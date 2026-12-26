//! Local Windows volumes only. Files inherit the private store directory's ACL.
//! All writers keep the same zero-length lock file; never unlink a live lock.
use super::{failure, regular, Error, Result};
use std::{
    fs::{self, File},
    io,
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Component, Path, Prefix},
};

const LOCK: &str = ".macaron.lock";
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_SHARE_READ: u32 = 1;
const FILE_SHARE_WRITE: u32 = 2;

pub(super) fn reparse(meta: &fs::Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

pub(super) fn validate_root(path: &Path) -> Result<()> {
    // Windows absolute() resolves ".." before the shared ancestor check.
    for component in path.components() {
        match component {
            Component::Prefix(p)
                if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) =>
            {
                return Err(Error::Unsupported)
            }
            Component::ParentDir => return Err(Error::Denied),
            Component::Normal(s) if s.encode_wide().any(|c| c == 0 || c == b':' as u16) => {
                return Err(Error::Denied)
            }
            _ => {}
        }
    }
    Ok(())
}

fn valid_lock(meta: &fs::Metadata) -> bool {
    regular(meta) && meta.len() == 0
}

pub(super) fn open_lock(root: &Path) -> Result<File> {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(root.join(LOCK))
        .map_err(failure)?;
    if !valid_lock(&file.metadata().map_err(failure)?) {
        return Err(Error::Denied);
    }
    Ok(file)
}

pub(super) fn empty(entries: &mut fs::ReadDir) -> Result<bool> {
    for entry in entries {
        let entry = entry.map_err(failure)?;
        if entry.file_name() != LOCK || !valid_lock(&entry.metadata().map_err(failure)?) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn publish(_lock: &File, stage: &Path, target: &Path) -> Result<()> {
    replace(stage, target)
}
pub(crate) fn replace(stage: &Path, target: &Path) -> Result<()> {
    const MOVEFILE_REPLACE_EXISTING: u32 = 1;
    const MOVEFILE_WRITE_THROUGH: u32 = 8;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(old: *const u16, new: *const u16, flags: u32) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (old, new) = (wide(stage), wide(target));
    // SAFETY: both buffers are NUL terminated and live for the call. The
    // staged file is already flushed. Never allow a cross-volume copy.
    let ok = unsafe {
        MoveFileExW(
            old.as_ptr(),
            new.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        return Err(failure(io::Error::last_os_error()));
    }
    Ok(())
}

pub(super) fn is_lock(path: &Path) -> Result<bool> {
    if path.file_name() != Some(LOCK.as_ref()) {
        return Ok(false);
    }
    if !valid_lock(&path.symlink_metadata().map_err(failure)?) {
        return Err(Error::Denied);
    }
    Ok(true)
}
