use super::*;
use history::{search_snapshots, SearchSnapshot};
use serde_json::Value;
use std::collections::BTreeMap;

fn selected(device: &Device, project: &'static str, id: &'static str) -> Scope<'static> {
    Scope {
        sync_id: project,
        threads: if id == "a" { &["a"] } else { &["b"] },
        ..scope(device.source().id())
    }
}
fn write(
    dir: &Dir,
    d: &Device,
    s: Scope,
    tail: &str,
    expected: Option<u64>,
    proof: bool,
) -> String {
    let mut p = project("");
    let mut h = history(s.threads[0], tail);
    h.turns.remove(0);
    h.entries.remove(0);
    if proof {
        let root = format!("/workspace/{}", d.source().id());
        h.metadata["cwd"] = json!(root);
        p.metadata["roots"] = json!([root]);
    }
    p.threads = vec![h];
    let mut r = request(d, expected);
    r.scope = s;
    publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        r,
        &p,
        &mut Library(false),
        |_| false,
        |_| Decision::Confirm,
    )
    .unwrap()
    .version
    .unwrap()
    .snapshot
}
fn pin<'a>(view: &'a published::Published<'a>, snapshot: &'a str) -> SearchSnapshot<'a> {
    SearchSnapshot {
        view,
        snapshot,
        epoch: Uuid::nil(),
    }
}
fn query(pins: &[SearchSnapshot], cursor: Option<&str>, project: Option<&str>) -> Option<Value> {
    let mut options = BTreeMap::from([("limit", vec!["1"])]);
    if let Some(c) = cursor {
        options.insert("cursor", vec![c]);
    }
    if let Some(p) = project {
        options.insert("project", vec![p]);
    }
    search_snapshots(
        &history::Request {
            positional: &["needle"],
            options: &options,
            since: None,
            until: None,
        },
        pins,
    )
}

#[test]
fn verified_originals_merge_but_equal_excerpts_without_proof_do_not() {
    let (ha, hb, a, b) = (Dir::new(), Dir::new(), Dir::new(), Dir::new());
    let (da, db) = (ha.device(), hb.device());
    let sa = || selected(&da, "sync", "a");
    let sb = || selected(&db, "sync", "a");
    let va = write(&a, &da, sa(), "needle shared", None, true);
    let vb = write(&b, &db, sb(), "needle shared", None, true);
    let (store_a, store_b) = (a.open(), b.open());
    let left = published::Published::new(&store_a, sa(), &[], &|| true);
    let right = published::Published::new(&store_b, sb(), &[], &|| true);
    let merged = query(&[pin(&left, &va), pin(&right, &vb)], None, None).unwrap();
    let versions = &merged["data"]["items"][0]["versions"];
    assert_eq!(versions.as_array().unwrap().len(), 1);
    assert_eq!(versions[0]["sources"].as_array().unwrap().len(), 2);
    for (device, snapshot) in [(&da, &va), (&db, &vb)] {
        assert!(versions[0]["locations"].as_array().unwrap().contains(
            &json!({"projectId":"sync","source":device.source().id(),"snapshotId":snapshot})
        ));
    }
    let delta = write(&a, &da, sa(), "needle fork", Some(1), true);
    let split = query(&[pin(&left, &delta), pin(&right, &vb)], None, None).unwrap();
    let rows = split["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (snap, text) in [(&delta, "needle fork"), (&vb, "needle shared")] {
        assert!(rows
            .iter()
            .any(|r| r["snapshotId"] == *snap && r["snippet"] == text));
    }
    let ua = write(&a, &da, sa(), "needle same", Some(2), false);
    let ub = write(&b, &db, sb(), "needle same", Some(1), false);
    let unproved = query(&[pin(&left, &ua), pin(&right, &ub)], None, None).unwrap();
    let rows = unproved["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .all(|r| r["equivalence"] == "unknown" && r["sources"].as_array().unwrap().len() == 1));
}

#[test]
fn pinned_projects_survive_append_and_reject_changed_scope() {
    let (ha, hb, a, b) = (Dir::new(), Dir::new(), Dir::new(), Dir::new());
    let (da, db) = (ha.device(), hb.device());
    let sa = || selected(&da, "alpha", "a");
    let sb = || selected(&db, "beta", "b");
    let va = write(&a, &da, sa(), "needle first", None, true);
    let vb = write(&b, &db, sb(), "needle old", None, true);
    let (store_a, store_b) = (a.open(), b.open());
    let left = published::Published::new(&store_a, sa(), &[], &|| true);
    let right = published::Published::new(&store_b, sb(), &[], &|| true);
    let pins = [pin(&left, &va), pin(&right, &vb)];
    let first = query(&pins, None, None).unwrap();
    assert_eq!(first["data"]["items"][0]["projectId"], "alpha");
    let cursor = Some(first["data"]["nextCursor"].as_str().unwrap());
    let new = write(&b, &db, sb(), "needle new", Some(1), true);
    let before = (a.files(), b.files());
    let second = query(&pins, cursor, None).unwrap();
    assert_eq!(second["data"]["items"][0]["snippet"], "needle old");
    assert!(second["data"]["nextCursor"].is_null());
    assert!(query(&[pin(&left, &va), pin(&right, &new)], cursor, None).is_none());
    assert!(query(&pins[..1], cursor, None).is_none());
    let mut renewed = pin(&right, &vb);
    renewed.epoch = Uuid::new_v4();
    assert!(query(&[pin(&left, &va), renewed], cursor, None).is_none());
    let other = published::Published::new(
        &store_b,
        Scope {
            dataset: "another",
            ..sb()
        },
        &[],
        &|| true,
    );
    assert!(query(&[pin(&left, &va), pin(&other, &vb)], None, None).is_none());
    let denied = published::Published::new(&store_b, sb(), &[], &|| false);
    let restricted = [pin(&left, &va), pin(&denied, &vb)];
    assert!(query(&restricted, cursor, None).is_none());
    assert!(query(&restricted, None, None).is_none());
    let filtered = query(&restricted, None, Some("alpha")).unwrap();
    assert!(!filtered.to_string().contains("beta"));
    assert!(filtered["data"]["nextCursor"].is_null());
    assert_eq!(before, (a.files(), b.files()));
}

#[test]
fn masked_inputs_and_different_media_stay_separate() {
    let (ha, hb, a, b) = (Dir::new(), Dir::new(), Dir::new(), Dir::new());
    let (da, db) = (ha.device(), hb.device());
    let (sa, sb) = (scope(da.source().id()), scope(db.source().id()));
    let va = write(
        &a,
        &da,
        scope(sa.device),
        "needle password=FIRST",
        None,
        true,
    );
    let vb = write(
        &b,
        &db,
        scope(sb.device),
        "needle password=OTHER",
        None,
        true,
    );
    let (store_a, store_b) = (a.open(), b.open());
    let left = published::Published::new(&store_a, sa, &["a"], &|| true);
    let right = published::Published::new(&store_b, sb, &["a"], &|| true);
    let masked = query(&[pin(&left, &va), pin(&right, &vb)], None, None).unwrap();
    let versions = masked["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    assert!(versions.iter().all(|v| v["redacted"] == true
        && v["equivalence"] == "unknown"
        && v["snippet"] == "needle password=*****"));
    let save_image = |dir: &Dir, d: &Device, data: &str, prior| {
        let mut p = project("needle image");
        let root = format!("/root/{}", d.source().id());
        p.metadata["roots"] = json!([root]);
        let h = &mut p.threads[0];
        h.metadata["cwd"] = json!(root);
        let parts = json!([{"type":"text","text":"picture"},{"type":"image","url":format!("data:image/png;base64,{data}")}]);
        h.entries[0][0]["item"]["content"] = parts.clone();
        h.turns[0]["items"][0]["content"] = parts;
        publish(
            macaron_adapters::PLATFORM,
            &mut dir.open(),
            request(d, Some(prior)),
            &p,
            &mut Library(false),
            |_| true,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap()
        .snapshot
    };
    let one="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let two="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGP49R8AAvYB+iHKH5cAAAAASUVORK5CYII=";
    let a1 = save_image(&a, &da, one, 1);
    let b1 = save_image(&b, &db, one, 1);
    let same = query(&[pin(&left, &a1), pin(&right, &b1)], None, None).unwrap();
    assert_eq!(
        same["data"]["items"][0]["versions"][0]["sources"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let b2 = save_image(&b, &db, two, 2);
    let changed = query(&[pin(&left, &a1), pin(&right, &b2)], None, None).unwrap();
    let rows = changed["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (view, snap, data) in [(&left, &a1, one), (&right, &b2, two)] {
        let row = rows.iter().find(|v| v["snapshotId"] == *snap).unwrap();
        assert_eq!(row["sources"].as_array().unwrap().len(), 1);
        let (_, h) = view.open("a", snap).unwrap();
        let expected =
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, data).unwrap();
        assert_eq!(
            h.reading.records[0].assets[0].blob,
            ObjectRef::seal(&expected)
        );
    }
}
