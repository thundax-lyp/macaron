use crate::{local::Local, storage::ObjectStore};
use std::{
    ffi::{CStr, CString},
    fs::{self, File},
    io::ErrorKind,
    os::unix::fs::MetadataExt,
    path::Path,
};

type Result<T> = std::result::Result<T, &'static str>;
const UNSAFE: &str = "请使用当前用户独占的规范绝对目录，权限设为 0700。";
const ACCESS: &str = "无法确认本地目录可读写和条件发布能力，请检查权限、文件系统和目录锁。";

fn private(path: &Path) -> Result<()> {
    let m = path.symlink_metadata().map_err(|_| UNSAFE)?;
    // SAFETY: geteuid takes no pointers.
    if !m.is_dir()
        || m.uid() != unsafe { libc::geteuid() }
        || m.mode() & 0o7777 != 0o700
        || path.canonicalize().map_err(|_| UNSAFE)?.as_os_str() != path.as_os_str()
    {
        return Err(UNSAFE);
    }
    Ok(())
}

fn absent(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(_) => Err(ACCESS),
    }
}

// Darwin sys/acl.h. A mode-only preview cannot reason about inherited ACEs
// or delete_child, so accept only the absence of an extended ACL.
fn no_extended_acl(fd: libc::c_int) -> Result<()> {
    use libc::{c_int, c_void};
    const ACL_TYPE_EXTENDED: c_int = 0x100;
    unsafe extern "C" {
        fn acl_get_fd_np(fd: c_int, kind: c_int) -> *mut c_void;
        fn acl_free(acl: *mut c_void) -> c_int;
    }
    // SAFETY: the caller retains the open descriptor. A non-null ACL is
    // owned by this call and released once using the matching Darwin API.
    let acl = unsafe { acl_get_fd_np(fd, ACL_TYPE_EXTENDED) };
    if !acl.is_null() {
        unsafe { acl_free(acl) };
        return Err(ACCESS);
    }
    if std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT) {
        return Ok(());
    }
    Err(ACCESS)
}

fn writable_local(dir: &File, path: &Path) -> Result<()> {
    use std::os::{fd::AsRawFd, macos::fs::MetadataExt as DarwinMetadata};
    no_extended_acl(dir.as_raw_fd())?;
    // Append-only directories allow creation but prevent replacing a reference.
    let flags = dir.metadata().map_err(|_| ACCESS)?.st_flags();
    if flags & (libc::UF_APPEND | libc::SF_APPEND | libc::UF_IMMUTABLE | libc::SF_IMMUTABLE) != 0 {
        return Err(ACCESS);
    }
    let name = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|_| UNSAFE)?;
    let mut buf = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: live descriptor, writable statfs buffer, NUL-terminated path.
    let info = unsafe {
        if libc::fstatfs(dir.as_raw_fd(), buf.as_mut_ptr()) != 0
            || libc::access(name.as_ptr(), libc::R_OK | libc::W_OK | libc::X_OK) != 0
        {
            return Err(ACCESS);
        }
        buf.assume_init()
    };
    // SAFETY: Darwin returns a NUL-terminated filesystem name.
    let kind = unsafe { CStr::from_ptr(info.f_fstypename.as_ptr()) };
    if info.f_flags & (libc::MNT_LOCAL | libc::MNT_RDONLY) as u32 != libc::MNT_LOCAL as u32
        || !matches!(kind.to_bytes(), b"apfs" | b"hfs")
    {
        return Err(ACCESS);
    }
    Ok(())
}

fn checked_target(home: &Path, source: &Path, target: &Path) -> Result<(Local, File)> {
    private(target)?;
    let config = home.join(".macaron");
    // Accept an absent source leaf only under a canonical existing parent.
    let existing = if absent(source)? {
        source.parent().ok_or(UNSAFE)?
    } else {
        source
    };
    if !source.is_absolute()
        || !existing.is_dir()
        || existing.canonicalize().map_err(|_| UNSAFE)?.as_os_str() != existing.as_os_str()
    {
        return Err(UNSAFE);
    }
    for (a, b) in [(source, target), (source, &config), (&config, target)] {
        if a.starts_with(b) || b.starts_with(a) {
            return Err("来源、本机配置和存储目录必须相互独立。");
        }
    }
    let local = Local::open(target).map_err(|_| ACCESS)?;
    let caps = local.capabilities();
    if !(caps.read && caps.write && caps.conditional) {
        return Err(ACCESS);
    }
    let dir = File::open(target).map_err(|_| ACCESS)?;
    dir.try_lock().map_err(|_| ACCESS)?;
    writable_local(&dir, target)?;
    Ok((local, dir))
}

use crate::{identity::Device, storage::Key};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    os::{
        fd::AsRawFd,
        unix::fs::{DirBuilderExt, OpenOptionsExt},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const STALE: &str = "确认已失效或已取消。请重新检查目标。";
const STATE: &str = "本机状态不完整或与仓库不符，请保留现场并检查配置和仓库引用。";
type Comparison = fn(&Path, u32, bool, &Value) -> Option<[u8; 32]>;

fn lock(path: &Path) -> Result<File> {
    private(path)?;
    let file = File::open(path).map_err(|_| ACCESS)?;
    file.try_lock().map_err(|_| ACCESS)?;
    writable_local(&file, path)?;
    Ok(file)
}
fn ensure_files(dir: &Path) -> Result<()> {
    for f in fs::read_dir(dir).map_err(|_| STATE)? {
        let path = f.map_err(|_| STATE)?.path();
        ensure_file(&path)?;
    }
    Ok(())
}
fn ensure_file(path: &Path) -> Result<()> {
    let m = path.symlink_metadata().map_err(|_| STATE)?;
    // SAFETY: geteuid takes no pointers.
    if !m.is_file()
        || m.uid() != unsafe { libc::geteuid() }
        || m.nlink() != 1
        || m.mode() & 0o7777 != 0o600
    {
        return Err(STATE);
    }
    no_extended_acl(File::open(path).map_err(|_| STATE)?.as_raw_fd())
}
fn stamp(path: &Path) -> Result<Value> {
    if absent(path)? {
        return Ok(Value::Null);
    }
    let m = path.symlink_metadata().map_err(|_| ACCESS)?;
    Ok(json!([m.dev(), m.ino(), m.ctime(), m.ctime_nsec()]))
}
fn mkdir(path: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(path)
        .map_err(|_| STATE)?;
    private(path)
}
fn metadata(dataset: Uuid) -> (Key, Vec<u8>) {
    (
        Key::Named(dataset.to_string()),
        json!({"dataset":dataset,"version":1,"encrypted":false})
            .to_string()
            .into_bytes(),
    )
}
fn sync(file: &File) -> Result<()> {
    file.sync_all().map_err(|_| STATE)
}
pub enum Outcome {
    Empty,
    Candidate(String),
    Saved(Value),
    Legacy,
}
pub fn configure(
    home: &Path,
    source: &Path,
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
) -> Result<Outcome> {
    configure_inner(home, source, requested, answer, key, None)
}

/// Supply a freshly enumerated native candidate. With sync set, only verify
/// the saved mapping. This never grants access to threads or attachments.
/// Recheck before capture and publication, since locks end on return.
pub struct Selection<'a> {
    pub project: &'a crate::capture::Candidate,
    pub sync: Option<&'a str>,
    pub answer: Option<&'a str>,
}

// Hold the same configuration lock across token consumption, native
// enumeration and save. An unavailable source cannot resurrect a reply.
fn read_setup(path: &Path) -> Result<Value> {
    ensure_file(path)?;
    let raw = fs::read(path).map_err(|_| STATE)?;
    let c: Value = serde_json::from_slice(&raw).map_err(|_| STATE)?;
    if c.to_string().as_bytes() != raw {
        return Err(STALE);
    }
    Ok(c)
}
fn begin(home: &Path, answer: Option<&str>, requested: Option<&Path>) -> Result<File> {
    let dir = home.join(".macaron");
    let guard = lock(&dir)?;
    // Never invalidate another launcher's prompt before checking its target.
    if let Some(target) = requested {
        let saved = read_setup(&dir.join("setup.json"))?;
        if saved["target"].as_str().map(Path::new).map(Path::as_os_str) != Some(target.as_os_str())
        {
            return Err(STALE);
        }
    }
    let pending = dir.join("bind.pending");
    if let Some(answer) = answer {
        let (id, action) = answer.split_once('=').ok_or(STALE)?;
        verify_pending(&pending, id)?;
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
        if action == "cancel" {
            return Err("已暂缓绑定，原确认项已失效。");
        }
        if action != "bind" {
            return Err(STALE);
        }
    } else if !absent(&pending)? {
        ensure_file(&pending)?;
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
    }
    Ok(guard)
}

pub fn bind_project(
    home: &Path,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    bind_project_at(home, None, key, answer, enumerate)
}
/// Native services pin the launch target for proposals, replies and cancellation.
pub fn bind_project_at(
    home: &Path,
    requested: Option<&Path>,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    let guard = begin(home, answer, requested)?;
    let (source, project) = enumerate()?;
    selected(
        home,
        &source,
        key,
        Selection {
            project: &project,
            sync: None,
            answer,
        },
        guard,
    )
}

fn verify_pending(path: &Path, id: &str) -> Result<()> {
    ensure_file(path).map_err(|_| STALE)?;
    if fs::read_to_string(path).map_err(|_| STALE)? != id {
        return Err(STALE);
    }
    Ok(())
}

pub fn select(
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
) -> Result<Outcome> {
    if choice.sync.is_some() && choice.answer.is_some() {
        return Err(STALE);
    }
    let guard = if choice.sync.is_some() {
        lock(&home.join(".macaron"))?
    } else {
        begin(home, choice.answer, None)?
    };
    selected(home, source, key, choice, guard)
}

fn selected(
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
    guard: File,
) -> Result<Outcome> {
    match configure_inner(home, source, None, None, key, Some((choice, guard)))? {
        Outcome::Empty | Outcome::Legacy => Err("请先用 setup 初始化本机 Local 仓库。"),
        result => Ok(result),
    }
}

fn configure_inner(
    home: &Path,
    source: &Path,
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
    selection: Option<(Selection<'_>, File)>,
) -> Result<Outcome> {
    let home_lock = lock(home)?;
    let dir = home.join(".macaron");
    if !source.is_absolute()
        || source.starts_with(&dir)
        || dir.starts_with(source)
        || home.to_str().is_none()
    {
        return Err(UNSAFE);
    }
    // A missing leaf cannot be canonicalized. Under HOME reserve all
    // ASCII case variants and fail closed on unknown Unicode equivalences.
    if source.parent() == Some(home) {
        let leaf = source.file_name().and_then(|n| n.to_str()).ok_or(UNSAFE)?;
        if leaf.eq_ignore_ascii_case(".macaron") || (!leaf.is_ascii() && absent(source)?) {
            return Err(UNSAFE);
        }
    }
    let mut config_lock = if let Some((_, guard)) = &selection {
        Some(guard.try_clone().map_err(|_| STATE)?)
    } else if absent(&dir)? {
        None
    } else {
        Some(lock(&dir)?)
    };
    let path = dir.join("setup.json");
    let identity = dir.join("identity");
    let owner = home_lock.metadata().map_err(|_| ACCESS)?.uid();
    let open = |p: &Path| Local::open(p).map_err(|_| STATE);
    if config_lock.is_some() && !absent(&dir.join("local.json"))? {
        if requested.is_some() || !absent(&path)? {
            return Err(STATE);
        }
        return Ok(Outcome::Legacy);
    }
    let saved = if config_lock.is_some() && !absent(&path)? {
        if answer.is_some() {
            return Err(STALE);
        }
        Some(read_setup(&path)?)
    } else {
        if config_lock.is_some() && !open(&dir)?.is_empty().map_err(|_| STATE)? {
            return Err(STATE);
        }
        None
    };
    let target = match &saved {
        Some(c) => {
            let p = Path::new(c["target"].as_str().ok_or(STATE)?);
            if requested.is_some_and(|r| r.as_os_str() != p.as_os_str()) {
                return Err(STALE);
            }
            p
        }
        None => match requested {
            Some(p) => p,
            None => return Ok(Outcome::Empty),
        },
    };
    let (mut local, guard) = checked_target(home, source, target)?;
    let m = guard.metadata().map_err(|_| ACCESS)?;
    target.to_str().ok_or(UNSAFE)?;
    let target_id = json!([m.dev(), m.ino()]);
    let config = |dataset: Uuid, id: Uuid| json!({"version":2,"target":target,"directory":target_id,"dataset":dataset,"encrypted":false,"device":id,"bound":false,"redaction":"mask"});
    let verify = |store: &Local, dataset: Uuid, id: Uuid| -> Result<Outcome> {
        ensure_files(target)?;
        let _identity_lock = lock(&identity)?;
        ensure_file(&dir.join("comparison"))?;
        ensure_files(&identity)?;
        let device = Device::open(open(&identity)?).map_err(|_| STATE)?;
        let (object, bytes) = metadata(dataset);
        let reference = store.read_ref("repository").map_err(|_| STATE)?;
        if reference.version != 1
            || reference.object != object
            || store.get(&object).map_err(|_| STATE)? != bytes
            || device.source().id() != id
        {
            return Err(STATE);
        }
        key(&dir, owner, false, &config(dataset, id)).ok_or(STATE)?;
        drop(_identity_lock);
        let dataset_name = dataset.to_string();
        if let Some((choice, _)) = &selection {
            let context = Context {
                home,
                source,
                target,
                dataset: &dataset_name,
                device: id,
            };
            return context.apply(choice);
        }
        let bindings = crate::binding::Settings::open(&identity, &dataset_name, &[])
            .map_err(|_| STATE)?
            .bindings();
        Ok(Outcome::Saved(
            json!({"configured":true,"storage":"local","repository":dataset,"encrypted":false,"device":id,"bound":!bindings.is_empty(),"bindings":bindings,"redaction":"mask"}),
        ))
    };
    if let Some(ref c) = saved {
        let dataset = Uuid::parse_str(c["dataset"].as_str().ok_or(STATE)?).map_err(|_| STATE)?;
        let id = Uuid::parse_str(c["device"].as_str().ok_or(STATE)?).map_err(|_| STATE)?;
        if *c != config(dataset, id) {
            return Err(STATE);
        }
        return verify(&local, dataset, id);
    }
    if !local.is_empty().map_err(|_| ACCESS)? {
        return Err("目录非空，可能为锁定仓库或未知数据。请另选空目录，已有仓库须先验证并解锁。");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| STALE)?
        .as_secs();
    let token = |time: u64| -> Result<String> {
        let plan = json!([
            "local-mask-v2",
            time,
            home,
            stamp(home)?,
            stamp(&dir)?,
            source.to_str().ok_or(UNSAFE)?,
            stamp(source)?,
            target,
            stamp(target)?
        ]);
        Ok(format!("{time}-{:x}", Sha256::digest(plan.to_string())))
    };
    let Some(answer) = answer else {
        return Ok(Outcome::Candidate(token(now)?));
    };
    let id = answer.strip_suffix("=save").ok_or(STALE)?;
    let (issued, digest) = id.split_once('-').ok_or(STALE)?;
    let time = issued.parse::<u64>().map_err(|_| STALE)?;
    if !(now.saturating_sub(300)..=now).contains(&time)
        || issued != time.to_string()
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(STALE);
    }
    if id != token(time)? {
        return Ok(Outcome::Candidate(token(now)?));
    }
    if config_lock.is_none() {
        mkdir(&dir)?;
        config_lock = Some(lock(&dir)?);
        sync(&home_lock)?;
    }
    let config_lock = config_lock.ok_or(STATE)?;
    mkdir(&identity)?;
    let device = Device::initialize(open(&identity)?).map_err(|_| STATE)?;
    let id = device.source().id();
    let dataset = Uuid::new_v4();
    let c = config(dataset, id);
    key(&dir, owner, true, &c).ok_or(STATE)?;
    let pending = dir.join("pending");
    let mut file = File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&pending)
        .map_err(|_| STATE)?;
    file.write_all(c.to_string().as_bytes())
        .map_err(|_| STATE)?;
    sync(&file)?;
    sync(&config_lock)?;
    let (object, bytes) = metadata(dataset);
    let check = target.symlink_metadata().map_err(|_| ACCESS)?;
    if (check.dev(), check.ino()) != (m.dev(), m.ino()) {
        return Err(STALE);
    }
    private(target)?;
    writable_local(&guard, target)?;
    local
        .initialize_empty(&guard, &object, &bytes)
        .map_err(|_| STATE)?;
    let result = verify(&local, dataset, id)?;
    // Only the final exclusive rename commits. Preserve interrupted preparations.
    let name = |p: &Path| CString::new(p.as_os_str().as_encoded_bytes()).map_err(|_| STATE);
    // SAFETY: both C strings live through the Darwin call.
    if unsafe {
        libc::renamex_np(
            name(&pending)?.as_ptr(),
            name(&path)?.as_ptr(),
            libc::RENAME_EXCL,
        )
    } != 0
    {
        return Err(STATE);
    }
    sync(&config_lock)?;
    Ok(result)
}

struct Context<'a> {
    home: &'a Path,
    source: &'a Path,
    target: &'a Path,
    dataset: &'a str,
    device: Uuid,
}

impl Context<'_> {
    fn apply(&self, selection: &Selection<'_>) -> Result<Outcome> {
        use crate::binding::{Candidate, Choice, Policy, Root, Settings};
        let p = selection.project;
        let [path] = p.roots.as_slice() else {
            return Err(STALE);
        };
        let root = Path::new(path);
        let dir = self.home.join(".macaron");
        private(self.source)?;
        let identity = dir.join("identity");
        // One outstanding prompt per locked local configuration. Consume a
        // matching answer before checking mutable directory identities.
        let pending = dir.join("bind.pending");

        let fingerprint = |path: &Path| -> Result<Value> {
            let m = path.symlink_metadata().map_err(|_| STALE)?;
            if !m.is_dir()
                || path.canonicalize().map_err(|_| STALE)?.as_os_str() != path.as_os_str()
            {
                return Err(STALE);
            }
            Ok(json!([
                path,
                m.dev(),
                m.ino(),
                m.created().map_err(|_| STALE)?
            ]))
        };
        if [&dir, self.source, self.target]
            .iter()
            .any(|other| root.starts_with(other) || other.starts_with(root))
        {
            return Err(UNSAFE);
        }
        let digest = |v: Value| format!("{:x}", Sha256::digest(v.to_string()));
        let scope = || -> Result<String> {
            Ok(digest(json!([
                "local-project-v1",
                self.dataset,
                self.device,
                p.id,
                fingerprint(self.source)?,
                fingerprint(root)?
            ])))
        };
        let sync = scope()?;
        let grant = Candidate {
            native_id: p.id.clone(),
            name: p.name.clone(),
            target: root.into(),
        };
        let grants = std::slice::from_ref(&grant);
        let open = || Settings::open(&identity, self.dataset, grants).map_err(|_| STATE);
        let mut settings = open()?;
        let key = Root {
            sync_id: &sync,
            source: self.device,
            path,
        };
        let bound = |s: &Settings<'_>| -> Result<bool> {
            Ok(matches!(
                s.resolve(key, "", Policy::ExplicitOnly)
                    .map_err(|_| STATE)?,
                Choice::Bound(_)
            ))
        };
        let data = json!({"syncId":sync,"nativeProject":p.id,"roots":p.roots,"redaction":"mask","collectionAuthorized":false});
        if let Some(id) = selection.sync {
            if id != sync || !bound(&settings)? || selection.answer.is_some() {
                return Err(STALE);
            }
            return Ok(Outcome::Saved(data));
        }
        if bound(&settings)? {
            return if selection.answer.is_none() {
                Ok(Outcome::Saved(data))
            } else {
                Err(STALE)
            };
        }
        if settings
            .bindings()
            .iter()
            .any(|b| b["nativeProject"] == p.id)
        {
            return Err(STALE);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| STALE)?
            .as_secs();
        let token = |time: u64, nonce: &str| -> Result<String> {
            let hash = digest(json!([
                "bind-mask-v1",
                nonce,
                time,
                data,
                p.name,
                settings.revision(),
                fingerprint(self.target)?,
                fingerprint(&identity)?
            ]));
            Ok(format!("{time}-{nonce}-{hash}"))
        };
        let Some(answer) = selection.answer else {
            let id = token(now, &Uuid::new_v4().simple().to_string())?;
            let mut file = File::options()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&pending)
                .map_err(|_| STATE)?;
            file.write_all(id.as_bytes()).map_err(|_| STATE)?;
            file.sync_all().map_err(|_| STATE)?;
            File::open(&dir)
                .and_then(|d| d.sync_all())
                .map_err(|_| STATE)?;
            return Ok(Outcome::Candidate(id));
        };
        let id = answer.strip_suffix("=bind").ok_or(STALE)?;
        let time = id
            .split_once('-')
            .ok_or(STALE)?
            .0
            .parse()
            .map_err(|_| STALE)?;
        if !(now.saturating_sub(300)..=now).contains(&time)
            || token(time, id.split('-').nth(1).ok_or(STALE)?)? != id
            || scope()? != sync
        {
            return Err(STALE);
        }
        settings.confirm(key, Some(&grant)).map_err(|_| STATE)?;
        if !bound(&open()?)? || scope()? != sync {
            return Err(STATE);
        }
        Ok(Outcome::Saved(data))
    }
}

/// Pin the configuration lock through the last observation. Recheck directory
/// identities and the saved grant before every history request.
pub fn preview<T: crate::provider::Transport>(
    home: &Path,
    source: &Path,
    key: Comparison,
    sync: &str,
    client: &crate::provider::Client<T>,
) -> std::result::Result<Value, crate::capture::Gap> {
    use crate::capture::{Candidate, Gap};
    let Outcome::Saved(config) =
        configure(home, source, None, None, key).map_err(|_| Gap::InvalidScope)?
    else {
        return Err(Gap::InvalidScope);
    };
    let mut matches = config["bindings"]
        .as_array()
        .ok_or(Gap::InvalidScope)?
        .iter()
        .filter(|b| b["syncId"] == sync);
    let binding = matches.next().ok_or(Gap::InvalidScope)?;
    if matches.next().is_some() {
        return Err(Gap::InvalidScope);
    }
    let id = binding["nativeProject"].as_str().ok_or(Gap::InvalidScope)?;
    let dir = home.join(".macaron");
    let guard = lock(&dir).map_err(|_| Gap::InvalidScope)?;
    let project = client.preview_project(id, |row| {
        let roots = row["roots"].as_array().ok_or(Gap::Changed)?;
        if roots.len() != 1 || roots[0]["path"] != binding["roots"][0] {
            return Err(Gap::Changed);
        }
        let project = Candidate {
            id: id.into(),
            name: row["name"].as_str().ok_or(Gap::Changed)?.into(),
            roots: vec![roots[0]["path"].as_str().ok_or(Gap::Changed)?.into()],
        };
        let now = dir.symlink_metadata().map_err(|_| Gap::Changed)?;
        let old = guard.metadata().map_err(|_| Gap::Changed)?;
        if (now.dev(), now.ino()) != (old.dev(), old.ino()) {
            return Err(Gap::Changed);
        }
        let selected = selected(
            home,
            source,
            key,
            Selection {
                project: &project,
                sync: Some(sync),
                answer: None,
            },
            guard.try_clone().map_err(|_| Gap::Changed)?,
        )
        .map_err(|_| Gap::InvalidScope)?;
        if !matches!(selected, Outcome::Saved(_)) {
            return Err(Gap::InvalidScope);
        }
        Ok(())
    })?;
    let mut counts = [0usize; 4];
    let mut turns = 0;
    let mut archived = 0;
    for h in &project.threads {
        archived += usize::from(h.archived == Some(true));
        turns += h.turns.len();
        for entry in h.entries.iter().flatten() {
            counts[match entry["item"]["type"].as_str() {
                Some("userMessage") => 0,
                Some("agentMessage") => 1,
                Some(
                    "commandExecution" | "mcpToolCall" | "dynamicToolCall" | "webSearch"
                    | "fileChange",
                ) => 2,
                _ => 3,
            }] += 1;
        }
    }
    Ok(
        json!({"active":project.threads.len()-archived,"archived":archived,"turns":turns,"users":counts[0],"answers":counts[1],"tools":counts[2],"other":counts[3],"items":counts.iter().sum::<usize>()}),
    )
}
