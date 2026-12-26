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
    capture_branch(rows, append.then_some(NEXT))
}
fn capture_branch(rows: &[&str], tail: Option<&str>) -> Result<Project, capture::Gap> {
    let thread = json!({"id":"a","projectId":"project","source":"cli","updatedAt":7,
        "status":{"type":"idle"},"turns":[],"historyMode":"legacy","forkedFromId":"parent"});
    let mut turns = vec![];
    let mut pages = vec![];
    for entries in [rows, tail.as_slice()]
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

// TEST-12 step 1: gzip is a test input container, never an App Server field.
// Node zlib.gzipSync over SOURCE, with the final LF. Do not round-trip the
// source through the product serializer when deriving the expected bytes.
const SOURCE: &str = r#"{"turnId":"kept", "item":{"id":"u1","type":"userMessage","content":[{"type":"localImage","path":"photo"}]},"future":{"tag":"\u0041","n":1.00}}
{"item":{"id":"c","type":"commandExecution","command":"echo ok","status":"completed","cwd":".","commandActions":[],"aggregatedOutput":"合成结果","future":42},"turnId":"kept"}
{"turnId":"kept","item":{"type":"userMessage","id":"u2","content":[{"type":"text","text":"again"},{"type":"localImage","path":"photo"}]}}
"#;
const GZIP: &str = "H4sIAAAAAAAAE42QsU7DMBCG9z5F9c9WlVadvDEwdEA8QOlgOYcTNbGt+CyKIu8dK7EiXoTnobwGOBFEVB2YfLr7/d9/Xw+Ond2UkNiTZ4g5aqYWskedm3EJAX72lOtA3R2FoAxBQDvLZBly2/8IGqdVs2nHuVdcQcJXjh3SLgk8Ro4dZWtWBhIPsSjW2d9CLhdFkdKs/7tdT8u1a1tly9sD6ci1s0OCoQUJ0pWbuz0EAiuOYdT7hpjKLHzKosX05UZniwC53QkoYzoyiqm8j+wjf/t9nI7n4+nz/eX89oop+HqVxAWvHPmC4O8JV7GNVFfXATIdssHwSCijaosk/sc3zb4A9j1uLswBAAA=";
const SOURCE_SHA: &str = "215ac80d1e6660efb5c00978fc918966c3568bbc4298eaa94c20d4b08e505f35";

#[derive(serde::Deserialize)]
struct SavedLine<'a> {
    ordinal: usize,
    #[serde(borrow)]
    record: SavedRecord<'a>,
}
#[derive(serde::Deserialize)]
struct SavedRecord<'a> {
    #[serde(borrow)]
    event: &'a serde_json::value::RawValue,
}

#[test]
fn gzip_fixture_rebuilt_from_detached_local_snapshot() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use flate2::read::GzDecoder;
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let replica = Dir::new();
    let compressed = STANDARD.decode(GZIP).unwrap();
    let id = {
        let mut inflated = String::new();
        GzDecoder::new(compressed.as_slice())
            .read_to_string(&mut inflated)
            .unwrap();
        assert_eq!(inflated, SOURCE);
        assert_eq!(
            format!("{:x}", Sha256::digest(inflated.as_bytes())),
            SOURCE_SHA
        );
        let (home, dir) = (Dir::new(), Dir::new());
        let d = home.device();
        let p = capture(&inflated.lines().collect::<Vec<_>>(), true).unwrap();
        let out = publish_project(&dir, request(&d, None), &p);
        assert!(out.changed && out.skipped.is_empty(), "{:?}", out.skipped);
        for (file, data) in dir.files() {
            fs::write(replica.0.join(file), data).unwrap();
        }
        d.source().id()
    };
    let store = replica.open();
    let s = scope(id);
    let versions = versions(&store, &s).unwrap();
    assert_eq!(versions.len(), 1);
    let grant = locate(&store, &s, &versions[0], "a").unwrap();
    let read = || reader::read(&store, &grant.source, |_| Ok(grant.clone()));
    let history = read().unwrap();
    assert!(!history.masked && history.degraded.is_empty() && history.gaps.is_empty());
    assert_eq!(history.tools, [Tool::Pair(1, 1)]);
    assert_eq!(history.records.len(), 4);
    let (_, idx) = index(&store, &grant);
    let parts = idx["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 4);
    let mut rebuilt = String::new();
    let mut segments = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let r: ObjectRef = serde_json::from_value(part["segment"].clone()).unwrap();
        let data = store.get(&r.key()).unwrap();
        assert_eq!(r.length, data.len() as u64);
        assert_eq!(r.sha256[..], Sha256::digest(&data)[..]);
        let line: SavedLine = serde_json::from_slice(&data).unwrap();
        assert_eq!(
            (line.ordinal, &part["first"], &part["count"]),
            (i, &json!(i), &json!(1))
        );
        let raw = line.record.event.get();
        assert_eq!(
            history.records[i].event,
            serde_json::from_str::<Value>(raw).unwrap()
        );
        if i < 3 {
            rebuilt.push_str(raw);
            rebuilt.push('\n');
        } else {
            assert_eq!(raw, NEXT);
        }
        segments.push(data);
    }
    assert_eq!(rebuilt.as_bytes(), SOURCE.as_bytes());
    assert_eq!(format!("{:x}", Sha256::digest(&rebuilt)), SOURCE_SHA);
    let image = png();
    for (n, item, pointer) in [(0, "u1", "/content/0/path"), (2, "u2", "/content/1/path")] {
        let [asset] = history.records[n].assets.as_slice() else {
            panic!()
        };
        let pos: Position = serde_json::from_str(&asset.location).unwrap();
        assert_eq!(
            (
                pos.thread.as_str(),
                pos.turn.as_str(),
                pos.item.as_str(),
                pos.pointer.as_str()
            ),
            ("a", "kept", item, pointer)
        );
        assert_eq!(store.get(&asset.blob.key()).unwrap(), image);
        assert_eq!(asset.blob.sha256[..], Sha256::digest(&image)[..]);
    }
    assert_eq!(
        replica.files().iter().filter(|(_, b)| *b == image).count(),
        1
    );
    let before = replica.files();
    for (good, bad) in [
        (&segments[0], compressed),
        (&segments[1], segments[2].clone()),
        (&image, image[..8].to_vec()),
    ] {
        let file = &before.iter().find(|(_, b)| b == good).unwrap().0;
        let path = replica.0.join(file);
        fs::write(&path, bad).unwrap();
        assert!(read().is_err());
        fs::write(&path, good).unwrap();
        assert!(read().is_ok());
    }
    assert_eq!(before, replica.files());
}

// Same on all platforms. Inflate before the RPC fixture, compare against the
// pre-compression source, including repeated hits on either side of the fork.
#[test]
fn representation_gzip_branch() {
    use flate2::{
        read::{GzDecoder, GzEncoder},
        Compression,
    };
    use std::io::Read;
    let branch = NEXT.replace("\"text\":\"branch\"", "\"text\":\"branch password=ABC\"");
    let mut raw = ENTRIES.to_vec();
    raw.push(&branch);
    let source = raw.join("\n");
    let mut gzip = Vec::new();
    GzEncoder::new(source.as_bytes(), Compression::default())
        .read_to_end(&mut gzip)
        .unwrap();
    let mut decoded = String::new();
    GzDecoder::new(gzip.as_slice())
        .read_to_string(&mut decoded)
        .unwrap();
    assert!(decoded == source);
    let rows = decoded.lines().collect::<Vec<_>>();
    let (tail, base) = rows.split_last().unwrap();
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    for (rev, append) in [(None, None), (Some(1), Some(*tail))] {
        let project = capture_branch(base, append).unwrap();
        let out = publish_project(&dir, request(&d, rev), &project);
        assert!(out.changed && out.skipped.is_empty());
    }
    let s = scope(d.source().id());
    let store = dir.open();
    let versions = versions(&store, &s).unwrap();
    assert_eq!(versions.len(), 2);
    let mut prefix = vec![];
    for (n, v) in versions.iter().enumerate() {
        let g = locate(&store, &s, v, "a").unwrap();
        let h = reader::read(&store, &g.source, |_| Ok(g.clone())).unwrap();
        assert!(h.masked && h.degraded.is_empty());
        let (_, idx) = index(&store, &g);
        let parts = idx["parts"].as_array().unwrap();
        assert_eq!(parts.len(), base.len() + n);
        if n == 0 {
            prefix = parts.clone();
        } else {
            assert_eq!(prefix, parts[..base.len()]);
        }
        for (i, part) in parts.iter().enumerate() {
            let r: ObjectRef = serde_json::from_value(part["segment"].clone()).unwrap();
            let data = store.get(&r.key()).unwrap();
            let line: SavedLine = serde_json::from_slice(&data).unwrap();
            let expected = raw[i]
                .replace("password=ABC", "password=***")
                .replace("password=密码", "password=******")
                .replace(r"password=\u0041", "password=******");
            assert_eq!(raw[i].len(), expected.len());
            assert!(line.record.event.get() == expected);
            assert_eq!(part["first"], i);
            assert_eq!(line.ordinal, i);
            assert_eq!(part["messages"]["source"], json!(ObjectRef::seal(&data)));
            let msg: ObjectRef =
                serde_json::from_value(part["messages"]["object"].clone()).unwrap();
            let payload = store.get(&msg.key()).unwrap();
            assert_eq!(msg, ObjectRef::seal(&payload));
            if i == 0 || i == base.len() {
                let row: Value = serde_json::from_slice(&payload).unwrap();
                assert_eq!(row["recordIndex"], 0);
                assert!(row["text"].as_str().unwrap().ends_with("password=***"));
            }
        }
    }
}
