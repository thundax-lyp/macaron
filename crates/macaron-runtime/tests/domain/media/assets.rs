use crate::asset_fixture::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::{
    assets::*,
    objects::ObjectRef,
    storage::{Error, Memory, ObjectStore},
};
use serde_json::json;
#[test]
fn paths_in_text_and_command_output_are_not_uploads() {
    let mut store = Memory::default();
    let mut library = Library(Ok(png(3)), 0);
    let plain = history(
        "A",
        vec![json!([
            {"type":"userMessage","id":"u","content":[{"type":"text","text":"ok.png private.png"}]},
            {"type":"commandExecution","id":"x","command":"cat private.png","aggregatedOutput":"ok.png"}
        ])],
    );
    assert!(
        collect(macaron_adapters::PLATFORM, &plain, &mut library, &mut store)
            .unwrap()
            .is_empty()
    );
    assert_eq!(library.1, 0);
    assert_eq!(store.object_count(), Ok(0));
    let upload = history(
        "A",
        vec![
            json!([{"type":"userMessage","id":"u","content":[{"type":"localImage","path":"ok.png"}]}]),
        ],
    );
    let slots = collect(
        macaron_adapters::PLATFORM,
        &upload,
        &mut library,
        &mut store,
    )
    .unwrap();
    assert_eq!(slots.len(), 1);
    assert!(slots[0].result.is_ok());
    assert_eq!(library.1, 1);
    assert_eq!(store.object_count(), Ok(1));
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
    let slots = collect(
        macaron_adapters::PLATFORM,
        &mixed("B"),
        &mut library,
        &mut store,
    )
    .unwrap();
    assert!(slots.iter().all(|s| s.position.thread == "B"));
    assert!(matches!(slots[0].result, Err(Gap::Denied)));
    assert_eq!(library.1, 0);
    assert_eq!(store.object_count(), Ok(4));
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
        let slots = collect(
            macaron_adapters::PLATFORM,
            &h,
            &mut Library(response, 0),
            &mut store,
        )
        .unwrap();
        assert_eq!(slots[0].result.as_ref().err(), Some(&gap));
    }
    let mut library = Library(Ok(png(2)), 0);
    let mut bad = mixed("A");
    bad.entries[1][0]["turnId"] = json!("t0");
    assert!(matches!(
        collect(macaron_adapters::PLATFORM, &bad, &mut library, &mut store),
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
    let slots = collect(macaron_adapters::PLATFORM, &bad, &mut library, &mut store).unwrap();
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
