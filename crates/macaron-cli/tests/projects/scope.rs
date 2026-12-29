//! Same assertions on macOS, Linux and Windows using the official 0.180.0 host.
use super::*;
pub(super) fn lost_receipt(
    m: &Machine,
    store: &Path,
    saved: &Value,
    mut retry: impl FnMut() -> Value,
) {
    let dir = m.home.join(".macaron");
    let cfg: Value = serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
    let other = dir.join(format!("publication.journal-{}", text(&cfg["dataset"])));
    let journal = if other.exists() {
        other
    } else {
        dir.join("publication.journal")
    };
    let full = fs::read(&journal).unwrap();
    assert_eq!(points(&journal).last(), Some(&4));
    fs::write(&journal, &full[..full.len() - 129]).unwrap();
    let before = files(store);
    for _ in 0..2 {
        let r = retry();
        let d = &r["data"];
        assert_eq!(d["publicationStatus"], "verified");
        assert_eq!(d["published"], true);
        assert_eq!(d["complete"], false);
        assert_eq!(d["enumeration"], "unknown");
        assert_eq!(d["versions"], saved["data"]["versions"]);
        assert_eq!(d["changed"], false);
        assert_eq!(r["success"], saved["success"]);
        assert_eq!(d["skipped"], saved["data"]["skipped"]);
        assert_eq!(text(&d["batchId"]), text(&saved["data"]["batchId"]));
        let rows = d["batchItems"].as_array().unwrap();
        let expected = saved["results"].as_array().unwrap();
        assert_eq!(rows.len(), expected.len());
        for item in expected {
            assert!(rows.iter().any(|row| row["published"] == true
                && ["projectId", "threadId", "snapshotId", "queryOnly"]
                    .iter()
                    .all(|k| row[*k] == item[*k])));
        }
        assert!(fs::read(&journal).unwrap() == full);
        assert!(before == files(store));
    }
}
pub(super) fn bind(m: &Machine, s: &mut StdioServer, n: u64) -> (Value, String, PathBuf) {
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
pub(super) fn add(s: &mut StdioServer, n: u64, root: &Path, p: &Value) -> Value {
    let endpoint = responder();
    let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(s, n + 1, &id, "SCOPE_TEST");
    id
}
struct ScopeTemp(PathBuf);
impl Drop for ScopeTemp {
    fn drop(&mut self) {
        // A host descendant can still finish a write while the isolated
        // fixture is being removed. Never ignore persistent cleanup failures.
        for _ in 0..10 {
            match fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                Err(e) if e.kind() == std::io::ErrorKind::DirectoryNotEmpty => {
                    std::thread::sleep(std::time::Duration::from_millis(50))
                }
                Err(e) => panic!("scope fixture cleanup failed: {e}"),
            }
        }
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn temp() -> ScopeTemp {
    ScopeTemp(rpc_temp())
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
    // The fixed batch covers both the unchanged single-project snapshot
    // and the newly published version. Only the latter is in versions.
    let mut covered = saved.clone();
    covered["results"].as_array_mut().unwrap().push(json!({"projectId":x,"threadId":t,"snapshotId":old["data"]["snapshotId"],"queryOnly":false}));
    lost_receipt(&m, &m.store, &covered, || {
        m.run(
            &[fixed.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
            0,
        )
    });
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
    let saved = a.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    assert_eq!(owners(&rows, &free), ["default"]);
    let row = rows.iter().find(|r| r["sync_id"] == "default").unwrap();
    assert_eq!(row["members"][0]["original"]["cwd"], json!(a.root));
    let (b, mut h, target, _) = Machine::new(&tmp.0.join("destination"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (other, _, path) = bind(&b, &mut h, 20);
    drop(h);
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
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
    let mut imported = Value::Null;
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
        if is_default {
            imported = item["targetThreadId"].clone();
        }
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
    assert_eq!(retry["results"][0]["targetThreadId"], imported);
    let mut h = b.start();
    rpc(
        &mut h,
        31,
        "thread/resume",
        json!({"threadId":imported,"projectId":other,"cwd":path,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut h, 32, &imported, "FOLLOW_UP");
    drop(h);
    let mut h = b.start();
    let r = rpc(
        &mut h,
        33,
        "thread/read",
        json!({"threadId":imported,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["id"], imported);
    assert_eq!(r["thread"]["cwd"], json!(path));
    assert_eq!(r["thread"]["projectId"], other);
    assert!(r["thread"]["turns"].to_string().contains("FOLLOW_UP"));
    assert_eq!(rows, manifests(&a, &saved));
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

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn project_time_and_frozen_restore() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let (b, y, path) = bind(&m, &mut s, 5);
    let u = add(&mut s, 6, &path, &b);
    let first = m.confirm(&["backup"], "mask");
    let mut prior = manifests(&m, &first);
    let mut head = current(&m);
    for (n, id, sync) in [(10, &t, &x), (11, &u, &y)] {
        turn(&mut s, n, id, "UPDATE");
        let args = ["backup", "--project", sync];
        let saved = m.confirm(&args, "mask");
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), 1);
        let old = prior.iter_mut().find(|r| r["sync_id"] == *sync).unwrap();
        assert_eq!(rows[0]["sync_id"], *sync);
        assert_ne!(rows[0]["snapshot"], old["snapshot"]);
        assert!(
            rows[0]["created_at_ms"].as_i64().unwrap() > old["created_at_ms"].as_i64().unwrap()
        );
        *old = rows[0].clone();
        let after = current(&m);
        assert_eq!(after.0, head.0 + 1);
        for p in after.1["projects"].as_array().unwrap() {
            if p["sync_id"] != *sync {
                assert!(head.1["projects"].as_array().unwrap().contains(p));
            }
        }
        head = after;
        m.run(&args, 0);
        assert_eq!(head, current(&m));
    }
    let (d, mut h, target, _) = Machine::new(&tmp.0.join("destination"));
    d.configure(&m.store);
    d.confirm(
        &["project", "bind", text(&target), d.root.to_str().unwrap()],
        "bind",
    );
    let (_, _, other) = bind(&d, &mut h, 31);
    drop(h);
    let map1 = format!("{x}={}", d.root.display());
    let map2 = format!("{y}={}", other.display());
    let args = ["restore", "--map", &map1, "--map", &map2];
    let q = d.run(&args, 1);
    assert_eq!(q["data"]["projects"], 2);
    for r in &prior {
        assert!(q["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["data"]["snapshotId"] == r["snapshot"]));
    }
    let (c, _, root) = bind(&m, &mut s, 20);
    add(&mut s, 21, &root, &c);
    m.confirm(&["backup"], "mask");
    let intents = files_for_intent(&d.home);
    let stale = d.run(
        &[args.as_slice(), &["--confirm", &answer(&q, 0, "restore")]].concat(),
        1,
    );
    assert_ne!(stale["success"], true);
    assert_eq!(d.run(&args, 1)["data"]["projects"], 3);
    assert_eq!(intents, files_for_intent(&d.home));
    let old = m.run(
        &[
            "restore",
            "--snapshot",
            text(&first["data"]["batchId"]),
            "--dry-run",
        ],
        1,
    );
    assert_eq!(old["data"]["projects"], 2);
    for r in manifests(&m, &first) {
        assert!(old["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["data"]["snapshotId"] == r["snapshot"]));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn default_package_refused() {
    let tmp = temp();
    let (m, mut s, initial, _) = Machine::new(&tmp.0);
    add(&mut s, 2, &m.root, &initial);
    let (p, y, root) = bind(&m, &mut s, 5);
    let t = add(&mut s, 6, &root, &p);
    let free = add(&mut s, 8, &root, &Value::Null);
    let saved = m.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&m, &saved);
    assert_eq!(owners(&rows, &t), [y]);
    assert_eq!(owners(&rows, &free), ["default"]);
    let snap = &rows.iter().find(|r| r["sync_id"] == "default").unwrap()["snapshot"];
    let output = tmp.0.join("default.bin");
    let before = files(&m.store);
    fn settings(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut out = std::collections::BTreeMap::new();
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                out.extend(settings(&p));
            } else {
                out.insert(p.clone(), fs::read(p).unwrap());
            }
        }
        out
    }
    let config = m.home.join(".macaron");
    let state = settings(&config);
    for id in [&free, &t] {
        let r = m.run(
            &[
                "backup",
                "--thread",
                text(id),
                "--snapshot",
                text(snap),
                "--output",
                output.to_str().unwrap(),
                "--redaction",
                "original",
            ],
            1,
        );
        assert!(text(&r["error"]).contains("独立包不可用"));
        assert!(r.get("confirmations").is_none());
        assert!(!output.exists());
        assert_eq!(before, files(&m.store));
        assert!(state == settings(&config));
    }
}

struct Faults<'a> {
    host: StdioServer,
    projects: &'a [Value],
    denied: &'a Value,
    pending: Option<(Value, usize)>,
}
impl Transport for Faults<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, v: Value) -> std::io::Result<()> {
        let fault = match v["method"].as_str() {
            Some("thread/list") => self
                .projects
                .iter()
                .position(|p| *p == v["params"]["projectId"]),
            Some("thread/read") if &v["params"]["threadId"] == self.denied => Some(3),
            _ => None,
        };
        if let Some(n) = fault {
            self.pending = Some((v["id"].clone(), n));
        }
        self.host.send(v)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        let mut v = self.host.receive()?;
        if let Some((id, n)) = &self.pending {
            if *id == v["id"] && v.get("result").is_some() {
                match n {
                    0 => v["result"]["data"] = Value::Null,
                    1 => v["result"]["data"][0]["projectId"] = Value::Null,
                    2 => v["result"]["data"] = json!([]),
                    _ => {
                        v = json!({"id":id,"error":{"code":-32603,"message":"Permission denied (os error 13)"}})
                    }
                }
                self.pending = None;
            }
        }
        Ok(v)
    }
    fn take_frame(&mut self) -> Option<String> {
        self.host.take_frame()
    }
    fn close(&mut self) {
        self.host.close()
    }
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn mixed_scan_failures() {
    use macaron_core::{backup::formal::Selection, provider::Client};
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let denied = add(&mut s, 2, &m.root, &p);
    let mut projects = vec![];
    let mut blocked = vec![];
    for n in [10, 20, 30] {
        let (a, y, root) = bind(&m, &mut s, n);
        let id = add(&mut s, n + 1, &root, &a);
        projects.push(a);
        blocked.push((id, y));
    }
    let first = m.confirm(&["backup"], "mask");
    let prior = current(&m);
    let (normal, y, root) = bind(&m, &mut s, 40);
    let good = add(&mut s, 41, &root, &normal);
    let free = add(&mut s, 43, &root, &Value::Null);
    let run = |answers: &[(&str, &str)]| {
        Selection {
            home: &m.home,
            source: &m.host,
            sync: "",
            key: macaron_cli::archive::key,
        }
        .projects(
            &[],
            (None, false),
            &[],
            || {
                Client::connect_capture(Faults {
                    host: StdioServer::spawn(&m.program, &m.host).ok()?,
                    projects: &projects,
                    denied: &denied,
                    pending: None,
                })
                .ok()
            },
            answers,
            None,
        )
        .unwrap()
    };
    let q = run(&[]);
    let r = run(&[(text(&q["confirmations"][0]["id"]), "mask")]);
    assert_eq!(r["success"], false);
    assert_eq!(r["data"]["published"], true);
    lost_receipt(&m, &m.store, &r, || {
        run(&[(text(&q["confirmations"][0]["id"]), "mask")])
    });
    let gaps = r["data"]["gaps"].as_array().unwrap();
    for (sync, reason) in [
        (&blocked[0].1, "Malformed"),
        (&blocked[1].1, "WrongIdentity"),
        (&blocked[2].1, "missingOrMoved"),
        (&x, "Unavailable"),
    ] {
        assert!(
            gaps.iter()
                .any(|g| g["projectId"] == *sync && text(&g["reason"]).starts_with(reason)),
            "{gaps:?}"
        );
    }
    let rows = manifests(&m, &r);
    assert_eq!(rows.len(), 2);
    assert_eq!(owners(&rows, &good), [y]);
    assert_eq!(owners(&rows, &free), ["default"]);
    let after = current(&m);
    assert_eq!(after.0, prior.0 + 1);
    for c in prior.1["projects"].as_array().unwrap() {
        assert!(after.1["projects"].as_array().unwrap().contains(c));
    }
    let old = manifests(&m, &first);
    blocked.push((denied, x));
    for (id, sync) in blocked {
        assert!(owners(&rows, &id).is_empty());
        assert_eq!(owners(&old, &id), [sync]);
    }
    for (id, project) in [(good, normal), (free, Value::Null)] {
        let t = rpc(
            &mut s,
            55,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(t["thread"].get("projectId"), Some(&project));
    }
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
fn archive_preserves_replica_grant() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0.join("source"));
    let t = add(&mut s, 2, &m.root, &a);
    let free = add(&mut s, 4, &m.root, &Value::Null);
    let saved = m.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&m, &saved);
    for (id, sync) in [(&t, x.as_str()), (&free, "default")] {
        let (d, h, target, _) = Machine::new(&tmp.0.join(sync));
        drop(h);
        let snap = text(&rows.iter().find(|r| r["sync_id"] == sync).unwrap()["snapshot"]);
        let map = format!("{sync}={}", d.root.display());
        let root = m.store.to_str().unwrap();
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(id),
            "--replica",
            root,
            "--map",
            &map,
        ];
        let read = [
            "thread",
            "read",
            text(id),
            "--snapshot",
            snap,
            "--replica",
            root,
        ];
        d.run(&read, 1);
        let q = d.run(&args, 1);
        let permit = answer(&q, 1, "grant");
        d.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 1);
        let old = d.run(&read, 0);
        assert!(old.to_string().contains("SCOPE_TEST"));
        m.confirm(&["project", "archive", sync], "archive");
        let before = files(&m.store);
        assert_eq!(old, d.run(&read, 0));
        let skip = d.run(&args, 1);
        assert_eq!(skip["confirmations"].as_array().unwrap().len(), 1);
        assert_eq!(skip["confirmations"][0]["subject"], "offlineRead");
        assert!(files_for_intent(&d.home).is_empty());
        let included = d.confirm(
            &[args.as_slice(), &["--include-archived"]].concat(),
            "restore",
        );
        assert_eq!(included["data"]["association"], "verified");
        let mut h = d.start();
        let r = rpc(
            &mut h,
            44,
            "thread/read",
            json!({"threadId":included["data"]["targetThreadId"],"includeTurns":false}),
        );
        assert_eq!(r["thread"]["projectId"], target);
        drop(h);
        let again = d.run(&args, 1);
        assert_eq!(again["confirmations"].as_array().unwrap().len(), 1);
        d.run(
            &[
                args.as_slice(),
                &["--confirm", &answer(&again, 0, "revoke")],
            ]
            .concat(),
            0,
        );
        d.run(&read, 1);
        assert_eq!(before, files(&m.store));
    }
}

// Interrupt only the last capture, after the first directory has been staged.
struct LastScan<'a> {
    host: StdioServer,
    store: &'a Path,
    prior: std::collections::BTreeSet<PathBuf>,
    hit: &'a std::cell::Cell<bool>,
}
impl Transport for LastScan<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, v: Value) -> std::io::Result<()> {
        if v["method"] == "thread/list"
            && files(self.store)
                .into_iter()
                .filter(|(path, _)| !self.prior.contains(path))
                .map(|(_, v)| v)
                .any(|b| serde_json::from_slice::<Value>(&b).is_ok_and(|v| v["batches"].is_array()))
        {
            self.hit.set(true);
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        self.host.send(v)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.host.receive()
    }
    fn take_frame(&mut self) -> Option<String> {
        self.host.take_frame()
    }
    fn close(&mut self) {
        self.host.close()
    }
}
pub(super) fn points(path: &Path) -> Vec<u8> {
    let raw = fs::read(path).unwrap();
    let records = raw.strip_prefix(b"MACARON-J1\n").unwrap();
    assert_eq!(records.len() % 129, 0);
    records.as_chunks::<129>().0.iter().map(|r| r[0]).collect()
}
fn fail_final_scan(m: &Machine, ids: &[&str], ticket: &str) {
    fail_scan_for(m, ids, ticket, None);
}
fn fail_scan_for(m: &Machine, ids: &[&str], ticket: &str, archive: Option<bool>) {
    let action = match archive {
        None => "mask",
        Some(true) => "archive",
        Some(false) => "unarchive",
    };
    use macaron_core::{backup::formal::Selection, provider::Client};
    let hit = std::cell::Cell::new(false);
    let r = Selection {
        home: &m.home,
        source: &m.host,
        key: macaron_cli::archive::key,
        sync: ids.first().copied().unwrap_or(""),
    }
    .projects(
        ids,
        (archive, false),
        &[],
        || {
            Client::connect_capture(LastScan {
                host: StdioServer::spawn(&m.program, &m.host).ok()?,
                store: &m.store,
                prior: files(&m.store).into_keys().collect(),
                hit: &hit,
            })
            .ok()
        },
        &[(ticket, action)],
        None,
    );
    assert!(hit.get() && r.is_none());
}
fn interrupted_first(window: &str) {
    use macaron_core::{
        local::Local,
        storage::{Error, Key, ObjectStore},
    };
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let free = add(&mut s, 4, &m.root, &Value::Null);
    let args = match window {
        "objects" => vec!["backup", "--project", "default"],
        "prepared" => vec!["backup", "--project", &x, "--project", "default"],
        _ => vec!["backup"],
    };
    let ids = args[1..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| p[1])
        .collect::<Vec<_>>();
    let q = m.run(&args, 1);
    let ticket = text(&q["confirmations"][0]["id"]);
    fail_final_scan(&m, &ids, ticket);
    let journal = m.home.join(".macaron/publication.journal");
    assert_eq!(points(&journal), [7, 2]);
    let files_before = files(&m.store);
    let decoded = files_before
        .iter()
        .filter_map(|(p, b)| Some((p, serde_json::from_slice::<Value>(b).ok()?)))
        .collect::<Vec<_>>();
    let (path, dir) = decoded
        .iter()
        .find(|(_, v)| v["batches"].is_array())
        .unwrap();
    let old = dir["batches"][0]["changed"].as_array().unwrap();
    assert_eq!(old.len(), if window == "objects" { 1 } else { 2 });
    // Recreate the durable prefix before the error was reported. These are
    // synthetic Macaron files only. No host persistence is opened.
    if window != "failed" {
        let raw = fs::read(&journal).unwrap();
        fs::write(&journal, &raw[..raw.len() - 129]).unwrap();
        assert_eq!(points(&journal), [7]);
    }
    if window == "objects" {
        fs::remove_file(path).unwrap();
        for (p, v) in &decoded {
            if v["generation"] == 1 || v["changed"].is_array() {
                fs::remove_file(p).unwrap();
            }
        }
    }
    let staged = files(&m.store);
    let local = Local::open(&m.store).unwrap();
    assert_eq!(
        local.get(&Key::Named("backup:first:closed".into())),
        Err(Error::Missing)
    );
    assert!(!staged.values().any(|b| serde_json::from_slice::<Value>(b)
        .is_ok_and(|v| v["name"].as_str().is_some_and(|s| s.starts_with("device:")))));
    drop(local);
    for v in old {
        let denied = m.run(
            &["restore", "--snapshot", text(&v["snapshot"]), "--dry-run"],
            1,
        );
        assert!(denied["data"]["snapshotId"].is_null());
    }
    if window == "prepared" {
        let foreign = m.store.join("foreign");
        fs::write(&foreign, b"unknown").unwrap();
        mode(&foreign, 0o600);
        let denied = m.run(&args, 1);
        assert!(denied.get("confirmations").is_none());
        assert_eq!(points(&journal), [7]);
        fs::remove_file(foreign).unwrap();
        let (claim, raw) = staged
            .iter()
            .find(|(_, raw)| {
                serde_json::from_slice::<Value>(raw).is_ok_and(|v| v[0]["intent"].is_array())
            })
            .unwrap();
        let mut bad: Value = serde_json::from_slice(raw).unwrap();
        bad[1][0] = json!(bad[1][0].as_u64().unwrap() ^ 1);
        fs::write(claim, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(m.run(&args, 1).get("confirmations").is_none());
        assert_eq!(points(&journal), [7]);
        fs::write(claim, raw).unwrap();
    }
    let stale = m.run(
        &[args.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
        1,
    );
    assert_ne!(stale["confirmations"][0]["id"], ticket);
    assert_eq!(points(&journal), [7, 2]);
    assert!(files(&m.store) == staged);
    let saved = m.confirm(&args, "mask");
    assert_eq!(points(&journal), [7, 2, 7, 0, 4]);
    let head = current(&m);
    assert_eq!(head.0, 1);
    assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
    assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
    assert_eq!(head.1["batches"][0]["id"], saved["data"]["batchId"]);
    let rows = manifests(&m, &saved);
    assert_eq!(owners(&rows, &free), ["default"]);
    if window != "objects" {
        assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    }
    for v in old {
        assert!(!head.1.to_string().contains(text(&v["snapshot"])));
        let denied = m.run(
            &["restore", "--snapshot", text(&v["snapshot"]), "--dry-run"],
            1,
        );
        assert!(denied["data"]["snapshotId"].is_null());
    }
    assert_eq!(m.run(&args, 0)["data"]["changed"], false);
    assert_eq!(head, current(&m));
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn first_batch_interrupted() {
    for window in ["failed", "objects", "prepared"] {
        interrupted_first(window);
    }
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn first_batch_uncertain() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    add(&mut s, 2, &m.root, &a);
    add(&mut s, 4, &m.root, &Value::Null);
    m.confirm(&["backup"], "mask");
    let journal = m.home.join(".macaron/publication.journal");
    assert_eq!(points(&journal), [7, 0, 4]);
    let raw = fs::read(&journal).unwrap();
    fs::write(&journal, &raw[..raw.len() - 129]).unwrap();
    for (p, b) in files(&m.store) {
        if serde_json::from_slice::<Value>(&b)
            .is_ok_and(|v| v["name"].as_str().is_some_and(|s| s.starts_with("device:")))
        {
            fs::remove_file(p).unwrap();
        }
    }
    let before = files(&m.store);
    let log = fs::read(&journal).unwrap();
    for args in [
        &["backup"][..],
        &["backup", "--project", &x],
        &["backup", "--project", "default"],
        &["backup", "--project", &x, "--project", "default"],
    ] {
        assert!(m.run(args, 1).get("confirmations").is_none());
        assert_eq!(points(&journal), [7, 0]);
        assert!(fs::read(&journal).unwrap() == log);
        assert!(before == files(&m.store));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn batch_representation_orders() {
    for original_first in [true, false] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0.join("source"));
        let ordinary = add(&mut s, 2, &m.root, &p);
        let free = add(&mut s, 4, &m.root, &Value::Null);
        rpc(
            &mut s,
            6,
            "thread/name/set",
            json!({"threadId":free,"name":"password=TITLE_SYNTHETIC"}),
        );
        let mask = ["backup", "--project", &x, "--project", "default"];
        let original = ["backup", "--redaction", "original"];
        let (o, k) = if original_first {
            (m.confirm(&original, "original"), m.confirm(&mask, "mask"))
        } else {
            let token = answer(&m.run(&mask, 1), 0, "mask");
            let apply = [&mask[..], &["--confirm", &token]].concat();
            let k = m.run(&apply, 0);
            lost_receipt(&m, &m.store, &k, || m.run(&apply, 0));
            (m.confirm(&original, "original"), k)
        };
        let version = |r: &Value| {
            manifests(&m, r)
                .into_iter()
                .find(|p| p["sync_id"] == "default")
                .unwrap()
        };
        for (r, policy, count) in [(&o, "original", 0), (&k, "mask", 1)] {
            let item = r["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["threadId"] == free)
                .unwrap();
            assert_eq!(item["publication"], policy);
            assert_eq!(item["maskedCount"], count);
            assert_eq!(item["queryOnly"], count > 0);
            assert_eq!(item["originalVerified"], count == 0);
        }
        let unmasked = version(&o);
        let masked = version(&k);
        let a = &unmasked["members"][0];
        let b = &masked["members"][0];
        assert_eq!(a["thread"], free);
        assert_eq!(a["business"], b["business"]);
        assert!(a["info"].to_string().contains("TITLE_SYNTHETIC"));
        assert!(b["info"].to_string().contains("***************"));
        assert!(a["original"].is_object() && b["original"].is_null());
        let before = files(&m.store);
        for (args, expected) in [(original.as_slice(), &unmasked), (mask.as_slice(), &masked)] {
            let retry = m.run(args, 0);
            assert_eq!(retry["data"]["changed"], false);
            let entry = retry["data"]["projectVersions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["projectId"] == "default")
                .unwrap();
            assert_eq!(entry["reusedSnapshot"], expected["snapshot"]);
            assert_eq!(entry["publication"], expected["publication"]);
        }
        assert!(before == files(&m.store));
        let head = current(&m);
        turn(&mut s, 7, &ordinary, "ONLY_OTHER");
        let mixed = if original_first {
            m.confirm(&original, "original")
        } else {
            m.confirm(&mask, "mask")
        };
        let changed = manifests(&m, &mixed);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0]["sync_id"], x);
        let after = current(&m);
        assert_eq!(after.0, head.0 + 1);
        let batch = after.1["batches"].as_array().unwrap().last().unwrap();
        let expected = if original_first { &unmasked } else { &masked };
        assert_eq!(batch["covered"]["default"], expected["snapshot"]);
        assert_eq!(batch["id"], mixed["data"]["batchId"]);
        let (d, h, target, _) = Machine::new(&tmp.0.join("target"));
        drop(h);
        d.configure(&m.store);
        d.confirm(
            &["project", "bind", text(&target), d.root.to_str().unwrap()],
            "bind",
        );
        fs::write(d.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let map = format!("default={}", d.root.display());
        let restore = ["restore", "--project", "default", "--map", &map];
        let pinned = |v: &Value| d.run(&[restore.as_slice(), &["--snapshot", text(v)]].concat(), 1);
        let frozen = pinned(&batch["id"]);
        assert_eq!(frozen["data"]["snapshotId"], expected["snapshot"]);
        for pin in [&masked["snapshot"], &k["data"]["batchId"]] {
            let denied = pinned(pin);
            assert_eq!(denied["results"][0]["decision"], "queryOnly");
            assert!(
                denied["confirmations"].is_null()
                    && d.host_threads().is_empty()
                    && files_for_intent(&d.home).is_empty()
            );
        }
        let q = d.run(&restore, 1);
        assert_eq!(q["data"]["snapshotId"], unmasked["snapshot"]);
        assert_eq!(q["results"][0]["decision"], "prepare");
        let r = d.run(
            &[
                restore.as_slice(),
                &["--confirm", &answer(&q, 0, "restore")],
            ]
            .concat(),
            0,
        );
        let item = &r["results"][0];
        assert_eq!(item["threadId"], free);
        assert_eq!(item["association"], "verified");
        let imported = &item["targetThreadId"];
        let (tx, rx) = std::sync::mpsc::channel();
        let url = observed_fixture(false, Some(tx));
        let mut host = d.start();
        rpc(
            &mut host,
            51,
            "thread/resume",
            json!({"threadId":imported,"projectId":target,"cwd":d.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut host, 52, imported, "FOLLOW_SEC");
        drop(host);
        let request = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .to_string();
        assert_eq!(request.matches("SCOPE_TEST").count(), 1);
        assert!(!request.contains("TITLE_SYNTHETIC") && !request.contains("***************"));
        let receipts = files_for_intent(&d.home);
        let threads = d.host_threads();
        assert_eq!(threads.len(), 1);
        turn(&mut s, 8, &free, "NEWER_BODY");
        let later = m.confirm(&mask, "mask");
        let latest = version(&later);
        assert_ne!(latest["members"][0]["business"], a["business"]);
        let stop = d.run(&restore, 1);
        assert_eq!(stop["data"]["snapshotId"], latest["snapshot"]);
        // RST-05-01: a masked new body has no recoverable original. The prior
        // native receipt cannot make this snapshot eligible or change the target.
        assert!(latest["members"][0]["original"].is_null());
        assert_eq!(stop["results"][0]["threadId"], free);
        assert_eq!(stop["results"][0]["decision"], "queryOnly");
        assert_eq!(stop["results"][0]["prepared"], false);
        assert!(stop["confirmations"].is_null());
        assert_eq!(threads, d.host_threads());
        assert!(receipts == files_for_intent(&d.home));
    }
}

// The CLI hashes directory identities. Select distinct real bindings by their
// actual order instead of relying on the order in which they were created.
fn changed_first(remove: bool) {
    let tmp = temp();
    let (m, mut s, a, x) = (0..64)
        .map(|i| Machine::new(&tmp.0.join(i.to_string())))
        .find(|(_, _, _, id)| ("8".."d").contains(&id.as_str()))
        .unwrap();
    let old_thread = add(&mut s, 2, &m.root, &a);
    let free = add(&mut s, 4, &m.root, &Value::Null);
    let args = ["backup"];
    let old = m.run(&args, 1);
    assert_eq!(old["data"]["projectVersions"][0]["projectId"], x);
    fail_final_scan(&m, &[], text(&old["confirmations"][0]["id"]));
    let journal = m.home.join(".macaron/publication.journal");
    assert_eq!(points(&journal), [7, 2]);
    let mut added = vec![];
    let first = if remove {
        rpc(&mut s, 10, "project/delete", json!({"projectId":a}));
        let probe = rpc(
            &mut s,
            11,
            "thread/read",
            json!({"threadId":old_thread,"includeTurns":false}),
        );
        assert_eq!(probe["thread"].get("projectId"), Some(&Value::Null));
        "default".to_owned()
    } else {
        for n in (10..330).step_by(5) {
            let (p, y, root) = bind(&m, &mut s, n);
            let id = add(&mut s, n + 1, &root, &p);
            added.push((id, y.clone()));
            if y < x {
                break;
            }
        }
        let y = added.last().unwrap().1.clone();
        assert!(y < x);
        y
    };
    let before = files(&m.store);
    let stale = m.run(&["backup", "--confirm", &answer(&old, 0, "mask")], 1);
    assert_ne!(
        stale["confirmations"][0]["id"],
        old["confirmations"][0]["id"]
    );
    assert_eq!(stale["data"]["projectVersions"][0]["projectId"], first);
    assert_eq!(
        stale["data"]["selected"],
        if remove { 1 } else { added.len() + 2 }
    );
    assert!(before == files(&m.store));
    if remove {
        assert!(stale["data"]["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["projectId"] == x));
    }
    let stale = if remove {
        fail_final_scan(&m, &[], text(&stale["confirmations"][0]["id"]));
        assert_eq!(points(&journal), [7, 2, 7, 2]);
        let fresh = m.run(&args, 1);
        assert_ne!(
            fresh["confirmations"][0]["id"],
            stale["confirmations"][0]["id"]
        );
        assert_eq!(fresh["data"]["selected"], 1);
        fresh
    } else {
        stale
    };
    let before = files(&m.store);
    let code = if remove { 1 } else { 0 };
    let saved = m.run(&["backup", "--confirm", &answer(&stale, 0, "mask")], code);
    assert_eq!(saved["data"]["published"], true);
    let head = current(&m);
    assert_eq!(head.0, 1);
    assert_eq!(head.1["projects"][0]["sync_id"], first);
    assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
    assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
    assert_eq!(head.1["receipts"][0]["snapshot"], saved["data"]["batchId"]);
    assert_eq!(head.1["batches"][0]["id"], saved["data"]["batchId"]);
    assert_eq!(head.1["batches"][0]["partial"], remove);
    assert_eq!(
        head.1["retry_snapshot"],
        head.1["projects"][0]["versions"][0]["snapshot"]
    );
    assert_eq!(
        points(&journal),
        if remove {
            vec![7, 2, 7, 2, 7, 0, 4]
        } else {
            vec![7, 2, 7, 0, 4]
        }
    );
    let rows = manifests(&m, &saved);
    assert_eq!(owners(&rows, &free), ["default"]);
    if remove {
        assert!(owners(&rows, &old_thread).is_empty());
    } else {
        assert_eq!(owners(&rows, &old_thread), [x]);
        for (id, y) in added {
            assert_eq!(owners(&rows, &id), [y]);
        }
    }
    let mut checked = 0;
    for v in before
        .values()
        .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
        .filter(|v| v["members"].is_array())
    {
        let snap = text(&v["snapshot"]);
        assert!(!head.1.to_string().contains(snap));
        assert!(
            m.run(&["restore", "--snapshot", snap, "--dry-run"], 1)["data"]["snapshotId"].is_null()
        );
        checked += 1;
    }
    assert_eq!(checked, if remove { 3 } else { 2 });
    let committed = files(&m.store);
    assert_eq!(m.run(&args, code)["data"]["changed"], false);
    assert_eq!(current(&m), head);
    assert!(files(&m.store) == committed);
    use macaron_core::{
        local::Local,
        storage::{Key, ObjectStore},
    };
    let local = Local::open(&m.store).unwrap();
    let new = local
        .get(&Key::Named(format!(
            "backup:first:retry:{}",
            text(&head.1["retry_snapshot"])
        )))
        .unwrap();
    assert_ne!(new, local.get(&Key::Named("backup:first".into())).unwrap());
    drop(local);
    let published_slot = committed.iter().find(|(_, raw)| **raw == new).unwrap().0;
    if !remove {
        fs::remove_file(published_slot).unwrap();
        let damaged = files(&m.store);
        assert!(m.run(&args, 1).get("confirmations").is_none());
        assert!(damaged == files(&m.store));
    }
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_removed_first() {
    changed_first(true)
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_new_first() {
    changed_first(false)
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_fixed_after_dynamic() {
    for pending in [false, true] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (q, y, path) = bind(&m, &mut s, 2);
        let t = add(&mut s, 3, &m.root, &p);
        let u = add(&mut s, 5, &path, &q);
        let ((a, omitted), (b, chosen)) = if x < y {
            ((x, t), (y, u))
        } else {
            ((y, u), (x, t))
        };
        let initial = files(&m.store);
        let old = m.run(&["backup"], 1);
        assert_eq!(old["data"]["projectVersions"][0]["projectId"], a);
        assert_eq!(old["data"]["selected"], 2);
        fail_final_scan(&m, &[], text(&old["confirmations"][0]["id"]));
        let journal = m.home.join(".macaron/publication.journal");
        assert_eq!(points(&journal), [7, 2]);
        if pending {
            let frames = fs::read(&journal).unwrap();
            fs::write(&journal, &frames[..frames.len() - 129]).unwrap();
            assert_eq!(points(&journal), [7]);
        }
        let staged = files(&m.store);
        let args = ["backup", "--project", &b];
        // Removing only synthetic staged files must not turn an interrupted
        // batch into a fresh single-project bootstrap.
        let held = tmp.0.join("held");
        private_dir(&held);
        let mut moved = vec![];
        for path in staged.keys().filter(|p| !initial.contains_key(*p)) {
            let dest = held.join(path.file_name().unwrap());
            fs::rename(path, &dest).unwrap();
            moved.push((path, dest));
        }
        let log = fs::read(&journal).unwrap();
        assert!(m.run(&args, 1).get("confirmations").is_none());
        assert!(initial == files(&m.store));
        assert!(fs::read(&journal).unwrap() == log);
        for (path, dest) in moved {
            fs::rename(dest, path).unwrap();
        }
        let stale = m.run(
            &[args.as_slice(), &["--confirm", &answer(&old, 0, "mask")]].concat(),
            1,
        );
        assert_ne!(stale["data"]["published"], true);
        assert_eq!(points(&journal), [7, 2]);
        let plan = m.run(&args, 1);
        assert_ne!(
            plan["confirmations"][0]["id"],
            old["confirmations"][0]["id"]
        );
        assert_eq!(plan["data"]["scope"], "fixed");
        assert_eq!(plan["data"]["selected"], 1);
        let projects = plan["data"]["projectVersions"].as_array().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0]["projectId"], b);
        assert!(staged == files(&m.store));
        let saved = m.run(
            &[args.as_slice(), &["--confirm", &answer(&plan, 0, "mask")]].concat(),
            0,
        );
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), 1);
        assert_eq!(owners(&rows, &chosen), std::slice::from_ref(&b));
        assert!(owners(&rows, &omitted).is_empty());
        let head = current(&m);
        assert_eq!(head.0, 1);
        assert_eq!(head.1["projects"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["projects"][0]["sync_id"], b);
        assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
        let batch = &head.1["batches"][0];
        assert_eq!(batch["dynamic"], false);
        assert_eq!(batch["selection"], json!([b]));
        assert_eq!(batch["covered"], json!({(b.clone()):rows[0]["snapshot"]}));
        assert_eq!(batch["id"], saved["data"]["batchId"]);
        assert_eq!(head.1["receipts"][0]["snapshot"], batch["id"]);
        assert_eq!(points(&journal), [7, 2, 7, 0, 4]);
        let mut count = 0;
        for v in staged
            .values()
            .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
            .filter(|v| v["members"].is_array())
        {
            let snap = text(&v["snapshot"]);
            assert!(!head.1.to_string().contains(snap));
            assert!(
                m.run(&["restore", "--snapshot", snap, "--dry-run"], 1)["data"]["snapshotId"]
                    .is_null()
            );
            count += 1;
        }
        assert_eq!(count, 2);
        let before = files(&m.store);
        assert_eq!(m.run(&args, 0)["data"]["changed"], false);
        assert_eq!(current(&m), head);
        assert!(before == files(&m.store));
        assert_eq!(points(&journal), [7, 2, 7, 0, 4]);
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_switch_batch_scope() {
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (q, y, path) = bind(&m, &mut s, 2);
        let t = add(&mut s, 3, &m.root, &p);
        let u = add(&mut s, 5, &path, &q);
        let free = add(&mut s, 7, &m.root, &Value::Null);
        let modes = [vec![], vec![x.as_str(), y.as_str()], vec!["default"]];
        let args = |i: usize| {
            std::iter::once("backup")
                .chain(modes[i].iter().flat_map(|id| ["--project", *id]))
                .collect::<Vec<_>>()
        };
        let old = m.run(&args(from), 1);
        fail_final_scan(&m, &modes[from], text(&old["confirmations"][0]["id"]));
        let log = m.home.join(".macaron/publication.journal");
        assert_eq!(points(&log), [7, 2]);
        let staged = files(&m.store);
        let next = args(to);
        m.run(
            &[next.as_slice(), &["--confirm", &answer(&old, 0, "mask")]].concat(),
            1,
        );
        let plan = m.run(&next, 1);
        assert_ne!(
            plan["confirmations"][0]["id"],
            old["confirmations"][0]["id"]
        );
        assert_eq!(plan["data"]["selected"], [3, 2, 1][to]);
        assert!(files(&m.store) == staged);
        let saved = m.run(
            &[next.as_slice(), &["--confirm", &answer(&plan, 0, "mask")]].concat(),
            0,
        );
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), [3, 2, 1][to]);
        for (thread, id) in [(&t, x.as_str()), (&u, y.as_str()), (&free, "default")] {
            let selected = to == 0 || modes[to].contains(&id);
            assert_eq!(
                owners(&rows, thread),
                if selected { vec![id] } else { vec![] }
            );
        }
        let head = current(&m);
        assert_eq!(head.0, 1);
        assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"][0]["dynamic"], to == 0);
        assert_eq!(points(&log), [7, 2, 7, 0, 4]);
        assert_eq!(m.run(&next, 0)["data"]["changed"], false);
        assert_eq!(current(&m), head);
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn multi_root_and_default() {
    let tmp = temp();
    let (a, mut s, _, _) = Machine::new(&tmp.0.join("src"));
    let create = |m: &Machine, h: &mut StdioServer| {
        let paths = ["left", "right"].map(|p| m.home.join(p));
        for p in &paths {
            private_dir(p);
        }
        let [l, r] = &paths;
        let id=rpc(h,20,"project/create",json!({"name":"Default","roots":[{"path":r},{"path":l}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone();
        let bound = m.confirm(
            &[
                "project",
                "bind",
                text(&id),
                l.to_str().unwrap(),
                r.to_str().unwrap(),
            ],
            "bind",
        );
        (id, text(&bound["data"]["syncId"]).to_owned(), paths)
    };
    let (p, x, [l, r]) = create(&a, &mut s);
    let t=rpc(&mut s,21,"thread/start",json!({"cwd":r,"projectId":p,"runtimeWorkspaceRoots":[l,r],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 22, &t, "BOTH_ROOTS");
    let free = add(&mut s, 24, &a.root, &Value::Null);
    let args = [
        "backup",
        "--project",
        &x,
        "--project",
        "default",
        "--redaction",
        "original",
    ];
    let masked = manifests(&a, &a.confirm(&args[..5], "mask"));
    let saved = a.confirm(&args, "original");
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &t), [x.as_str()]);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert_eq!(a.run(&args, 0)["data"]["changed"], false);
    for id in [x.as_str(), "default"] {
        a.confirm(
            &["backup", "--project", id, "--offline-read", "grant"],
            "grant",
        );
        a.run(
            &[
                "snapshot",
                "list",
                "--project",
                if id == "default" { &x } else { "default" },
            ],
            1,
        );
        let snap = a.run(&["snapshot", "list", "--project", id], 0);
        assert_eq!(snap["data"]["items"].as_array().unwrap().len(), 1);
        assert_eq!(
            snap["data"]["items"][0]["id"],
            masked.iter().find(|r| r["sync_id"] == id).unwrap()["snapshot"]
        );
        let list = a.run(
            &[
                "thread",
                "list",
                "--project",
                id,
                "--snapshot",
                text(&snap["data"]["items"][0]["id"]),
            ],
            0,
        );
        assert_eq!(
            &list["data"]["items"][0]["threadId"],
            if id == "default" { &free } else { &t }
        );
        a.confirm(
            &["backup", "--project", id, "--offline-read", "revoke"],
            "revoke",
        );
        a.run(&["snapshot", "list", "--project", id], 1);
    }
    let (b, mut h, target, _) = Machine::new(&tmp.0.join("dst"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (other, _, [left, right]) = create(&b, &mut h);
    drop(h);
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
    let map = format!("default={}", b.root.display());
    let args = [
        "restore",
        "--project",
        &x,
        "--project",
        "default",
        "--map",
        &map,
        "--map",
        &x,
        l.to_str().unwrap(),
        left.to_str().unwrap(),
        "--map",
        &x,
        r.to_str().unwrap(),
        right.to_str().unwrap(),
    ];
    let before = files(&a.store);
    let q = b.run(&args, 1);
    let permit = answer(&q, 0, "restore");
    b.run(&[&args[..11], &["--confirm", &permit]].concat(), 1);
    assert!(files_for_intent(&b.home).is_empty());
    let saved = b.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 0);
    let mut h = b.start();
    let results = saved["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    for result in results {
        let item = &result["results"][0];
        let read = rpc(
            &mut h,
            30,
            "thread/read",
            json!({"threadId":item["targetThreadId"],"includeTurns":false}),
        );
        let default = item["threadId"] == free;
        assert_eq!(
            &read["thread"]["projectId"],
            if default { &target } else { &other }
        );
        assert_eq!(
            read["thread"]["cwd"],
            json!(if default { &b.root } else { &right })
        );
    }
    assert!(before == files(&a.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_default() {
    same_device_restore(false);
}
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_default_project() {
    same_device_restore(true);
}
fn same_device_restore(project_first: bool) {
    let tmp = temp();
    let (m, mut s, target, _) = Machine::new(&tmp.0);
    let free = add(&mut s, 2, &m.root, &Value::Null);
    drop(s);
    let saved = m.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    let rows = manifests(&m, &saved);
    let snap = text(&rows[0]["snapshot"]);
    let map = format!("default={}", m.root.display());
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--thread",
        text(&free),
        "--map",
        &map,
    ];
    fs::write(m.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
    let before = files(&m.store);
    let group = ["restore", "--project", "default", "--map", &map];
    let first = if project_first {
        let preview = m.run(&group, 1);
        assert_eq!(preview["results"][0]["decision"], "prepare");
        let permit = answer(&preview, 0, "restore");
        m.run(&[group.as_slice(), &["--confirm", &permit]].concat(), 0)["results"][0].clone()
    } else {
        m.confirm(&args, "restore")["data"].clone()
    };
    let id = &first["targetThreadId"];
    assert_ne!(id, &free);
    assert_eq!(first["association"], "verified");
    let intents = files_for_intent(&m.home);
    let created: Vec<_> = intents
        .iter()
        .filter(|(p, _)| p.extension().is_some_and(|e| e == "created"))
        .collect();
    assert_eq!(created.len(), 1);
    assert_eq!(&serde_json::from_slice::<Value>(created[0].1).unwrap(), id);
    let project_retry = m.confirm(&group[..3], "restore");
    assert_eq!(project_retry["results"][0]["reused"], true);
    assert_eq!(&project_retry["results"][0]["targetThreadId"], id);
    let retry = m.confirm(&args[..5], "restore");
    assert!(intents == files_for_intent(&m.home));
    assert_eq!(retry["data"]["reused"], true);
    assert_eq!(&retry["data"]["targetThreadId"], id);
    let mut h = m.start();
    let read = rpc(
        &mut h,
        10,
        "thread/read",
        json!({"threadId":id,"includeTurns":false}),
    );
    assert_eq!(read["thread"]["projectId"], target);
    assert_eq!(read["thread"]["cwd"], json!(m.root));
    let src = rpc(
        &mut h,
        11,
        "thread/read",
        json!({"threadId":free,"includeTurns":false}),
    );
    assert_eq!(src["thread"].get("projectId"), Some(&Value::Null));
    rpc(
        &mut h,
        20,
        "thread/resume",
        json!({"threadId":id,"projectId":target,"cwd":m.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut h, 21, id, "SAME_DEVICE");
    drop(h);
    let mut h = m.start();
    for archived in [false, true] {
        let page = rpc(
            &mut h,
            12 + u64::from(archived),
            "thread/list",
            json!({"projectId":target,"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
        );
        assert!(page["nextCursor"].is_null());
        assert_eq!(
            page["data"].as_array().unwrap().len(),
            usize::from(!archived)
        );
        if !archived {
            assert_eq!(&page["data"][0]["id"], id);
        }
    }
    assert!(before == files(&m.store));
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
fn archive_local_images() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let (q, y, root) = bind(&m, &mut s, 2);
    add(&mut s, 3, &root, &q);
    let other = ["backup", "--project", &y];
    m.confirm(&other, "mask");
    let raw=STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap();
    let paths = ["one.png", "two.png"].map(|name| m.root.join(name));
    for path in &paths {
        fs::write(path, &raw).unwrap();
        mode(path, 0o600);
    }
    let [one, two] = &paths;
    let id=rpc(&mut s,5,"thread/start",json!({"cwd":m.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    rpc(
        &mut s,
        6,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"PRJ_MEDIA"},{"type":"localImage","path":one},{"type":"localImage","path":two}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
    drop(s);
    let grants = [
        "--allow-image",
        one.to_str().unwrap(),
        "--allow-image",
        two.to_str().unwrap(),
    ];
    let backup = ["backup", "--project", &x, "--redaction", "original"];
    let saved = m.confirm(&[backup.as_slice(), &grants].concat(), "original");
    let old = manifests(&m, &saved);
    assert_eq!(old[0]["members"][0]["thread"], id);
    let initial = current(&m);
    let project = |head: &Value, sync: &str| {
        head["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["sync_id"] == sync)
            .unwrap()
            .clone()
    };
    for (action, archived) in [("archive", true), ("unarchive", false)] {
        let base = ["project", action, &x];
        let args = [base.as_slice(), &grants].concat();
        let before = files(&m.store);
        let head = current(&m);
        let plan = m.run(&args, 1);
        let ticket = answer(&plan, 0, action);
        let confirm = ["--confirm", &ticket];
        let probe =
            |sync: &str, paths: &[&str], expected_read: bool| {
                use macaron_core::{backup::formal::Selection, provider::Client};
                let hit = std::cell::Cell::new(false);
                let result = Selection {
                    home: &m.home,
                    source: &m.host,
                    key: macaron_cli::archive::key,
                    sync,
                }
                .projects(
                    &[sync],
                    (Some(archived), false),
                    paths,
                    || {
                        Client::connect_capture(UnavailableImage {
                            host: StdioServer::spawn(&m.program, &m.host).ok()?,
                            hit: &hit,
                        })
                        .ok()
                    },
                    &[(&ticket, action)],
                    None,
                );
                assert_eq!(hit.get(), expected_read);
                assert!(result.is_none_or(
                    |v| v["data"]["published"] != true && v.get("confirmations").is_none()
                ));
                assert!(before == files(&m.store));
            };
        let authorized = [grants[1], grants[3]];
        probe(&x, &authorized, true);
        probe(&x, &authorized[..1], false);
        probe(&y, &authorized, false);
        for supplied in [&grants[..0], &grants[..2]] {
            m.run(&[base.as_slice(), supplied, &confirm].concat(), 1);
        }
        m.run(&[&["project", action, &y][..], &grants].concat(), 1);
        let extra = root.join("unknown.png");
        m.run(
            &[args.as_slice(), &["--allow-image", extra.to_str().unwrap()]].concat(),
            1,
        );
        probe(&x, &[grants[1], grants[3], extra.to_str().unwrap()], false);
        fs::write(one, b"changed").unwrap();
        m.run(&[args.as_slice(), &confirm].concat(), 1);
        fs::remove_file(one).unwrap();
        m.run(&[args.as_slice(), &confirm].concat(), 1);
        fs::write(one, &raw).unwrap();
        mode(one, 0o600);
        assert!(before == files(&m.store));
        assert_eq!(current(&m), head);
        let result = m.confirm(&args, action);
        let rows = manifests(&m, &result);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["project"]["archived"] == true, archived);
        assert_eq!(
            rows[0]["members"][0]["original"],
            old[0]["members"][0]["original"]
        );
        let now = current(&m);
        assert_eq!(now.0, head.0 + 1);
        assert_eq!(project(&now.1, &y), project(&initial.1, &y));
        assert_eq!(
            project(&now.1, &x)["versions"].as_array().unwrap().len(),
            if archived { 2 } else { 3 }
        );
        assert_eq!(manifests(&m, &saved), old);
    }
}

struct UnavailableImage<'a> {
    host: StdioServer,
    hit: &'a std::cell::Cell<bool>,
}
impl Transport for UnavailableImage<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, v: Value) -> std::io::Result<()> {
        if v["method"] == "fs/readFile" {
            self.hit.set(true);
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        self.host.send(v)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.host.receive()
    }
    fn take_frame(&mut self) -> Option<String> {
        self.host.take_frame()
    }
    fn close(&mut self) {
        self.host.close()
    }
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
fn empty_archive() {
    use macaron_core::{
        contracts::{Action, Task},
        journal::{Error, Intent},
    };
    for action in [Action::Backup, Action::Sync] {
        assert!(matches!(
            Intent::new(
                "batch",
                "local",
                "scope",
                &Task {
                    action,
                    selected: vec![]
                }
            ),
            Err(Error::InvalidIntent)
        ));
    }
    for default in [false, true] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (other, y, path) = bind(&m, &mut s, 2);
        let sync = if default { "default" } else { x.as_str() };
        let source = if default { Value::Null } else { p };

        let mut both = vec!["backup", "--project", sync, "--project", &y];
        let policy = if default {
            both.extend(["--redaction", "original"]);
            "original"
        } else {
            "mask"
        };
        let before = files(&m.store);
        let archive = ["project", "archive", sync];
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(before == files(&m.store));
        let t = add(&mut s, 4, &path, &source);
        add(&mut s, 6, &path, &other);
        let saved = m.confirm(&both, policy);
        let first = manifests(&m, &saved);
        rpc(
            &mut s,
            8,
            "thread/metadata/update",
            json!({"threadId":t,"projectId":other}),
        );
        let before = files(&m.store);
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(before == files(&m.store));
        let moved = m.confirm(&both, policy);
        let rows = manifests(&m, &moved);
        assert_eq!(owners(&rows, &t), [y.as_str()]);
        let empty = rows.iter().find(|r| r["sync_id"] == sync).unwrap();
        assert_eq!(empty["members"], json!([]));
        let journal = m.home.join(".macaron/publication.journal");
        let stable = files(&m.store);
        let (file, _) = stable
            .iter()
            .find(|(_, b)| serde_json::from_slice::<Value>(b).is_ok_and(|v| v == *empty))
            .unwrap();
        let held = tmp.0.join("held");
        fs::rename(file, &held).unwrap();
        let incomplete = files(&m.store);
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(incomplete == files(&m.store));
        fs::rename(&held, file).unwrap();
        for (action, state) in [("archive", true), ("unarchive", false)] {
            let base = ["project", action, sync];
            let head = current(&m);
            let before = files(&m.store);
            let preview = m.run(&base, 1);
            assert_eq!(preview["data"]["selected"], 0);
            assert_eq!(preview["data"]["projectVersions"][0]["members"], 0);
            let permit = answer(&preview, 0, action);
            let args = [base.as_slice(), &["--confirm", &permit]].concat();
            let cancel = answer(&preview, 0, "cancel");
            m.run(&[base.as_slice(), &["--confirm", &cancel]].concat(), 1);
            m.run(&args, 1);
            assert!(before == files(&m.store));
            let failed = m.run(&base, 1);
            let failed_id = text(&failed["confirmations"][0]["id"]);
            fail_scan_for(&m, &[sync], failed_id, Some(state));
            assert!(points(&journal).ends_with(&[0, 2]));
            assert_eq!(current(&m), head);
            let staged = files(&m.store);
            let full = fs::read(&journal).unwrap();
            let pending = &full[..full.len() - 129];
            fs::write(&journal, pending).unwrap();
            assert!(m.run(&base, 1).get("confirmations").is_none());
            assert_eq!(fs::read(&journal).unwrap(), pending);
            fs::write(&journal, &full).unwrap();
            m.run(
                &[base.as_slice(), &["--confirm", &answer(&failed, 0, action)]].concat(),
                1,
            );
            assert!(staged == files(&m.store));
            let plan = m.run(&base, 1);
            assert_ne!(plan["confirmations"][0]["id"], failed_id);
            let ok = answer(&plan, 0, action);
            let confirm = [base.as_slice(), &["--confirm", &ok]].concat();
            let result = m.run(&confirm, 0);
            let versions = manifests(&m, &result);
            assert_eq!(versions.len(), 1);
            assert_eq!(versions[0]["sync_id"], sync);
            assert_eq!(versions[0]["members"], json!([]));
            assert_eq!(versions[0]["project"]["archived"] == true, state);
            let now = current(&m);
            assert_eq!(now.0, head.0 + 1);
            let catalog = |h: &Value, id: &str| {
                h["projects"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|v| v["sync_id"] == id)
                    .unwrap()
                    .clone()
            };
            assert_eq!(catalog(&now.1, &y), catalog(&head.1, &y));
            assert_eq!(
                catalog(&now.1, sync)["versions"].as_array().unwrap().len(),
                if state { 3 } else { 4 }
            );
            let batch = now.1["batches"].as_array().unwrap().last().unwrap();
            assert_eq!(batch["action"], action);
            assert_eq!(batch["covered"], json!({(sync):versions[0]["snapshot"]}));
            assert_eq!(
                batch["id"],
                now.1["receipts"].as_array().unwrap().last().unwrap()["snapshot"]
            );
            let frozen = files(&m.store);
            let log = fs::read(&journal).unwrap();
            assert_eq!(m.run(&confirm, 0)["data"]["batchId"], batch["id"]);
            assert_eq!(m.run(&base, 0)["data"]["changed"], false);
            assert_eq!(m.run(&both, 0)["data"]["changed"], false);
            assert!(m
                .run(&["backup", "--project", sync], 1)
                .get("confirmations")
                .is_none());
            let restore = ["restore", "--project", sync, "--dry-run"];
            let check = m.run(&restore, i32::from(state));
            assert_eq!(check["success"], !state);
            assert_eq!(
                m.run(&[restore.as_slice(), &["--include-archived"]].concat(), 0)["data"]["empty"],
                true
            );
            assert!(log == fs::read(&journal).unwrap());
            assert!(frozen == files(&m.store));
            assert_eq!(rows, manifests(&m, &moved));
            assert_eq!(first, manifests(&m, &saved));
        }
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn root_only_receipt() {
    let tmp = temp();
    let (m, mut host, project, sync) = Machine::new(&tmp.0.join("password=SYNTHETIC_ROOT"));
    let id = add(&mut host, 2, &m.root, &project);
    drop(host);
    let args = ["backup", "--project", &sync];
    let token = answer(&m.run(&args, 1), 0, "mask");
    let apply = [&args[..], &["--confirm", &token]].concat();
    let first = m.run(&apply, 0);
    assert_eq!(first["results"][0]["queryOnly"], true);
    let before = files(&m.store);
    let journal = m.home.join(".macaron/publication.journal");
    let full = fs::read(&journal).unwrap();
    fs::write(&journal, &full[..full.len() - 129]).unwrap();
    for repaired in [true, false] {
        let r = m.run(&apply, 0);
        let d = &r["data"];
        assert_eq!(d["publicationStatus"], "verified");
        assert_eq!(d["snapshotId"], first["data"]["snapshotId"]);
        if repaired {
            assert_eq!(d["queryOnly"], 1);
            assert_eq!(d["batchItems"][0]["threadId"], id);
            assert_eq!(d["batchItems"][0]["queryOnly"], true);
        } else {
            assert_eq!(r["results"][0]["threadId"], id);
            assert_eq!(r["results"][0]["queryOnly"], true);
        }
        assert!(full == fs::read(&journal).unwrap());
        assert!(before == files(&m.store));
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn default_trust_retry() {
    let tmp = temp();
    let (a, mut src, named, _) = Machine::new(&tmp.0.join("src"));
    let free = add(&mut src, 10, &a.root, &Value::Null);
    add(&mut src, 12, &a.root, &named);
    drop(src);
    a.confirm(&["backup"], "mask");
    let archive = files(&a.store);
    let (b, mut host, first, _) = Machine::new(&tmp.0.join("dst"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&first), b.root.to_str().unwrap()],
        "bind",
    );
    let (second, _, safe) = bind(&b, &mut host, 20);
    drop(host);
    private_dir(&b.root.join(".git"));
    let cfg = || fs::read(b.host.join("config.toml")).unwrap();
    let before = cfg();
    let restore = |path: &Path, code| {
        let map = format!("default={}", path.display());
        let args = ["restore", "--project", "default", "--map", &map];
        let q = b.run(&args, 1);
        b.run(
            &[&args[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
            code,
        )
    };
    let denied = restore(&b.root, 1);
    assert_eq!(denied["results"][0]["prepared"], false);
    assert!(text(&denied["results"][0]["error"]).contains("原生项目信任"));
    assert!(files_for_intent(&b.home).is_empty() && before == cfg());
    let ok = restore(&safe, 0);
    let row = &ok["results"][0];
    assert_eq!(row["threadId"], free);
    let id = &row["targetThreadId"];
    let read = rpc(
        &mut b.start(),
        2,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["projectId"], second);
    assert_eq!(read["thread"]["cwd"], json!(safe));
    let retry = b.confirm(&["restore", "--project", "default"], "restore");
    assert_eq!(retry["results"][0]["targetThreadId"], *id);
    assert!(before == cfg() && files(&a.store) == archive);
}
