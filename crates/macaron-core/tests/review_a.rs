use macaron_core::{capture, review_a::*, risk::Category::*};
use serde_json::json;
use std::{fs, path::PathBuf};

fn item(id: &str) -> Item<'_> {
    Item {
        identity: id,
        content: Content::Text(b"password=fixture01"),
        display: true,
        representation: Representation::Original,
        requires: &[],
    }
}
fn plan<'a>(items: &'a [Item<'a>]) -> Plan<'a> {
    Plan {
        destination: "target",
        protection: Protection::Plain,
        mode: Mode::Interactive,
        items,
    }
}
struct Store(PathBuf);
impl Store {
    fn new(label: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("macaron-review-{}-{label}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let store = Self(path);
        fs::write(store.0.join("base"), b"protected").unwrap();
        store
    }
    fn apply(&self, result: &Publication<'_>) {
        for (index, payload) in result.writes() {
            let Content::Text(bytes) = payload else {
                panic!("unexpected history")
            };
            fs::write(self.0.join(index.to_string()), bytes).unwrap();
        }
    }
    fn verify(&self, count: usize) {
        assert!(fs::read(self.0.join("base")).unwrap() == b"protected");
        assert_eq!(fs::read_dir(&self.0).unwrap().count(), count + 1);
    }
}
impl Drop for Store {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn before_write() {
    let store = Store::new("cancel");
    let key = format!("sk-{}", "mock01".repeat(4));
    let token = "synthetic02".repeat(3);
    let items = vec![
        json!({"type":"userMessage","content":[{"type":"text","text":key}]}),
        json!({"type":"agentMessage","text":format!("Bearer {token}")}),
        json!({"type":"commandExecution","command":"run --password 'fixture03'"}),
        json!({"type":"mcpToolCall","result":{"content":[{"type":"text","text":"-----BEGIN RSA PRIVATE KEY-----"}]}}),
    ];
    let page = items
        .iter()
        .map(|i| json!({"turnId":"t","item":i}))
        .collect();
    let history = capture::History {
        raw_entries: None,
        verification: capture::Verification::BidirectionalPages,
        archived: Some(false),
        metadata: json!(null),
        entries: vec![page],
        turns: vec![json!({"id":"t","items":items})],
    };
    let batch = [Item {
        content: Content::History(&history),
        display: false,
        ..item("hidden")
    }];
    for protection in [Protection::Plain, Protection::Encrypted] {
        for mode in [Mode::Automatic, Mode::Interactive] {
            let current = || Plan {
                protection,
                mode,
                ..plan(&batch)
            };
            for (decision, expected) in [
                (Decision::Cancel, Status::Cancelled),
                (Decision::Defer, Status::Paused),
            ] {
                let pending = review(current()).unwrap();
                let notice = pending.notice();
                assert_eq!((notice.mode, notice.protection), (mode, protection));
                assert_eq!(
                    notice.risks.counts,
                    [(ApiKey, 1), (Token, 1), (Password, 1), (PrivateKey, 1)].into()
                );
                assert!(notice.risks.affected.is_empty());
                for marker in ["mock01", "synthetic02", "fixture03", "BEGIN RSA", "hidden"] {
                    assert!(!format!("{notice:?}").contains(marker));
                }
                store.verify(0);
                let out = pending.decide(decision, current()).unwrap();
                assert_eq!(out.target(), ("target", protection));
                assert_eq!(out.status(), &expected);
                store.apply(&out);
                store.verify(0);
            }
        }
    }
}
#[test]
fn mask_dependencies() {
    use Representation::*;
    let store = Store::new("mask");
    let linked = |id, requires| Item {
        requires,
        ..item(id)
    };
    let masked = |id, representation| Item {
        representation,
        ..item(id)
    };
    let batch = [
        linked("parent", &[1]),
        linked("child", &[2]),
        masked("bad", UnverifiedMask),
        masked("ok", VerifiedMask(b"********")),
        masked("fallback", VerifiedMask(b"password=fixture01")),
        linked("missing", &[9]),
        linked("cycle", &[6]),
        Item {
            content: Content::Text(&[255]),
            ..item("binary")
        },
    ];
    for _ in 0..2 {
        let out = review(plan(&batch))
            .unwrap()
            .decide(Decision::Confirm, plan(&batch))
            .unwrap();
        assert_eq!(out.status(), &Status::Partial);
        assert_eq!(
            out.skipped(),
            &[
                (0, Skip::Dependency),
                (1, Skip::Dependency),
                (2, Skip::UnverifiedMask),
                (4, Skip::ResidualRisk),
                (5, Skip::Dependency),
                (6, Skip::Dependency),
                (7, Skip::Unchecked)
            ]
        );
        store.apply(&out);
        store.verify(1);
        assert!(fs::read(store.0.join("3")).unwrap() == b"********");
    }
    let failed = || plan(&batch[..3]);
    let out = review(failed())
        .unwrap()
        .decide(Decision::Confirm, failed())
        .unwrap();
    assert_eq!(out.status(), &Status::Paused);
    store.apply(&out);
    store.verify(1);
    assert!(batch
        .iter()
        .take(5)
        .all(|i| i.content == Content::Text(b"password=fixture01")));
}
#[test]
fn stale_confirmation() {
    let store = Store::new("changed");
    let old = [item("a")];
    let new = [Item {
        content: Content::Text(b"password=fixture02"),
        ..item("a")
    }];
    let masked = [Item {
        representation: Representation::VerifiedMask(b"***"),
        ..item("a")
    }];
    for changed in [
        plan(&new),
        plan(&masked),
        Plan {
            destination: "other",
            ..plan(&old)
        },
        Plan {
            protection: Protection::Encrypted,
            ..plan(&old)
        },
        Plan {
            mode: Mode::Automatic,
            ..plan(&old)
        },
    ] {
        let pending = review(plan(&old)).unwrap();
        let err = pending.decide(Decision::Confirm, changed).err().unwrap();
        assert_eq!(err, Error::Changed);
        assert!(!err.to_string().contains("fixture"));
        store.verify(0);
    }
    let again = review(plan(&new)).unwrap();
    assert_eq!(again.notice().risks.counts[&Password], 1);
    let out = again.decide(Decision::Confirm, plan(&new)).unwrap();
    assert_eq!(out.status(), &Status::Ready);
    store.apply(&out);
    store.verify(1);
    assert!(fs::read(store.0.join("0")).unwrap() == b"password=fixture02");
}
#[test]
fn invalid_scope() {
    let store = Store::new("invalid");
    assert!(matches!(review(plan(&[])), Err(Error::EmptyScope)));
    let duplicate = [item("same"), item("same")];
    let result = review(plan(&duplicate));
    assert!(matches!(result, Err(Error::InvalidIdentity)));
    store.verify(0);
}
