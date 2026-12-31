use super::*;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn move_both() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let independent = add(&mut s, 4, &m.root, &a);
    let (b, y, path) = bind(&m, &mut s, 6);
    let u = add(&mut s, 7, &path, &b);
    let both = ["backup", "--project", &x, "--project", &y];
    let first = m.confirm(&both, "mask");
    let old = manifests(&m, &first);
    assert_eq!(owners(&old, &t), std::slice::from_ref(&x));
    rpc(
        &mut s,
        10,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":b}),
    );
    let before = files(&m.store);
    for sync in [&x, &y] {
        let paused = m.run(&["backup", "--project", sync], 1);
        assert_eq!(paused["data"]["published"], false);
        assert!(paused.get("confirmations").is_none());
        assert_eq!(before, files(&m.store));
    }
    turn(&mut s, 11, &independent, "INDEPENDENT");
    let q = m.run(&["backup", "--project", &x], 1);
    let update = m.run(
        &[
            "backup",
            "--project",
            &x,
            "--confirm",
            &answer(&q, 0, "mask"),
        ],
        1,
    );
    assert_eq!(update["data"]["published"], true);
    let kept = manifests(&m, &update);
    assert_eq!(owners(&kept, &t), std::slice::from_ref(&x));
    let prior = current(&m);
    let changed = m.confirm(&both, "mask");
    let after = current(&m);
    assert_eq!(after.0, prior.0 + 1);
    let catalogs = after.1["projects"].as_array().unwrap();
    assert_eq!(catalogs.len(), 2);
    for c in catalogs {
        let old = prior.1["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["sync_id"] == c["sync_id"])
            .unwrap();
        assert_eq!(
            c["versions"].as_array().unwrap().len(),
            old["versions"].as_array().unwrap().len() + 1
        );
        assert!(changed["data"]["versions"]
            .as_array()
            .unwrap()
            .contains(c["versions"].as_array().unwrap().last().unwrap()));
    }
    let new = manifests(&m, &changed);
    assert_eq!(new.len(), 2);
    assert_eq!(owners(&new, &t), std::slice::from_ref(&y));
    assert_eq!(owners(&new, &u), std::slice::from_ref(&y));
    assert_eq!(owners(&new, &independent), std::slice::from_ref(&x));
    assert_eq!(old, manifests(&m, &first));
    assert_eq!(m.run(&both, 0)["data"]["changed"], false);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn removed_project_is_a_gap() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 10, &a.root, &p);
    let first = a.confirm(&["backup"], "mask");
    let old = current(&a);
    rpc(&mut s, 13, "project/delete", json!({"projectId":p}));
    let before = files(&a.store);
    let gap = a.run(&["backup"], 1);
    assert_eq!(gap["data"]["published"], false);
    assert!(gap["data"]["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .any(|g| g["projectId"] == x));
    assert_eq!(before, files(&a.store));
    assert_eq!(current(&a), old);
    assert_eq!(owners(&manifests(&a, &first), &t), [x]);
    let detached = add(&mut s, 14, &a.root, &Value::Null);
    let q = a.run(&["backup"], 1);
    let saved = a.run(&["backup", "--confirm", &answer(&q, 0, "mask")], 1);
    assert_eq!(saved["data"]["published"], true);
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &detached), ["default"]);
    assert!(owners(&rows, &t).is_empty());
    let new = current(&a);
    assert_eq!(new.0, old.0 + 1);
    assert_eq!(new.1["projects"][0], old.1["projects"][0]);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn move_last_member_and_restore() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0.join("src"));
    let (b, y, path) = bind(&m, &mut s, 6);
    // Native cwd already points at the destination. Moving never changes cwd.
    let t = add(&mut s, 10, &path, &a);
    add(&mut s, 12, &path, &b);
    let both = ["backup", "--project", &x, "--project", &y];
    let before = m.confirm(&both, "mask");
    let old = manifests(&m, &before);
    assert_eq!(owners(&old, &t), std::slice::from_ref(&x));
    rpc(
        &mut s,
        15,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":b}),
    );
    let q = m.run(&both, 1);
    let permit = answer(&q, 0, "mask");
    let args = [both.as_slice(), &["--confirm", &permit]].concat();
    let saved = m.run(&args, 0);
    let after = current(&m);
    let replay = m.run(&args, 0);
    assert_eq!(m.run(&both, 0)["data"]["changed"], false);
    assert_eq!(replay["data"]["batchId"], saved["data"]["batchId"]);
    assert_eq!(current(&m), after);
    let new = manifests(&m, &saved);
    assert_eq!(owners(&new, &t), std::slice::from_ref(&y));
    assert!(new
        .iter()
        .any(|r| r["sync_id"] == x && r["members"] == json!([])));
    let (dest, h, target, _) = Machine::new(&tmp.0.join("dest"));
    drop(h);
    dest.configure(&m.store);
    dest.confirm(
        &[
            "project",
            "bind",
            text(&target),
            dest.root.to_str().unwrap(),
        ],
        "bind",
    );
    let map = format!("{y}={}", dest.root.display());
    let restore = ["restore", "--project", &y, "--map", &map];
    let result = dest.confirm(&restore, "restore");
    let rows = result["results"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let moved = rows.iter().find(|r| r["threadId"] == t).unwrap();
    let mut host = dest.start();
    let read = rpc(
        &mut host,
        55,
        "thread/read",
        json!({"threadId":moved["targetThreadId"],"includeTurns":false}),
    );
    assert_eq!(read["thread"]["projectId"], target);
    assert_eq!(read["thread"]["cwd"], json!(dest.root));
    drop(host);
    let retry = dest.confirm(&restore, "restore");
    assert!(retry["results"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["reused"] == true));
    assert_eq!(current(&m), after);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn legacy_move_keeps_unrelated_update() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let u = add(&mut s, 4, &m.root, &a);
    let (b, y, _) = bind(&m, &mut s, 6);
    let args = ["backup", "--project", &x];
    let first = m.confirm(&args, "mask");
    let head = current(&m);
    assert!(head.1.get("projects").is_none());
    assert_eq!(head.1["sync_id"], x);
    let versions = json!({"data":{"versions":head.1["versions"]}});
    let old = manifests(&m, &versions);
    assert_eq!(old[0]["snapshot"], first["data"]["snapshotId"]);
    rpc(
        &mut s,
        7,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":b}),
    );
    turn(&mut s, 8, &u, "INDEPENDENT");
    let q = m.run(&args, 1);
    let r = m.run(
        &[args.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
        1,
    );
    assert_eq!(r["data"]["published"], true);
    let interim = current(&m);
    assert_eq!(interim.0, head.0 + 1);
    assert_eq!(interim.1["projects"].as_array().unwrap().len(), 1);
    let rows = manifests(&m, &r);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    assert_eq!(owners(&rows, &u), std::slice::from_ref(&x));
    let member = |rows: &[Value], id: &Value| {
        rows[0]["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["thread"] == *id)
            .unwrap()
            .clone()
    };
    for field in ["content", "business", "original", "info"] {
        assert_eq!(member(&old, &t)[field], member(&rows, &t)[field]);
    }
    assert_ne!(member(&old, &u)["business"], member(&rows, &u)["business"]);
    let both = ["backup", "--project", &x, "--project", &y];
    let moved = m.confirm(&both, "mask");
    let latest = manifests(&m, &moved);
    assert_eq!(owners(&latest, &t), std::slice::from_ref(&y));
    assert_eq!(owners(&latest, &u), std::slice::from_ref(&x));
    assert_eq!(current(&m).0, interim.0 + 1);
    assert_eq!(old, manifests(&m, &versions));
    assert_eq!(m.run(&both, 0)["data"]["changed"], false);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_removed_first() {
    changed_first(true)
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_default_moved() {
    let tmp = temp();
    let (m, mut s, target, _) = Machine::new(&tmp.0);
    let free = add(&mut s, 2, &m.root, &Value::Null);
    let rows = manifests(
        &m,
        &m.confirm(
            &["backup", "--project", "default", "--redaction", "original"],
            "original",
        ),
    );
    let map = format!("default={}", m.root.display());
    let args = [
        "restore",
        "--snapshot",
        text(&rows[0]["snapshot"]),
        "--thread",
        text(&free),
        "--map",
        &map,
    ];
    let permit = answer(&m.run(&args, 1), 0, "restore");
    rpc(
        &mut s,
        5,
        "thread/metadata/update",
        json!({"threadId":free,"projectId":target}),
    );
    let read = rpc(
        &mut s,
        6,
        "thread/read",
        json!({"threadId":free,"includeTurns":false}),
    );
    assert_eq!(read["thread"]["projectId"], target);
    drop(s);
    let before = files(&m.store);
    m.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 1);
    let conflict = m.run(&["restore", "--project", "default", "--map", &map], 1);
    assert_eq!(conflict["results"][0]["decision"], "relationshipUnknown");
    assert!(conflict.get("confirmations").is_none());
    assert!(files_for_intent(&m.home).is_empty());
    assert!(before == files(&m.store));
    let mut h = m.start();
    let page = rpc(
        &mut h,
        7,
        "thread/list",
        json!({"projectId":target,"archived":false,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":50}),
    );
    assert!(page["nextCursor"].is_null());
    assert_eq!(page["data"].as_array().unwrap().len(), 1);
    assert_eq!(page["data"][0]["id"], free);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_project_moved_elsewhere() {
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let free = add(&mut s, 3, &m.root, &Value::Null);
    let ordinary = add(&mut s, 5, &m.root, &p);
    m.confirm(&["backup", "--redaction", "original"], "original");
    let (other, _, _) = bind(&m, &mut s, 8);
    let map = format!("default={}", m.root.display());
    let args = ["restore", "--project", "default", "--map", &map];
    let permit = answer(&m.run(&args, 1), 0, "restore");
    for (i, id) in [&free, &ordinary].into_iter().enumerate() {
        rpc(
            &mut s,
            10 + i as u64,
            "thread/metadata/update",
            json!({"threadId":id,"projectId":other}),
        );
        let read = rpc(
            &mut s,
            20 + i as u64,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(read["thread"]["projectId"], other);
    }
    drop(s);
    let before = files(&m.store);
    m.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 1);
    let moved = m.run(&args, 1);
    assert!(moved.get("confirmations").is_none());
    assert_eq!(moved["results"][0]["decision"], "missingOrUnverifiedSource");
    let normal = m.run(&["restore", "--project", &x], 1);
    assert_eq!(normal["results"][0]["decision"], "localMissing");
    assert!(normal.get("confirmations").is_none());
    assert!(files_for_intent(&m.home).is_empty());
    assert!(before == files(&m.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn interrupt_move_before_device_cas() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let (b, y, path) = bind(&m, &mut s, 6);
    let u = add(&mut s, 7, &path, &b);
    let both = ["backup", "--project", &x, "--project", &y];
    let old = m.confirm(&both, "mask");
    let prior = current(&m);
    use macaron_runtime::{
        identity::Device,
        storage::{Error, Key, ObjectStore},
        sync::sources::Policy,
    };
    let marker = |v: &Value| Key::Named(format!("published-v1:{}", text(&v["snapshot"])));
    let prior_markers = || {
        old["data"]["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                macaron_adapters::PLATFORM
                    .open(&m.store)
                    .unwrap()
                    .get(&marker(v))
                    .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let original = prior_markers();
    rpc(
        &mut s,
        10,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":b}),
    );
    drop(s);
    let q = m.run(&both, 1);
    fail_final_scan(&m, &[&x, &y], text(&q["confirmations"][0]["id"]));
    let journal = m.home.join(".macaron/publication.journal");
    assert_eq!(points(&journal).last(), Some(&8));
    assert_eq!(current(&m), prior);
    let rows = manifests(&m, &old);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    assert_eq!(owners(&rows, &u), std::slice::from_ref(&y));
    assert!(prior_markers() == original);
    let staged = files(&m.store)
        .values()
        .filter_map(|raw| serde_json::from_slice::<Value>(raw).ok())
        .find(|v| v["batches"].as_array().is_some_and(|a| a.len() == 2))
        .unwrap();
    let candidates = staged["batches"][1]["changed"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    for v in candidates {
        assert!(matches!(
            macaron_adapters::PLATFORM
                .open(&m.store)
                .unwrap()
                .get(&marker(v)),
            Err(Error::Missing)
        ));
    }
    let stale = answer(&q, 0, "mask");
    let fresh = m.run(&[both.as_slice(), &["--confirm", &stale]].concat(), 1);
    assert!(points(&journal).ends_with(&[8, 3]));
    assert_ne!(fresh["confirmations"][0]["id"], q["confirmations"][0]["id"]);
    assert_eq!(current(&m), prior);
    let permit = answer(&fresh, 0, "mask");
    let apply = [both.as_slice(), &["--confirm", &permit]].concat();
    let saved = m.run(&apply, 0);
    assert!(points(&journal).ends_with(&[8, 4]));
    lost_receipt(&m, &m.store, &saved, || m.run(&apply, 0));
    let head = current(&m);
    assert_eq!(head.0, prior.0 + 1);
    let rows = manifests(&m, &saved);
    unique_live_member(&rows, &t);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&y));
    assert_eq!(owners(&rows, &u), std::slice::from_ref(&y));
    assert_eq!(m.run(&both, 0)["data"]["changed"], false);
    assert_eq!(current(&m), head);
    let mut s = m.start();
    let read = rpc(
        &mut s,
        11,
        "thread/read",
        json!({"threadId":t,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["cwd"], json!(m.root));
    assert_eq!(read["thread"]["turns"].as_array().unwrap().len(), 1);
    drop(s);
    let (peer, mut host, p, _) = Machine::new(&tmp.0.join("peer"));
    add(&mut host, 12, &peer.root, &p);
    drop(host);
    let project = crate::authorization::join(&peer, &m.store, &p);
    let published = peer.confirm(
        &["backup", "--project", &project, "--redaction", "original"],
        "original",
    );
    let reopen = |machine: &Machine| {
        let dir = machine.home.join(".macaron");
        let name = Device::open(
            macaron_adapters::PLATFORM
                .open(dir.join("identity"))
                .unwrap(),
        )
        .unwrap()
        .namespace(
            Policy::load(macaron_adapters::PLATFORM, &dir)
                .unwrap()
                .dataset(),
        )
        .unwrap()
        .device_ref();
        let store = macaron_adapters::PLATFORM.open(&m.store).unwrap();
        let r = store.read_ref(&name).unwrap();
        let raw = store.get(&r.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), r.object);
        (r.version, serde_json::from_slice::<Value>(&raw).unwrap())
    };
    assert_eq!(reopen(&m), head);
    let (generation, catalog) = reopen(&peer);
    assert_eq!(generation, 1);
    assert_eq!(
        text(&catalog["versions"][0]["snapshot"]),
        text(&published["data"]["snapshotId"])
    );
    assert!(prior_markers() == original);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn sync_pair_default_move() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let u = add(&mut s, 4, &m.root, &Value::Null);
    let old = m.confirm(&["backup", "--redaction", "original"], "original");
    let prior = current(&m);
    rpc(
        &mut s,
        9,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":""}),
    );
    drop(s);
    let pair = ["sync", "--project", &x, "--project", "default"];
    let prompt = m.run(&pair, 1);
    assert_eq!(prompt["data"]["moves"][0]["threadId"], t);
    assert_eq!(current(&m), prior);
    let permit = answer(&prompt, 0, "original");
    let args = [pair.as_slice(), &["--confirm", &permit]].concat();
    let saved = m.run(&args, 0);
    assert_eq!(saved["data"]["baselineAdvanced"], false);
    lost_receipt(&m, &m.store, &saved, || m.run(&args, 0));
    assert_eq!(owners(&manifests(&m, &old), &t), std::slice::from_ref(&x));
    let rows = manifests(&m, &saved);
    unique_live_member(&rows, &t);
    for id in [&t, &u] {
        assert_eq!(owners(&rows, id), ["default"]);
    }
    let head = current(&m);
    assert_eq!(head.0, prior.0 + 1);
    assert_eq!(m.run(&args, 0)["data"]["batchId"], saved["data"]["batchId"]);
    assert_eq!(m.run(&pair, 0)["data"]["changed"], false);
    assert_eq!(head, current(&m));
}

fn nested_project(m: &Machine, s: &mut StdioServer) -> (Value, String) {
    let root = m.root.join("nested");
    let p = rpc(
        s,
        23,
        "project/create",
        json!({"name":"nested","roots":[{"path":root}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    let b = m.confirm(
        &["project", "bind", text(&p), root.to_str().unwrap()],
        "bind",
    );
    (p, text(&b["data"]["syncId"]).into())
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn verify_linked_native_move() {
    linked_move(false)
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn verify_linked_default_move() {
    linked_move(true)
}
fn linked_move(default: bool) {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0.join("src"));
    let (b, y) = if default {
        (json!(""), "default".to_string())
    } else {
        nested_project(&m, &mut s)
    };
    let t = add(&mut s, 31, &m.root.join("nested"), &a);
    let u = (!default).then(|| add(&mut s, 33, &m.root, &a));
    m.confirm(
        &["backup", "--project", &x, "--redaction", "original"],
        "original",
    );
    let initial = current(&m);
    let device = text(&initial.1["versions"][0]["device"]);
    let (dest, mut h, target, _) = Machine::new(&tmp.0.join("dest"));
    dest.configure(&m.store);
    dest.confirm(
        &[
            "project",
            "bind",
            text(&target),
            dest.root.to_str().unwrap(),
        ],
        "bind",
    );
    let (next, _) = nested_project(&dest, &mut h);
    let mx = format!("{x}={}", dest.root.display());
    let my = format!("{y}={}", dest.root.join("nested").display());
    let first = dest.confirm(&["restore", "--project", &x, "--map", &mx], "restore");
    let targets = first["results"].as_array().unwrap();
    let lookup = |id: &Value| {
        targets.iter().find(|r| r["threadId"] == *id).unwrap()["targetThreadId"].clone()
    };
    let native = &lookup(&t);
    let independent = u.as_ref().map(lookup);
    // Empty handoff targets can be absent from thread/list. Pin all creation
    // receipts and independently read each original ID via thread/read below.
    let intents = files_for_intent(&dest.home);
    let created = intents
        .iter()
        .filter(|(path, _)| path.extension().is_some_and(|ext| ext == "created"))
        .map(|(_, bytes)| serde_json::from_slice::<Value>(bytes).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(created.len(), 1 + usize::from(u.is_some()));
    assert!(created.contains(native));
    if let Some(id) = &independent {
        assert_ne!(id, native);
        assert!(created.contains(id));
    }
    assert!(native.is_string());
    rpc(
        &mut s,
        40,
        "thread/metadata/update",
        json!({"threadId":t,"projectId":b}),
    );
    drop(s);
    let pair = ["sync", "--project", &x, "--project", &y];
    let saved = m.confirm(&pair, "original");
    let rows = manifests(&m, &saved);
    unique_live_member(&rows, &t);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&y));
    let restore = ["restore", "--project", &x, "--project", &y, "--map", &my];
    let decision = |r: &Value| {
        r["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["data"]["projectId"] == y)
            .unwrap()["results"][0]
            .clone()
    };
    let before = current(&m);
    let paused = dest.run(&restore, 1);
    assert_eq!(decision(&paused)["decision"], "nativeMoveRequired");
    if default {
        assert!(paused.get("confirmations").is_none());
    }
    rpc(
        &mut h,
        52,
        "thread/metadata/update",
        json!({"threadId":native,"projectId":next}),
    );
    drop(h);
    let single = dest.run(&["restore", "--project", &y, "--map", &my], 1);
    assert!(single.get("confirmations").is_none());
    let wrong = format!("{y}={}", dest.root.display());
    let refused = dest.run(
        &["restore", "--project", &x, "--project", &y, "--map", &wrong],
        1,
    );
    assert!(refused.get("confirmations").is_none());
    let q = dest.run(&restore, 1);
    let permit = answer(&q, 0, "restore");
    let mut h = dest.start();
    rpc(
        &mut h,
        60,
        "thread/metadata/update",
        json!({"threadId":native,"projectId":target}),
    );
    let stale = dest.run(&[restore.as_slice(), &["--confirm", &permit]].concat(), 1);
    assert_ne!(stale["success"], true);
    let unchanged = rpc(
        &mut h,
        61,
        "thread/read",
        json!({"threadId":native,"includeTurns":false}),
    );
    assert_eq!(unchanged["thread"]["projectId"], target);
    rpc(
        &mut h,
        62,
        "thread/metadata/update",
        json!({"threadId":native,"projectId":next}),
    );
    drop(h);
    if default {
        let q = dest.run(&restore, 1);
        let cancel = answer(&q, 0, "cancel");
        dest.run(&[restore.as_slice(), &["--confirm", &cancel]].concat(), 1);
        let without = dest.run(&restore[..5], 1);
        assert!(without.get("confirmations").is_none());
    }
    let ok = dest.confirm(&restore, "restore");
    let row = decision(&ok);
    assert_eq!(row["decision"], "moveVerified");
    assert_eq!(row["targetThreadId"], *native);
    assert_eq!(row["threadId"], t);
    assert_eq!(current(&m), before);
    let mut h = dest.start();
    let read = rpc(
        &mut h,
        55,
        "thread/read",
        json!({"threadId":native,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["projectId"], next);
    assert_eq!(read["thread"]["cwd"], json!(dest.root.join("nested")));
    assert_eq!(read["thread"]["turns"], json!([]));
    drop(h);
    let peer = [pair.as_slice(), &["--from", device]].concat();
    assert!(dest.run(&peer, 1)["confirmations"].is_null());
    dest.confirm(&["setup", "--authorize-device", device], "save");
    let synced = dest.run(&peer, 0);
    assert_eq!(decision(&synced), row);
    let again = dest.run(&peer, 0);
    assert_eq!(decision(&again), row);
    assert_eq!(again["data"]["baselineAdvanced"], false);
    if let Some(other) = independent {
        for report in [&ok, &synced, &again] {
            let stable = &report["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["data"]["projectId"] == x)
                .unwrap()["results"][0];
            assert_eq!(stable["decision"], "unchangedVerified");
            assert_eq!(stable["targetThreadId"], other);
            assert_eq!(stable["threadId"], *u.as_ref().unwrap());
        }
        let mut h = dest.start();
        let r = rpc(
            &mut h,
            77,
            "thread/read",
            json!({"threadId":other,"includeTurns":true}),
        );
        assert_eq!(r["thread"]["projectId"], target);
        assert_eq!(r["thread"]["turns"], json!([]));
        assert_eq!(
            owners(&manifests(&m, &saved), u.as_ref().unwrap()),
            std::slice::from_ref(&x)
        );
    }
    dest.confirm(&["setup", "--revoke-device", device], "save");
    assert!(dest.run(&peer, 1).get("confirmations").is_none());
    assert_eq!(synced["data"]["baselineAdvanced"], false);
    assert_eq!(current(&m), before);
    assert!(files_for_intent(&dest.home) == intents);
    assert_eq!(device, text(&saved["data"]["versions"][0]["device"]));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn reject_backup_as_move() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    add(&mut s, 2, &m.root, &a);
    let (b, y, path) = bind(&m, &mut s, 6);
    add(&mut s, 7, &path, &b);
    drop(s);
    let backup = [
        "backup",
        "--project",
        &x,
        "--project",
        &y,
        "--redaction",
        "original",
    ];
    let permit = answer(&m.run(&backup, 1), 0, "original");
    let apply = [backup.as_slice(), &["--confirm", &permit]].concat();
    let saved = m.run(&apply, 0);
    assert_eq!(saved["data"]["published"], true);
    let before = files(&m.store);
    let rejected = m.run(
        &[
            "sync",
            "--project",
            &x,
            "--project",
            &y,
            "--confirm",
            &permit,
        ],
        1,
    );
    assert_eq!(rejected["success"], false);
    assert_ne!(rejected["data"]["published"], true);
    assert_ne!(rejected["data"]["publicationStatus"], "verified");
    assert_eq!(
        m.run(&apply, 0)["data"]["batchId"],
        saved["data"]["batchId"]
    );
    assert!(before == files(&m.store));
}

// Local has only live content revisions. Count entries, not matching projects.
fn unique_live_member(rows: &[Value], id: &Value) {
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row["skipped"], 0);
        assert!(row.get("deletions").is_none());
        for member in row["members"].as_array().unwrap() {
            assert!(member.get("deleted").is_none());
            assert!(member["content"]["length"].as_u64().unwrap() > 0);
            assert!(member["receipt"]["length"].as_u64().unwrap() > 0);
        }
    }
    let members = rows
        .iter()
        .flat_map(|r| r["members"].as_array().unwrap())
        .filter(|m| &m["thread"] == id)
        .collect::<Vec<_>>();
    assert_eq!(members.len(), 1);
    let m = members[0];
    assert_eq!(m["business"].as_array().unwrap().len(), 32);
}
