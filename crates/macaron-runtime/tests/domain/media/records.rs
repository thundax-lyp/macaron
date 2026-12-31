use crate::media_fixture::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_runtime::{
    assets::Gap,
    media::*,
    objects::ObjectRef,
    redaction::{reopen, Defaults, Operation, Skip},
    segments,
    storage::{Memory, ObjectStore},
};
use serde_json::json;
#[test]
fn gaps() {
    let h = history(json!([
        {"type":"Compacted","id":"c","references":["a","b"]},
        {"type":"ReplaySource","id":"r","references":["c","d"]},
        {"type":"dynamicToolCall","id":"d","contentItems":[{"type":"inputImage"}]},
        {"type":"mcpToolCall","id":"m","result":{"content":[{"type":"image","data":"!"}]}}
    ]));
    let a = collect(
        macaron_adapters::PLATFORM,
        &h,
        &mut Library(true),
        &mut Memory::default(),
    )
    .unwrap();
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
    let mut a = collect(
        macaron_adapters::PLATFORM,
        &history(json!([user()])),
        &mut Library(false),
        &mut s,
    )
    .unwrap();
    let g = &a.grants[0];
    let r = &mut a.records[0];
    assert!(g.expected().missing);
    let b = read(macaron_adapters::PLATFORM, &s, r, 0, g).unwrap();
    assert_eq!(image::guess_format(&b).unwrap(), image::ImageFormat::Png);
    assert_eq!(ObjectRef::seal(&b), g.expected().blob);
    let mut u = user();
    u["content"][1]["placeholder"] = json!(true);
    let mut v = user();
    v["id"] = json!("v");
    v["content"][1]["path"] = json!("private");
    let denied = collect(
        macaron_adapters::PLATFORM,
        &history(json!([u, v])),
        &mut Library(false),
        &mut s,
    )
    .unwrap();
    assert!(denied.grants.is_empty());
    assert_eq!(denied.gaps[0].1, Gap::UnknownSource);
    assert_eq!(denied.gaps[1].1, Gap::Denied);
    use macaron_runtime::{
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
    let batch = prepare(
        macaron_adapters::PLATFORM,
        &s,
        &[turn],
        std::slice::from_ref(&slot),
    )
    .unwrap();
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
    assert_eq!(
        read(macaron_adapters::PLATFORM, &bad, r, 0, g),
        Err(Gap::DigestMismatch)
    );
    r.assets[0].location = r.assets[0]
        .location
        .replace("/content/1/path", "/content/01/path");
    assert_eq!(
        read(macaron_adapters::PLATFORM, &s, r, 0, g),
        Err(Gap::Denied)
    );
    assert_eq!(s.get(&prior.key()).unwrap(), b"keep");
    assert_eq!(s.object_count().unwrap(), 2);
}
#[test]
fn mask() {
    let mut s = Memory::default();
    let a = collect(
        macaron_adapters::PLATFORM,
        &mixed(),
        &mut Library(true),
        &mut s,
    )
    .unwrap();
    assert_eq!(s.object_count().unwrap(), 1);
    let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
    let d = Defaults {
        operation: Operation::Backup,
        interactive: false,
    };
    assert_eq!(
        d.prepare(macaron_adapters::PLATFORM, &s, &[(root.clone(), source())])
            .exit_code(),
        1
    );
    let c = d
        .prepare_media(
            macaron_adapters::PLATFORM,
            &s,
            &root,
            &source(),
            a.permit.as_ref().unwrap(),
        )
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
    assert_eq!(
        read(
            macaron_adapters::PLATFORM,
            &dest,
            &o.query()[0],
            0,
            &a.grants[0]
        ),
        Ok(png())
    );
    assert!(matches!(o.native_candidate(), Err(Skip::QueryOnly)));
    let h = history(
        json!([{"type":"mcpToolCall","id":"m","result":{"content":[{"type":"resource","resource":{"blob":STANDARD.encode("password=ABC")}}]}}]),
    );
    let b = collect(macaron_adapters::PLATFORM, &h, &mut Library(true), &mut s).unwrap();
    let other = save(&mut s, &segments::encode(source(), &b.records, 1).unwrap());
    for p in [a.permit, b.permit] {
        assert!(matches!(
            d.prepare_media(
                macaron_adapters::PLATFORM,
                &s,
                &other,
                &source(),
                &p.unwrap()
            ),
            Err(Skip::Unsupported)
        ));
    }
}
#[test]
fn marked_copy() {
    let mut s = Memory::default();
    let a = collect(
        macaron_adapters::PLATFORM,
        &history(json!([user()])),
        &mut Library(false),
        &mut s,
    )
    .unwrap();
    let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
    let d = Defaults {
        operation: Operation::Export,
        interactive: true,
    };
    let c = d
        .prepare_media(
            macaron_adapters::PLATFORM,
            &s,
            &root,
            &source(),
            a.permit.as_ref().unwrap(),
        )
        .unwrap();
    assert_eq!(c.masked, 1);
    assert_eq!(
        c.images,
        [read(
            macaron_adapters::PLATFORM,
            &s,
            &a.records[0],
            0,
            &a.grants[0]
        )
        .unwrap()]
    );
}
#[test]
fn unknown_receipt() {
    use macaron_runtime::storage::Error;
    let mut s = Memory::default();
    s.lose_next_ack();
    let mut u = user();
    u["content"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"localImage","path":"allowed"}));
    let a = collect(
        macaron_adapters::PLATFORM,
        &history(json!([u])),
        &mut Library(false),
        &mut s,
    )
    .unwrap();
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
        macaron_adapters::PLATFORM,
        &history(json!([user()])),
        &mut Library(false),
        &mut original,
    )
    .unwrap();
    let marker = read(
        macaron_adapters::PLATFORM,
        &original,
        &b.records[0],
        0,
        &b.grants[0],
    )
    .unwrap();
    let mut s = Memory::default();
    s.lose_next_ack();
    let h = history(
        json!([user(),{"type":"imageGeneration","id":"g","result":STANDARD.encode(marker)}]),
    );
    let r = collect(macaron_adapters::PLATFORM, &h, &mut Library(false), &mut s).unwrap();
    assert_eq!(r.gaps.len(), 2);
    assert!(r.grants.is_empty() && r.permit.is_none());
}
