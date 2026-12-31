// macOS, Linux, Windows: same original staging, projection and refusal rules.
use super::*;
use crate::{assets::Kind, capture::Verification, media_preview::EmbeddedOnly};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

fn sample(items: Value) -> History {
    let entries = items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| json!({"turnId":"t","item":item,"sourceKey":"source"}))
        .collect();
    History {
        metadata: json!({"id":"thread"}),
        turns: vec![json!({"id":"t","items":items,"status":"completed"})],
        entries: vec![entries],
        archived: Some(false),
        verification: Verification::BidirectionalPages,
        raw_entries: None,
    }
}

#[test]
fn original_tool_attachments() {
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(3, 3)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    let png = buf.into_inner();
    let data = STANDARD.encode(&png);
    let url = format!("data:image/png;base64,{data}");
    let h = sample(json!([
        {"type":"imageGeneration","id":"gen","result":data},
        {"type":"dynamicToolCall","id":"dyn","contentItems":[{"type":"inputText","text":"ok"},{"type":"inputImage","imageUrl":url}]},
        {"type":"mcpToolCall","id":"tool","result":{"content":[{"type":"image","data":data},{"type":"resource","resource":{"mimeType":"application/octet-stream","blob":"YWJj"}}]}}
    ]));
    let (scratch, report) = collect(
        macaron_adapters::PLATFORM,
        &h,
        &mut EmbeddedOnly,
        &|_| true,
        true,
    )
    .unwrap();
    let grants = report.grants.clone();
    let src = source("thread", "snapshot");
    let copy = stage(
        macaron_adapters::PLATFORM,
        src.clone(),
        scratch,
        report,
        true,
        None,
    )
    .unwrap();
    assert_eq!(copy.images.len(), 2);
    let mut store = Memory::default();
    for b in copy
        .images
        .iter()
        .chain(&copy.archive.segments)
        .chain(&copy.archive.messages)
    {
        put(&mut store, b).unwrap();
    }
    put(&mut store, &copy.archive.index.bytes().unwrap()).unwrap();
    let receipt = put(&mut store, &copy.receipt).unwrap();
    let opened = crate::redaction::reopen(&store, &receipt, &src).unwrap();
    let records = opened.native_candidate().unwrap();
    let media = MediaIndex::V1(grants.iter().cloned().map(media::ArchivedGrant).collect());
    let proof = Original {
        cwd: "fixture".into(),
        records: media.seal(records).unwrap(),
        media,
    };
    let mut wire = serde_json::to_value(&proof).unwrap();
    let verify = |value: Value| {
        serde_json::from_value::<Original>(value)
            .ok()
            .is_some_and(|p| p.verified_media(records).is_some())
    };
    assert!(verify(wire.clone()));
    let index = wire.as_object_mut().unwrap().remove("media").unwrap();
    assert!(!verify(wire.clone()));
    for invalid in [Value::Null, json!({"V2":index["V1"]}), json!({"V1":[]})] {
        wire["media"] = invalid;
        assert!(!verify(wire.clone()));
    }
    wire["media"] = index;
    wire["media"]["V1"][0]
        .as_object_mut()
        .unwrap()
        .remove("reference")
        .unwrap();
    assert!(!verify(wire));
    let mut n = 0;
    for r in records {
        for slot in 0..r.assets.len() {
            let grant = &grants[n];
            let bytes = media::read(macaron_adapters::PLATFORM, &store, r, slot, grant).unwrap();
            let expected = if grant.expected().position.kind == Kind::ToolBlob {
                &b"abc"[..]
            } else {
                png.as_slice()
            };
            assert_eq!(bytes, expected);
            assert_eq!(grant.expected().blob, ObjectRef::seal(expected));
            assert!(media::read(
                macaron_adapters::PLATFORM,
                &store,
                r,
                slot,
                &grants[(n + 1) % 4]
            )
            .is_err());
            n += 1;
        }
        let mut projected: crate::objects::Record = decode(&bytes(r).unwrap()).unwrap();
        history::project_record("thread", &mut projected).unwrap();
        assert!(!projected.event.to_string().contains(&data));
    }
    assert_eq!(n, 4);
    let mut wrong: crate::objects::Record = decode(&bytes(&records[1]).unwrap()).unwrap();
    wrong.assets[0].location = wrong.assets[0].location.replace("/1/", "/0/");
    assert!(history::project_record("thread", &mut wrong).is_none());
    assert!(media::read(macaron_adapters::PLATFORM, &store, &wrong, 0, &grants[1]).is_err());
}
#[test]
fn compressed_dependencies_block_original() {
    for ty in ["Compacted", "ReplaySource"] {
        let h = sample(json!([{"type":ty,"id":"ref","references":["a","b"]}]));
        let p = crate::media_preview::preview(macaron_adapters::PLATFORM, std::slice::from_ref(&h))
            .unwrap();
        assert_eq!(p.gaps().len(), 2);
        for (i, (pos, _)) in p.gaps().iter().enumerate() {
            assert_eq!(pos.pointer, format!("/references/{i}"));
        }
        assert!(collect(
            macaron_adapters::PLATFORM,
            &h,
            &mut EmbeddedOnly,
            &|_| true,
            true
        )
        .is_err());
    }
}

#[test]
fn only_explicit_rpc_absence_qualifies() {
    use crate::assets::ReadFailure;
    let absent = std::io::Error::from_raw_os_error(2).to_string();
    let quoted = format!("Permission denied: {absent}");
    for (code, message, eligible) in [
        (-32603, absent.as_str(), true),
        (-32602, absent.as_str(), false),
        (-32603, quoted.as_str(), false),
        (-32603, "No such file or directory (os error 2)", true),
        (-32603, "Permission denied (os error 13)", false),
        (-32603, "unavailable", false),
        (-32602, "No such file or directory (os error 2)", false),
        (
            -32603,
            "Permission denied: No such file or directory (os error 2)",
            false,
        ),
    ] {
        let mut rpc = Scripted::default();
        let sent = rpc.sent.clone();
        rpc.responses.extend([
            json!({"id":0,"result":{"userAgent":"macaron/0.180.0 (test)"}}),
            json!({"id":1,"error":{"code":code,"message":message}}),
        ]);
        let client = Client::connect_capture(rpc).unwrap();
        assert_eq!(
            matches!(
                client.upload("fixture", 100),
                Err(ReadFailure::ConfirmedAbsent)
            ),
            eligible
        );
        assert_eq!(
            sent.borrow()[2],
            json!({"method":"fs/readFile","params":{"path":"fixture"},"id":1})
        );
    }
}

#[test]
fn text_and_unverified_sources_never_request_bytes() {
    struct Never;
    impl Uploads for Never {
        fn authorized(&self, _: &crate::assets::Position, _: &str) -> bool {
            panic!("unexpected path")
        }
        fn read(
            &mut self,
            _: &crate::assets::Position,
            _: &str,
            _: usize,
        ) -> std::result::Result<Vec<u8>, crate::assets::ReadFailure> {
            panic!("unexpected read")
        }
    }
    let text = sample(
        json!([{"id":"u","type":"userMessage","content":[{"type":"text","text":"/fixture.png"}]}]),
    );
    assert!(collect(
        macaron_adapters::PLATFORM,
        &text,
        &mut Never,
        &|_| true,
        true
    )
    .is_ok());
    for key in ["fileId", "isPlaceholder", "sourceKey"] {
        let bad = sample(
            json!([{"id":"u","type":"userMessage","content":[{"type":"localImage","path":"/fixture.png",(key):"foreign"}]}]),
        );
        assert!(collect(
            macaron_adapters::PLATFORM,
            &bad,
            &mut Never,
            &|_| true,
            true
        )
        .is_err());
    }
}

use macaron_adapters::provider::{Client, Scripted};
use macaron_core::provider::Native;
