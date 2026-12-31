use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::{
    assets::*,
    capture::{History, Verification},
    objects::{AssetRef, ObjectRef},
    storage::ObjectStore,
};
use serde_json::{json, Value};

pub(crate) fn png(w: u32) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(w, 2)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    buf.into_inner()
}

pub(crate) fn history(thread: &str, groups: Vec<Value>) -> History {
    let mut turns = vec![];
    let mut entries = vec![];
    for (i, items) in groups.into_iter().enumerate() {
        let id = format!("t{i}");
        entries.push(
            items
                .as_array()
                .unwrap()
                .iter()
                .map(|item| json!({"turnId":id,"item":item,"sourceKey":"src"}))
                .collect(),
        );
        turns.push(json!({"id":id,"items":items}));
    }
    History {
        raw_entries: None,
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: json!({"id":thread}),
        turns,
        entries,
    }
}

pub fn mixed(thread: &str) -> History {
    let data = STANDARD.encode(png(2));
    let url = format!("data:image/png;base64,{data}");
    history(
        thread,
        vec![
            json!([{"id":"u","type":"userMessage","content":[
                {"type":"text","text":"private.png"},{"type":"localImage","path":"ok.png"},{"type":"image","url":url}]},
                {"id":"g","type":"imageGeneration","result":data}]),
            json!([{"id":"u","type":"dynamicToolCall","contentItems":[{"type":"inputImage","imageUrl":url}]},
                {"id":"m","type":"mcpToolCall","result":{"content":[{"type":"image","data":data},
                {"type":"resource","resource":{"blob":STANDARD.encode(b"document")}},
                {"type":"resource","resource":{"blob":""}}]}}]),
        ],
    )
}

pub(crate) struct Library(pub(crate) Result<Vec<u8>, ReadFailure>, pub(crate) usize);
impl Uploads for Library {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        p.thread == "A" && p.source_key.as_deref() == Some("src") && path == "ok.png"
    }
    fn read(&mut self, p: &Position, path: &str, limit: usize) -> Result<Vec<u8>, ReadFailure> {
        assert!(self.authorized(p, path));
        assert_eq!(p.kind, Kind::LocalImage);
        assert_eq!(limit, MAX_BYTES);
        self.1 += 1;
        std::mem::replace(&mut self.0, Err(ReadFailure::Unavailable))
    }
}

pub(crate) fn archive(store: &mut dyn ObjectStore) -> Vec<AssetRef> {
    let mut library = Library(Ok(png(3)), 0);
    let slots = collect(macaron_adapters::PLATFORM, &mixed("A"), &mut library, store).unwrap();
    assert_eq!(library.1, 1);
    let expected = [
        ("t0", "u", "/content/1/path", Kind::LocalImage),
        ("t0", "u", "/content/2/url", Kind::Inline),
        ("t0", "g", "/result", Kind::Generated),
        ("t1", "u", "/contentItems/0/imageUrl", Kind::ToolImage),
        ("t1", "m", "/result/content/0/data", Kind::ToolImage),
        ("t1", "m", "/result/content/1/resource/blob", Kind::ToolBlob),
        ("t1", "m", "/result/content/2/resource/blob", Kind::ToolBlob),
    ];
    assert_eq!(slots.len(), expected.len());
    slots
        .into_iter()
        .zip(expected)
        .map(|(s, want)| {
            let a = s.result.unwrap();
            let p: Position = serde_json::from_str(&a.location).unwrap();
            assert_eq!(p, s.position);
            assert_eq!(
                (p.turn.as_str(), p.item.as_str(), p.pointer.as_str(), p.kind),
                want
            );
            a
        })
        .collect()
}

pub(crate) fn verify(store: &dyn ObjectStore, refs: &[AssetRef]) {
    for (i, a) in refs.iter().enumerate() {
        let expected = match i {
            0 => png(3),
            6 => vec![],
            5 => b"document".to_vec(),
            _ => png(2),
        };
        let bytes = read(store, a).unwrap();
        assert_eq!(bytes, expected);
        assert_eq!(a.blob, ObjectRef::seal(&expected));
        if i < 5 {
            image::load_from_memory(&bytes).unwrap();
        }
    }
}
