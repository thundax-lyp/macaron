//! Flat, private local directory. Requires cooperative writers, stable ancestors,
//! per-store locks and atomic same-directory rename. No network filesystem or
//! hostile concurrent filesystem mutation support.
#[cfg(windows)]
pub mod ntfs;
#[cfg(windows)]
mod windows;
use crate::{
    contracts::{Failure, LogicalThreadId, Revision, Storage},
    storage::{Capabilities, Error, Key, ObjectStore, Reference},
};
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
    pub(crate) codec: Option<crate::vault::Codec>,
    configured: Option<(File, PathBuf)>,
    // Only a locked Local publisher can establish this view. Content keys and
    // device references remain shared; only bootstrap slots are device-local.
    branch: Option<String>,
    committed: std::collections::HashSet<PathBuf>,
    interrupt: bool,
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
            configured: None,
            branch: None,
            committed: Default::default(),
            codec: None,
            interrupt: false,
            lose_ack: false,
        })
    }

    /// Test fault: abandon the next staged write before publication.
    #[doc(hidden)]
    pub fn interrupt_next_write(&mut self) {
        self.interrupt = true;
    }

    #[doc(hidden)]
    pub fn lose_next_ack(&mut self) {
        self.lose_ack = true;
    }

    pub(crate) fn replace_header(
        &mut self,
        guard: &File,
        key: &Key,
        data: &[u8],
    ) -> checks::Result<()> {
        self.publish_file(guard, &self.object(key).map_err(|_| checks::STATE)?, data)
            .map_err(|_| checks::STATE)
    }
    pub(crate) fn audit(&self, codec: &crate::vault::Codec) -> checks::Result<()> {
        use crate::vault::LOCKED;
        let key = Key::Named(codec.id.to_string());
        let r = self.read_ref("repository").map_err(|_| LOCKED)?;
        if r.version != 1 || r.object != key {
            return Err(LOCKED);
        }
        let header = self.object(&key).map_err(|_| LOCKED)?;
        let reference = self.reference("repository").map_err(|_| LOCKED)?;
        for e in fs::read_dir(&self.root).map_err(|_| LOCKED)? {
            let path = e.map_err(|_| LOCKED)?.path();
            #[cfg(windows)]
            if windows::is_lock(&path).map_err(|_| LOCKED)? {
                continue;
            }
            if path == header || path == reference {
                continue;
            }
            let name = path.file_name().and_then(|s| s.to_str()).ok_or(LOCKED)?;
            codec
                .decode(name, &read(&path).map_err(|_| LOCKED)?)
                .map_err(|_| LOCKED)?;
        }
        Ok(())
    }
    fn address(&self, name: String) -> PathBuf {
        self.root.join(
            self.codec
                .as_ref()
                .map_or_else(|| name.clone(), |c| c.address(&name)),
        )
    }
    fn load(&self, path: &Path) -> Result<Vec<u8>> {
        let data = read(path)?;
        match &self.codec {
            Some(c) => c.decode(
                path.file_name()
                    .and_then(|s| s.to_str())
                    .ok_or(Error::Denied)?,
                &data,
            ),
            None => Ok(data),
        }
    }
    fn object(&self, key: &Key) -> Result<PathBuf> {
        if let (Some(branch), Key::Named(slot)) = (&self.branch, key) {
            if slot == "backup:first" || slot.starts_with("backup:first:") {
                return self.object(&Key::Named(format!("{branch}:{slot}")));
            }
        }
        let encoded = serde_json::to_vec(&Target::from_key(key)?).map_err(|_| Error::Unknown)?;
        let name = format!("obj-{:x}", Sha256::digest(encoded));
        if self
            .codec
            .as_ref()
            .is_some_and(|c| key == &Key::Named(c.id.to_string()))
        {
            return Ok(self.root.join(name));
        }
        Ok(self.address(name))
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

    // Each operation owns its own descriptor. Drop releases the lock on all exits.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn initialize_empty(&mut self, dir: &File, key: &Key, bytes: &[u8]) -> Result<()> {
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
    pub(crate) fn configured(&mut self, dir: File, key: &Key, bytes: &[u8]) -> Result<()> {
        let r = self.read_ref("repository")?;
        if r.version != 1 || &r.object != key || self.get(key)? != bytes {
            return Err(Error::Denied);
        }
        self.configured = Some((dir, self.object(key)?));
        Ok(())
    }

    pub(crate) fn device_refs(&self) -> Result<Vec<String>> {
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

    pub(crate) fn select_branch(
        &mut self,
        name: String,
        refs: &[String],
        markers: &[Key],
    ) -> Result<()> {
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
    pub(crate) fn check_staging(&self, markers: &[Key]) -> Result<()> {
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
            if self.object(&crate::objects::ObjectRef::seal(&self.load(&path)?).key())? != path {
                return Err(Error::Conflict);
            }
        }
        Ok(())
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
        let encrypted;
        let bytes = if let Some(codec) = &self.codec {
            encrypted = codec.encode(
                path.file_name()
                    .and_then(|s| s.to_str())
                    .ok_or(Error::Denied)?,
                bytes,
            )?;
            &encrypted[..]
        } else {
            bytes
        };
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
        if std::mem::take(&mut self.interrupt) {
            file.write_all(&bytes[..bytes.len() / 2]).map_err(failure)?;
            return Err(Error::Unknown);
        }
        file.write_all(bytes).map_err(failure)?;
        file.sync_all().map_err(failure)?;
        drop(file);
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
                    if !self.committed.is_empty()
                        && self
                            .object(&crate::objects::ObjectRef::seal(&self.load(&path)?).key())?
                            == path
                    {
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
        if let Some(c) = &self.codec {
            let (k, b) = checks::metadata(c.id);
            if &k == key {
                return Ok(b);
            }
        }
        self.load(&self.object(key)?)
    }

    fn put(&mut self, key: &Key, bytes: &[u8]) -> Result<()> {
        let (dir, _pin) = self.writer()?;
        let path = self.object(key)?;
        match self.load(&path) {
            Ok(old) if old == bytes => Ok(()),
            Ok(_) => Err(Error::Conflict),
            Err(Error::Missing) => self.publish_file(&dir, &path, bytes),
            Err(e) => Err(e),
        }
    }

    fn read_ref(&self, name: &str) -> Result<Reference> {
        check_directory(&self.root)?;
        let path = self.reference(name)?;
        let data = if name == "repository" {
            read(&path)?
        } else {
            self.load(&path)?
        };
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
        if name == "repository" && self.codec.is_some() {
            return Err(Error::Denied);
        }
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
pub fn create_dir(path: &Path) -> io::Result<()> {
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(builder, 0o700);
    builder.create(path)
}

#[derive(Clone, Copy)]
pub enum LockMode {
    Shared,
    Exclusive,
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
