#![cfg(any(unix, windows))]
use macaron_adapters::storage::local::Local;
use macaron_core::storage::local::Archive as _;
use macaron_runtime::{
    contracts::{Failure, LogicalThreadId, Revision, Storage, WriteAttempt},
    objects::ObjectRef,
    storage::{Error::*, Key, ObjectStore},
};
#[cfg(unix)]
use std::os::unix::fs::{symlink as link_dir, symlink as link_file};
#[cfg(windows)]
#[path = "../../../../tests/windows_links.rs"]
mod windows_links;
use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
#[cfg(windows)]
use windows_links::{link_dir, link_file};

fn lock_handle(root: &std::path::Path) -> fs::File {
    #[cfg(unix)]
    let path = root;
    #[cfg(windows)]
    let path = root.join(".macaron.lock");
    fs::File::open(path).unwrap()
}

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let n = ID.fetch_add(1, Ordering::Relaxed);
        let name = format!("macaron-local-{}-{n}", std::process::id());
        let path = std::env::temp_dir().canonicalize().unwrap().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn open(&self) -> Local {
        Local::open(&self.0).unwrap()
    }
    fn files(&self) -> Vec<PathBuf> {
        let entries = fs::read_dir(&self.0).unwrap();
        entries
            .map(|e| e.unwrap().path())
            .filter(|p| !cfg!(windows) || p.file_name().unwrap() != ".macaron.lock")
            .collect()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn key(data: &[u8]) -> Key {
    ObjectRef::seal(data).key()
}
fn check(s: &Local, name: &str, version: u64, data: &[u8]) {
    let r = s.read_ref(name).unwrap();
    assert_eq!(r.version, version);
    assert_eq!(r.object, key(data));
    assert_eq!(s.get(&r.object).unwrap(), data);
}

#[test]
fn probe_and_immutable() {
    let dir = Temp::new();
    let mut s = dir.open();
    let c = s.capabilities();
    assert!(c.read && c.write && c.conditional);
    assert_eq!(s.is_empty(), Ok(true));
    assert_eq!(s.read_ref("head"), Err(Missing));
    let rev = Revision {
        logical_thread_id: LogicalThreadId("a".into()),
        source_revision: "1".into(),
    };
    let k = Key::Archive(rev.clone());
    let mut attempt = WriteAttempt::default();
    s.lose_next_ack();
    let receipt = attempt.run(|| s.publish(&rev, &b"old".to_vec()));
    assert!(matches!(receipt, Err(Failure::Unknown(_))));
    assert_eq!(attempt.run(|| panic!("replayed")), receipt);
    assert_eq!(dir.open().read(&rev).unwrap(), b"old");
    s.put(&k, b"old").unwrap();

    assert_eq!(s.get(&key(b"absent")), Err(Missing));
    assert_eq!(s.is_empty(), Ok(false));
    s.compare_exchange("head", None, &k).unwrap();
    assert_eq!(s.compare_exchange("head", None, &k), Err(Conflict));
    let missing = key(b"missing");
    assert_eq!(s.compare_exchange("head", Some(1), &missing), Err(Missing));
    assert_eq!(s.put(&k, b"new"), Err(Conflict));
    let conflict = s.publish(&rev, &vec![2]);
    assert!(matches!(conflict, Err(Failure::Rejected(_))));
    let r = dir.open().read_ref("head").unwrap();
    assert_eq!(r.version, 1);
    assert_eq!(r.object, k);
    assert_eq!(dir.open().get(&k).unwrap(), b"old");
}

#[test]
fn independent_publications_keep_both_device_heads() {
    let dir = Temp::new();
    let (mut a, mut b) = (dir.open(), dir.open());
    for (name, bytes) in [("device-a", b"a1"), ("device-b", b"b1")] {
        a.put(&key(bytes), bytes).unwrap();
        a.compare_exchange(name, None, &key(bytes)).unwrap();
    }
    let prior = a.read_ref("device-a").unwrap();
    a.put(&key(b"a2"), b"a2").unwrap();
    check(&a, "device-b", 1, b"b1");
    // B publishes after A's last observation but before A commits its own branch.
    b.put(&key(b"b2"), b"b2").unwrap();
    b.compare_exchange("device-b", Some(1), &key(b"b2"))
        .unwrap();
    a.compare_exchange("device-a", Some(prior.version), &key(b"a2"))
        .unwrap();
    for reader in [dir.open(), dir.open()] {
        check(&reader, "device-a", 2, b"a2");
        check(&reader, "device-b", 2, b"b2");
    }
}

#[test]
fn two_versions() {
    let (copy, outside) = (Temp::new(), Temp::new());
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, b"protected").unwrap();
    {
        let dir = Temp::new();
        let mut s = dir.open();
        let (old, new) = (key(b"old"), key(b"new"));
        s.put(&old, b"old").unwrap();
        for name in ["head", "keep"] {
            s.compare_exchange(name, None, &old).unwrap();
        }
        s.interrupt_next_write();
        assert_eq!(s.put(&new, b"new"), Err(Unknown));
        assert_eq!(dir.open().get(&new), Err(Missing));
        assert_eq!(dir.files().len(), 3);
        check(&dir.open(), "head", 1, b"old");
        s.lose_next_ack();
        assert_eq!(s.put(&new, b"new"), Err(Unknown));
        assert_eq!(dir.open().get(&new).unwrap(), b"new");
        s.interrupt_next_write();
        assert_eq!(s.compare_exchange("head", Some(1), &new), Err(Unknown));
        check(&dir.open(), "head", 1, b"old");
        check(&dir.open(), "keep", 1, b"old");
        assert_eq!(dir.files().len(), 4);
        let stale = dir.0.join(".pending-0");
        fs::write(&stale, b"partial").unwrap();
        let link = dir.0.join(".pending-1");
        link_file(&sentinel, &link).unwrap();
        check(&dir.open(), "head", 1, b"old");
        let mut s = dir.open();

        s.compare_exchange("head", Some(1), &new).unwrap();
        check(&dir.open(), "head", 2, b"new");
        check(&dir.open(), "keep", 1, b"old");
        assert_eq!(fs::read(&stale).unwrap(), b"partial");
        assert!(fs::read_link(&link).is_ok());
        assert_eq!(fs::read(&sentinel).unwrap(), b"protected");
        assert_eq!(dir.files().len(), 6);
        for p in dir
            .files()
            .into_iter()
            .filter(|p| p != &stale && p != &link)
        {
            fs::copy(&p, copy.0.join(p.file_name().unwrap())).unwrap();
        }
    }
    check(&copy.open(), "head", 2, b"new");
    check(&copy.open(), "keep", 1, b"old");
}

#[test]
fn one_winner() {
    #[cfg(unix)]
    let _spawn = crate::PROCESS_CREATION.read().unwrap();
    if let Ok(role) = std::env::var("MACARON_B02_CHILD") {
        let mut s = Local::open(".").unwrap();
        let data = role.as_bytes();
        if data.len() == 2 {
            check(&s, "head", 2, &data[1..]);
            assert_eq!(s.get(&key(b"a")).unwrap(), b"a");
            return;
        }
        assert!(matches!(
            lock_handle(std::path::Path::new(".")).try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
        println!("READY");
        match s.compare_exchange("head", Some(1), &key(data)) {
            Ok(()) => return,
            Err(Conflict) => std::process::exit(42),
            other => panic!("{other:?}"),
        }
    }
    let d = Temp::new();
    let mut s = d.open();
    for b in [b"a", b"b", b"c"] {
        s.put(&key(b), b).unwrap();
    }
    s.compare_exchange("head", None, &key(b"a")).unwrap();

    let lock = lock_handle(&d.0);
    lock.lock().unwrap();
    let spawn = |role: &str| {
        Command::new(std::env::current_exe().unwrap())
            .current_dir(&d.0)
            .args(["--exact", "storage::local::one_winner", "--nocapture"])
            .env("MACARON_B02_CHILD", role)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let mut pair = ["b", "c"].map(spawn);
    for child in &mut pair {
        assert!(BufReader::new(child.stdout.as_mut().unwrap())
            .lines()
            .any(|l| l.unwrap().ends_with("READY")));
    }
    drop(lock);
    let winner = match pair.map(|mut c| c.wait().unwrap().code().unwrap()) {
        [0, 42] => "vb",
        [42, 0] => "vc",
        other => panic!("{other:?}"),
    };
    assert!(spawn(winner).wait_with_output().unwrap().status.success());
}

#[test]
fn escape() {
    let (d, outside) = (Temp::new(), Temp::new());
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, b"protected").unwrap();
    let mut s = d.open();
    let k = key(b"ok");
    s.put(&k, b"ok").unwrap();
    let absolute = sentinel.to_str().unwrap();
    for name in ["..", ".", "../sentinel", "a/b", "a\\b", absolute] {
        assert_eq!(s.put(&Key::Named(name.into()), b"x"), Err(Denied));
        assert_eq!(s.compare_exchange(name, None, &k), Err(Denied));
    }
    let obj = d.files().pop().unwrap();
    s.compare_exchange("head", None, &k).unwrap();
    let reference = d.files().into_iter().find(|p| p != &obj).unwrap();
    for p in [reference, obj] {
        fs::remove_file(&p).unwrap();
        link_file(&sentinel, &p).unwrap();
        assert_eq!(s.compare_exchange("head", Some(1), &k), Err(Denied));
        assert!(fs::read_link(&p).is_ok());
    }
    assert_eq!(s.get(&k), Err(Denied));
    assert_eq!(s.put(&k, b"x"), Err(Denied));

    link_dir(&outside.0, d.0.join("link")).unwrap();
    // Joining ".." to a verbatim Windows path would erase the component before open.
    #[cfg(windows)]
    let root = std::env::temp_dir().join(d.0.file_name().unwrap());
    #[cfg(unix)]
    let root = &d.0;
    for alias in [
        "link", "link/", "link//", "link/.", "link/./", "link/..", "..",
    ] {
        assert!(
            matches!(Local::open(root.join(alias)), Err(Denied)),
            "{alias}"
        );
    }
    assert!(Local::open(d.0.join("./")).is_ok());
    assert_eq!(outside.files(), std::slice::from_ref(&sentinel));
    assert_eq!(fs::read(sentinel).unwrap(), b"protected");
}

#[cfg(windows)]
#[test]
fn windows_busy_reference_keeps_previous_version() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Temp::new();
    let mut store = d.open();
    for bytes in [b"old", b"new"] {
        store.put(&key(bytes), bytes).unwrap();
    }
    store.compare_exchange("head", None, &key(b"old")).unwrap();
    let reference = d
        .files()
        .into_iter()
        .find(|p| p.file_name().unwrap().to_str().unwrap().starts_with("ref-"))
        .unwrap();
    // Permit reads, but withhold FILE_SHARE_DELETE so replacement must fail.
    let reader = fs::File::options()
        .read(true)
        .share_mode(1)
        .open(reference)
        .unwrap();
    assert!(matches!(
        store.compare_exchange("head", Some(1), &key(b"new")),
        Err(Denied | Unknown)
    ));
    check(&d.open(), "head", 1, b"old");
    assert_eq!(d.files().len(), 3);
    drop(reader);
    store
        .compare_exchange("head", Some(1), &key(b"new"))
        .unwrap();
    check(&d.open(), "head", 2, b"new");
}

#[cfg(windows)]
#[test]
fn windows_lock_is_reserved_and_never_follows_links() {
    let d = Temp::new();
    let mut s = d.open();
    let lock = d.0.join(".macaron.lock");
    assert!(!lock.exists());
    s.interrupt_next_write();
    assert_eq!(s.put(&key(b"x"), b"x"), Err(Unknown));
    assert_eq!(s.is_empty(), Ok(true));
    fs::write(&lock, b"foreign").unwrap();
    assert_eq!(s.is_empty(), Ok(false));
    assert_eq!(s.put(&key(b"x"), b"x"), Err(Denied));
    assert_eq!(fs::read(&lock).unwrap(), b"foreign");
    fs::remove_file(&lock).unwrap();
    let outside = Temp::new();
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, []).unwrap();
    link_file(&sentinel, &lock).unwrap();
    assert_eq!(s.put(&key(b"x"), b"x"), Err(Denied));
    assert_eq!(s.is_empty(), Ok(false));
    assert!(d.files().is_empty());
}

#[test]
fn preview_excludes_plain_writers_without_creating_a_lock_file() {
    let d = Temp::new();
    let mut store = d.open();
    #[cfg(unix)]
    let guard = {
        let guard = lock_handle(&d.0);
        guard.try_lock().unwrap();
        // Unix writers block on the directory. Probe the same lock without waiting.
        assert!(matches!(
            lock_handle(&d.0).try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
        guard
    };
    #[cfg(windows)]
    let guard = macaron_adapters::storage::local::ntfs::lock(&d.0).unwrap();
    #[cfg(windows)]
    assert!(store.put(&key(b"pending"), b"pending").is_err());
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
    drop(guard);
    store.put(&key(b"pending"), b"pending").unwrap();
    assert_eq!(store.get(&key(b"pending")).unwrap(), b"pending");
}

#[test]
fn directory_lock_excludes_writers_until_last_reader_drops() {
    #[cfg(unix)]
    let _no_spawn = crate::PROCESS_CREATION.write().unwrap();
    use macaron_runtime::local::LockMode::{Exclusive, Shared};
    let temp = Temp::new();
    let acquire = |mode| (macaron_adapters::PLATFORM.files.try_directory_lock)(&temp.0, mode);
    let reader = acquire(Shared).unwrap();
    assert!(acquire(Exclusive).is_none());
    let second = acquire(Shared);
    assert_eq!(second.is_some(), cfg!(unix));
    drop(reader);
    if second.is_some() {
        assert!(acquire(Exclusive).is_none());
    }
    drop(second);
    let writer = acquire(Exclusive).unwrap();
    assert!(acquire(Shared).is_none() && acquire(Exclusive).is_none());
    drop(writer);
    assert!(acquire(Shared).is_some());
}
