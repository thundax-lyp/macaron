#![cfg(any(unix, windows))]
use macaron_runtime::{
    identity::{Device, IdentityError::*, Source},
    local::Local,
    objects::{decode, encode, ObjectRef},
    storage::{Error, ObjectStore},
};
use std::{fs, path::PathBuf, sync::Barrier, thread};
use uuid::Uuid;

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn store(&self) -> Local {
        macaron_adapters::PLATFORM.open(&self.0).unwrap()
    }
    fn init(&self) -> Device {
        Device::initialize_with(self.store(), || Some("same".into())).unwrap()
    }
    fn reopen(&self) -> Device {
        Device::open(self.store()).unwrap()
    }
    fn file(&self, prefix: &str) -> PathBuf {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.file_name().unwrap().to_str().unwrap().starts_with(prefix))
            .unwrap()
    }
    fn seed(&self, name: &str, data: &[u8]) {
        let mut store = self.store();
        let key = ObjectRef::seal(data).key();
        store.put(&key, data).unwrap();
        store.compare_exchange(name, None, &key).unwrap();
    }
    fn read(&self, name: &str) -> Vec<u8> {
        let store = self.store();
        let r = store.read_ref(name).unwrap();
        assert_eq!(r.version, 1);
        store.get(&r.object).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn concurrent_creation_and_loss() {
    let dir = Temp::new();
    assert!(matches!(
        Device::open(dir.store()),
        Err(Storage(Error::Missing))
    ));
    assert!(dir.store().is_empty().unwrap());
    let gate = Barrier::new(8);
    thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    Device::initialize_with(dir.store(), || {
                        gate.wait();
                        Some("same".into())
                    })
                    .unwrap()
                    .source()
                    .id()
                })
            })
            .collect();
        for handle in handles {
            assert_eq!(handle.join().unwrap(), dir.reopen().source().id());
        }
    });
    let old = dir.reopen();
    assert_eq!(old.source().id().get_version_num(), 4);
    fs::remove_file(dir.file("ref-")).unwrap();
    let replacement = dir.init();
    assert_ne!(replacement.source().id(), old.source().id());
    assert!(matches!(old.rename("stale".into()), Err(Stale)));
    assert!(dir.reopen().source() == replacement.source());
}

#[test]
fn rename_only_and_business_change() {
    let dir = Temp::new();
    let original = dir.init();
    let stale = dir.reopen();
    let history = original.freeze_change(None, &1).unwrap();
    let sealed = encode(&history).unwrap();
    let renamed = original.rename("new".into()).unwrap();
    assert!(matches!(stale.rename("overwrite".into()), Err(Stale)));
    assert!(renamed.freeze_change(Some(&1), &1).unwrap().is_none());
    let next = renamed.freeze_change(Some(&1), &2).unwrap().unwrap();
    let old = decode::<Option<Source>>(&sealed).unwrap().unwrap();
    assert_eq!(old.name(), "same");
    assert_eq!(next.name(), "new");
    assert_eq!(old.id(), next.id());
    let upgraded = Device::initialize_with(dir.store(), || panic!()).unwrap();
    assert!(upgraded.source() == &next);
    #[derive(serde::Deserialize)]
    struct Legacy {
        device: Option<Source>,
    }
    assert!(decode::<Legacy>(b"{}").unwrap().device.is_none());
    assert!(matches!(renamed.rename("  ".into()), Err(InvalidName)));
    assert!(dir.reopen().source() == &next);
}

#[test]
fn separate_refs_and_simulated_restore() {
    let (a, b, repo) = (Temp::new(), Temp::new(), Temp::new());
    let (source, target) = (a.init(), b.init());
    assert_eq!(source.source().name(), target.source().name());
    assert_ne!(source.source().id(), target.source().id());
    let first = source.namespace("one").unwrap();
    let second = source.namespace("two").unwrap();
    let other = target.namespace("one").unwrap();
    repo.seed(&first.device_ref(), &encode(source.source()).unwrap());
    a.seed(&first.baseline(), b"source");
    a.seed(&first.state(), b"local");
    b.seed(&other.baseline(), b"target");
    repo.seed(&other.device_ref(), b"B");
    repo.seed(&second.device_ref(), b"A2");
    a.seed(&second.baseline(), b"next");
    a.seed(&second.state(), b"separate");
    // Simulate selecting and decoding a foreign snapshot, no native restore.
    let selected: Source = decode(&repo.read(&first.device_ref())).unwrap();
    assert!(selected == *source.source());
    assert!(b.reopen().source() == target.source());
    let restored = b.reopen().namespace("one").unwrap();
    assert_eq!(b.read(&restored.baseline()), b"target");
    assert_eq!(repo.read(&restored.device_ref()), b"B");
    let prior = a.reopen().namespace("one").unwrap();
    assert_eq!(a.read(&prior.baseline()), b"source");
    assert_eq!(a.read(&prior.state()), b"local");
    assert_eq!(repo.read(&second.device_ref()), b"A2");
    assert_eq!(a.read(&second.baseline()), b"next");
    assert_eq!(a.read(&second.state()), b"separate");
}

#[test]
fn damage_never_triggers_reinitialization() {
    let dir = Temp::new();
    dir.init();
    let pointer = dir.file("ref-");
    let original = fs::read(&pointer).unwrap();
    let object = dir.file("obj-");
    fs::write(&object, b"broken").unwrap();
    for _ in 0..2 {
        assert!(matches!(
            Device::initialize_with(dir.store(), || panic!()),
            Err(Corrupt)
        ));
        assert_eq!(fs::read(&pointer).unwrap(), original);
        if object.exists() {
            fs::remove_file(&object).unwrap();
        }
    }
    fs::write(&pointer, b"invalid").unwrap();
    assert!(matches!(
        Device::initialize_with(dir.store(), || panic!()),
        Err(Storage(Error::Unknown))
    ));
    assert_eq!(fs::read(pointer).unwrap(), b"invalid");
}

#[test]
fn interrupted_writes_protect_current_identity() {
    let dir = Temp::new();
    let mut store = dir.store();
    store.interrupt_next_write();
    assert!(matches!(
        Device::initialize_with(store, || Some("first".into())),
        Err(Storage(Error::Unknown))
    ));
    assert!(dir.store().is_empty().unwrap());
    let before = dir.init();
    let mut store = dir.store();
    store.interrupt_next_write();
    assert!(matches!(
        Device::open(store).unwrap().rename("lost".into()),
        Err(Storage(Error::Unknown))
    ));
    assert!(dir.reopen().source() == before.source());
}

#[test]
fn coordination_record_distinguishes_absence_corruption_conflict_and_lost_ack() {
    use macaron_core::storage::local::RecordError;
    let tmp = Temp::new();
    let mut store = tmp.store();
    let name = "sync-test";
    assert_eq!(
        store.read_record(name),
        Err(RecordError::Storage(Error::Missing))
    );
    use macaron_core::{objects::VersionRef, sync::baseline::Baseline};
    let scope = ("d", "p", "t");
    assert_eq!(store.baseline(name, scope), Ok(None));
    let version = VersionRef {
        dataset: "d".into(),
        device: "local".into(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(b"v"),
    };
    let row = Baseline::published("p", "t", version, [0; 32], &None);
    let raw = store.baseline_bytes(&row).unwrap();
    let mut fields: serde_json::Value = decode(&raw).unwrap();
    assert_eq!(fields["project"], "p");
    assert_eq!(fields["thread"], "t");
    assert_eq!(fields["publication"]["snapshot"], "s");
    assert_eq!(fields.get("receipt"), Some(&serde_json::Value::Null));
    assert!(fields["title"]["key"].is_string());
    let noncanonical = serde_json::to_vec_pretty(&row).unwrap();
    assert_eq!(decode::<Baseline>(&noncanonical).unwrap(), row);
    fields["retired"]["t"] = "stamp".into();
    let invalid: Baseline = serde_json::from_value(fields).unwrap();
    assert_eq!(store.baseline_bytes(&invalid), Err(RecordError::Corrupt));
    for bytes in [noncanonical, encode(&invalid).unwrap()] {
        let isolated = Temp::new();
        isolated.seed(name, &bytes);
        assert_eq!(
            isolated.store().baseline(name, scope),
            Err(RecordError::Corrupt)
        );
    }
    assert_eq!(store.commit_record(name, None, &raw), Ok(1));
    assert_eq!(store.baseline(name, scope).unwrap().unwrap().1, row);
    for wrong in [
        ("other", "p", "t"),
        ("d", "other", "t"),
        ("d", "p", "other"),
    ] {
        assert_eq!(store.baseline(name, wrong), Err(RecordError::Corrupt));
    }
    assert_eq!(store.commit_record(name, None, &raw), Err(Error::Conflict));
    // Reusing the same content makes the reference update the next physical write.
    store.lose_next_ack();
    assert_eq!(
        store.commit_record(name, Some(1), &raw),
        Err(Error::Unknown)
    );
    assert_eq!(store.read_record(name).unwrap().0.version, 2);
    let path = tmp.file("obj-");
    fs::write(&path, b"bad").unwrap();
    assert_eq!(store.read_record(name), Err(RecordError::Corrupt));
    fs::remove_file(path).unwrap();
    assert_eq!(store.baseline(name, scope), Err(RecordError::Corrupt));
    assert_eq!(store.read_record(name), Err(RecordError::Corrupt));
}
