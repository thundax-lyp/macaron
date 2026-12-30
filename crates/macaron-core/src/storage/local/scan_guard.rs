//! Short-lived invalidation for one Local project restore. Only the flat
//! backup store is observed. A directory event alone cannot detect chmod
//! or a hard link created elsewhere, so every existing file must be covered.
use super::checks::{fingerprint, private, writable_local, RepositoryScan};
use std::{
    cell::Cell,
    fs::{self, File},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::OpenOptionsExt,
    },
    path::Path,
    ptr,
};

pub(crate) struct Guard {
    queue: OwnedFd,
    _files: Vec<File>,
    invalid: Cell<bool>,
    scan: RepositoryScan,
}

impl Guard {
    pub(crate) fn new(root: &Path) -> Option<Self> {
        private(root).ok()?;
        let initial = fingerprint(root).ok()?;
        let dir = File::open(root).ok()?;
        writable_local(&dir, root).ok()?;
        // SAFETY: kqueue returns a fresh descriptor or -1.
        let fd = unsafe { libc::kqueue() };
        if fd < 0 {
            return None;
        }
        // SAFETY: ownership of this new descriptor is transferred once.
        let queue = unsafe { OwnedFd::from_raw_fd(fd) };
        // SAFETY: queue owns fd. Do not pass it to the host.
        if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return None;
        }
        let mut files = Vec::new();
        Self::add(&queue, &dir)?;
        if fingerprint(root).ok()? != initial {
            return None;
        }
        files.push(dir);
        for entry in fs::read_dir(root).ok()? {
            // Limit descriptor use. Larger repositories take the normal path.
            if files.len() >= 2048 {
                return None;
            }
            let path = entry.ok()?.path();
            if !path.symlink_metadata().ok()?.is_file() {
                return None;
            }
            let file = File::options()
                .read(true)
                .custom_flags(libc::O_EVTONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(&path)
                .ok()?;
            Self::add(&queue, &file)?;
            files.push(file);
        }
        // Arm all watches before validating. A change during enumeration
        // or validation invalidates the whole guard, not just that entry.
        let scan = RepositoryScan::new(root).ok()?;
        let guard = Self {
            queue,
            _files: files,
            invalid: Cell::new(false),
            scan,
        };
        guard.current(root)?;
        Some(guard)
    }

    fn add(queue: &OwnedFd, file: &File) -> Option<()> {
        let change = libc::kevent {
            ident: file.as_raw_fd() as usize,
            filter: libc::EVFILT_VNODE,
            flags: libc::EV_ADD | libc::EV_ENABLE | libc::EV_CLEAR,
            fflags: libc::NOTE_DELETE
                | libc::NOTE_WRITE
                | libc::NOTE_EXTEND
                | libc::NOTE_ATTRIB
                | libc::NOTE_LINK
                | libc::NOTE_RENAME
                | libc::NOTE_REVOKE,
            data: 0,
            udata: ptr::null_mut(),
        };
        // SAFETY: one initialized change, no output buffer, live descriptors.
        (unsafe {
            libc::kevent(
                queue.as_raw_fd(),
                &change,
                1,
                ptr::null_mut(),
                0,
                ptr::null(),
            )
        } == 0)
            .then_some(())
    }

    pub(crate) fn current(&self, root: &Path) -> Option<RepositoryScan> {
        if self.invalid.get() {
            return None;
        }
        let mut event = std::mem::MaybeUninit::uninit();
        let now = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: poll a live queue into one writable event, never read its contents.
        let result = unsafe {
            libc::kevent(
                self.queue.as_raw_fd(),
                ptr::null(),
                0,
                event.as_mut_ptr(),
                1,
                &now,
            )
        };
        if result != 0 || self.scan.check(root).is_err() {
            self.invalid.set(true);
            return None;
        }
        Some(self.scan.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

    #[test]
    fn invalidates_on_external_link_permissions_and_new_entries() {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(uuid::Uuid::new_v4().to_string());
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let path = root.join("object");
        let link = root.with_extension("link");
        File::options()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        let first = Guard::new(&root).unwrap();
        assert!(first.current(&root).is_some());
        fs::hard_link(&path, &link).unwrap();
        let linked = first.current(&root).is_none();
        fs::remove_file(&link).unwrap();
        assert!(linked && first.current(&root).is_none());
        let second = Guard::new(&root).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(second.current(&root).is_none());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let third = Guard::new(&root).unwrap();
        fs::create_dir(root.join("added")).unwrap();
        assert!(third.current(&root).is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
