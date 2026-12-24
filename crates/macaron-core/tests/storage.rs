use macaron_core::contracts::{Failure, LogicalThreadId, Revision, Storage, WriteAttempt};
use macaron_core::storage::{Error::*, Key, Memory, ObjectStore, Reference};

fn sample(name: &str) -> (Memory, Key) {
    let mut store = Memory::default();
    let key = Key::Named(name.into());
    store.put(&key, b"protected").unwrap();
    (store, key)
}

#[test]
fn cfg_01_02_probe() {
    let empty = Memory::default();
    assert_eq!(empty.is_empty(), Ok(true));
    assert_eq!(empty.object_count(), Ok(0));
    assert_eq!(empty.read_ref("head"), Err(Missing));
    let marker = Key::Named("encrypted".into());
    assert_eq!(empty.get(&marker), Err(Missing));
    for name in ["encrypted", "unknown"] {
        let (mut store, key) = sample(name);
        assert_eq!(store.is_empty(), Ok(false));
        if name == "unknown" {
            assert_eq!(store.get(&marker), Err(Missing));
        } else {
            assert_eq!(store.get(&marker).unwrap(), b"protected");
        }
        store.put(&key, b"protected").unwrap();
        assert_eq!(store.put(&key, b"changed"), Err(Conflict));
        store.access.read = false;
        assert!(!store.capabilities().read);
        assert_eq!(store.is_empty(), Err(Denied));
        assert_eq!(store.get(&marker), Err(Denied));
        assert_eq!(store.read_ref("head"), Err(Denied));
        assert_eq!(store.put(&Key::Named("new".into()), b"x"), Err(Denied));
        store.access.read = true;
        store.access.write = false;
        assert!(!store.capabilities().write);
        assert_eq!(store.compare_exchange("head", None, &key), Err(Denied));
        store.access.write = true;
        store.access.conditional = false;
        assert!(!store.capabilities().conditional);
        assert_eq!(store.compare_exchange("head", None, &key), Err(Unsupported));
        assert_eq!(store.read_ref("head"), Err(Missing));
        assert_eq!(store.object_count(), Ok(1));
        assert_eq!(store.get(&key).unwrap(), b"protected");
    }
}

#[test]
fn competing_snapshots_and_lost_receipt() {
    let (mut store, key) = sample("encrypted");
    let next = Key::Named("next".into());
    assert_eq!(store.compare_exchange("head", None, &next), Err(Missing));
    store.compare_exchange("head", None, &key).unwrap();
    store.put(&next, b"next").unwrap();
    let a = store.read_ref("head").unwrap();
    let b = store.read_ref("head").unwrap();
    assert_eq!(a, b);
    store
        .compare_exchange("head", Some(a.version), &next)
        .unwrap();
    assert_eq!(
        store.compare_exchange("head", Some(b.version), &key),
        Err(Conflict)
    );
    assert_eq!(store.compare_exchange("head", None, &key), Err(Conflict));
    assert_eq!(
        store.read_ref("head"),
        Ok(Reference {
            version: 2,
            object: next.clone()
        })
    );
    store.lose_next_ack();
    let mut attempt = WriteAttempt::default();
    let receipt = attempt.run(|| {
        store
            .compare_exchange("head", Some(2), &key)
            .map_err(Into::into)
    });
    assert!(matches!(receipt, Err(Failure::Unknown(_))));
    assert_eq!(attempt.run(|| panic!("replayed")), receipt);
    assert_eq!(
        store.read_ref("head"),
        Ok(Reference {
            version: 3,
            object: key.clone()
        })
    );
    assert_eq!(store.get(&key).unwrap(), b"protected");
    assert_eq!(store.get(&next).unwrap(), b"next");
}

#[test]
fn legacy_revision_uses_immutable_object() {
    let mut store = Memory::default();
    let rev = Revision {
        logical_thread_id: LogicalThreadId("sample".into()),
        source_revision: "1".into(),
    };
    store.lose_next_ack();
    assert!(matches!(
        store.publish(&rev, &vec![1]),
        Err(Failure::Unknown(_))
    ));
    assert!(matches!(
        store.publish(&rev, &vec![2]),
        Err(Failure::Rejected(_))
    ));
    assert_eq!(store.read(&rev), Ok(vec![1]));
    assert_eq!(store.get(&Key::Archive(rev)), Ok(vec![1]));
}
