#![cfg(any(unix, windows))]
use macaron_core::{
    assets::{Gap, Kind, Position},
    local::Local,
    objects::{AssetRef, ObjectRef, Record},
    reader::{Tool::*, *},
    redaction::{Defaults, Operation},
    segments::{self, Fault, Source},
    storage::ObjectStore,
};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn open(&self) -> Local {
        Local::open(&self.0).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn put(s: &mut Local, b: &[u8]) -> ObjectRef {
    let r = ObjectRef::seal(b);
    s.put(&r.key(), b).unwrap();
    r
}
fn save(s: &mut Local, v: &str, events: &Value, skip: &str) -> Grant {
    let source = Source {
        thread: "t".into(),
        revision: v.into(),
        snapshot: v.into(),
    };
    let items = events.as_array().unwrap();
    let mut rows: Vec<_> = items
        .iter()
        .map(|e| Record {
            event: e.clone(),
            assets: vec![],
        })
        .collect();
    let mut gaps = vec![];
    if rows.len() > 1 {
        rows[0].assets.push(AssetRef {
            location: "/content/1".into(),
            blob: put(s, v.as_bytes()),
        });
        let p = Position {
            thread: "t".into(),
            turn: "1".into(),
            item: "u".into(),
            pointer: "/content/2".into(),
            source_key: None,
            kind: Kind::Inline,
        };
        gaps.push((p, Gap::Unavailable));
    }
    let a = segments::encode(source.clone(), &rows, 1).unwrap();
    for (kind, list) in [("segment", a.segments), ("index", a.messages)] {
        if kind != skip {
            for b in list {
                put(s, &b);
            }
        }
    }
    let pin = Pin::Original(put(s, &a.index.bytes().unwrap()));
    Grant { source, pin, gaps }
}
fn query(s: &Local, g: &Grant) -> Result<Reading, Error> {
    read(s, &g.source, |_| Ok(g.clone()))
}
#[test]
fn offline_versions() {
    let dir = Temp::new();
    let marker = dir.0.join("executed");
    let mut cases = vec![];
    for v in ["old", "new"] {
        let events = json!([
        {"turnId":"1","item":{"id":"u","type":"userMessage","content":[{"type":"text","text":v},{"type":"image"},{"type":"image"}]}},
        {"turnId":"r","item":{"type":"function_call","call_id":"a","callId":"a","turnId":"r"}},{"type":"function_call","call_id":"b"},
        {"type":"function_call_output","call_id":"b","output":v},
        {"type":"function_call_output","call_id":"a","turnId":"r","output":123},
        {"type":"commandExecution","command":format!("touch {}",marker.display()),"exitCode":0},
        {"type":"agentMessage","text":v},
        {"type":"toolCall","callId":"c","turnId":"1"},{"type":"toolResult","callId":"c","turnId":"2"},
        {"type":"function_call","call_id":"d","callId":"e"},{"type":"function_call_output","call_id":"d"},
        {"turnId":"x","item":{"type":"toolCall","callId":"f","turnId":"y"}},{"type":"toolResult","callId":"f","turnId":"x"}
        ]);
        cases.push((save(&mut dir.open(), v, &events, ""), events));
    }
    for (g, events) in cases {
        let s = dir.open();
        let r = query(&s, &g).unwrap();
        assert_eq!(r.source, g.source);
        assert_eq!(r.gaps, g.gaps);
        assert_eq!(r.tools[..3], [Pair(1, 4), Pair(2, 3), Pair(5, 5)]);
        assert_eq!(r.tools[3..5], [MissingResult(7), MissingCall(8)]);
        assert_eq!(r.tools[5..7], [MissingResult(9), MissingCall(10)]);
        assert_eq!(r.tools[7..], [MissingResult(11), MissingCall(12)]);
        assert_eq!(r.records.len(), 13);
        for (i, row) in r.records.iter().enumerate() {
            assert_eq!(row.event, events[i]);
        }
        let a = &r.records[0].assets[0];
        assert_eq!(a.location, "/content/1");
        assert_eq!(s.get(&a.blob.key()).unwrap(), g.source.snapshot.as_bytes());
        assert!(!marker.exists());
    }
}
#[test]
fn integrity_and_access() {
    let dir = Temp::new();
    let events = json!([{"type":"agentMessage","text":"private"}]);
    let g = save(&mut dir.open(), "v", &events, "segment");
    assert_eq!(
        query(&dir.open(), &g).err(),
        Some(Error::Incomplete(Fault::Segment(0)))
    );
    let dir = Temp::new();
    let g = save(&mut dir.open(), "v", &events, "index");
    let s = dir.open();
    let r = query(&s, &g).unwrap();
    assert_eq!(r.degraded, [0]);
    assert_eq!(r.records[0].event["text"], "private");
    let before = fs::read_dir(&dir.0).unwrap().count();
    let denied = Some(Error::Access(Access::Denied));
    assert_eq!(
        read(&s, &g.source, |_| Err(Access::Locked)).err(),
        Some(Error::Access(Access::Locked))
    );
    assert_eq!(read(&s, &g.source, |_| Err(Access::Denied)).err(), denied);
    let mut once = Some(g.clone());
    assert_eq!(
        read(&s, &g.source, |_| once.take().ok_or(Access::Denied)).err(),
        denied
    );
    let mut other = g.source.clone();
    other.revision.push('2');
    assert_eq!(read(&s, &other, |_| Ok(g.clone())).err(), denied);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), before);
    assert_eq!(query(&dir.open(), &g).unwrap().degraded, [0]);
}
#[test]
fn query_copy() {
    let dir = Temp::new();
    let mut s = dir.open();
    let events = json!([{"type":"agentMessage","text":"password=ABC"}]);
    let mut g = save(&mut s, "v", &events, "");
    let Pin::Original(root) = g.pin else {
        unreachable!()
    };
    let defaults = Defaults {
        operation: Operation::Backup,
        interactive: false,
        encrypted: true,
    };
    let batch = defaults.prepare(&s, &[(root, g.source.clone())]);
    let copy = batch.items[0].as_ref().unwrap();
    let target = Temp::new();
    let mut dest = target.open();
    let a = &copy.archive;
    for b in a.segments.iter().chain(&a.messages) {
        put(&mut dest, b);
    }
    put(&mut dest, &a.index.bytes().unwrap());
    g.pin = Pin::Receipt(put(&mut dest, &copy.receipt));
    drop(dir);
    let r = query(&target.open(), &g).unwrap();
    assert!(r.masked);
    assert_eq!(r.records[0].event["text"], "password=***");
}
