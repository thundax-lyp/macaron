use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_core::{
    assets::*,
    capture::{History, Verification},
    objects::{AssetRef, ObjectRef},
    storage::{Error, Memory, ObjectStore},
};
use serde_json::{json, Value};

fn png(w: u32) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(w, 2)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    buf.into_inner()
}

fn history(thread: &str, groups: Vec<Value>) -> History {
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

struct Library(Result<Vec<u8>, ReadFailure>, usize);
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

fn archive(store: &mut dyn ObjectStore) -> Vec<AssetRef> {
    let mut library = Library(Ok(png(3)), 0);
    let slots = collect(&mixed("A"), &mut library, store).unwrap();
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

fn verify(store: &dyn ObjectStore, refs: &[AssetRef]) {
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

#[test]
fn repeat_and_separate_threads() {
    let mut store = Memory::default();
    for _ in 0..2 {
        let refs = archive(&mut store);
        verify(&store, &refs);
        assert_eq!(store.object_count(), Ok(4));
    }
    let mut library = Library(Ok(png(3)), 0);
    let slots = collect(&mixed("B"), &mut library, &mut store).unwrap();
    assert!(slots.iter().all(|s| s.position.thread == "B"));
    assert!(matches!(slots[0].result, Err(Gap::Denied)));
    assert_eq!(library.1, 0);
    assert_eq!(store.object_count(), Ok(4));
}

#[cfg(any(unix, windows))]
#[test]
fn reopen_without_library() {
    use macaron_core::local::Local;
    use std::fs;
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap()
        }
    }
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("assets-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let root = Temp(path);
    let refs = archive(&mut Local::open(&root.0).unwrap());
    verify(&Local::open(&root.0).unwrap(), &refs);
}

#[test]
fn classify_and_protect() {
    let mut store = Memory::default();
    let key = ObjectRef::seal(b"unselected").key();
    store.put(&key, b"unselected").unwrap();
    store.compare_exchange("base", None, &key).unwrap();
    let before = store.read_ref("base").unwrap();
    let h = history(
        "A",
        vec![
            json!([{"type":"userMessage","id":"u","content":[{"type":"localImage","path":"ok.png"}]}]),
        ],
    );
    for (response, gap) in [
        (Err(ReadFailure::ConfirmedAbsent), Gap::Eligible404),
        (Err(ReadFailure::Denied), Gap::Denied),
        (Err(ReadFailure::Unavailable), Gap::Unavailable),
        (Ok(png(4097)), Gap::TooLarge),
        (Ok(vec![0; MAX_BYTES + 1]), Gap::TooLarge),
        (Ok(b"unknown".to_vec()), Gap::Unsupported),
        (Ok(b"GIF89a".to_vec()), Gap::Unsupported),
        (Ok(png(2)[..20].to_vec()), Gap::Corrupt),
    ] {
        let slots = collect(&h, &mut Library(response, 0), &mut store).unwrap();
        assert_eq!(slots[0].result.as_ref().err(), Some(&gap));
    }
    let mut library = Library(Ok(png(2)), 0);
    let mut bad = mixed("A");
    bad.entries[1][0]["turnId"] = json!("t0");
    assert!(matches!(
        collect(&bad, &mut library, &mut store),
        Err(Gap::UnknownSource)
    ));
    let bad = history(
        "A",
        vec![json!([{"type":"userMessage","id":"u","content":[
                {"type":"localImage","path":"ok.png","sourceKey":"other"},
                {"type":"image","url":"https://invalid"}]},
                {"type":"mcpToolCall","id":"m","result":{"content":[{"type":"image","mimeType":"image/jpeg","data":STANDARD.encode(png(2))},
                {"type":"resource","resource":{"mimeType":"image/png","blob":""}},
                {"type":"resource","resource":{}}]}},
                {"type":"dynamicToolCall","id":"d","contentItems":[{"type":"localImage","path":"ok.png"}]}])],
    );
    let slots = collect(&bad, &mut library, &mut store).unwrap();
    let gaps: Vec<_> = slots.into_iter().filter_map(|s| s.result.err()).collect();
    assert_eq!(
        gaps,
        [
            Gap::UnknownSource,
            Gap::Unsupported,
            Gap::Corrupt,
            Gap::UnknownSource,
            Gap::UnknownSource,
            Gap::UnknownSource
        ]
    );
    assert_eq!(library.1, 0);
    assert_eq!(store.object_count(), Ok(1));
    assert_eq!(store.read_ref("base").unwrap(), before);
    assert_eq!(store.get(&key).unwrap(), b"unselected");
}

#[test]
fn archive_damage_never_qualifies_for_404() {
    let refs = archive(&mut Memory::default());
    let mut store = Memory::default();
    let a = &refs[0];
    assert_eq!(read(&store, a), Err(Gap::Archive(Error::Missing)));
    store.put(&a.blob.key(), b"wrong").unwrap();
    assert_eq!(read(&store, a), Err(Gap::DigestMismatch));
    store.access.read = false;
    assert_eq!(read(&store, a), Err(Gap::Archive(Error::Denied)));
}
