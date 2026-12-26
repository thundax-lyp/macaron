// BKP-01-02, BKP-02-01/02, SEC-01/02. Same assertions on all three hosts.
use super::*;
use macaron_core::{
    capture,
    provider::{Client, Transport},
    reader::{Pin, Tool},
};
use serde_json::Value;
use std::{collections::VecDeque, io};

struct Wire {
    rows: VecDeque<String>,
    frame: Option<String>,
}
impl Transport for Wire {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, _: Value) -> io::Result<()> {
        Ok(())
    }
    fn receive(&mut self) -> io::Result<Value> {
        self.frame = self.rows.pop_front();
        Ok(serde_json::from_str(self.frame.as_deref().unwrap())?)
    }
    fn take_frame(&mut self) -> Option<String> {
        self.frame.take()
    }
}

const ENTRIES: &[&str] = &[
    r#"{"turnId":"kept", "item":{"type":"userMessage","id":"u","content":[{"type":"text","text":"password=ABC"}]}, "future":{"x":"literal: ABC"}}"#,
    r#"{"turnId":"kept","item":{"type":"commandExecution","command":"echo hello","commandActions":[],"cwd":".","id":"c","status":"completed","aggregatedOutput":"password=密码","future":42}}"#,
    r#"{"item":{"type":"functionCallOutput","id":"o","name":"tool","output":"password=\u0041"},"turnId":"kept"}"#,
    r#"{"item":{"id":"m","type":"contextCompaction","startedAtMs":1,"completedAtMs":2},"turnId":"kept"}"#,
    r#"{"turnId":"kept","item":{"type":"functionCallOutput","id":"r","name":"tool","output":[{"type":"input_text","text":"password=ABC"}]}}"#,
];
const NEXT: &str = r#"{"turnId":"branch","item":{"id":"b","type":"agentMessage","text":"branch"}}"#;

fn capture(rows: &[&str], append: bool) -> Result<Project, capture::Gap> {
    let thread = json!({"id":"a","projectId":"project","source":"cli","updatedAt":7,
        "status":{"type":"idle"},"turns":[],"historyMode":"legacy","forkedFromId":"parent"});
    let mut turns = vec![];
    let mut pages = vec![];
    for entries in [rows, if append { &[NEXT][..] } else { &[] }]
        .into_iter()
        .filter(|a| !a.is_empty())
    {
        let items: Vec<Value> = entries
            .iter()
            .map(|e| serde_json::from_str::<Value>(e).unwrap()["item"].clone())
            .collect();
        turns.push(json!({"id":if turns.is_empty(){"kept"}else{"branch"},"status":"completed","items":items}));
        pages.push(format!(
            r#"{{"data":[{}],"nextCursor":null}}"#,
            entries.join(",")
        ));
    }
    let mut hydrated = thread.clone();
    hydrated["turns"] = json!(turns);
    let scan = [
        json!({"data":[{"id":"project","updatedAt":1}],"nextCursor":null}).to_string(),
        json!({"data":[thread],"nextCursor":null}).to_string(),
        json!({"thread":thread}).to_string(),
        json!({"data":turns,"nextCursor":null}).to_string(),
    ]
    .into_iter()
    .chain(pages)
    .chain([
        json!({"thread":hydrated}).to_string(),
        json!({"data":[],"nextCursor":null}).to_string(),
    ]);
    let rows = std::iter::once(json!({"userAgent":"macaron/0.180.0"}).to_string())
        .chain(scan.clone())
        .chain(scan)
        .enumerate()
        .map(|(i, r)| format!(r#"{{"id":{i},"result":{r},"outside":"NEVER_STORE"}}"#))
        .collect();
    Client::connect_capture(Wire { rows, frame: None })
        .unwrap()
        .capture(&[capture::Scope {
            project: "project",
            known: &["a"],
        }])
        .map(|mut p| p.remove(0))
}
fn index(store: &Local, grant: &reader::Grant) -> (ObjectRef, Value) {
    let Pin::Receipt(pin) = &grant.pin else {
        panic!()
    };
    let load = |r: &ObjectRef| {
        let bytes = store.get(&r.key()).unwrap();
        assert_eq!(ObjectRef::seal(&bytes), *r);
        serde_json::from_slice::<Value>(&bytes).unwrap()
    };
    let root: ObjectRef = serde_json::from_value(load(pin)["index"].clone()).unwrap();
    let index = load(&root);
    (root, index)
}

#[test]
fn offline_masked_wire_prefix_and_integrity() {
    let replica = Dir::new();
    let id = {
        let (home, dir) = (Dir::new(), Dir::new());
        let device = home.device();
        for (n, name) in ["first", "renamed", "renamed"].iter().enumerate() {
            let mut project = capture(ENTRIES, n == 2).unwrap();
            project.threads[0].metadata["name"] = json!(name);
            let outcome = publish_project(
                &dir,
                request(&device, [None, Some(1), Some(2)][n]),
                &project,
            );
            assert!(outcome.changed, "{:?}", outcome.skipped);
            assert_eq!(
                project.threads[0].entries[0][2]["item"]["output"],
                "password=A"
            );
        }
        for (file, bytes) in dir.files() {
            let text = String::from_utf8_lossy(&bytes);
            for forbidden in [
                "NEVER_STORE",
                "password=ABC",
                "password=密码",
                "password=A",
                r"password=\u0041",
            ] {
                assert!(!text.contains(forbidden));
            }
            fs::write(replica.0.join(file), bytes).unwrap();
        }
        device.source().id()
    };
    let s = scope(id);
    let store = replica.open();
    let versions = versions(&store, &s).unwrap();
    assert_eq!(versions.len(), 3);
    let mut prefix = None;
    for (n, v) in versions.iter().enumerate() {
        let grant = locate(&store, &s, v, "a").unwrap();
        let read = || reader::read(&store, &grant.source, |_| Ok(grant.clone()));
        let history = read().unwrap();
        assert!(history.masked && history.degraded.is_empty());
        assert_eq!(
            history.tools,
            [Tool::Pair(1, 1), Tool::MissingCall(2), Tool::MissingCall(4)]
        );
        let (root, index) = index(&store, &grant);
        let parts = index["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 5 + usize::from(n == 2));
        assert_eq!(history.records.len(), parts.len());
        assert_eq!(
            &parts[..5],
            prefix.get_or_insert_with(|| parts[..5].to_vec())
        );
        let mut objects = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let r: ObjectRef = serde_json::from_value(part["segment"].clone()).unwrap();
            let data = store.get(&r.key()).unwrap();
            assert_eq!(ObjectRef::seal(&data), r);
            assert_eq!(part["first"], i);
            assert_eq!(part["count"], 1);
            assert_eq!(part["messages"]["count"], usize::from(i == 0 || i == 5));
            let raw = ENTRIES.get(i).copied().unwrap_or(NEXT);
            let expected = raw
                .replace("password=ABC", "password=***")
                .replace("password=密码", "password=******")
                .replace(r"password=\u0041", "password=******");
            assert_eq!(raw.len(), expected.len());
            assert_eq!(data,format!("{{\"ordinal\":{i},\"record\":{{\"assets\":[],\"event\":{expected}}},\"rpc\":true}}\n").as_bytes());
            assert_eq!(
                history.records[i].event,
                serde_json::from_str::<Value>(&expected).unwrap()
            );
            objects.push(data);
        }
        if n == 2 {
            let original = store.get(&root.key()).unwrap();
            let mut forged = index.clone();
            forged["parts"].as_array_mut().unwrap().swap(0, 1);
            for (good, bad) in [
                (&objects[0], objects[0][..10].to_vec()),
                (&objects[0], objects[1].clone()),
                (&original, serde_json::to_vec(&forged).unwrap()),
            ] {
                let file = replica
                    .files()
                    .into_iter()
                    .find(|(_, b)| b == good)
                    .unwrap()
                    .0;
                let path = replica.0.join(file);
                fs::write(&path, bad).unwrap();
                assert!(read().is_err());
                fs::write(&path, good).unwrap();
                assert!(read().is_ok());
            }
        }
    }
}

#[test]
fn reject_unverified_entries_before_publication() {
    let home = Dir::new();
    let device = home.device();
    let dir = Dir::new();
    for output in [
        json!([{"type":"input_image","file_id":"unavailable"}]),
        json!([{"type":"input_text","text":"ok","extra":1}]),
        json!([{"type":"encrypted_content","encrypted_content":"opaque"}]),
        json!(null),
    ] {
        let row=json!({"turnId":"kept","item":{"type":"functionCallOutput","id":"o","name":"tool","output":output}}).to_string();
        let p = capture(&[&row], false).unwrap();
        assert!(!publish_project(&dir, request(&device, None), &p).changed);
    }
    let row = ENTRIES[3].replace("\"id\"", r#""payload":"opaque","id""#);
    let p = capture(&[&row], false).unwrap();
    assert!(!publish_project(&dir, request(&device, None), &p).changed);
    let duplicate = ENTRIES[2].replace("\"output\"", r#""out\u0070ut":"hidden","output""#);
    assert_eq!(
        capture(&[&duplicate], false),
        Err(capture::Gap::PartialView)
    );
    assert!(dir.files().is_empty());
}

#[test]
fn display_only_verified_items() {
    use macaron_core::backup::history::{fragment, project_record};
    for (i, entry) in ENTRIES.iter().enumerate() {
        let mut record = macaron_core::objects::Record {
            event: serde_json::from_str(entry).unwrap(),
            assets: vec![],
        };
        let projection = project_record("a", &mut record);
        if i < 2 {
            // Unknown fields survive storage but cannot silently enter display.
            assert!(projection.is_none());
        } else {
            projection.unwrap();
            let (row, next) = fragment((i, &record), 0).unwrap();
            assert_eq!(next, 0);
            assert_eq!(
                serde_json::from_str::<Value>(row["content"].as_str().unwrap()).unwrap(),
                record.event["item"]
            );
        }
    }
}

#[test]
fn review_binds_exact_bytes_and_skips_only_unverifiable_thread() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let p = capture(ENTRIES, false).unwrap();
    let view = preview(&mut store, request(&d, None), &p);
    assert_eq!(view.notice.risks.counts.values().sum::<usize>(), 4);
    assert_eq!(view.query_only, [0]);
    let notice = format!("{view:?}");
    assert!(!notice.contains("password="));
    let id = view.id.unwrap();
    let direct = ENTRIES[2].replace(r"\u0041", "A");
    let mut rows = ENTRIES.to_vec();
    rows[2] = &direct;
    let changed = capture(&rows, false).unwrap();
    assert_eq!(p.threads[0].entries, changed.threads[0].entries);
    let Review::Pending(next) = review_local(
        &mut store,
        request(&d, None),
        &changed,
        &mut Library(true),
        |_| true,
        None,
        Action::Answer(&[(&id, "mask")]),
    )
    .unwrap() else {
        panic!()
    };
    assert_ne!(next.id.as_ref(), Some(&id));
    assert!(matches!(
        publish(
            &mut store,
            request(&d, None),
            &p,
            &mut Library(true),
            |_| true,
            |_| Decision::Cancel
        ),
        Err(Error::Cancelled)
    ));
    assert!(dir.files().is_empty());
    let split=json!({"turnId":"kept","item":{"id":"o","type":"functionCallOutput","name":"tool","output":[{"type":"input_text","text":"pass"},{"type":"input_text","text":"word=HIDDEN"}]}}).to_string();
    let mut p = capture(&[&split], false).unwrap();
    let mut other = capture(ENTRIES, false).unwrap().threads.remove(0);
    other.metadata["id"] = json!("b");
    p.threads.push(other);
    let mut req = request(&d, None);
    req.scope.threads = &["a", "b"];
    let out = publish_project(&dir, req, &p);
    assert!(out.changed && out.exit_code() == 1);
    assert_eq!(out.skipped, [("a".into(), Skip::Mask)]);
    assert!(dir
        .files()
        .iter()
        .all(|(_, b)| !String::from_utf8_lossy(b).contains("HIDDEN")));
}
