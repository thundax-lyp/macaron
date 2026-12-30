use crate::{local::Local, storage::ObjectStore};
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::Path,
};

pub(crate) type Result<T> = std::result::Result<T, &'static str>;
pub(crate) const UNSAFE: &str =
    "请使用当前用户独占的规范绝对目录，Unix 权限设为 0700，Windows 使用私有且可继承的 NTFS ACL。";
pub(crate) const ACCESS: &str =
    "无法确认本地目录可读写和条件发布能力，请检查权限、文件系统和目录锁。";

#[cfg(unix)]
pub(crate) fn private(path: &Path) -> Result<()> {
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

pub(crate) fn absent(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(_) => Err(ACCESS),
    }
}

// Darwin sys/acl.h. A mode-only preview cannot reason about inherited ACEs
// or delete_child, so accept only the absence of an extended ACL.
#[cfg(target_os = "macos")]
pub(crate) fn no_extended_acl(fd: libc::c_int) -> Result<()> {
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

#[cfg(target_os = "linux")]
pub(crate) fn no_extended_acl(fd: libc::c_int) -> Result<()> {
    for key in [c"system.posix_acl_access", c"system.posix_acl_default"] {
        // SAFETY: valid descriptor and static NUL-terminated name; size query only.
        if unsafe { libc::fgetxattr(fd, key.as_ptr(), std::ptr::null_mut(), 0) } != -1
            || !matches!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::ENODATA | libc::ENOTSUP)
            )
        {
            return Err(ACCESS);
        }
    }
    Ok(())
}
#[cfg(target_os = "linux")]
pub(crate) fn writable_local(dir: &File, _: &Path) -> Result<()> {
    let fd = dir.as_raw_fd();
    no_extended_acl(fd)?;
    // Check the locked mount, including read-only bind mounts of writable filesystems.
    let mut mount = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: fd stays open, the output buffer is valid, and "." is NUL-terminated.
    unsafe {
        if libc::fstatvfs(fd, mount.as_mut_ptr()) != 0 {
            return Err(ACCESS);
        }
        if mount.assume_init().f_flag & libc::ST_RDONLY != 0 {
            return Err("目录所在挂载为只读，无法确认条件发布能力。");
        }
        if libc::faccessat(
            fd,
            c".".as_ptr(),
            libc::R_OK | libc::W_OK | libc::X_OK,
            libc::AT_EACCESS,
        ) != 0
        {
            return Err(ACCESS);
        }
    }
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: fstatfs initializes stat on success.
    if unsafe { libc::fstatfs(dir.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
        return Err(ACCESS);
    }
    // SAFETY: successful fstatfs above.
    match unsafe { stat.assume_init() }.f_type as u64 {
        0xef53 | 0x794c7630 | 0x01021994 | 0x58465342 | 0x9123683e => Ok(()),
        _ => Err(ACCESS),
    }
}
#[cfg(target_os = "macos")]
use std::ffi::{CStr, CString};
#[cfg(target_os = "macos")]
pub(crate) fn writable_local(dir: &File, path: &Path) -> Result<()> {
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

pub(crate) fn checked_target(home: &Path, source: &Path, target: &Path) -> Result<(Local, File)> {
    private(target).map_err(|_| "Local 目标须为当前用户所有的规范绝对目录，Unix 权限为 0700，Windows 须有私有且可继承的 NTFS ACL。")?;
    let config = home.join(".macaron");
    // Accept an absent source leaf only under a canonical existing parent.
    let existing = if absent(source)? {
        source.parent().ok_or(UNSAFE)?
    } else {
        source
    };
    if !source.is_absolute() || !existing.is_dir() || !canonical(existing) {
        return Err(UNSAFE);
    }
    for (a, b) in [(source, target), (source, &config), (&config, target)] {
        if crate::local::overlap(a, b) {
            return Err("来源、本机配置和存储目录必须相互独立。");
        }
    }
    let local = Local::open(target).map_err(|_| ACCESS)?;
    let caps = local.capabilities();
    if !(caps.read && caps.write && caps.conditional) {
        return Err(ACCESS);
    }
    let dir = lock(target)?;
    Ok((local, dir))
}

pub(crate) const STALE: &str = "确认已失效或已取消。请重新检查目标。";
pub(crate) const STATE: &str = "本机状态不完整或与仓库不符，请保留现场并检查配置和仓库引用。";
pub(crate) type Comparison = fn(&Path, u32, bool, &Value) -> Option<[u8; 32]>;

#[cfg(unix)]
pub(crate) fn lock(path: &Path) -> Result<File> {
    private(path)?;
    let file = super::try_directory_lock(path, super::LockMode::Exclusive).ok_or(ACCESS)?;
    writable_local(&file, path)?;
    Ok(file)
}
pub(crate) fn ensure_files(dir: &Path) -> Result<()> {
    scan(dir)
}

/// A directory identity alone cannot establish that file permissions are
/// unchanged. Reuse across calls requires a live guard covering every entry.
#[derive(Clone)]
pub(crate) struct RepositoryScan(Value);

impl RepositoryScan {
    pub(crate) fn new(root: &Path) -> Result<Self> {
        private(root)?;
        let stamp = fingerprint(root)?;
        ensure_files(root)?;
        let checked = Self(stamp);
        checked.check(root)?;
        Ok(checked)
    }

    pub(crate) fn check(&self, root: &Path) -> Result<()> {
        (fingerprint(root)? == self.0).then_some(()).ok_or(STALE)
    }
}
#[cfg(windows)]
fn scan(dir: &Path) -> Result<()> {
    super::ntfs::scan(dir).ok_or(STATE)
}
#[cfg(unix)]
fn scan(dir: &Path) -> Result<()> {
    for f in fs::read_dir(dir).map_err(|_| STATE)? {
        let path = f.map_err(|_| STATE)?.path();
        ensure_file(&path)?;
    }
    Ok(())
}
#[cfg(unix)]
pub(crate) fn ensure_file(path: &Path) -> Result<()> {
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
pub(crate) fn metadata(dataset: Uuid) -> (Key, Vec<u8>) {
    (
        Key::Named(dataset.to_string()),
        json!({"dataset":dataset,"version":1})
            .to_string()
            .into_bytes(),
    )
}
pub(crate) fn read_setup(path: &Path) -> Result<Value> {
    ensure_file(path)?;
    let raw = fs::read(path).map_err(|_| STATE)?;
    let c: Value = serde_json::from_slice(&raw).map_err(|_| STATE)?;
    if c.to_string().as_bytes() != raw {
        return Err(STALE);
    }
    Ok(c)
}
pub(crate) fn fingerprint(path: &Path) -> Result<Value> {
    let m = path.symlink_metadata().map_err(|_| STALE)?;
    if !m.is_dir() || !canonical(path) {
        return Err(STALE);
    }
    #[cfg(windows)]
    {
        let [volume, id] = super::ntfs::directory_id(path).ok_or(STALE)?;
        Ok(json!([path, volume, id, m.created().map_err(|_| STALE)?]))
    }
    #[cfg(unix)]
    Ok(json!([
        path,
        m.dev(),
        m.ino(),
        m.created().map_err(|_| STALE)?
    ]))
}
use crate::storage::Key;
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::{fd::AsRawFd, unix::fs::MetadataExt};
use uuid::Uuid;

/// Publish only if the destination is absent. Never fall back to replacing rename.
#[cfg(unix)]
pub(crate) fn rename_exclusive(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::ffi::CString;
    let from = CString::new(from.as_os_str().as_encoded_bytes())?;
    let to = CString::new(to.as_os_str().as_encoded_bytes())?;
    // SAFETY: both NUL-terminated paths remain live for the call.
    let rc = unsafe {
        #[cfg(target_os = "macos")]
        {
            libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL)
        }
        #[cfg(target_os = "linux")]
        {
            libc::syscall(
                libc::SYS_renameat2,
                libc::AT_FDCWD,
                from.as_ptr(),
                libc::AT_FDCWD,
                to.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        }
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[test]
fn exclusive_commit_preserves_existing_config_and_pending() {
    let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&dir).unwrap();
    let pending = dir.join("pending");
    let config = dir.join("setup.json");
    fs::write(&pending, b"candidate").unwrap();
    fs::write(&config, b"original").unwrap();
    assert_eq!(
        rename_exclusive(&pending, &config).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read(&config).unwrap(), b"original");
    assert_eq!(fs::read(&pending).unwrap(), b"candidate");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
fn canonical(p: &Path) -> bool {
    p.canonicalize()
        .is_ok_and(|c| c.as_os_str() == p.as_os_str())
}
#[cfg(windows)]
use super::ntfs::canonical;
#[cfg(windows)]
pub(crate) fn private(p: &Path) -> Result<()> {
    super::ntfs::private(p, true).ok_or(UNSAFE)
}
#[cfg(windows)]
pub(crate) fn ensure_file(p: &Path) -> Result<()> {
    super::ntfs::private(p, false).ok_or(STATE)
}
#[cfg(windows)]
pub(crate) fn lock(p: &Path) -> Result<File> {
    private(p)?;
    super::try_directory_lock(p, super::LockMode::Exclusive).ok_or(ACCESS)
}
#[cfg(windows)]
pub(crate) fn writable_local(f: &File, p: &Path) -> Result<()> {
    if handle_id(f)? != directory_id(p)? {
        return Err(ACCESS);
    }
    private(p)
}
pub(crate) fn directory_id(path: &Path) -> Result<[u64; 2]> {
    #[cfg(windows)]
    {
        super::ntfs::directory_id(path).ok_or(ACCESS)
    }
    #[cfg(unix)]
    {
        let m = path.symlink_metadata().map_err(|_| ACCESS)?;
        Ok([m.dev(), m.ino()])
    }
}
pub(crate) fn handle_id(file: &File) -> Result<[u64; 2]> {
    #[cfg(windows)]
    {
        super::ntfs::identity(file).ok_or(ACCESS)
    }
    #[cfg(unix)]
    {
        let m = file.metadata().map_err(|_| ACCESS)?;
        Ok([m.dev(), m.ino()])
    }
}
#[cfg(windows)]
pub(crate) fn rename_exclusive(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (a, b) = (wide(from), wide(to));
    // SAFETY: both buffers are NUL terminated and live throughout the call.
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[test]
fn directory_scan_rechecks_links_between_calls() {
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("macaron-scan-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&root).unwrap();
    let entry = root.join("entry");
    let alias = root.join("alias");
    let mut options = File::options();
    options.create_new(true).write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    drop(options.open(&entry).unwrap());
    let before = ensure_files(&root);
    fs::hard_link(&entry, &alias).unwrap();
    let linked = ensure_files(&root);
    fs::remove_file(alias).unwrap();
    let after = ensure_files(&root);
    fs::remove_file(entry).unwrap();
    fs::remove_dir(root).unwrap();
    assert_eq!((before, linked, after), (Ok(()), Err(STATE), Ok(())));
}

pub fn private_path(path: &Path, uid: u32, dir: bool) -> Option<()> {
    #[cfg(windows)]
    {
        let _ = uid;
        super::ntfs::private(path, dir)
    }
    #[cfg(unix)]
    {
        let m = path.symlink_metadata().ok()?;
        (m.uid() == uid
            && m.mode() & 0o077 == 0
            && if dir {
                m.is_dir() && canonical(path)
            } else {
                m.is_file() && m.nlink() == 1
            })
        .then_some(())
    }
}

pub(crate) fn owner_field(meta: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        meta.uid()
    }
    #[cfg(windows)]
    {
        let _ = meta;
        0
    }
}

#[cfg(unix)]
pub(crate) fn change_stamp(m: &fs::Metadata) -> Value {
    json!([m.dev(), m.ino(), m.ctime(), m.ctime_nsec()])
}

pub(crate) fn resource_stamp(path: &Path, m: &fs::Metadata) -> Option<Value> {
    #[cfg(unix)]
    {
        if m.nlink() != 1 || m.uid() != path.parent()?.metadata().ok()?.uid() {
            return None;
        }
        Some(change_stamp(m))
    }
    #[cfg(windows)]
    {
        ensure_file(path).ok()?;
        Some(json!(m.created().ok()?))
    }
}
