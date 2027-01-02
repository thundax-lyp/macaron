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
pub(super) fn manifests(m: &Machine, report: &Value) -> Vec<Value> {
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
pub(super) fn owners(rows: &[Value], id: &Value) -> Vec<String> {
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

pub(super) fn current(m: &Machine) -> (u64, Value) {
    use macaron_runtime::storage::ObjectStore;
    let data = files(&m.store);
    let hint = data
        .values()
        .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
        .find(|v| v["name"].as_str().is_some_and(|n| n.starts_with("device:")))
        .unwrap();
    let store = macaron_adapters::PLATFORM.open(&m.store).unwrap();
    let head = store.read_ref(text(&hint["name"])).unwrap();
    let raw = store.get(&head.object).unwrap();
    assert_eq!(ObjectRef::seal(&raw).key(), head.object);
    (head.version, serde_json::from_slice(&raw).unwrap())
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
    use macaron_runtime::backup::formal::Selection;
    let hit = std::cell::Cell::new(false);
    let r = Selection {
        platform: macaron_adapters::PLATFORM,
        log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
        connection: None,
        home: &m.home,
        source: &m.host,
        key: macaron_runtime::setup::comparison_key,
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
    use macaron_runtime::storage::{Error, Key, ObjectStore};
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
    let local = macaron_adapters::PLATFORM.open(&m.store).unwrap();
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
    use macaron_runtime::storage::{Key, ObjectStore};
    let local = macaron_adapters::PLATFORM.open(&m.store).unwrap();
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
    if project_first {
        for name in ["peer1", "peer2"] {
            let (peer, _, _) = authorization::publish(&tmp.0.join(name), Some(&m.store));
            let id = authorization::list(&peer)["device"].clone();
            m.confirm(&["setup", "--authorize-device", text(&id)], "save");
        }
    }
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
            json!({"projectId":target,"archived":archived,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":50}),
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

#[path = "selection.rs"]
mod selection;

#[path = "movement.rs"]
mod movement;

#[path = "default_project.rs"]
mod default_project;

#[path = "archive.rs"]
mod archive;

#[path = "batch_retry.rs"]
mod batch_retry;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn quota_preserves_published_batch() {
    let tmp = temp();
    let (a, mut host, project, sync) = Machine::new(&tmp.0.join("quota"));
    let old = add(&mut host, 10, &a.root, &project);
    let args = ["backup", "--redaction", "original"];
    let config = a.home.join(".macaron");
    let setup: Value =
        serde_json::from_slice(&fs::read(config.join("setup.json")).unwrap()).unwrap();
    let limits = config.join(format!("limits-{}.json", text(&setup["dataset"])));
    let empty = files(&a.store);
    fs::write(&limits, r#"{"repositoryBytes":1}"#).unwrap();
    mode(&limits, 0o600);
    let token = answer(&a.run(&args, 1), 0, "original");
    let failed = a.run(&[args.as_slice(), &["--confirm", &token]].concat(), 1);
    assert!(text(&failed["error"]).contains("仓库写入后"));
    assert!(files(&a.store) == empty);
    fs::remove_file(&limits).unwrap();
    let saved = a.confirm(&args, "original");
    assert_eq!(
        saved["data"]["storageLimits"],
        json!({"fileBytes":null,"repositoryBytes":null,"availableBytes":null})
    );
    let original = manifests(&a, &saved);
    assert_eq!(owners(&original, &old), std::slice::from_ref(&sync));
    let head = current(&a);
    let export = |name: &str| {
        let path = tmp.0.join(name);
        let file = path.to_str().unwrap();
        a.confirm(
            &[
                "backup",
                "--thread",
                text(&old),
                "--snapshot",
                text(&original[0]["snapshot"]),
                "--output",
                file,
                "--redaction",
                "original",
            ],
            "original",
        );
        a.run(&["verify", "--source", file], 0);
        ObjectRef::seal(&fs::read(path).unwrap())
    };
    let digest = export("old");
    let before = files(&a.store);
    let next = add(&mut host, 20, &a.root, &project);
    for (rule, reason) in [
        (json!({"fileBytes":1}), "单文件"),
        (
            json!({"repositoryBytes":before.values().map(Vec::len).sum::<usize>()}),
            "仓库写入后",
        ),
    ] {
        fs::write(&limits, rule.to_string()).unwrap();
        mode(&limits, 0o600);
        let token = answer(&a.run(&args, 1), 0, "original");
        let r = a.run(&[args.as_slice(), &["--confirm", &token]].concat(), 1);
        let message = text(&r["error"]);
        assert!(
            message.contains(reason) && message.contains("重试"),
            "{message}"
        );
        assert_ne!(r["data"]["published"], true);
        assert_eq!(current(&a), head);
        assert_eq!(export(reason), digest);
        assert!(files(&a.store) == before);
        assert_eq!(manifests(&a, &saved), original);
    }
    fs::remove_file(&limits).unwrap();
    let latest = a.confirm(&args, "original");
    let rows = manifests(&a, &latest);
    for id in [old, next] {
        assert_eq!(owners(&rows, &id), std::slice::from_ref(&sync));
    }
    let prior = current(&a);
    rpc(
        &mut host,
        30,
        "project/delete",
        json!({"projectId":project}),
    );
    add(&mut host, 31, &a.root, &Value::Null);
    fs::write(&limits, r#"{"fileBytes":1}"#).unwrap();
    mode(&limits, 0o600);
    let gap = a.run(&args, 1);
    assert!(gap["data"]["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .any(|g| g["projectId"] == sync));
    let failed = a.run(
        &[
            args.as_slice(),
            &["--confirm", &answer(&gap, 0, "original")],
        ]
        .concat(),
        1,
    );
    assert!(text(&failed["error"]).contains("单文件"));
    assert_eq!(current(&a), prior);
    fs::remove_file(&limits).unwrap();
    let question = a.run(&args, 1);
    let retried = a.run(
        &[
            args.as_slice(),
            &["--confirm", &answer(&question, 0, "original")],
        ]
        .concat(),
        1,
    );
    assert_eq!(retried["data"]["published"], true);
    assert_eq!(current(&a).1["projects"][0], prior.1["projects"][0]);
    assert_eq!(manifests(&a, &saved), original);
}

use macaron_adapters::provider::Client;
