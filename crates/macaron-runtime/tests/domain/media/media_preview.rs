use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::{
    assets::{Gap, Kind},
    capture::{History, Verification},
    media_preview::preview,
    objects::AssetRef,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

// Same 1x1 PNG as macaron-cli/tests/archive.rs.
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

fn history(id: &str, items: Vec<Value>) -> History {
    History {
        raw_entries: None,
        verification: Verification::LegacyFullRead,
        archived: Some(false),
        metadata: json!({"id":id}),
        turns: vec![json!({"id":"t","items":items})],
        entries: vec![items
            .iter()
            .map(|item| json!({"threadId":id,"turnId":"t","item":item}))
            .collect()],
    }
}

fn message() -> Value {
    json!({"type":"userMessage","id":"u","content":[
        {"type":"text","text":"password=SYNTHETIC"},
        {"type":"image","url":format!("data:image/png;base64,{PNG}")}
    ]})
}

#[test]
fn repeated_content_preserves_every_owner_and_matches_independent_hashes() {
    let input = [
        history(
            "a",
            vec![
                message(),
                json!({"id":"g","type":"imageGeneration","result":PNG}),
                json!({"id":"d","type":"dynamicToolCall","contentItems":[{"type":"inputImage","imageUrl":PNG}]}),
                json!({"id":"m","type":"mcpToolCall","sourceKey":"key","result":{"content":[
                    {"type":"image","data":PNG,"mimeType":"image/png"},
                    {"type":"resource","resource":{"blob":"YWJj"}},
                    {"type":"resource","resource":{"blob":"YWJj"}},
                    {"type":"resource","resource":{"blob":""}}
                ]}}),
            ],
        ),
        history("b", vec![message()]),
    ];
    let result = preview(macaron_adapters::PLATFORM, &input).unwrap();
    assert!(result.gaps().is_empty());
    let resources = result.resources();
    assert_eq!(resources.len(), 3);
    let png = STANDARD.decode(PNG).unwrap();
    assert_eq!(png.len(), 68);
    for (resource, bytes) in resources.iter().zip([png.as_slice(), b"abc", b""]) {
        assert_eq!(resource.blob.length, bytes.len() as u64);
        assert_eq!(
            resource.blob.sha256,
            <[u8; 32]>::from(Sha256::digest(bytes))
        );
        for owner in &resource.owners {
            assert_eq!(owner.turn, "t");
            assert_eq!(
                owner.source_key.as_deref(),
                (owner.item == "m").then_some("key")
            );
            result
                .check(&AssetRef {
                    location: serde_json::to_string(owner).unwrap(),
                    blob: resource.blob.clone(),
                })
                .unwrap();
        }
    }
    let owners: Vec<_> = resources
        .iter()
        .flat_map(|r| {
            r.owners.iter().map(|p| {
                (
                    p.thread.as_str(),
                    p.item.as_str(),
                    p.kind,
                    p.pointer.as_str(),
                )
            })
        })
        .collect();
    assert_eq!(
        owners,
        [
            ("a", "u", Kind::Inline, "/content/1/url"),
            ("a", "g", Kind::Generated, "/result"),
            ("a", "d", Kind::ToolImage, "/contentItems/0/imageUrl"),
            ("a", "m", Kind::ToolImage, "/result/content/0/data"),
            ("b", "u", Kind::Inline, "/content/1/url"),
            ("a", "m", Kind::ToolBlob, "/result/content/1/resource/blob"),
            ("a", "m", Kind::ToolBlob, "/result/content/2/resource/blob"),
            ("a", "m", Kind::ToolBlob, "/result/content/3/resource/blob"),
        ]
    );
    assert_eq!(resources[0].owners.len(), 5);
    assert_eq!(resources[1].owners.len(), 2);
}

#[test]
fn external_and_invalid_slots_remain_gaps_alongside_valid_content() {
    let input = history(
        "a",
        vec![
            message(),
            json!({"type":"userMessage","id":"other","content":[
                {"type":"localImage","path":"/tmp/la06-forbidden.png"},
                {"type":"image","url":"https://la06.invalid/remote"},
                {"type":"image","url":format!("data:image/png;base64,{PNG}"),"placeholder":true}
            ]}),
            json!({"id":"m","type":"mcpToolCall","result":{"content":[
                {"type":"resource","resource":{"uri":"file:///tmp/la06-forbidden.bin"}},
                {"type":"resource","resource":{"blob":"%%%"}}
            ]}}),
            json!({"type":"ReplaySource","id":"r","references":["x","y"]}),
            json!({"type":"Compacted","id":"c","references":["z"]}),
        ],
    );
    let out = preview(macaron_adapters::PLATFORM, &[input]).unwrap();
    assert_eq!(out.resources().len(), 1);
    assert_eq!(out.resources()[0].owners.len(), 1);
    let gaps: Vec<_> = out
        .gaps()
        .iter()
        .map(|(p, g)| (p.item.as_str(), p.pointer.as_str(), *g))
        .collect();
    assert_eq!(
        gaps,
        [
            ("other", "/content/0/path", Gap::Denied),
            ("other", "/content/1/url", Gap::Unsupported),
            ("other", "/content/2/url", Gap::UnknownSource),
            ("m", "/result/content/0/resource/blob", Gap::UnknownSource),
            ("m", "/result/content/1/resource/blob", Gap::Corrupt),
            ("r", "/references/0", Gap::UnknownSource),
            ("r", "/references/1", Gap::UnknownSource),
            ("c", "/references/0", Gap::UnknownSource),
        ]
    );
}

#[test]
fn a_shared_digest_does_not_authorize_other_positions_or_broken_references() {
    let out = preview(macaron_adapters::PLATFORM, &[history("a", vec![message()])]).unwrap();
    let resource = &out.resources()[0];
    let owner = &resource.owners[0];
    let mut candidate = AssetRef {
        location: serde_json::to_string(owner).unwrap(),
        blob: resource.blob.clone(),
    };
    candidate.blob.sha256[0] ^= 1;
    assert_eq!(out.check(&candidate), Err(Gap::DigestMismatch));
    candidate.blob = resource.blob.clone();
    for (field, value) in [
        ("pointer", "/content/01/url"),
        ("pointer", "/content/0/text"),
        ("thread", "other"),
        ("source_key", "foreign"),
    ] {
        let mut position = serde_json::to_value(owner).unwrap();
        position[field] = json!(value);
        let changed: macaron_runtime::assets::Position = serde_json::from_value(position).unwrap();
        candidate.location = serde_json::to_string(&changed).unwrap();
        assert_eq!(out.check(&candidate), Err(Gap::UnknownSource));
    }
}

#[test]
fn duplicate_identity_and_inconsistent_envelopes_reject_selection() {
    let thread = || history("a", vec![message()]);
    assert_eq!(
        preview(macaron_adapters::PLATFORM, &[thread(), thread()]).unwrap_err(),
        Gap::UnknownSource
    );
    let mut changed = thread();
    changed.entries[0][0]["item"]["id"] = json!("other");
    assert_eq!(
        preview(macaron_adapters::PLATFORM, &[changed]).unwrap_err(),
        Gap::UnknownSource
    );
}
