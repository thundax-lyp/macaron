//! Flat, private local directory. Requires cooperative writers, stable ancestors,
//! per-store locks and atomic same-directory rename. No network filesystem or
//! hostile concurrent filesystem mutation support.
mod limits;
#[cfg(windows)]
pub mod ntfs;
#[cfg(windows)]
mod windows;
use crate::{
    contracts::{Failure, LogicalThreadId, Revision, Storage},
    storage::{Capabilities, Error, Key, ObjectStore, Reference},
};
pub use checks::rename_exclusive;
pub use limits::full;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Component, Path, PathBuf},
};

type Result<T, E = Error> = std::result::Result<T, E>;

fn failure(e: io::Error) -> Error {
    use io::ErrorKind::*;
    if full(&e) {
        return Error::Capacity;
    }
    match e.kind() {
        PermissionDenied | ReadOnlyFilesystem => Error::Denied,
        Unsupported => Error::Unsupported,
        AlreadyExists => Error::Conflict,
        _ => Error::Unknown,
    }
}

fn validate(s: &str) -> Result<()> {
    if matches!(s, "" | "." | "..") || s.contains(['/', '\\', '\0']) {
        return Err(Error::Denied);
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
enum Target {
    Named(String),
    Archive(String, String),
}

impl Target {
    fn from_key(key: &Key) -> Result<Self> {
        Ok(match key {
            Key::Named(s) => {
                validate(s)?;
                Self::Named(s.clone())
            }
            Key::Archive(r) => {
                validate(&r.logical_thread_id.0)?;
                validate(&r.source_revision)?;
                Self::Archive(r.logical_thread_id.0.clone(), r.source_revision.clone())
            }
        })
    }

    fn into_key(self) -> Key {
        match self {
            Self::Named(s) => Key::Named(s),
            Self::Archive(id, source_revision) => Key::Archive(Revision {
                logical_thread_id: LogicalThreadId(id),
                source_revision,
            }),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    name: String,
    version: u64,
    target: Target,
}

pub struct Local {
    root: PathBuf,
    check_reads: bool,
    configured: Option<(File, PathBuf)>,
    // Only a locked Local publisher can establish this view. Content keys and
    // device references remain shared; only bootstrap slots are device-local.
    branch: Option<String>,
    committed: std::collections::HashSet<PathBuf>,
    pending_markers: std::collections::HashMap<PathBuf, Option<crate::objects::ObjectRef>>,
    limits: limits::Limits,
    interrupt: Option<io::ErrorKind>,
    lose_ack: bool,
}

fn regular(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    if windows::reparse(m) {
        return false;
    }
    m.is_file()
}

fn check_directory(root: &Path) -> Result<()> {
    for path in root.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        #[cfg(windows)]
        if !path.has_root() {
            break; // A bare drive prefix refers to the drive's current directory.
        }
        let meta = fs::symlink_metadata(path).map_err(failure)?;
        #[cfg(windows)]
        if windows::reparse(&meta) {
            return Err(Error::Denied);
        }
        if !meta.is_dir() {
            return Err(Error::Denied);
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    match fs::symlink_metadata(path) {
        Ok(m) if regular(&m) => fs::read(path).map_err(failure),
        Ok(_) => Err(Error::Denied),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Error::Missing),
        Err(e) => Err(failure(e)),
    }
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

impl Local {
    /// Open an existing directory. Resolve trusted system aliases (e.g. /tmp)
    /// before supplying the path. Never initialize a missing store implicitly.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        if !cfg!(any(unix, windows)) {
            return Err(Error::Unsupported);
        }
        #[cfg(windows)]
        windows::validate_root(root.as_ref())?;
        let root = std::path::absolute(root).map_err(failure)?;
        // Strip trailing separators without resolving links or parent components.
        let root: PathBuf = root.components().collect();
        if root.components().any(|c| c == Component::ParentDir) {
            return Err(Error::Denied);
        }
        check_directory(&root)?;
        Ok(Self {
            root,
            check_reads: false,
            configured: None,
            branch: None,
            committed: Default::default(),
            pending_markers: Default::default(),
            limits: Default::default(),
            interrupt: None,
            lose_ack: false,
        })
    }

    fn address(&self, name: String) -> PathBuf {
        self.root.join(name)
    }
    fn load(&self, path: &Path) -> Result<Vec<u8>> {
        if self.check_reads {
            checks::ensure_file(path).map_err(|_| Error::Denied)?;
        }
        read(path)
    }

    fn is_valid_object_file(&self, path: &Path) -> Result<bool> {
        let object = crate::objects::ObjectRef::seal(&self.load(path)?);
        Ok(self.object(&object.key())? == path)
    }

    fn object(&self, key: &Key) -> Result<PathBuf> {
        if let (Some(branch), Key::Named(slot)) = (&self.branch, key) {
            if slot == "backup:first" || slot.starts_with("backup:first:") {
                return self.object(&Key::Named(format!("{branch}:{slot}")));
            }
        }
        Ok(self.address(object_name(key)?))
    }

    fn reference(&self, name: &str) -> Result<PathBuf> {
        validate(name)?;
        let file = format!("ref-{:x}", Sha256::digest(name));
        Ok(if name == "repository" {
            self.root.join(file)
        } else {
            self.address(file)
        })
    }

    fn writer(&self) -> Result<(File, Option<File>)> {
        if let Some((dir, _)) = &self.configured {
            return Ok((dir.try_clone().map_err(failure)?, None));
        }
        check_directory(&self.root)?;
        #[cfg(windows)]
        let pin = Some(ntfs::writer_pin(&self.root)?);
        #[cfg(not(windows))]
        let pin = None;
        #[cfg(windows)]
        let dir = windows::open_lock(&self.root)?;
        #[cfg(not(windows))]
        let dir = File::open(&self.root).map_err(failure)?;
        dir.lock().map_err(failure)?;
        Ok((dir, pin))
    }

    fn publish_file(&mut self, dir: &File, path: &Path, bytes: &[u8]) -> Result<()> {
        self.check_size(path, bytes.len() as u64, 0)?;
        self.stage_file(dir, path, bytes).map_err(|e| {
            if e == Error::Capacity {
                self.limit(
                    path,
                    "目标卷空间不足或触及文件系统限制，实际可用额度未知".into(),
                )
            } else {
                e
            }
        })
    }
    fn stage_file(&mut self, dir: &File, path: &Path, bytes: &[u8]) -> Result<()> {
        // A crashed writer may leave an unowned file. Never reuse or remove it.
        let mut index = 0u64;
        let (stage, mut file) = loop {
            let temp = self.root.join(format!(".pending-{index}"));
            match create_file(&temp) {
                Ok(file) => break (Stage(temp), file),
                // Windows may report access denied for CREATE_NEW on a junction.
                // Skip only a confirmed occupied slot, never a missing or inaccessible path.
                #[cfg(windows)]
                Err(e)
                    if e.kind() == io::ErrorKind::PermissionDenied
                        && temp.symlink_metadata().is_ok_and(|m| windows::reparse(&m)) =>
                {
                    index = index.checked_add(1).ok_or(Error::Unknown)?;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    index = index.checked_add(1).ok_or(Error::Unknown)?;
                }
                Err(e) => return Err(failure(e)),
            }
        };
        if let Some(kind) = self.interrupt.take() {
            file.write_all(&bytes[..bytes.len() / 2]).map_err(failure)?;
            return Err(failure(kind.into()));
        }
        file.write_all(bytes).map_err(failure)?;
        file.sync_all().map_err(failure)?;
        drop(file);
        if read(&stage.0)? != bytes {
            return Err(Error::Conflict);
        }
        #[cfg(windows)]
        windows::publish(dir, &stage.0, path)?;
        #[cfg(not(windows))]
        {
            fs::rename(&stage.0, path).map_err(failure)?;
            dir.sync_all().map_err(|_| Error::Unknown)?;
        }
        if std::mem::take(&mut self.lose_ack) {
            return Err(Error::Unknown);
        }
        Ok(())
    }
}

impl ObjectStore for Local {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            read: true,
            write: true,
            conditional: true,
        }
    }

    fn is_empty(&self) -> Result<bool> {
        check_directory(&self.root)?;
        if let Some((_, object)) = &self.configured {
            let reference = self.reference("repository")?;
            for entry in fs::read_dir(&self.root).map_err(failure)? {
                let path = entry.map_err(failure)?.path();
                #[cfg(windows)]
                if windows::is_lock(&path)? {
                    continue;
                }
                if &path != object && path != reference && !self.committed.contains(&path) {
                    if !self.committed.is_empty() && self.is_valid_object_file(&path)? {
                        continue;
                    }
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let mut entries = fs::read_dir(&self.root).map_err(failure)?;
        #[cfg(windows)]
        {
            windows::empty(&mut entries)
        }
        #[cfg(not(windows))]
        Ok(entries.next().transpose().map_err(failure)?.is_none())
    }

    fn get(&self, key: &Key) -> Result<Vec<u8>> {
        check_directory(&self.root)?;
        self.load(&self.object(key)?)
    }

    fn put(&mut self, key: &Key, bytes: &[u8]) -> Result<()> {
        let (dir, _pin) = self.writer()?;
        let path = self.object(key)?;
        match self.load(&path) {
            Ok(old) if old == bytes => Ok(()),
            Ok(_) => Err(Error::Conflict),
            Err(Error::Missing) => {
                self.publish_file(&dir, &path, bytes)?;
                if let Some(slot) = self.pending_markers.get_mut(&path) {
                    *slot = Some(crate::objects::ObjectRef::seal(bytes));
                }
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn read_ref(&self, name: &str) -> Result<Reference> {
        check_directory(&self.root)?;
        let path = self.reference(name)?;
        let data = self.load(&path)?;
        let record: Record = serde_json::from_slice(&data).map_err(|_| Error::Unknown)?;
        if record.name != name || record.version == 0 {
            return Err(Error::Unknown);
        }
        let object = record.target.into_key();
        Target::from_key(&object)?;
        Ok(Reference {
            version: record.version,
            object,
        })
    }

    fn compare_exchange(&mut self, name: &str, expected: Option<u64>, object: &Key) -> Result<()> {
        let (dir, _pin) = self.writer()?;
        let current = match self.read_ref(name) {
            Ok(r) => Some(r.version),
            Err(Error::Missing) => None,
            Err(e) => return Err(e),
        };
        if current != expected {
            return Err(Error::Conflict);
        }
        self.get(object)?;
        let record = Record {
            name: name.to_owned(),
            version: expected
                .unwrap_or_default()
                .checked_add(1)
                .ok_or(Error::Conflict)?,
            target: Target::from_key(object)?,
        };
        let bytes = serde_json::to_vec(&record).map_err(|_| Error::Unknown)?;
        self.publish_file(&dir, &self.reference(name)?, &bytes)
    }
}
impl Storage for Local {
    type Content = Vec<u8>;
    fn read(&self, revision: &Revision) -> Result<Self::Content, Failure> {
        Ok(self.get(&Key::Archive(revision.clone()))?)
    }
    fn publish(&mut self, revision: &Revision, content: &Self::Content) -> Result<(), Failure> {
        Ok(self.put(&Key::Archive(revision.clone()), content)?)
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub(crate) mod checks;
#[cfg(target_os = "macos")]
pub(crate) mod scan_guard;

/// Compare directory boundaries, including mixed drive and verbatim paths.
pub fn overlap(a: &Path, b: &Path) -> bool {
    #[cfg(windows)]
    {
        let normalize = |p: &Path| {
            let text = p.to_string_lossy();
            PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text).to_uppercase())
        };
        let (a, b) = (normalize(a), normalize(b));
        a.starts_with(&b) || b.starts_with(&a)
    }
    #[cfg(not(windows))]
    {
        a.starts_with(b) || b.starts_with(a)
    }
}

pub fn same_root(a: &Path, b: &Path) -> bool {
    if a.as_os_str() == b.as_os_str() {
        return true;
    }
    #[cfg(windows)]
    {
        ntfs::canonical(a)
            && ntfs::canonical(b)
            && a.canonicalize()
                .is_ok_and(|full| b.canonicalize().is_ok_and(|other| full == other))
    }
    #[cfg(unix)]
    false
}

pub use checks::private_path;

// The caller supplies a checked private parent and owns publication/sync.
pub fn create_file(path: &Path) -> io::Result<File> {
    let mut opts = File::options();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.write(true).create_new(true).open(path)
}
#[cfg(unix)]
fn create_child(parent: &File, name: &Path) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    if name.file_name() != Some(name.as_os_str()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let leaf = std::ffi::CString::new(name.as_os_str().as_encoded_bytes())?;
    // SAFETY: a live directory descriptor and one NUL-terminated component.
    if unsafe { libc::mkdirat(parent.as_raw_fd(), leaf.as_ptr(), 0o700) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn create_dir(path: &Path) -> io::Result<()> {
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(builder, 0o700);
    builder.create(path)
}

/// The file is the guard. Windows deliberately serializes readers as well.
pub fn try_directory_lock(path: &Path, mode: LockMode) -> Option<File> {
    #[cfg(windows)]
    {
        let _ = mode;
        ntfs::lock(path)
    }
    #[cfg(unix)]
    {
        let file = File::open(path).ok()?;
        match mode {
            LockMode::Shared => file.try_lock_shared().ok()?,
            LockMode::Exclusive => file.try_lock().ok()?,
        }
        Some(file)
    }
}

pub fn effective_uid() -> u32 {
    #[cfg(unix)]
    // SAFETY: geteuid has no pointer arguments.
    unsafe {
        libc::geteuid()
    }
    #[cfg(windows)]
    {
        0
    } // Compatibility field only. NTFS checks the process token.
}

pub(crate) fn object_name(key: &Key) -> Result<String> {
    let encoded = serde_json::to_vec(&Target::from_key(key)?).map_err(|_| Error::Unknown)?;
    Ok(format!("obj-{:x}", Sha256::digest(encoded)))
}

use macaron_core::storage::local::{self as contract, Files, LockMode, Notice, RepositoryScan};
impl contract::Scan for checks::Stamp {
    fn check(&self, p: &Path) -> checks::Result<()> {
        self.check(p)
    }
}
#[cfg(target_os = "macos")]
impl contract::Watch for scan_guard::Guard {
    fn current(&self, root: &Path) -> Option<RepositoryScan> {
        Some(std::rc::Rc::new(self.current(root)?))
    }
}
use contract::Archive;
use macaron_core::{objects::ObjectRef, storage::local::RecordError, sync::baseline::Baseline};
impl Archive for Local {
    fn read_record(&self, name: &str) -> Result<(Reference, Vec<u8>), RecordError> {
        let head = self.read_ref(name)?;
        let raw = self.get(&head.object).map_err(|e| match e {
            Error::Missing => RecordError::Corrupt,
            other => other.into(),
        })?;
        if ObjectRef::seal(&raw).key() != head.object {
            return Err(RecordError::Corrupt);
        }
        Ok((head, raw))
    }
    fn commit_record(&mut self, name: &str, expected: Option<u64>, raw: &[u8]) -> Result<u64> {
        let version = expected
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(Error::Conflict)?;
        let key = ObjectRef::seal(raw).key();
        self.put(&key, raw)?;
        if self.get(&key)? != raw {
            return Err(Error::Unknown);
        }
        self.compare_exchange(name, expected, &key)?;
        let head = self.read_ref(name).map_err(|_| Error::Unknown)?;
        if head.version != version
            || head.object != key
            || self.get(&key).map_err(|_| Error::Unknown)? != raw
        {
            return Err(Error::Unknown);
        }
        Ok(version)
    }
    fn baseline_bytes(&self, b: &Baseline) -> Result<Vec<u8>, RecordError> {
        if !b.valid() {
            return Err(RecordError::Corrupt);
        }
        serde_json::to_vec(b).map_err(|_| RecordError::Corrupt)
    }
    fn baseline(
        &self,
        name: &str,
        scope: (&str, &str, &str),
    ) -> Result<Option<(Reference, Baseline)>, RecordError> {
        let (head, raw) = match self.read_record(name) {
            Err(RecordError::Storage(Error::Missing)) => return Ok(None),
            result => result?,
        };
        let (dataset, project, thread) = scope;
        let row: Baseline = serde_json::from_slice(&raw).map_err(|_| RecordError::Corrupt)?;
        if !row.matches(dataset, project, thread) || self.baseline_bytes(&row)? != raw {
            return Err(RecordError::Corrupt);
        }
        Ok(Some((head, row)))
    }
    /// Test fault: abandon the next staged write before publication.
    #[doc(hidden)]
    fn interrupt_next_write(&mut self) {
        self.interrupt = Some(io::ErrorKind::Other);
    }

    fn fill_next_write(&mut self) {
        self.interrupt = Some(io::ErrorKind::StorageFull);
    }

    #[doc(hidden)]
    fn lose_next_ack(&mut self) {
        self.lose_ack = true;
    }

    // Each operation owns its own descriptor. Drop releases the lock on all exits.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn initialize_empty(&mut self, dir: &File, key: &Key, bytes: &[u8]) -> Result<()> {
        if !self.is_empty()? {
            return Err(Error::Conflict);
        }
        let record = Record {
            name: "repository".into(),
            version: 1,
            target: Target::from_key(key)?,
        };
        self.publish_file(dir, &self.object(key)?, bytes)?;
        self.publish_file(
            dir,
            &self.reference("repository")?,
            &serde_json::to_vec(&record).map_err(|_| Error::Unknown)?,
        )
    }

    // Only the checked setup pair is outside the publication namespace.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn configured(&mut self, dir: File, key: &Key, bytes: &[u8]) -> Result<()> {
        let r = self.read_ref("repository")?;
        if r.version != 1 || &r.object != key || self.get(key)? != bytes {
            return Err(Error::Denied);
        }
        self.configured = Some((dir, self.object(key)?));
        Ok(())
    }

    fn device_refs(&self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(failure)? {
            let path = entry.map_err(failure)?.path();
            if !path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("ref-"))
                || path == self.reference("repository")?
            {
                continue;
            }
            let record: Record =
                serde_json::from_slice(&self.load(&path)?).map_err(|_| Error::Denied)?;
            if self.reference(&record.name)? != path {
                return Err(Error::Denied);
            }
            names.push(record.name);
        }
        Ok(names)
    }

    fn select_branch(&mut self, name: String, refs: &[String], markers: &[Key]) -> Result<()> {
        if self.configured.is_none() || !name.starts_with("device:") {
            return Err(Error::Denied);
        }
        for reference in refs {
            self.committed.insert(self.reference(reference)?);
        }
        for marker in markers {
            self.committed.insert(self.object(marker)?);
        }
        self.branch = Some(name);
        Ok(())
    }

    /// Before a first publication only the setup pair, the bootstrap marker
    /// and intact immutable staged objects may coexist. Reject foreign refs.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn check_staging(&self, markers: &[Key]) -> Result<()> {
        let (_, object) = self.configured.as_ref().ok_or(Error::Denied)?;
        let reference = self.reference("repository")?;
        let allowed = markers
            .iter()
            .map(|k| self.object(k))
            .collect::<Result<std::collections::HashSet<_>>>()?;
        for entry in fs::read_dir(&self.root).map_err(failure)? {
            let path = entry.map_err(failure)?.path();
            #[cfg(windows)]
            if windows::is_lock(&path)? {
                continue;
            }
            if &path == object
                || path == reference
                || allowed.contains(&path)
                || self.committed.contains(&path)
            {
                continue;
            }
            if !self.is_valid_object_file(&path)? {
                return Err(Error::Conflict);
            }
        }
        Ok(())
    }

    // Only record files created by this attempt under the configured writer lock.
    fn track_marker(&mut self, key: &Key) -> Result<()> {
        self.configured.as_ref().ok_or(Error::Denied)?;
        self.pending_markers.insert(self.object(key)?, None);
        Ok(())
    }

    fn discard_markers(&mut self) -> Result<()> {
        let (_dir, _pin) = self.writer()?;
        for (path, seal) in std::mem::take(&mut self.pending_markers) {
            let Some(expected) = seal else { continue };
            if expected.verify(&self.load(&path)?).is_err() {
                return Err(Error::Conflict);
            }
            fs::remove_file(path).map_err(failure)?;
        }
        #[cfg(unix)]
        _dir.sync_all().map_err(failure)?;
        Ok(())
    }

    fn set_limits(&mut self, dir: &Path, dataset: uuid::Uuid, notice: Notice) -> Option<()> {
        self.set_limits(dir, dataset, notice)
    }
    fn capacity_failed(&self) -> bool {
        self.capacity_failed()
    }
    fn check_stage(&self, key: &Key, size: u64) -> Result<()> {
        self.check_stage(key, size)
    }
    fn check_first(&self, name: &str, root: &Key, seal: u64) -> Result<()> {
        self.check_first(name, root, seal)
    }

    fn check_restore_reads(
        mut self: Box<Self>,
        scan: Option<&RepositoryScan>,
    ) -> Option<contract::Local> {
        if let Some(checked) = scan {
            checked.check(&self.root).ok()?;
            self.check_reads = true;
        }
        Some(self)
    }
}
#[cfg(windows)]
use ntfs::replace;
#[cfg(unix)]
fn replace(stage: &Path, target: &Path) -> Result<()> {
    fs::rename(stage, target).map_err(failure)
}

fn publish_record(stage: &Path, target: &Path) -> Result<()> {
    replace(stage, target)?;
    #[cfg(unix)]
    File::open(target.parent().ok_or(Error::Denied)?)
        .and_then(|dir| dir.sync_all())
        .map_err(failure)?;
    Ok(())
}

pub const FILES: Files = Files {
    task_lock,
    open: |p| Ok(Box::new(Local::open(p)?)),
    checked_target: |h, s, t| {
        let (store, lock) = checks::checked_target(h, s, t)?;
        Ok((Box::new(store), lock))
    },
    scan: |p| Ok(std::rc::Rc::new(checks::Stamp::new(p)?)),
    #[cfg(target_os = "macos")]
    watch: |p| Some(Box::new(scan_guard::Guard::new(p)?)),
    #[cfg(unix)]
    change_stamp: checks::change_stamp,
    publish_record,
    replace,
    #[cfg(unix)]
    no_extended_acl: checks::no_extended_acl,
    private: checks::private,
    absent: checks::absent,
    writable_local: checks::writable_local,
    lock: checks::lock,
    ensure_files: checks::ensure_files,
    ensure_file: checks::ensure_file,
    read_setup: checks::read_setup,
    fingerprint: checks::fingerprint,
    directory_id: checks::directory_id,
    handle_id: checks::handle_id,
    private_path: checks::private_path,
    owner_field: checks::owner_field,
    resource_stamp: checks::resource_stamp,
    rename_exclusive: checks::rename_exclusive,
    #[cfg(unix)]
    create_child,
    create_dir,
    create_file,
    effective_uid,
    try_directory_lock,
    same_root,
    overlap,
    full,
};

// Independent of HOME and TMPDIR. Never unlink a live lock or reclaim it by age.
#[cfg(unix)]
fn task_lock(key: &str) -> io::Result<contract::TaskGuard> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    // Empty lock directories contain no payload. A UUID shared by multiple
    // local accounts must have a single inode even with different TMPDIRs.
    let path = Path::new("/tmp").join(format!("macaron-writer-{:x}", Sha256::digest(key)));
    match fs::DirBuilder::new().mode(0o555).create(&path) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    let guard = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY)
        .open(&path)?;
    guard.try_lock()?;
    Ok(Box::new(guard))
}

#[cfg(windows)]
fn task_lock(key: &str) -> io::Result<contract::TaskGuard> {
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::CreateEventW,
    };
    let name: Vec<_> = format!("Global\\MacaronWriter-{:x}\0", Sha256::digest(key))
        .encode_utf16()
        .collect();
    // SAFETY: terminated UTF-16 name, default security, no inheritance.
    let raw = unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: read the creation result before any intervening system call.
    let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // SAFETY: CreateEventW returned an owned, non-null handle.
    let guard = unsafe { std::os::windows::io::OwnedHandle::from_raw_handle(raw) };
    if exists {
        return Err(io::ErrorKind::WouldBlock.into());
    }
    Ok(Box::new(guard))
}
