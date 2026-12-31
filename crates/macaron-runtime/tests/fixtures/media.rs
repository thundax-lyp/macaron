use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::{
    assets::{Position, ReadFailure, Uploads},
    capture::{History, Verification},
    objects::ObjectRef,
    segments::{Archive, Source},
    storage::ObjectStore,
};
use serde_json::{json, Value};
pub(crate) fn png() -> Vec<u8> {
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(3, 2)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    buf.into_inner()
}
pub(crate) struct Library(pub(crate) bool);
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
pub(crate) fn user() -> Value {
    json!({"type":"userMessage","id":"u","content":[{"type":"text","text":"password=ABC"},{"type":"localImage","path":"allowed"}]})
}
pub(crate) fn mixed() -> History {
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
pub(crate) fn put(s: &mut dyn ObjectStore, b: &[u8]) -> ObjectRef {
    let r = ObjectRef::seal(b);
    s.put(&r.key(), b).unwrap();
    r
}
pub(crate) fn save(s: &mut dyn ObjectStore, a: &Archive) -> ObjectRef {
    for b in a.segments.iter().chain(&a.messages) {
        put(s, b);
    }
    put(s, &a.index.bytes().unwrap())
}
pub(crate) fn source() -> Source {
    Source {
        thread: "A".into(),
        revision: "r".into(),
        snapshot: "s".into(),
    }
}
