//! Windows setup is restricted to private local NTFS directories. The caller
//! keeps the directory handle open through confirmation checks and publication.
use super::{check_directory, windows};
use std::{
    fs::File,
    io,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::Path,
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::Threading::*,
};

fn open(path: &Path, write: bool) -> io::Result<File> {
    let mut opts = File::options();
    opts.read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
    if write {
        opts.access_mode(FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    opts.open(path)
}

fn info(f: &File) -> Option<BY_HANDLE_FILE_INFORMATION> {
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: live handle and writable output structure.
    (unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut i) } != 0).then_some(i)
}
pub fn identity(f: &File) -> Option<[u64; 2]> {
    let i = info(f)?;
    Some([
        i.dwVolumeSerialNumber.into(),
        (u64::from(i.nFileIndexHigh) << 32) | u64::from(i.nFileIndexLow),
    ])
}
pub fn directory_id(p: &Path) -> Option<[u64; 2]> {
    identity(&open(p, false).ok()?)
}

fn acl(f: &File, dir: bool) -> Option<()> {
    let mut token = null_mut();
    // SAFETY: all output pointers refer to live storage. SID and ACE pointers
    // borrow the token buffer or the descriptor until the final LocalFree.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut user = [0usize; 64];
        let mut size = 0;
        let ok = GetTokenInformation(
            token,
            TokenUser,
            user.as_mut_ptr().cast(),
            size_of_val(&user) as u32,
            &mut size,
        );
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let me = (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let (mut owner, mut dacl, mut sd) = (null_mut(), null_mut(), null_mut());
        if GetSecurityInfo(
            f.as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let check = || {
            if owner.is_null()
                || dacl.is_null()
                || (EqualSid(owner, me) == 0
                    && !(IsWellKnownSid(me, WinLocalSystemSid) != 0
                        && IsWellKnownSid(owner, WinBuiltinAdministratorsSid) != 0))
            {
                return None;
            }
            let mut inherited = !dir;
            let mut direct = false;
            for n in 0..(*dacl).AceCount {
                let mut raw = null_mut();
                if GetAce(dacl, n.into(), &mut raw) == 0 {
                    return None;
                }
                let a = &*raw.cast::<ACCESS_ALLOWED_ACE>();
                if a.Header.AceType != 0 {
                    return None;
                }
                let sid = std::ptr::addr_of!(a.SidStart).cast_mut().cast();
                if EqualSid(sid, me) == 0
                    && IsWellKnownSid(sid, WinLocalSystemSid) == 0
                    && IsWellKnownSid(sid, WinBuiltinAdministratorsSid) == 0
                {
                    return None;
                }
                if EqualSid(sid, me) != 0 && a.Mask & FILE_ALL_ACCESS == FILE_ALL_ACCESS {
                    let flags = u32::from(a.Header.AceFlags);
                    direct |= flags & INHERIT_ONLY_ACE == 0;
                    inherited |= flags
                        & (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE | NO_PROPAGATE_INHERIT_ACE)
                        == (OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE);
                }
            }
            (direct && inherited).then_some(())
        };
        let result = check();
        LocalFree(sd);
        result
    }
}
pub fn canonical(path: &Path) -> bool {
    if !path.is_absolute()
        || windows::validate_root(path).is_err()
        || check_directory(path).is_err()
    {
        return false;
    }
    let Ok(full) = path.canonicalize() else {
        return false;
    };
    let Some(full) = full.to_str() else {
        return false;
    };
    path.to_str()
        .is_some_and(|s| s == full || Some(s) == full.strip_prefix(r"\\?\"))
}
pub fn private(path: &Path, dir: bool) -> Option<()> {
    let parent = if dir { path } else { path.parent()? };
    if !canonical(parent) {
        return None;
    }
    private_entry(path, dir)
}

// Keep the fast path private: only names from this enumeration may skip
// ancestor checks. Setup's DELETE lock can prevent pinning; use full checks then.
pub(super) fn scan(root: &Path) -> Option<()> {
    let mut ancestors: Vec<_> = root.ancestors().take_while(|p| p.has_root()).collect();
    ancestors.reverse();
    let pins = ancestors
        .iter()
        .filter(|p| p.parent().is_some())
        .map(|p| {
            let f = File::options()
                .access_mode(FILE_READ_ATTRIBUTES)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(p)
                .ok()?;
            let attrs = info(&f)?.dwFileAttributes;
            (attrs & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY)
                == FILE_ATTRIBUTE_DIRECTORY)
                .then_some(f)
        })
        .collect::<Option<Vec<_>>>();
    if !canonical(root) {
        return None;
    }
    for entry in std::fs::read_dir(root).ok()? {
        let path = entry.ok()?.path();
        if pins.is_some() {
            private_entry(&path, false)?;
        } else {
            private(&path, false)?;
        }
    }
    canonical(root).then_some(())
}

fn private_entry(path: &Path, dir: bool) -> Option<()> {
    let file = open(path, false).ok()?;
    let i = info(&file)?;
    if (i.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0) != dir
        || i.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || (!dir && i.nNumberOfLinks != 1)
    {
        return None;
    }
    acl(&file, dir)
}
pub fn lock(path: &Path) -> Option<File> {
    private(path, true)?;
    let f = open(path, true).ok()?;
    let mut name = [0u16; 32];
    let mut flags = 0;
    // SAFETY: live file and fixed-size output buffer; optional outputs omitted.
    if unsafe {
        GetVolumeInformationByHandleW(
            f.as_raw_handle(),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            &mut flags,
            name.as_mut_ptr(),
            32,
        )
    } == 0
        || flags & 0x80000 != 0
        || !name.starts_with(&[78, 84, 70, 83, 0])
    {
        return None;
    }
    Some(f)
}
pub(crate) use super::windows::replace;

// Normal Local writers share the directory and serialize on .macaron.lock.
// Setup claims DELETE without sharing it, excluding those writers even when
// previewing an empty directory where no lock file may be created.
pub(super) fn writer_pin(path: &Path) -> super::Result<File> {
    File::options()
        .access_mode(FILE_GENERIC_READ)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(super::failure)
}
