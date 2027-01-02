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
    let check = |code: i32, message: &str, eligible: bool| {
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
    };
    for message in std::collections::BTreeSet::from([
        absent.as_str(),
        "No such file or directory (os error 2)",
    ]) {
        check(-32603, message, true);
        check(-32602, message, false);
        check(-32603, &format!("Permission denied: {message}"), false);
    }
    check(-32603, "Permission denied (os error 13)", false);
    check(-32603, "unavailable", false);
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

// TEST-19: count object probes, including attempts that never return a history.
#[test]
fn side_asset_scope() {
    use crate::storage::{Capabilities, Reference};
    use std::cell::Cell;
    struct Count(Memory, Key, Cell<usize>);
    impl ObjectStore for Count {
        fn capabilities(&self) -> Capabilities {
            self.0.capabilities()
        }
        fn is_empty(&self) -> std::result::Result<bool, Storage> {
            self.0.is_empty()
        }
        fn get(&self, key: &Key) -> std::result::Result<Vec<u8>, Storage> {
            if key == &self.1 {
                self.2.set(self.2.get() + 1);
            }
            self.0.get(key)
        }
        fn read_ref(&self, name: &str) -> std::result::Result<Reference, Storage> {
            self.0.read_ref(name)
        }
        fn put(&mut self, _: &Key, _: &[u8]) -> std::result::Result<(), Storage> {
            panic!()
        }
        fn compare_exchange(
            &mut self,
            _: &str,
            _: Option<u64>,
            _: &Key,
        ) -> std::result::Result<(), Storage> {
            panic!()
        }
    }
    let mut buf = std::io::Cursor::new(vec![]);
    image::RgbImage::new(2, 2)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    let png = buf.into_inner();
    let mut store = Memory::default();
    let mut stage_one = |id: &str, item: Value| {
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        std::fs::create_dir(&path).unwrap();
        let device =
            Device::initialize_with(macaron_adapters::PLATFORM.open(&path).unwrap(), || {
                Some("test".into())
            })
            .unwrap();
        let req = Request {
            scope: Scope {
                dataset: "set",
                device: device.source().id(),
                sync_id: "sync",
                native_project: "project",
                threads: &[id],
            },
            device: &device,
            destination: "test",
            snapshot: Uuid::new_v4(),
            expected: None,
            comparison_key: &[1; 32],
        };
        let mut h = sample(json!([item]));
        h.metadata = json!({"id":id,"projectId":"project","cwd":"fixture"});
        let project = Project {
            metadata: json!({"id":"project"}),
            requested_sources: crate::capture::SOURCES,
            threads: vec![h],
        };
        let cat = Catalog {
            format: FORMAT,
            sync_id: "sync".into(),
            native_project: "project".into(),
            versions: vec![],
        };
        let prepared = prepare(
            &store,
            &req,
            &project,
            (macaron_adapters::PLATFORM, &mut EmbeddedOnly),
            |_| true,
            (CLOSED, true, Protection::Plain),
            Some((cat, &[])),
        )
        .unwrap();
        let (_, v, _, root) = stage_project(&mut store, &req, prepared, false, vec![]).unwrap();
        store
            .compare_exchange(&req.scope.name().unwrap(), None, &root.key())
            .unwrap();
        let s = load(&store, &req.scope, &v).unwrap();
        drop(device);
        std::fs::remove_dir_all(path).unwrap();
        (v, s)
    };
    let (mut v, mut s) = stage_one(
        "main",
        json!({"type":"agentMessage","id":"a","text":"hello"}),
    );
    let (peer, other) = stage_one(
        "side",
        json!({"type":"imageGeneration","id":"img","result":STANDARD.encode(&png)}),
    );
    let mut big = png.clone();
    big.resize(49001, 0);
    let large = stage_one(
        "large",
        json!({"type":"imageGeneration","id":"img","result":STANDARD.encode(&big)}),
    );
    s.sides.push(Side {
        main: "main".into(),
        logical: "logical".into(),
        version: peer.clone(),
        project: other.project.clone(),
        member: other.member("side").unwrap().clone(),
    });
    let mut store = Count(store, ObjectRef::seal(&png).key(), Cell::new(0));
    {
        use crate::query::model::{deliver_image, image};
        let decoder = macaron_adapters::PLATFORM.images;
        let pins = [(peer.clone(), other)];
        let scope = Scope {
            dataset: "set",
            device: pins[0].1.origin.id(),
            sync_id: "sync",
            native_project: "project",
            threads: &["side"],
        };
        let view = published::Published::new(&store, scope, &["side"], &|| true).restricted(&pins);
        let snap = &peer.snapshot;
        let mut selected = image(&view, "side", snap, 0, 0).unwrap();
        assert!(image(&view, "side", "wrong", 0, 0).is_none());
        assert!(image(&view, "side", snap, 0, 1).is_none());
        selected.asset.blob.sha256[0] ^= 1;
        assert!(deliver_image(&view, "side", snap, &selected, decoder, || true).is_none());
        assert_eq!(store.2.get(), 0);
        selected.asset.blob.sha256[0] ^= 1;
        assert_eq!(
            deliver_image(&view, "side", snap, &selected, decoder, || true).unwrap()["base64"],
            STANDARD.encode(&png)
        );
        assert_eq!(store.2.replace(0), 1);
        assert!(deliver_image(&view, "side", snap, &selected, decoder, || false).is_none());
        assert_eq!(store.2.get(), 0);
        view.open("side", snap).unwrap();
        assert_eq!(store.2.replace(0), 1);
        let pins = [large];
        store.1 = ObjectRef::seal(&big).key();
        let scope = Scope {
            dataset: "set",
            device: pins[0].1.origin.id(),
            sync_id: "sync",
            native_project: "project",
            threads: &["large"],
        };
        let view = published::Published::new(&store, scope, &["large"], &|| true).restricted(&pins);
        assert!(image(&view, "large", &pins[0].0.snapshot, 0, 0).is_none());
        assert_eq!(store.2.get(), 0);
        store.1 = ObjectRef::seal(&png).key();
    }
    for missing in [false, true] {
        if missing {
            s.sides[0].member.original.as_mut().unwrap().media = MediaIndex::Absent;
        }
        v.manifest = put(&mut store.0, &bytes(&s).unwrap()).unwrap();
        let pins = [(v.clone(), decode(&bytes(&s).unwrap()).unwrap())];
        for images in [&[][..], &["side"][..]] {
            let scope = Scope {
                dataset: "set",
                device: s.origin.id(),
                sync_id: "sync",
                native_project: "project",
                threads: &["main", "side"],
            };
            let view = published::Published::new(&store, scope, images, &|| true).restricted(&pins);
            let (handle, _) = view.open("main", &v.snapshot).unwrap();
            let ok = !missing && !images.is_empty();
            store.2.set(0);
            assert_eq!(view.verify(&v.snapshot, None, None).unwrap()["success"], ok);
            assert_eq!(store.2.replace(0) > 0, !images.is_empty());
            let read = handle.read_side(&peer.snapshot, "side", |_, _| true);
            assert_eq!(read.is_ok(), ok);
            assert_eq!(store.2.get() > 0, !images.is_empty());
            if ok {
                assert_eq!(
                    read.unwrap().reading.records[0].assets[0].blob.key(),
                    store.1
                );
            }
        }
    }
}
