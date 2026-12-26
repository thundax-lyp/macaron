//! Same assertions on macOS, Linux and Windows using the official 0.180.0 host.
use super::*;
fn bind(m: &Machine, s: &mut StdioServer, n: u64) -> (Value, String, PathBuf) {
    let root = m.home.join(n.to_string());
    private_dir(&root);
    let p = rpc(
        s,
        n,
        "project/create",
        json!({"name":"Default","roots":[{"path":root}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    let b = m.confirm(
        &["project", "bind", text(&p), root.to_str().unwrap()],
        "bind",
    );
    (p, text(&b["data"]["syncId"]).into(), root)
}
fn add(s: &mut StdioServer, n: u64, root: &Path, p: &Value) -> Value {
    let endpoint = responder();
    let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(s, n + 1, &id, "SCOPE_TEST");
    id
}
fn temp() -> Temp {
    Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    )
}
fn manifests(m: &Machine, report: &Value) -> Vec<Value> {
    let stored = files(&m.store);
    report["data"]["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let seal: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
            let raw = stored
                .values()
                .find(|data| ObjectRef::seal(data) == seal)
                .unwrap();
            let row: Value = serde_json::from_slice(raw).unwrap();
            assert_eq!(row["snapshot"], v["snapshot"]);
            row
        })
        .collect()
}
fn owners(rows: &[Value], id: &Value) -> Vec<String> {
    rows.iter()
        .filter(|r| {
            r["members"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| &m["thread"] == id)
        })
        .map(|r| text(&r["sync_id"]).into())
        .collect()
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn dynamic_and_fixed() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let old = m.confirm(&["backup", "--project", &x], "mask");
    let (b, y, path) = bind(&m, &mut s, 5);
    let u = add(&mut s, 6, &path, &b);
    let free = add(&mut s, 8, &m.root, &Value::Null);
    let list = m.run(&["project", "list"], 0);
    for expected in [
        "本机 Codex App Server",
        "SSH",
        "附属",
        "缺口数量未知",
        "不能据此判断删除",
    ] {
        assert!(text(&list["data"]["scopeWarning"]).contains(expected));
    }
    let fixed = ["backup", "--project", &x, "--project", &y, "--project", &y];
    let before = files(&m.store);
    let dry = m.run(&["backup", "--dry-run"], 0);
    assert_eq!(dry["data"]["selected"], 3);
    assert_eq!(dry["data"]["published"], false);
    assert_eq!(before, files(&m.store));
    let q = m.run(&fixed, 1);
    assert_eq!(q["data"]["selected"], 2, "{:?}", q["error"]);
    let all = m.run(&["backup"], 1);
    assert_eq!(all["data"]["selected"], 3, "{:?}", all["error"]);
    let (c, z, third) = bind(&m, &mut s, 10);
    let w = add(&mut s, 11, &third, &c);
    let before = files(&m.store);
    let stale = m.run(&["backup", "--confirm", &answer(&all, 0, "mask")], 1);
    assert_eq!(stale["data"]["selected"], 4);
    m.run(&["backup", "--project", &x, "--project", "all"], 1);
    m.run(&["backup", "--project", &x, "--project", "unknown"], 1);
    m.run(&["backup", "--project", ""], 2);
    assert_eq!(before, files(&m.store));
    let saved = m.run(
        &[fixed.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
        0,
    );
    let rows = manifests(&m, &saved);
    assert_eq!(rows.len(), 1);
    assert_eq!(owners(&rows, &u), std::slice::from_ref(&y));
    let next = m.confirm(&["backup"], "mask");
    let rows = manifests(&m, &next);
    assert_eq!(rows.len(), 2);
    assert_eq!(owners(&rows, &w), [z]);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert!(owners(&rows, &t).is_empty());
    let before = files(&m.store);
    let retry = m.run(&["backup"], 0);
    assert_eq!(retry["data"]["changed"], false);
    assert_eq!(before, files(&m.store));
    let p = m.run(&["restore", "--project", &x, "--dry-run"], 1);
    assert_eq!(p["data"]["snapshotId"], old["data"]["snapshotId"]);
    let grant = ["backup", "--project", "default", "--offline-read", "grant"];
    m.confirm(&grant, "grant");
    let snaps = m.run(&["snapshot", "list", "--project", "default"], 0);
    let query = m.run(
        &[
            "thread",
            "list",
            "--project",
            "default",
            "--snapshot",
            text(&snaps["data"]["items"][0]["id"]),
        ],
        0,
    );
    assert_eq!(query["data"]["items"][0]["threadId"], free);
    let fixed_read = m.run(
        &[
            "restore",
            "--snapshot",
            text(&saved["data"]["batchId"]),
            "--dry-run",
        ],
        1,
    );
    assert_eq!(fixed_read["data"]["projects"], 2);
    let read = rpc(
        &mut s,
        14,
        "thread/read",
        json!({"threadId":free,"includeTurns":false}),
    );
    assert_eq!(read["thread"].get("projectId"), Some(&Value::Null));
}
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
fn default_binding_and_restore_set() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let free = add(&mut s, 10, &a.root, &Value::Null);
    let t = add(&mut s, 12, &a.root, &p);
    let saved = a.confirm(&["backup"], "mask");
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    assert_eq!(owners(&rows, &free), ["default"]);
    let (b, mut h, target, _) = Machine::new(&tmp.0.join("destination"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (other, _, path) = bind(&b, &mut h, 20);
    drop(h);
    let map = format!("default={}", path.display());
    let named = format!("{x}={}", b.root.display());
    let args = [
        "restore",
        "--project",
        &x,
        "--project",
        "default",
        "--map",
        &map,
        "--map",
        &named,
    ];
    let before = files(&a.store);
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["projects"], 2, "{:?}", q["error"]);
    let permit = answer(&q, 0, "restore");
    let invalid = b.run(
        &[
            "restore",
            "--project",
            &x,
            "--map",
            &named,
            "--confirm",
            &permit,
        ],
        1,
    );
    assert_ne!(invalid["success"], true);
    assert!(files_for_intent(&b.home).is_empty());
    let restored = b.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 0);
    let mut h = b.start();
    for r in restored["results"].as_array().unwrap() {
        let item = &r["results"][0];
        assert_eq!(item["association"], "verified");
        let read = rpc(
            &mut h,
            21,
            "thread/read",
            json!({"threadId":item["targetThreadId"],"includeTurns":false}),
        );
        let is_default = item["threadId"] == free;
        assert_eq!(
            &read["thread"]["projectId"],
            if is_default { &other } else { &target }
        );
        assert_eq!(
            read["thread"]["cwd"],
            json!(if is_default { &path } else { &b.root })
        );
    }
    drop(h);
    let retry = b.confirm(&["restore", "--project", "default"], "restore");
    assert_eq!(retry["results"][0]["reused"], true);
    assert_eq!(retry["results"][0]["threadId"], free);
    assert_eq!(before, files(&a.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn archive_default() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let free = add(&mut s, 10, &a.root, &Value::Null);
    let t = add(&mut s, 12, &a.root, &p);
    a.confirm(&["backup"], "mask");
    let archived = a.confirm(&["project", "archive", "default"], "archive");
    let rows = manifests(&a, &archived);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["project"]["archived"], true);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert!(owners(&rows, &t).is_empty());
    let (b, h, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(h);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let map = format!("default={}", b.root.display());
    let skip = b.run(&["restore", "--project", "default", "--map", &map], 1);
    assert!(text(&skip["error"]).contains("归档"));
    assert!(files_for_intent(&b.home).is_empty());
    let normal = b.run(&["restore", "--project", &x, "--dry-run"], 1);
    assert_eq!(normal["data"]["projectId"], x);
    let r = b.confirm(
        &[
            "restore",
            "--project",
            "default",
            "--map",
            &map,
            "--include-archived",
        ],
        "restore",
    );
    assert_eq!(r["results"][0]["threadId"], free);
    assert_eq!(r["results"][0]["association"], "verified");
    assert_eq!(a.run(&["backup"], 0)["data"]["changed"], false);
    let active = a.confirm(&["project", "unarchive", "default"], "unarchive");
    assert_ne!(manifests(&a, &active)[0]["project"]["archived"], true);
}

fn current(m: &Machine) -> (u64, Value) {
    use macaron_core::{local::Local, storage::ObjectStore};
    let data = files(&m.store);
    let hint = data
        .values()
        .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
        .find(|v| v["name"].as_str().is_some_and(|n| n.starts_with("device:")))
        .unwrap();
    let store = Local::open(&m.store).unwrap();
    let head = store.read_ref(text(&hint["name"])).unwrap();
    let raw = store.get(&head.object).unwrap();
    assert_eq!(ObjectRef::seal(&raw).key(), head.object);
    (head.version, serde_json::from_slice(&raw).unwrap())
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

// A v2 device ref contains two project catalogs, but #71 packages still
// describe exactly one immutable source member.
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn batch_and_single_package_share_target() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let t = add(&mut s, 3, &a.root, &p);
    let (b, y, path) = bind(&a, &mut s, 8);
    add(&mut s, 9, &path, &b);
    let saved = a.confirm(
        &[
            "backup",
            "--project",
            &x,
            "--project",
            &y,
            "--redaction",
            "original",
        ],
        "original",
    );
    let rows = manifests(&a, &saved);
    let snap = text(&rows.iter().find(|m| m["sync_id"] == x).unwrap()["snapshot"]);
    let package = tmp.0.join("single.bin");
    let file = package.to_str().unwrap();
    let before = files(&a.store);
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&t),
            "--snapshot",
            snap,
            "--output",
            file,
            "--redaction",
            "original",
        ],
        "original",
    );
    a.run(&["verify", "--source", file], 0);
    for formal_first in [true, false] {
        let (dest, h, project, _) = Machine::new(&tmp.0.join(formal_first.to_string()));
        drop(h);
        let mapping = [
            "--map",
            &x,
            a.root.to_str().unwrap(),
            dest.root.to_str().unwrap(),
        ];
        let run = |formal: bool| {
            let request = if formal {
                vec![
                    "restore",
                    "--snapshot",
                    snap,
                    "--replica",
                    a.store.to_str().unwrap(),
                    "--thread",
                    text(&t),
                ]
            } else {
                vec!["restore", "--source", file]
            };
            dest.confirm(
                &[request.as_slice(), mapping.as_slice()].concat(),
                "restore",
            )
        };
        let first = run(formal_first);
        let prior = files_for_intent(&dest.home);
        let again = run(!formal_first);
        assert_eq!(again["data"]["association"], "verified");
        assert_eq!(again["data"]["reused"], true);
        assert_eq!(
            first["data"]["targetThreadId"],
            again["data"]["targetThreadId"]
        );
        assert_eq!(files_for_intent(&dest.home), prior);
        let mut host = dest.start();
        let read = rpc(
            &mut host,
            45,
            "thread/read",
            json!({"threadId":again["data"]["targetThreadId"],"includeTurns":false}),
        );
        assert_eq!(read["thread"]["projectId"], project);
    }
    assert_eq!(before, files(&a.store));
}
