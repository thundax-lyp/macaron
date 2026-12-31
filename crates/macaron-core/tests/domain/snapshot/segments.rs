use macaron_core::{
    objects::{AssetRef, ObjectRef, Record},
    segments::*,
    storage::{Memory, ObjectStore},
};
use serde_json::{json, Value};

fn source() -> Source {
    Source {
        thread: "t".into(),
        revision: "r".into(),
        snapshot: "s".into(),
    }
}
fn sample() -> Vec<Record> {
    serde_json::from_value(json!([
        {"event":{"z":[2,1],"a":{"x":null}},"assets":[]},
        {"event":{"future":"长\n文".repeat(500),"media":["image"]},
         "assets":[{"location":"/media/0","blob":ObjectRef::seal(b"img")}]},
        {"event":{"a":{}},"assets":[]}
    ]))
    .unwrap()
}
fn put(s: &mut Memory, b: &[u8]) -> ObjectRef {
    let r = ObjectRef::seal(b);
    s.put(&r.key(), b).unwrap();
    r
}
#[test]
fn fixed_vector_and_independent_read() {
    let original = sample();
    let a = encode(source(), &original, 256).unwrap();
    assert_eq!(a.segments.len(), 3);
    assert!(a.segments[1].len() > 256);
    assert_eq!(a.segments[0], vectors::FIRST_LINE);
    let repeat = encode(source(), &original, 256).unwrap();
    assert_eq!(a.index.bytes().unwrap(), repeat.index.bytes().unwrap());
    let mut s = Memory::default();
    put(&mut s, b"img");
    for b in a.segments.iter().rev() {
        put(&mut s, b);
    }
    let root = put(&mut s, &a.index.bytes().unwrap());
    let index: Value = serde_json::from_slice(&s.get(&root.key()).unwrap()).unwrap();
    assert_eq!(index["format"], 2);
    assert_eq!(index["encoding"], 1);
    for (i, p) in index["parts"].as_array().unwrap().iter().enumerate() {
        let r: ObjectRef = serde_json::from_value(p["segment"].clone()).unwrap();
        let bytes = s.get(&r.key()).unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["ordinal"], i);
        assert_eq!(v["record"], json!(original[i]));
    }
    let h = read(&s, &root, &source()).unwrap();
    assert_eq!(json!(h.records), json!(original));
    assert_eq!(h.degraded, [0, 1, 2]);
    // Unknown events can produce the same intact empty index as tool-only parts.
    for bytes in &a.messages {
        put(&mut s, bytes);
    }
    let mut problems = vec![];
    let history = read_reporting(&s, &root, &source(), true, |_, _, problem| {
        problems.push(problem);
        true
    })
    .unwrap();
    assert_eq!(history.degraded, [0, 1, 2]);
    assert_eq!(problems.len(), 3);
    assert!(problems
        .iter()
        .all(|p| *p == macaron_core::objects::Problem::IncompleteProjection));
}

#[test]
fn faults_and_query_only_loss() {
    use Fault::*;
    for (fault, error) in [
        ("ok", None),
        ("query", None),
        ("short", Some(Segment(1))),
        ("absent", Some(Segment(1))),
        ("swap", Some(Range(0))),
        ("omit", Some(Range(1))),
        ("index", Some(Index)),
        ("missing", Some(Index)),
        ("asset", Some(Asset(1, 0))),
        ("order", Some(Record(0))),
        ("parent", Some(Index)),
        ("cycle", Some(Index)),
        ("version", Some(Version)),
        ("codec", Some(Version)),
        ("source", Some(Index)),
        ("lf", Some(Segment(0))),
    ] {
        let mut s = Memory::default();
        let baseline = put(&mut s, b"protected");
        let mut input = sample();
        for r in &mut input {
            r.event["type"] = json!("commandExecution");
        }
        let mut a = encode(source(), &input, 256).unwrap();
        if fault != "asset" {
            put(&mut s, b"img");
        }
        if fault != "query" {
            put(&mut s, b"");
        }
        for (i, (p, b)) in a.index.parts.iter_mut().zip(&mut a.segments).enumerate() {
            match (fault, i) {
                ("short", 1) => {
                    b.pop();
                }
                ("absent", 1) => continue,
                ("lf", 0) => {
                    b.pop();
                    p.segment = ObjectRef::seal(b);
                }
                _ => {}
            }
            s.put(&p.segment.key(), b).unwrap();
        }
        let parts = &mut a.index.parts;
        match fault {
            "swap" => parts.swap(0, 1),
            "omit" => {
                parts.remove(1);
            }
            "order" => parts[0].segment = parts[1].segment.clone(),
            "version" => a.index.format = 1,
            "codec" => a.index.encoding = 2,
            "source" => a.index.source.revision = "other".into(),
            _ => {}
        }
        let mut bytes = a.index.bytes().unwrap();
        if matches!(fault, "cycle" | "parent") {
            let mut v: Value = serde_json::from_slice(&bytes).unwrap();
            v["base"] = json!(if fault == "cycle" { "s" } else { "unknown" });
            bytes = serde_json::to_vec(&v).unwrap();
        }
        let root = ObjectRef::seal(&bytes);
        if fault == "index" {
            bytes[1] ^= 1;
        }
        if fault != "missing" {
            s.put(&root.key(), &bytes).unwrap();
        }
        let count = s.object_count().unwrap();
        match read(&s, &root, &source()) {
            Err(e) => assert_eq!(Some(e), error, "{fault}"),
            Ok(h) => {
                assert_eq!(error, None, "{fault}");
                assert_eq!(json!(h.records), json!(input));
                let expected = if fault == "query" {
                    vec![0, 1, 2]
                } else {
                    vec![]
                };
                assert_eq!(h.degraded, expected);
            }
        }
        assert_eq!(s.object_count().unwrap(), count);
        assert_eq!(s.get(&baseline.key()).unwrap(), b"protected");
        if fault != "missing" {
            assert_eq!(s.get(&root.key()).unwrap(), bytes);
        }
    }
}

#[test]
fn empty_and_packed() {
    for records in [vec![], sample()] {
        let a = encode(source(), &records, 10000).unwrap();
        assert_eq!(a.segments.len(), usize::from(!records.is_empty()));
        let mut s = Memory::default();
        put(&mut s, b"img");
        for b in a.segments {
            put(&mut s, &b);
        }
        let root = put(&mut s, &a.index.bytes().unwrap());
        let h = read(&s, &root, &source()).unwrap();
        assert_eq!(json!(h.records), json!(records));
    }
}

#[test]
fn exact_limit_includes_lf_and_duplicate_locations_fail() {
    let mut records = sample();
    records.swap(1, 2);
    let packed = |limit| encode(source(), &records[..2], limit).unwrap().segments;
    let limit = packed(1024)[0].len();
    assert_eq!(packed(limit).len(), 1);
    assert_eq!(packed(limit - 1).len(), 2);
    records[2].assets.push(AssetRef {
        location: "/media/0".into(),
        blob: ObjectRef::seal(b"other"),
    });
    let error = encode(source(), &records, limit).err();
    assert_eq!(error, Some(Fault::Asset(2, 1)));
}

#[test]
fn visible_messages() {
    let late = "2026-12-24T00:00:20.100Z";
    let early = "2026-12-24T00:00:20Z";
    let events = [
        json!({"turnId":"r","timestamp":late,"item":{"id":"u","type":"userMessage","content":[{"type":"text","text":"问"},{"type":"image","url":"hidden"}]}}),
        json!({"type":"reasoning","text":"hidden"}),
        json!({"type":"agentMessage","text":"答","timestamp":early}),
        json!({"type":"agentMessage","text":"答"}),
        json!({"type":"commandExecution","text":"hidden".repeat(200)}),
    ];
    let input: Vec<_> = events
        .into_iter()
        .map(|event| Record {
            event,
            assets: vec![],
        })
        .collect();
    let known = project("t", &input[..3]);
    assert_eq!(known.min.as_deref(), Some(early));
    assert_eq!(known.max.as_deref(), Some(late));
    for fault in ["ok", "missing", "tamper", "binding", "rule", "object"] {
        let mut a = encode(source(), &input, 750).unwrap();
        let mut s = Memory::default();
        for b in a.segments {
            put(&mut s, &b);
        }
        assert_eq!(a.messages[1], b"");
        put(&mut s, b"");
        let p = &mut a.index.parts[0].messages;
        let key = ObjectRef::seal(&a.messages[0]).key();
        if fault != "missing" {
            if fault == "tamper" {
                a.messages[0][0] ^= 1;
            }
            s.put(&key, &a.messages[0]).unwrap();
        }
        match fault {
            "binding" => p["source"] = json!(ObjectRef::seal(b"x")),
            "rule" => p["version"] = json!(2),
            "object" => p["object"] = json!(ObjectRef::seal(b"")),
            "ok" => {
                assert!(p["minTimestamp"].is_null() && p["maxTimestamp"].is_null());
                let data = String::from_utf8(s.get(&key).unwrap()).unwrap();
                let rows: Vec<Value> = data
                    .lines()
                    .map(|l| serde_json::from_str(l).unwrap())
                    .collect();
                assert_eq!(rows.len(), 3);
                assert_eq!(
                    rows[0],
                    json!({"threadId":"t","turnId":"r","itemId":"u","recordIndex":0,"timestamp":late,"role":"user","text":"问"})
                );
                assert_eq!(rows[1]["recordIndex"], 2);
                assert_eq!(rows[1]["timestamp"], early);
                assert_eq!(rows[2]["text"], "答");
                assert!(rows[2]["timestamp"].is_null());
            }
            _ => {}
        }
        let root = put(&mut s, &a.index.bytes().unwrap());
        let h = read(&s, &root, &source()).unwrap();
        assert_eq!(h.degraded, if fault == "ok" { vec![] } else { vec![0] });
        assert_eq!(json!(h.records), json!(input));
    }
}
