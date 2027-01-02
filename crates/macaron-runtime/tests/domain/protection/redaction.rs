use macaron_runtime::{
    objects::{ObjectRef, Record},
    redaction::*,
    segments::{self, Archive, Source},
    storage::{Memory, ObjectStore},
};
use serde_json::{json, Value};

fn put(store: &mut Memory, bytes: &[u8]) -> ObjectRef {
    let r = ObjectRef::seal(bytes);
    store.put(&r.key(), bytes).unwrap();
    r
}
fn persist(store: &mut Memory, a: &Archive) -> (ObjectRef, Source) {
    for b in a.segments.iter().chain(&a.messages) {
        put(store, b);
    }
    (
        put(store, &a.index.bytes().unwrap()),
        a.index.source.clone(),
    )
}
fn fixture(text: &str) -> Archive {
    let source = Source {
        thread: "t".into(),
        snapshot: "s".into(),
        revision: "r".into(),
    };
    let events = json!([
        {"type":"agentMessage","text":text},
        {"type":"userMessage","content":[{"type":"text","text":text}]},
        {"type":"commandExecution","output":text}
    ]);
    let records: Vec<_> = events
        .as_array()
        .unwrap()
        .iter()
        .map(|event| Record {
            event: event.clone(),
            assets: vec![],
        })
        .collect();
    segments::encode(source, &records, 1).unwrap()
}
fn defaults() -> Defaults {
    Defaults {
        operation: Operation::Backup,
        interactive: false,
    }
}
#[test]
fn defaults_preserve_every_other_byte_and_rebuild_projection() {
    let mut original = Memory::default();
    let archive = fixture("前 ABC password=ABC password=密码 password='a\\b' 后");
    let selected = persist(&mut original, &archive);
    let expected = fixture("前 ABC password=*** password=****** password='****' 后");
    for interactive in [true, false] {
        for operation in [Operation::Backup, Operation::Export] {
            let config = Defaults {
                operation,
                interactive,
            };
            assert!(config.notice().contains("不可逆"));
            assert!(config.notice().contains("仅供查询"));
            let batch = config.prepare(
                macaron_adapters::PLATFORM,
                &original,
                std::slice::from_ref(&selected),
            );
            assert_eq!(batch.exit_code(), 0);
            let copy = batch.items[0].as_ref().unwrap();
            assert_eq!(copy.masked, 9);
            let a = &copy.archive;
            assert_eq!(a.segments, expected.segments);
            assert_eq!(a.messages, expected.messages);
            assert_eq!(a.index.bytes().unwrap(), expected.index.bytes().unwrap());
            for (i, p) in a.index.parts.iter().enumerate() {
                assert_eq!(p.first, i as u64);
                assert_eq!(p.segment.length, archive.index.parts[i].segment.length);
                assert_eq!(p.segment, ObjectRef::seal(&a.segments[i]));
                assert_eq!(p.messages["source"], json!(p.segment));
                assert_eq!(p.messages["object"], json!(ObjectRef::seal(&a.messages[i])));
                if i < 2 {
                    let row: Value = serde_json::from_slice(&a.messages[i]).unwrap();
                    assert_eq!(row["recordIndex"], 0);
                    assert_eq!(
                        row["text"],
                        "前 ABC password=*** password=****** password='****' 后"
                    );
                }
            }
        }
    }
    for b in archive.segments.iter().chain(&archive.messages) {
        assert_eq!(original.get(&ObjectRef::seal(b).key()).unwrap(), *b);
    }
    assert_eq!(
        original.get(&selected.0.key()).unwrap(),
        archive.index.bytes().unwrap()
    );
}

#[test]
fn intact_and_degraded_masked_copies_are_query_only() {
    let mut src = Memory::default();
    let input = persist(&mut src, &fixture("password=ABC"));
    let batch = defaults().prepare(macaron_adapters::PLATFORM, &src, &[input]);
    let copy = batch.items[0].as_ref().unwrap();
    let mut dest = Memory::default();
    let (_, source) = persist(&mut dest, &copy.archive);
    let pin = put(&mut dest, &copy.receipt);
    let mut partial = Memory::default();
    put(&mut partial, &copy.receipt);
    put(&mut partial, &copy.archive.index.bytes().unwrap());
    assert!(matches!(
        reopen(&partial, &pin, &source),
        Err(Skip::Integrity)
    ));
    for bytes in &copy.archive.segments {
        put(&mut partial, bytes);
    }
    let opened = reopen(&partial, &pin, &source).unwrap();
    assert_eq!(opened.degraded(), [0, 1, 2]);
    assert_eq!(opened.query()[0].event["text"], "password=***");
    assert!(matches!(opened.native_candidate(), Err(Skip::QueryOnly)));
    drop(batch);
    let intact = reopen(&dest, &pin, &source).unwrap();
    assert!(intact.degraded().is_empty());
    assert_eq!(intact.query()[0].event["text"], "password=***");
    assert!(matches!(intact.native_candidate(), Err(Skip::QueryOnly)));
    assert!(reopen(&dest, &ObjectRef::seal(b"missing"), &source).is_err());
}

#[test]
fn unsafe_and_corrupt_skip_only_selected_dependencies() {
    let mut store = Memory::default();
    let unsafe_item = persist(&mut store, &fixture("-----BEGIN PRIVATE KEY-----"));
    let mut corrupt = fixture("password=ABC");
    corrupt.messages[0].clear();
    let broken = persist(&mut store, &corrupt);
    let clean = fixture("public");
    let independent = persist(&mut store, &clean);
    let untouched = persist(&mut store, &fixture("password=untouched"));
    let batch = defaults().prepare(
        macaron_adapters::PLATFORM,
        &store,
        &[unsafe_item, broken, independent],
    );
    assert_eq!(batch.exit_code(), 1);
    assert_eq!(batch.items.len(), 3);
    assert!(matches!(batch.items[0], Err(Skip::UnsafeRange)));
    assert!(matches!(batch.items[1], Err(Skip::Unsupported)));
    let copy = batch.items[2].as_ref().unwrap();
    assert_eq!(copy.masked, 0);
    assert_eq!(copy.archive.segments, clean.segments);
    let mut out = Memory::default();
    let (root, source) = persist(&mut out, &copy.archive);
    assert!(out.get(&untouched.0.key()).is_err());
    assert_eq!(root, ObjectRef::seal(&clean.index.bytes().unwrap()));
    let pin = put(&mut out, &copy.receipt);
    let clean_copy = reopen(&out, &pin, &source).unwrap();
    assert_eq!(clean_copy.native_candidate().unwrap().len(), 3);
    assert_eq!(
        segments::read(&store, &untouched.0, &untouched.1)
            .unwrap()
            .records[0]
            .event["text"],
        "password=untouched"
    );
}

#[test]
fn packed_records_cover_structured_and_complete_block_values() {
    let block = "-----BEGIN PRIVATE KEY-----\nsample\n-----END PRIVATE KEY-----";
    let records: Vec<Record> = serde_json::from_value(json!([
        {"assets":[],"event":{"type":"commandExecution","password":"密码"}},
        {"assets":[],"event":{"type":"agentMessage","text":block}}
    ]))
    .unwrap();
    let archive = segments::encode(fixture("").index.source, &records, 4096).unwrap();
    let mut store = Memory::default();
    let selected = persist(&mut store, &archive);
    let batch = defaults().prepare(macaron_adapters::PLATFORM, &store, &[selected]);
    let copy = batch.items[0].as_ref().unwrap();
    assert_eq!(copy.masked, 2);
    let bytes = &copy.archive.segments[0];
    assert_eq!(bytes.len(), archive.segments[0].len());
    assert_eq!(
        bytes.iter().position(|&b| b == b'\n'),
        archive.segments[0].iter().position(|&b| b == b'\n')
    );
    let row: Value = serde_json::from_slice(&copy.archive.messages[0]).unwrap();
    assert_eq!(row["recordIndex"], 1);
    assert_eq!(row["text"], "*".repeat(block.len() + 2));
    assert!(std::str::from_utf8(bytes)
        .unwrap()
        .contains(r#""password":"******""#));
}

#[test]
fn split_hit_does_not_publish_a_suffix() {
    let records:Vec<Record>=serde_json::from_value(json!([{"assets":[],"event":{
        "type":"userMessage","content":[{"type":"text","text":"password=ABC"},{"type":"text","text":"DEF"}]
    }}])).unwrap();
    let split = segments::encode(fixture("").index.source, &records, 4096).unwrap();
    assert_isolated(&split);
}

#[test]
fn overlapping_hit_does_not_publish_a_suffix() {
    let input = fixture("-----BEGIN PRIVATE KEY-----\npassword='ABC-----END PRIVATE KEY-----DEF'");
    assert_isolated(&input);
}

fn assert_isolated(input: &Archive) {
    let mut src = Memory::default();
    let partial = persist(&mut src, input);
    let independent = persist(&mut src, &fixture("password=ABCDEF"));
    let batch = defaults().prepare(macaron_adapters::PLATFORM, &src, &[partial, independent]);
    if let Ok(copy) = &batch.items[0] {
        assert!(!copy.archive.messages[0].windows(3).any(|w| w == b"DEF"));
    }
    assert!(matches!(batch.items[0], Err(Skip::UnsafeRange)));
    assert_eq!(batch.exit_code(), 1);
    let copy = batch.items[1].as_ref().unwrap();
    assert_eq!(copy.archive.messages, fixture("password=******").messages);
    let mut dest = Memory::default();
    let (_, source) = persist(&mut dest, &copy.archive);
    let pin = put(&mut dest, &copy.receipt);
    let opened = reopen(&dest, &pin, &source).unwrap();
    assert_eq!(opened.query()[0].event["text"], "password=******");
    assert!(matches!(opened.native_candidate(), Err(Skip::QueryOnly)));
}

#[test]
fn matching_masks_do_not_supply_originals_or_cross_source_receipts() {
    let mut store = Memory::default();
    let mut masked = Vec::new();
    for text in ["password=ABC", "password=XYZ"] {
        let input = persist(&mut store, &fixture(text));
        let batch = defaults().prepare(macaron_adapters::PLATFORM, &store, &[input]);
        let copy = batch.items[0].as_ref().unwrap();
        let (_, mut source) = persist(&mut store, &copy.archive);
        let pin = put(&mut store, &copy.receipt);
        let opened = reopen(&store, &pin, &source).unwrap();
        assert!(matches!(opened.native_candidate(), Err(Skip::QueryOnly)));
        masked.push(macaron_core::objects::encode(&opened.query()).unwrap());
        source.thread = "other".into();
        assert!(matches!(
            reopen(&store, &pin, &source),
            Err(Skip::Integrity)
        ));
    }
    assert_eq!(masked[0], masked[1]);
}
