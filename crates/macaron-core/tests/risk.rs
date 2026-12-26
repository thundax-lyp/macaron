use macaron_core::{
    capture::{History, Verification},
    objects::ObjectRef,
    risk::{scan, Category::*, Gap::*, Input, Source, Summary},
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn history(items: Vec<Value>) -> History {
    let page = items
        .iter()
        .map(|item| json!({"turnId":"t","item":item}))
        .collect();
    History {
        raw_entries: None,
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: Value::Null,
        turns: vec![json!({"id":"t","items":items})],
        entries: vec![page],
    }
}
fn visible(source: Source<'_>) -> Input<'_> {
    Input::Authorized {
        display: true,
        source,
    }
}
fn text(s: &str) -> Summary {
    let b = s.as_bytes();
    scan(&[visible(Source::Text(&ObjectRef::seal(b), b))])
}

#[test]
fn occurrences() {
    let key = format!("sk-{}", "mock01".repeat(4));
    let token = "synthetic02".repeat(3);
    let mut h = history(vec![
        json!({"type":"userMessage","content":[{"type":"text","text":format!("{key} {key}")}]}),
        json!({"type":"agentMessage","text":format!("Bearer {token}")}),
        json!({"type":"commandExecution","command":"run --password 'fixture03'",
            "aggregatedOutput":"-----BEGIN RSA PRIVATE KEY-----"}),
        json!({"type":"mcpToolCall","result":{"content":[{"type":"text","text":key}]}}),
        json!({"type":"dynamicToolCall","contentItems":[{"access_token":token}]}),
    ]);
    h.entries[0][0]["extra"] = json!("password=fixture04");
    let dep = format!("API_KEY={key} token={token} password=fixture05 -----BEGIN PRIVATE KEY-----");
    let seal = ObjectRef::seal(dep.as_bytes());
    let inputs = [
        visible(Source::History(&h)),
        Input::Authorized {
            display: false,
            source: Source::Text(&seal, dep.as_bytes()),
        },
    ];
    let r = scan(&inputs);
    assert_eq!(
        r.counts,
        BTreeMap::from([(ApiKey, 4), (Token, 3), (PrivateKey, 2), (Password, 3)])
    );
    assert_eq!(r.affected, [0]);
    assert!(r.unchecked.is_empty());
    assert_eq!(r, scan(&inputs));
    for marker in [&key[..], &token, "fixture", "BEGIN", "run --", "extra"] {
        assert!(!format!("{r:?}").contains(marker));
    }
    assert!(ObjectRef::seal(dep.as_bytes()) == seal);
    assert!(h.turns[0]["items"][1] == h.entries[0][1]["item"]);
}
#[test]
fn gaps() {
    let bad = &[0xff];
    let r = scan(&[
        Input::Denied,
        Input::Unknown,
        Input::Missing,
        visible(Source::Media),
        visible(Source::Text(&ObjectRef::seal(b""), b"password=untrusted")),
        visible(Source::Text(&ObjectRef::seal(bad), bad)),
    ]);
    assert_eq!(
        r.unchecked,
        BTreeMap::from([
            (Unauthorized, 1),
            (Unknown, 1),
            (Missing, 1),
            (NonText, 2),
            (Integrity, 1)
        ])
    );
    assert!(r.counts.is_empty() && r.affected.is_empty());
    assert!(!format!("{r:?}").contains("untrusted"));
    assert_eq!(scan(&[]).unchecked[&Missing], 1);
}
#[test]
fn incomplete() {
    let mut h = history(vec![
        json!({"type":"agentMessage","text":"password="}),
        json!({"type":"agentMessage","text":"example"}),
        json!({"type":"future"}),
        json!({"type":"userMessage","content":[{"type":"localImage"},{"type":"text"}]}),
    ]);
    h.entries[0][0]["item"]["text"] = json!("password=different");
    let r = scan(&[visible(Source::History(&h))]);
    assert!(r.counts.is_empty());
    assert_eq!(
        r.unchecked,
        BTreeMap::from([
            (Unknown, 1),
            (Missing, 1),
            (InconsistentHistory, 1),
            (NonText, 1)
        ])
    );
}
#[test]
fn boundaries() {
    for sample in [
        "password == ignored password=\"\"",
        "PASSWORD=$ENV password=<placeholder> password=*****",
        "somepassword=ignore token=short api_key: null",
        "-----BEGIN PUBLIC KEY----- -----END PRIVATE KEY-----",
        "sk-short ghp_short Bearer example",
    ] {
        assert!(text(sample).counts.is_empty());
    }
    assert_eq!(
        text("密码 PASSWORD='示例值' password=\"''\"").counts[&Password],
        2
    );
    assert_eq!(
        text(&format!("ghp_{}", "test01".repeat(4))).counts[&Token],
        1
    );
}
#[test]
fn simulated_cancel() {
    let root = std::env::temp_dir().join(format!("macaron-b05-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let target = root.join("target");
    let baseline = root.join("baseline");
    std::fs::write(&target, b"old").unwrap();
    std::fs::write(&baseline, b"base").unwrap();
    let preview = |encrypted: bool, cancel: bool| {
        let result = text("password=synthetic");
        if !cancel {
            std::fs::write(&target, [encrypted as u8]).unwrap();
            std::fs::write(&baseline, b"advanced").unwrap();
        }
        result
    };
    for encrypted in [false, true] {
        assert_eq!(preview(encrypted, true).counts[&Password], 1);
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert_eq!(std::fs::read(&baseline).unwrap(), b"base");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
    }
    preview(false, false);
    assert_eq!(std::fs::read(&baseline).unwrap(), b"advanced");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn nested_text_and_unknown_parts() {
    let mut h = history(vec![
        json!({"type":"userMessage","content":[{"type":"future","text":"password=sample01"}]}),
    ]);
    h.metadata = json!({"title":"password=sample02"});
    h.turns[0]["error"] = json!({"message":"password=sample03"});
    let r = scan(&[visible(Source::History(&h))]);
    assert_eq!(r.counts[&Password], 3);
    assert_eq!(r.unchecked[&Unknown], 1);
    assert_eq!(
        text("password= token=synthetic00000").counts,
        BTreeMap::from([(Token, 1)])
    );
}
