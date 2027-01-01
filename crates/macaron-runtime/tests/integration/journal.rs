use macaron_runtime::contracts::{Action, Failure, Item, LogicalThreadId, Revision, Task};
use macaron_runtime::journal::{Error, Intent, Journal, Outcome, Point, Receipt};
use std::{cell::Cell, fs, path::PathBuf};
const OLD: [u8; 32] = [1; 32];
const NEW: [u8; 32] = [2; 32];
struct Sample(PathBuf);
impl Sample {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "journal-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("facts");
        Journal(&macaron_adapters::journal::Disk)
            .create(&path)
            .unwrap();
        Self(path)
    }
    fn bytes(&self) -> Vec<u8> {
        fs::read(&self.0).unwrap()
    }
}
impl Drop for Sample {
    fn drop(&mut self) {
        fs::remove_dir_all(self.0.parent().unwrap()).unwrap()
    }
}
fn intent(batch: &str, action: Action) -> Intent {
    let task = Task {
        action,
        selected: vec![Item {
            operation_id: "private-operation".into(),
            target_thread_id: None,
            revision: Revision {
                logical_thread_id: LogicalThreadId("private-session".into()),
                source_revision: "v1".into(),
            },
        }],
    };
    Intent::new(batch, "private-target", "private-plan", &task).unwrap()
}
#[test]
fn lost_response() {
    #[cfg(unix)]
    let _no_spawn = crate::PROCESS_CREATION.write().unwrap();
    for action in [Action::Backup, Action::Sync] {
        let s = Sample::new();
        let i = intent("private-batch", action);
        let writes = Cell::new(0);
        let mut remote = None;
        let head = Cell::new([0; 32]);
        let result = Journal(&macaron_adapters::journal::Disk).run(
            &s.0,
            &i,
            |_| panic!(),
            |request| {
                writes.set(writes.get() + 1);
                head.set(OLD);
                remote = Some(Receipt {
                    identity: request.identity(),
                    version: head.get(),
                });
                Err(Failure::Unknown("private-error".into()))
            },
        );
        assert_eq!(result, Err(Error::Unknown));
        assert_eq!(
            Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &i),
            Ok(Some(Point::Unknown))
        );
        head.set(NEW);
        let before = s.bytes();
        assert!(!String::from_utf8_lossy(&before).contains("private"));
        let retry = |task: &Intent, receipt| {
            Journal(&macaron_adapters::journal::Disk).run(
                &s.0,
                task,
                |key| {
                    assert_eq!(key, "private-batch");
                    receipt
                },
                |_| {
                    writes.set(writes.get() + 1);
                    head.set(OLD);
                    Ok(OLD)
                },
            )
        };
        assert_eq!(retry(&i, None), Err(Error::Unknown));
        let mismatch = Receipt {
            identity: NEW,
            version: OLD,
        };
        assert_eq!(retry(&i, Some(mismatch)), Err(Error::IdentityMismatch));
        let other = if action == Action::Backup {
            Action::Sync
        } else {
            Action::Backup
        };
        assert_eq!(
            retry(&intent(i.batch(), other), remote),
            Err(Error::IdentityMismatch)
        );
        assert_eq!(before, s.bytes());
        for _ in 0..2 {
            assert_eq!(retry(&i, remote), Ok(Outcome::Reused(OLD)));
            assert_eq!(
                Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &i),
                Ok(Some(Point::Published(OLD)))
            );
        }
        let changed = Receipt {
            identity: i.identity(),
            version: NEW,
        };
        assert_eq!(retry(&i, Some(changed)), Err(Error::IdentityMismatch));
        assert_eq!((writes.get(), head.get()), (1, NEW));
    }
}
#[test]
fn interrupted_and_busy() {
    let s = Sample::new();
    let i = intent("a", Action::Sync);
    let run = || {
        Journal(&macaron_adapters::journal::Disk).run(&s.0, &i, |_| None, |_| panic!("duplicate"))
    };
    let interrupted = std::panic::catch_unwind(|| {
        let _ = Journal(&macaron_adapters::journal::Disk).run(
            &s.0,
            &i,
            |_| panic!(),
            |_| {
                assert_eq!(run(), Err(Error::Busy));
                panic!("interrupt")
            },
        );
    })
    .unwrap_err();
    assert_eq!(interrupted.downcast_ref::<&str>(), Some(&"interrupt"));
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &i),
        Ok(Some(Point::Intent))
    );
    assert_eq!(run(), Err(Error::Unknown));
}
#[test]
fn damage() {
    let s = Sample::new();
    let a = intent("a", Action::Backup);
    let b = intent("b", Action::Sync);
    let run = |i: &Intent| {
        Journal(&macaron_adapters::journal::Disk).run(&s.0, i, |_| panic!(), |_| Ok(OLD))
    };
    assert_eq!(run(&a), Ok(Outcome::Published(OLD)));
    assert_eq!(run(&b), Ok(Outcome::Published(OLD)));
    let mut bytes = s.bytes();
    let last = bytes.len() - 1;
    fs::write(&s.0, &bytes[..last]).unwrap();
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &a),
        Ok(Some(Point::Published(OLD)))
    );
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &b),
        Ok(Some(Point::Intent))
    );
    assert_eq!(run(&b), Err(Error::Truncated));
    assert_eq!(s.bytes(), bytes[..last]);
    bytes[last] ^= 1;
    fs::write(&s.0, &bytes).unwrap();
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &b),
        Err(Error::Corrupt)
    );
    assert_eq!(run(&b), Err(Error::Corrupt));
    assert_eq!(s.bytes(), bytes);
    fs::remove_file(&s.0).unwrap();
    assert_eq!(run(&a), Err(Error::Io));
    assert!(!s.0.exists());
}
#[test]
fn confirmed_failure() {
    let s = Sample::new();
    let i = intent("a", Action::Backup);
    let result = Journal(&macaron_adapters::journal::Disk).run(
        &s.0,
        &i,
        |_| panic!(),
        |_| Err(Failure::Failed("private-error".into())),
    );
    assert_eq!(result, Err(Error::Failed));
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).inspect(&s.0, &i),
        Ok(Some(Point::Failed))
    );
    assert_eq!(
        Journal(&macaron_adapters::journal::Disk).run(&s.0, &i, |_| panic!(), |_| panic!()),
        Err(Error::Failed)
    );
}
