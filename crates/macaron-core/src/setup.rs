//! Candidate only. Local assumes stable ancestors and cooperative writers.
//! A commit must independently recheck identity, capabilities and contents.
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

pub fn unconfigured(home: &Path) -> Result<()> {
    private(home)?;
    let config = home.join(".macaron");
    if !absent(&config)? {
        private(&config)?;
        if fs::read_dir(config).map_err(|_| ACCESS)?.next().is_some() {
            return Err("已有本机状态，当前仅支持首次配置预览。");
        }
    }
    Ok(())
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

pub fn preview(home: &Path, source: &Path, target: &Path) -> Result<()> {
    unconfigured(home)?;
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
    if !local.is_empty().map_err(|_| ACCESS)? {
        return Err("目录非空，可能为锁定仓库或未知数据。请另选空目录，已有仓库须先验证并解锁。");
    }
    Ok(())
}
