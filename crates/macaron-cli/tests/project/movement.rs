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
        json!({"projectId":target,"archived":false,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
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
