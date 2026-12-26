use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_core::{
    assets::{Gap, Position, ReadFailure, Uploads},
    capture::{History, Verification},
    local::Local,
    media_a::*,
    objects::ObjectRef,
    redaction::{reopen, Defaults, Operation, Skip},
    segments::{self, Archive, Source},
    storage::{Memory, ObjectStore},
};
use serde_json::{json, Value};
fn png() -> Vec<u8> {
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(3, 2)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    buf.into_inner()
}
struct Library(bool);
impl Uploads for Library {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        p.thread == "A" && path == "allowed"
    }
    fn read(&mut self, _: &Position, path: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        assert_eq!(path, "allowed");
        if self.0 {
            Ok(png())
        } else {
            Err(ReadFailure::ConfirmedAbsent)
        }
    }
}
pub fn history(items: Value) -> History {
    let entries = items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| json!({"turnId":"t","item":item,"sourceKey":"k"}))
        .collect();
    History {
        raw_entries: None,
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: json!({"id":"A"}),
        turns: vec![json!({"id":"t","items":items})],
        entries: vec![entries],
    }
}
fn user() -> Value {
    json!({"type":"userMessage","id":"u","content":[{"type":"text","text":"password=ABC"},{"type":"localImage","path":"allowed"}]})
}
fn mixed() -> History {
    let data = STANDARD.encode(png());
    let url = format!("data:image/png;base64,{data}");
    let mut u = user();
    u["content"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"image","url":url}));
    history(json!([u,{"type":"imageGeneration","id":"g","result":data},
    {"type":"dynamicToolCall","id":"d","contentItems":[{"type":"inputImage","imageUrl":url}]},
    {"type":"mcpToolCall","id":"m","result":{"content":[{"type":"image","data":data}]}}]))
}
fn put(s: &mut dyn ObjectStore, b: &[u8]) -> ObjectRef {
    let r = ObjectRef::seal(b);
    s.put(&r.key(), b).unwrap();
    r
}
fn save(s: &mut dyn ObjectStore, a: &Archive) -> ObjectRef {
    for b in a.segments.iter().chain(&a.messages) {
        put(s, b);
    }
    put(s, &a.index.bytes().unwrap())
}
fn source() -> Source {
    Source {
        thread: "A".into(),
        revision: "r".into(),
        snapshot: "s".into(),
    }
}
#[test]
fn offline() {
    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&path).unwrap();
    let dir = Dir(path);
    for _ in 0..2 {
        let mut s = Local::open(&dir.0).unwrap();
        let a = collect(&mixed(), &mut Library(true), &mut s).unwrap();
        assert_eq!(a.grants.len(), 5);
        let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
        drop(s);
        let s = Local::open(&dir.0).unwrap();
        let mut h = segments::read(&s, &root, &source()).unwrap();
        assert!(h.degraded.is_empty());
        assert!(segments::project("A", &h.records[1..2]).bytes.is_empty());
        for (i, (r, j)) in [(0, 0), (0, 1), (1, 0), (2, 0), (3, 0)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(read(&s, &h.records[r], j, &a.grants[i]), Ok(png()));
        }
        assert_eq!(read(&s, &h.records[0], 1, &a.grants[0]), Err(Gap::Denied));
        for url in ["invalid", "data:image/png;base64,AAAA"] {
            h.records[0].event["item"]["content"][2]["url"] = json!(url);
            assert_eq!(
                read(&s, &h.records[0], 1, &a.grants[1]),
                Err(Gap::DigestMismatch)
            );
        }
    }
}
#[test]
fn gaps() {
    let h = history(json!([
        {"type":"Compacted","id":"c","references":["a","b"]},
        {"type":"ReplaySource","id":"r","references":["c","d"]},
        {"type":"dynamicToolCall","id":"d","contentItems":[{"type":"inputImage"}]},
        {"type":"mcpToolCall","id":"m","result":{"content":[{"type":"image","data":"!"}]}}
    ]));
    let a = collect(&h, &mut Library(true), &mut Memory::default()).unwrap();
    let pointers: Vec<_> = a
        .gaps
        .iter()
        .map(|(p, _)| (p.item.as_str(), p.pointer.as_str()))
        .collect();
    assert_eq!(
        pointers,
        [
            ("c", "/references/0"),
            ("c", "/references/1"),
            ("r", "/references/0"),
            ("r", "/references/1"),
            ("d", "/contentItems/0/imageUrl"),
            ("m", "/result/content/0/data")
        ]
    );
    assert!(a.permit.is_none());
}
#[test]
fn missing() {
    let mut s = Memory::default();
    let prior = put(&mut s, b"keep");
    let mut a = collect(&history(json!([user()])), &mut Library(false), &mut s).unwrap();
    let g = &a.grants[0];
    let r = &mut a.records[0];
    assert!(g.expected().missing);
    let b = read(&s, r, 0, g).unwrap();
    assert_eq!(image::guess_format(&b).unwrap(), image::ImageFormat::Png);
    assert_eq!(ObjectRef::seal(&b), g.expected().blob);
    let mut u = user();
    u["content"][1]["placeholder"] = json!(true);
    let mut v = user();
    v["id"] = json!("v");
    v["content"][1]["path"] = json!("private");
    let denied = collect(&history(json!([u, v])), &mut Library(false), &mut s).unwrap();
    assert!(denied.grants.is_empty());
    assert_eq!(denied.gaps[0].1, Gap::UnknownSource);
    assert_eq!(denied.gaps[1].1, Gap::Denied);
    use macaron_core::{
        assets::Slot,
        media_restore::{prepare, Turn},
    };
    let expected = g.expected().clone();
    let slot = Slot {
        position: expected.position.clone(),
        result: Ok(r.assets.remove(0)),
    };
    let turn = Turn {
        thread: "A".into(),
        turn: "t".into(),
        images: vec![expected],
    };
    let batch = prepare(&s, &[turn], std::slice::from_ref(&slot)).unwrap();
    let image = &batch[0].images[0];
    assert!(image.missing);
    assert_eq!(image.origin, slot.position);
    assert_eq!(
        image.image_url,
        format!("data:image/png;base64,{}", STANDARD.encode(&b))
    );
    r.assets.push(slot.result.unwrap());
    let mut bad = Memory::default();
    bad.put(&g.expected().blob.key(), b"wrong").unwrap();
    assert_eq!(read(&bad, r, 0, g), Err(Gap::DigestMismatch));
    r.assets[0].location = r.assets[0]
        .location
        .replace("/content/1/path", "/content/01/path");
    assert_eq!(read(&s, r, 0, g), Err(Gap::Denied));
    assert_eq!(s.get(&prior.key()).unwrap(), b"keep");
    assert_eq!(s.object_count().unwrap(), 2);
}
#[test]
fn mask() {
    let mut s = Memory::default();
    let a = collect(&mixed(), &mut Library(true), &mut s).unwrap();
    assert_eq!(s.object_count().unwrap(), 1);
    let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
    let d = Defaults {
        operation: Operation::Backup,
        interactive: false,
        encrypted: true,
    };
    assert_eq!(d.prepare(&s, &[(root.clone(), source())]).exit_code(), 1);
    let c = d
        .prepare_media(&s, &root, &source(), a.permit.as_ref().unwrap())
        .unwrap();
    assert_eq!(c.images, [png()]);
    let mut dest = Memory::default();
    put(&mut dest, &c.images[0]);
    save(&mut dest, &c.archive);
    let pin = put(&mut dest, &c.receipt);
    let o = reopen(&dest, &pin, &source()).unwrap();
    assert_eq!(
        o.query()[0].event["item"]["content"][0]["text"],
        "password=***"
    );
    assert_eq!(read(&dest, &o.query()[0], 0, &a.grants[0]), Ok(png()));
    assert!(matches!(o.native_candidate(), Err(Skip::QueryOnly)));
    let h = history(
        json!([{"type":"mcpToolCall","id":"m","result":{"content":[{"type":"resource","resource":{"blob":STANDARD.encode("password=ABC")}}]}}]),
    );
    let b = collect(&h, &mut Library(true), &mut s).unwrap();
    let other = save(&mut s, &segments::encode(source(), &b.records, 1).unwrap());
    for p in [a.permit, b.permit] {
        assert!(matches!(
            d.prepare_media(&s, &other, &source(), &p.unwrap()),
            Err(Skip::Unsupported)
        ));
    }
}
#[test]
fn marked_copy() {
    let mut s = Memory::default();
    let a = collect(&history(json!([user()])), &mut Library(false), &mut s).unwrap();
    let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
    let d = Defaults {
        operation: Operation::Export,
        interactive: true,
        encrypted: false,
    };
    let c = d
        .prepare_media(&s, &root, &source(), a.permit.as_ref().unwrap())
        .unwrap();
    assert_eq!(c.masked, 1);
    assert_eq!(
        c.images,
        [read(&s, &a.records[0], 0, &a.grants[0]).unwrap()]
    );
}
#[test]
fn unknown_receipt() {
    use macaron_core::storage::Error;
    let mut s = Memory::default();
    s.lose_next_ack();
    let mut u = user();
    u["content"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"localImage","path":"allowed"}));
    let a = collect(&history(json!([u])), &mut Library(false), &mut s).unwrap();
    assert_eq!(s.object_count().unwrap(), 1);
    assert_eq!(a.gaps.len(), 2);
    assert!(a
        .gaps
        .iter()
        .all(|(_, g)| *g == Gap::Archive(Error::Unknown)));
    assert!(a.grants.is_empty() && a.permit.is_none());
}
#[test]
fn marker_collision() {
    let mut original = Memory::default();
    let b = collect(
        &history(json!([user()])),
        &mut Library(false),
        &mut original,
    )
    .unwrap();
    let marker = read(&original, &b.records[0], 0, &b.grants[0]).unwrap();
    let mut s = Memory::default();
    s.lose_next_ack();
    let h = history(
        json!([user(),{"type":"imageGeneration","id":"g","result":STANDARD.encode(marker)}]),
    );
    let r = collect(&h, &mut Library(false), &mut s).unwrap();
    assert_eq!(r.gaps.len(), 2);
    assert!(r.grants.is_empty() && r.permit.is_none());
}
