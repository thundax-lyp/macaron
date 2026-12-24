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
    vec![
        Record {
            event: json!({"z":[2,1],"a":{"x":null}}),
            assets: vec![],
        },
        Record {
            event: json!({"future":"长\n文".repeat(500),"media":["image"]}),
            assets: vec![AssetRef {
                location: "/media/0".into(),
                blob: ObjectRef::seal(b"img"),
            }],
        },
        Record {
            event: json!({"a":{}}),
            assets: vec![],
        },
    ]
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
    assert_eq!(
        a.index.bytes().unwrap(),
        encode(source(), &original, 256)
            .unwrap()
            .index
            .bytes()
            .unwrap()
    );
    let mut s = Memory::default();
    put(&mut s, b"img");
    for b in a.segments.iter().rev() {
        put(&mut s, b);
    }
    let root = put(&mut s, &a.index.bytes().unwrap());
    let index: Value = serde_json::from_slice(&s.get(&root.key()).unwrap()).unwrap();
    assert_eq!(
        (index["format"].as_u64(), index["encoding"].as_u64()),
        (Some(2), Some(1))
    );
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
        let mut a = encode(source(), &sample(), 256).unwrap();
        if fault != "asset" {
            put(&mut s, b"img");
        }
        if fault != "query" {
            put(&mut s, b"");
        }
        for (i, (p, b)) in a.index.parts.iter_mut().zip(&mut a.segments).enumerate() {
            p.messages = Some(ObjectRef::seal(b""));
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
                assert_eq!(json!(h.records), json!(sample()));
                assert_eq!(
                    h.degraded,
                    if fault == "query" {
                        vec![0, 1, 2]
                    } else {
                        vec![]
                    }
                );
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
        assert_eq!(
            json!(read(&s, &root, &source()).unwrap().records),
            json!(records)
        );
    }
}

#[test]
fn exact_limit_includes_lf_and_duplicate_locations_fail() {
    let mut records = sample();
    records.swap(1, 2);
    let packed = encode(source(), &records[..2], 1024).unwrap();
    let limit = packed.segments[0].len();
    assert_eq!(
        encode(source(), &records[..2], limit)
            .unwrap()
            .segments
            .len(),
        1
    );
    assert_eq!(
        encode(source(), &records[..2], limit - 1)
            .unwrap()
            .segments
            .len(),
        2
    );
    records[2].assets.push(AssetRef {
        location: "/media/0".into(),
        blob: ObjectRef::seal(b"other"),
    });
    assert_eq!(
        encode(source(), &records, limit).err(),
        Some(Fault::Asset(2, 1))
    );
}
