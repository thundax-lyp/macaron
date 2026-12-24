#![cfg(unix)]
use macaron_core::{
    contracts::{LogicalThreadId, Revision},
    local::Local,
    objects::ObjectRef,
    storage::{Error::*, Key, ObjectStore, Reference},
};
use std::{
    fs,
    os::unix::fs::symlink,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Barrier,
    },
    thread,
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "macaron-local-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn open(&self) -> Local {
        Local::open(&self.0).unwrap()
    }
    fn files(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().path())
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
fn check(dir: &Temp, name: &str, version: u64, data: &[u8]) {
    let s = dir.open();
    let r = s.read_ref(name).unwrap();
    assert_eq!(
        r,
        Reference {
            version,
            object: key(data)
        }
    );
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
    let k = Key::Archive(Revision {
        logical_thread_id: LogicalThreadId("a".into()),
        source_revision: "1".into(),
    });
    s.put(&k, b"old").unwrap();
    s.put(&k, b"old").unwrap();
    assert_eq!(s.put(&k, b"new"), Err(Conflict));
    assert_eq!(s.get(&key(b"absent")), Err(Missing));
    assert_eq!(s.is_empty(), Ok(false));
    s.compare_exchange("head", None, &k).unwrap();
    assert_eq!(s.compare_exchange("head", None, &k), Err(Conflict));
    assert_eq!(
        s.compare_exchange("head", Some(1), &key(b"missing")),
        Err(Missing)
    );
    let r = dir.open().read_ref("head").unwrap();
    assert_eq!(r.version, 1);
    assert_eq!(r.object, k);
    assert_eq!(dir.open().get(&k).unwrap(), b"old");
}

#[test]
fn two_versions() {
    let copy = Temp::new();
    let outside = Temp::new();
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, b"protected").unwrap();
    {
        let dir = Temp::new();
        let mut s = dir.open();
        let old = key(b"old");
        let new = key(b"new");
        s.put(&old, b"old").unwrap();
        for name in ["head", "keep"] {
            s.compare_exchange(name, None, &old).unwrap();
        }
        s.interrupt_next_write();
        assert_eq!(s.put(&new, b"new"), Err(Unknown));
        assert_eq!(dir.open().get(&new), Err(Missing));
        assert_eq!(dir.files().len(), 3);
        check(&dir, "head", 1, b"old");
        s.lose_next_ack();
        assert_eq!(s.put(&new, b"new"), Err(Unknown));
        assert_eq!(dir.open().get(&new).unwrap(), b"new");
        s.interrupt_next_write();
        assert_eq!(s.compare_exchange("head", Some(1), &new), Err(Unknown));
        check(&dir, "head", 1, b"old");
        check(&dir, "keep", 1, b"old");
        assert_eq!(dir.files().len(), 4);
        let stale = dir.0.join(".pending-0");
        fs::write(&stale, b"partial").unwrap();
        let link = dir.0.join(".pending-1");
        symlink(&sentinel, &link).unwrap();
        check(&dir, "head", 1, b"old");
        let mut s = dir.open();
        s.put(&new, b"new").unwrap();
        s.compare_exchange("head", Some(1), &new).unwrap();
        check(&dir, "head", 2, b"new");
        check(&dir, "keep", 1, b"old");
        assert_eq!(fs::read(&stale).unwrap(), b"partial");
        assert!(link.is_symlink());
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
    check(&copy, "head", 2, b"new");
    check(&copy, "keep", 1, b"old");
}

#[test]
fn one_winner() {
    let d = Temp::new();
    let mut s = d.open();
    for b in [b"a", b"b", b"c"] {
        s.put(&key(b), b).unwrap();
    }
    s.compare_exchange("head", None, &key(b"a")).unwrap();
    let gate = Barrier::new(2);
    let compete = |data: &[u8]| {
        let mut store = d.open();
        gate.wait();
        store.compare_exchange("head", Some(1), &key(data))
    };
    let result = thread::scope(|scope| {
        let a = scope.spawn(|| compete(b"b"));
        let b = compete(b"c");
        (a.join().unwrap(), b)
    });
    let winner = match result {
        (Ok(()), Err(Conflict)) => b"b",
        (Err(Conflict), Ok(())) => b"c",
        other => panic!("{other:?}"),
    };
    check(&d, "head", 2, winner);
    assert_eq!(d.open().get(&key(b"a")).unwrap(), b"a");
}

#[test]
fn escape() {
    let d = Temp::new();
    let outside = Temp::new();
    let sentinel = outside.0.join("sentinel");
    fs::write(&sentinel, b"protected").unwrap();
    let mut s = d.open();
    let k = key(b"ok");
    s.put(&k, b"ok").unwrap();
    for name in [
        "..",
        ".",
        "../sentinel",
        "a/b",
        "a\\b",
        sentinel.to_str().unwrap(),
    ] {
        assert_eq!(s.put(&Key::Named(name.into()), b"x"), Err(Denied));
        assert_eq!(s.compare_exchange(name, None, &k), Err(Denied));
    }
    let obj = d.files().pop().unwrap();
    s.compare_exchange("head", None, &k).unwrap();
    let reference = d.files().into_iter().find(|p| p != &obj).unwrap();
    for p in [reference, obj] {
        fs::remove_file(&p).unwrap();
        symlink(&sentinel, &p).unwrap();
        assert_eq!(s.compare_exchange("head", Some(1), &k), Err(Denied));
        assert!(p.is_symlink());
    }
    assert_eq!(s.get(&k), Err(Denied));
    assert_eq!(s.put(&k, b"x"), Err(Denied));
    let link = d.0.join("link");
    symlink(&outside.0, &link).unwrap();
    assert!(matches!(Local::open(link), Err(Denied)));
    assert_eq!(outside.files().len(), 1);
    assert_eq!(fs::read(sentinel).unwrap(), b"protected");
}
