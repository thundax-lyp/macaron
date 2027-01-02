use super::authorization::*;
use super::*;
use macaron_app_server::local::data::Access;
use macaron_runtime::sync::sources::Policy;
use macaron_runtime::{
    backup,
    capture::{History, Project, Verification, SOURCES},
    identity::Device,
    review::Decision,
};
const METHOD: &str = "RestoreCandidates";
fn copy_objects(src: &Path, dst: &Path) {
    for (file, data) in files(src) {
        let path = dst.join(file.file_name().unwrap());
        if !path.exists() {
            fs::write(&path, data).unwrap();
            mode(&path, 0o600)
        }
    }
}
fn candidates(m: &Machine, args: &[&str], code: i32) -> Value {
    let before = macaron_state(config(m), false);
    let objects = files(&m.store);
    let command = ["restore", "--dry-run", "--candidates"];
    let r = m.run(&[&command[..], args].concat(), code);
    assert!(r.is_object() && r["schemaVersion"] == 1);
    assert!(r["data"].is_object() || r["error"].is_string());
    assert_eq!(r["success"], code == 0);
    assert!(before == macaron_state(config(m), false));
    assert!(objects == files(&m.store));
    assert!(!r.to_string().contains("QRY_SECRET"));
    assert!(r.get("confirmations").is_none());
    r["data"].clone()
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn versions() {
    let tmp = Temp(rpc_temp());
    let (a, s, p, x) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let policy = Policy::load(macaron_adapters::PLATFORM, &config(&a)).unwrap();
    let mut ids = vec![];
    let mut snaps = vec![];
    let mut receipt = vec![];
    for (i, word) in [
        "QRY_SECRET A",
        "QRY_SECRET B",
        "QRY_SECRET D",
        "QRY_SECRET B",
        "QRY_SECRET LARGE",
        "QRY_SECRET B",
        "password=QRY_SECRET",
    ]
    .into_iter()
    .enumerate()
    {
        let branch = tmp.0.join(format!("branch{i}"));
        private_dir(&branch);
        let identity = tmp.0.join(format!("identity{i}"));
        private_dir(&identity);
        let d = Device::initialize(macaron_adapters::PLATFORM.open(identity).unwrap()).unwrap();
        let native = &p;
        let root = &a.root;
        let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
        let large = (0..270).map(|n| format!("member-{n}")).collect::<Vec<_>>();
        let members = if i == 4 {
            large.iter().map(String::as_str).collect::<Vec<_>>()
        } else if i == 5 {
            vec!["a", "b", "omitted"]
        } else {
            vec!["a", "b"]
        };
        let mut sample=Project{metadata:json!({"id":native,"roots":[root]}), requested_sources:SOURCES,threads:members.iter().map(|id|{
 let word=if i==5 && *id=="b" {"password=QRY_SECRET"} else {word};
 let item=json!({"type":"userMessage","id":"u","content":[{"type":"text","text":word},{"type":"image","url":format!("data:image/png;base64,{png}")}]});
 History{raw_entries:None,verification:Verification::BidirectionalPages,archived:Some(false),metadata:json!({"id":id,"projectId":native,"cwd":root}),turns:vec![json!({"id":"t","status":"completed","items":[item]})],entries:vec![vec![json!({"turnId":"t","item":item})]]}
 }).collect()};
        if i == 5 {
            sample.threads[2].metadata["title"] = json!(42);
        }
        let req = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: d.source().id(),
                sync_id: &x,
                native_project: text(native),
                threads: &members,
            },
            device: &d,
            destination: "synthetic",
            comparison_key: &[17 + i as u8; 32],
            snapshot: Uuid::new_v4(),
            expected: None,
        };
        let version = backup::publish(
            macaron_adapters::PLATFORM,
            &mut macaron_adapters::PLATFORM.open(&branch).unwrap(),
            req,
            &sample,
            &mut Empty,
            |_| true,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap();
        // Low-level synthetic publications need the formal completion record.
        use macaron_runtime::{
            objects::ObjectRef,
            storage::{Key, ObjectStore},
        };
        let mut store = macaron_adapters::PLATFORM.open(&branch).unwrap();
        let hash = ObjectRef::seal(policy.dataset().as_bytes())
            .sha256
            .map(|b| format!("{b:02x}"))
            .concat();
        let name = format!("device:{}:{hash}", d.source().id());
        let head = store.read_ref(&name).unwrap();
        let catalog = ObjectRef::seal(&store.get(&head.object).unwrap());
        if i == 0 {
            let m: Value =
                serde_json::from_slice(&store.get(&version.manifest.key()).unwrap()).unwrap();
            let r: ObjectRef = serde_json::from_value(m["members"][0]["receipt"].clone()).unwrap();
            receipt = store.get(&r.key()).unwrap();
        }
        let snap = version.snapshot.clone();
        let marker =
            json!({"version":version,"generation":1,"catalog":catalog,"sync":x,"native":native});
        store
            .put(
                &Key::Named(format!("published-v1:{snap}")),
                &serde_json::to_vec(&marker).unwrap(),
            )
            .unwrap();
        copy_objects(&branch, &a.store);
        ids.push(d.source().id().to_string());
        snaps.push(snap);
    }
    let grant = |i: usize| {
        a.confirm(&["setup", "--authorize-device", &ids[i]], "save");
    };
    for i in 0..3 {
        grant(i)
    }
    let initial = candidates(&a, &[], 0);
    assert!(!initial.to_string().contains(&ids[3]));
    assert!(!initial.to_string().contains(&snaps[3]));
    let denied = |args: &[&str]| assert!(candidates(&a, args, 1).is_null());
    denied(&["--from", &ids[0], "--from", &ids[3]]);
    denied(&["--snapshot", &snaps[3]]);
    grant(3);
    let all = candidates(&a, &[], 0);
    let mut args = vec!["--project", x.as_str()];
    for i in [3, 2, 1, 0, 1] {
        args.extend(["--from", &ids[i]])
    }
    assert_eq!(all, candidates(&a, &args, 0));
    assert_eq!(all["complete"], true);
    let rows = all["projects"][0]["threads"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row["choiceRequired"], true);
        let versions = row["versions"].as_array().unwrap();
        assert_eq!(versions.len(), 3);
        for i in 0..4 {
            let matches = versions
                .iter()
                .filter(|v| {
                    v["locations"]
                        .as_array()
                        .unwrap()
                        .contains(&json!({"projectId":x,"source":ids[i],"snapshotId":snaps[i]}))
                })
                .collect::<Vec<_>>();
            assert_eq!(matches.len(), 1);
            assert_eq!(
                matches[0]["locations"].as_array().unwrap().len(),
                if i % 2 == 1 { 2 } else { 1 }
            );
        }
    }
    for access in [
        Access::Read,
        Access::Both,
        Access::Publish,
        Access::Sources,
        Access::SyncPreview,
        Access::Sync,
    ] {
        let mut old = wire(&a, &a.store, &x, access);
        assert!(old.call(METHOD, json!({})).is_null());
        old.finish();
    }
    let mut w = wire(&a, &a.store, &x, Access::RestoreCandidates);
    let before = macaron_state(config(&a), false);
    let objects = files(&a.store);
    assert_eq!(w.call(METHOD, json!({}))["data"], all);
    for bad in [
        json!({"project":"default"}),
        json!({"sourceDeviceIds":[]}),
        json!({"sourceDeviceIds":null}),
        json!({"sourceDeviceIds":[ids[0],Uuid::new_v4()]}),
        json!({"confirm":"yes"}),
    ] {
        assert_eq!(w.call(METHOD, bad), false);
    }
    assert!(before == macaron_state(config(&a), false));
    assert!(objects == files(&a.store));
    a.confirm(&["setup", "--exclude-device", &ids[3]], "save");
    assert_eq!(w.call(METHOD, json!({}))["data"], initial);
    denied(&["--from", &ids[3]]);
    let fixed = candidates(&a, &["--snapshot", &snaps[3]], 0);
    assert_eq!(fixed["snapshots"].as_array().unwrap().len(), 1);
    assert_eq!(fixed["snapshots"][0]["snapshotId"], snaps[3]);
    assert_eq!(w.call(METHOD, json!({"snapshot":snaps[3]}))["data"], fixed);
    assert_eq!(
        w.call(
            METHOD,
            json!({"snapshot":snaps[3],"sourceDeviceIds":[ids[0]]})
        ),
        false
    );
    a.confirm(&["setup", "--revoke-device", &ids[3]], "save");
    denied(&["--snapshot", &snaps[3]]);
    assert_eq!(w.call(METHOD, json!({"sourceDeviceIds":[ids[3]]})), false);
    assert_eq!(w.call(METHOD, json!({"snapshot":snaps[3]})), false);
    grant(5);
    grant(6);
    let before = macaron_state(config(&a), false);
    let masked = candidates(&a, &["--from", &ids[6]], 1);
    assert_eq!(masked["projects"][0]["threads"], json!([]));
    let skipped = masked["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 2);
    assert!(skipped.iter().all(|v| v["reason"] == "maskedOnly"));
    assert_eq!(
        w.call(METHOD, json!({"sourceDeviceIds":[ids[6]]}))["data"],
        masked
    );
    let mixed = candidates(
        &a,
        &["--from", &ids[5], "--from", &ids[1], "--from", &ids[0]],
        1,
    );
    assert_eq!(mixed["complete"], false);
    assert!(!mixed.to_string().contains("omitted"));
    assert_eq!(
        mixed["skipped"],
        json!([{"threadId":"b","reason":"maskedOnly","location":{"projectId":x,"source":ids[5],"snapshotId":snaps[5]}}])
    );
    let row = &mixed["projects"][0]["threads"][0];
    assert_eq!(row["threadId"], "a");
    assert_eq!(row["choiceRequired"], true);
    let versions = row["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    let same = versions
        .iter()
        .find(|v| v["locations"].as_array().unwrap().len() == 2)
        .unwrap();
    for i in [1, 5] {
        assert!(same["locations"]
            .as_array()
            .unwrap()
            .contains(&json!({"projectId":x,"source":ids[i],"snapshotId":snaps[i]})))
    }
    assert_eq!(
        w.call(METHOD, json!({"sourceDeviceIds":[ids[0],ids[1],ids[5]]}))["data"],
        mixed
    );
    assert!(before == macaron_state(config(&a), false));
    assert!(objects == files(&a.store));
    // Same partial snapshot must not establish equivalence for #91.
    use macaron_runtime::query::{search_snapshots, SearchSnapshot};
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let scope = backup::Scope {
        dataset: policy.dataset(),
        device: ids[5].parse().unwrap(),
        sync_id: &x,
        native_project: text(&p),
        threads: &["a", "b"],
    };
    let view =
        macaron_runtime::repository::published::Published::new(&store, scope, &["a", "b"], &|| {
            true
        });
    let history = search_snapshots(
        &macaron_runtime::query::Request {
            positional: &["QRY_SECRET"],
            options: &Default::default(),
            since: None,
            until: None,
        },
        &[SearchSnapshot {
            view: &view,
            snapshot: &snaps[5],
            epoch: Uuid::nil(),
        }],
    )
    .unwrap();
    assert_eq!(history["success"], false);
    assert_eq!(
        history["data"]["items"][0]["versions"][0]["equivalence"],
        "unknown"
    );
    grant(4);
    let large = candidates(&a, &["--from", &ids[4]], 0);
    assert!(large.to_string().len() > 65536);
    assert_eq!(w.call(METHOD, json!({"sourceDeviceIds":[ids[4]]})), false);
    let broken = objects
        .iter()
        .find(|(_, bytes)| **bytes == receipt)
        .unwrap()
        .0;
    fs::remove_file(broken).unwrap();
    let partial = candidates(&a, &["--from", &ids[0]], 1);
    assert_eq!(partial["complete"], false);
    assert_eq!(partial["skipped"][0]["reason"], "unreadable");
    assert_eq!(
        partial["projects"][0]["threads"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        w.call(METHOD, json!({"sourceDeviceIds":[ids[0]]}))["data"],
        partial
    );
    assert!(w.call("RestorePreview", json!({})).is_null());
    w.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn projects() {
    let tmp = Temp(rpc_temp());
    let (b, mut host, p, x) = Machine::new(&tmp.0.join("b"));
    let y = String::from("default");
    // Independent blank copies of the same Local dataset for batch writers.
    let peers = [tmp.0.join("cstore"), tmp.0.join("dstore")];
    for root in &peers {
        private_dir(root);
        copy_objects(&b.store, root);
    }
    let one = scope::add(&mut host, 10, &b.root, &p);
    let two = scope::add(&mut host, 20, &b.root, &Value::Null);
    drop(host);
    let backup = |m: &Machine, left: &str, right: &str| {
        let mut args = vec!["backup", "--redaction", "original"];
        for project in [left, right] {
            args.extend(["--project", project])
        }
        m.confirm(&args, "original")
    };
    let first = backup(&b, &x, &y);
    let bid = list(&b)["device"].clone();
    let (c, mut host, r, _) = Machine::new(&tmp.0.join("c"));
    let z = join(&c, &peers[0], &r);
    let three = scope::add(&mut host, 10, &c.root, &Value::Null);
    let four = scope::add(&mut host, 20, &c.root, &r);
    drop(host);
    backup(&c, &y, &z);
    let cid = list(&c)["device"].clone();
    let (d, last, five) = publish(&tmp.0.join("d"), Some(&peers[1]));
    for root in &peers {
        copy_objects(root, &b.store);
    }
    let did = list(&d)["device"].clone();
    let (mut a, host, _, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    a.configure(&b.store);
    a.store = b.store.clone();
    let mut grant = vec!["setup"];
    for id in [&bid, &cid, &did] {
        grant.extend(["--authorize-device", text(id)])
    }
    a.confirm(&grant, "save");
    let all = candidates(&a, &[], 0);
    let projects = all["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 4);
    for (project, expected) in [
        (&x, vec![one]),
        (&y, vec![two, three]),
        (&z, vec![four]),
        (&last, vec![five]),
    ] {
        let rows = projects
            .iter()
            .find(|v| v["projectId"] == *project)
            .unwrap()["threads"]
            .as_array()
            .unwrap();
        assert_eq!(rows.len(), expected.len());
        for id in expected {
            assert!(rows.iter().any(|row| row["threadId"] == id))
        }
    }
    let mut args = vec!["--project", y.as_str()];
    for id in [&cid, &bid, &cid] {
        args.extend(["--from", text(id)])
    }
    let limited = candidates(&a, &args, 0);
    assert_eq!(limited["projects"].as_array().unwrap().len(), 1);
    assert_eq!(
        limited["projects"][0]["threads"].as_array().unwrap().len(),
        2
    );
    let batch = candidates(&a, &["--snapshot", text(&first["data"]["batchId"])], 0);
    assert_eq!(batch["projects"].as_array().unwrap().len(), 2);
    assert!(batch["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .all(|v| v["source"] == bid));
    let before = files(&b.store);
    let (path, _) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(text(&did))
        })
        .unwrap();
    fs::remove_file(path).unwrap();
    assert!(candidates(&a, &[], 1).is_null());
    assert_eq!(
        candidates(
            &a,
            &["--project", &y, "--from", text(&bid), "--from", text(&cid)],
            0
        ),
        limited
    );
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn partial_batch() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, x) = Machine::new(&tmp.0.join("partial"));
    let good = scope::add(&mut host, 10, &m.root, &p);
    let (missing, y, _) = scope::bind(&m, &mut host, 20);
    rpc(
        &mut host,
        21,
        "project/delete",
        json!({"projectId":missing}),
    );
    drop(host);
    let mut args = vec!["backup", "--redaction", "original"];
    let confirm = answer(&m.run(&args, 1), 0, "original");
    args.extend(["--confirm", &confirm]);
    let saved = m.run(&args, 1);
    assert_eq!(saved["data"]["published"], true);
    assert!(saved["data"]["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["projectId"] == y));
    let batch = text(&saved["data"]["batchId"]);
    let preview = candidates(&m, &["--snapshot", batch], 1);
    assert_eq!(preview["complete"], false);
    assert_eq!(preview["projects"].as_array().unwrap().len(), 1);
    assert_eq!(preview["projects"][0]["projectId"], x);
    assert_eq!(preview["projects"][0]["threads"][0]["threadId"], good);
    let pin = text(&preview["snapshots"][0]["snapshotId"]);
    assert_eq!(candidates(&m, &["--snapshot", pin], 0)["complete"], true);
    let before = macaron_state(config(&m), false);
    let objects = files(&m.store);
    let mut w = wire(&m, &m.store, &x, Access::RestoreCandidates);
    let result = w.call(METHOD, json!({"snapshot":batch}));
    assert_eq!(result["success"], false);
    assert_eq!(result["data"], preview);
    w.finish();
    assert!(before == macaron_state(config(&m), false));
    assert!(objects == files(&m.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn missing_companion() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, x) = Machine::new(&tmp.0.join("pair"));
    let mut ids = [10, 20].map(|n| scope::add(&mut host, n, &m.root, &p));
    ids.sort_by_key(Value::to_string);
    drop(host);
    m.confirm(
        &["backup", "--project", &x, "--redaction", "original"],
        "original",
    );
    let old = candidates(&m, &[], 0)["snapshots"][0]["snapshotId"].clone();
    let mask = m.confirm(&["backup", "--project", &x], "mask");
    let latest = &mask["data"]["snapshotId"];
    assert_ne!(old, *latest);
    assert_eq!(candidates(&m, &[], 0)["snapshots"][0]["snapshotId"], old);
    let stored = files(&m.store);
    let manifest = stored
        .values()
        .filter_map(|raw| serde_json::from_slice::<Value>(raw).ok())
        .find(|v| v["snapshot"] == old && v["members"].is_array())
        .unwrap();
    let seal: ObjectRef =
        serde_json::from_value(manifest["members"][0]["receipt"].clone()).unwrap();
    let receipt = stored
        .iter()
        .find(|(_, v)| ObjectRef::seal(v) == seal)
        .unwrap()
        .0;
    let (path, _) = stored
        .iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw)
                .is_ok_and(|v| v["generation"] == 1 && v["version"]["snapshot"] == old)
        })
        .unwrap();
    for missing in [receipt, path] {
        fs::remove_file(missing).unwrap();
        let result = candidates(&m, &[], 0);
        let pins = result["snapshots"].as_array().unwrap();
        let rows = result["projects"][0]["threads"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(result["skipped"], json!([]));
        assert_eq!(pins.len(), if missing == receipt { 2 } else { 1 });
        for (i, row) in rows.iter().enumerate() {
            let expected = if missing == receipt && i == 1 {
                &old
            } else {
                latest
            };
            let pin = pins.iter().find(|v| v["snapshotId"] == *expected).unwrap();
            assert_eq!(
                *row,
                json!({"threadId":ids[i],"choiceRequired":false,"versions":[{"locations":[pin]}]})
            );
        }
        assert_eq!(result["complete"], true);
        let fixed = candidates(&m, &["--snapshot", text(&old)], 1);
        if missing == receipt {
            assert_eq!(fixed["skipped"][0]["reason"], "unreadable");
            assert_eq!(fixed["complete"], false)
        } else {
            assert!(fixed.is_null())
        }
        let before = macaron_state(config(&m), false);
        let objects = files(&m.store);
        let mut w = wire(&m, &m.store, &x, Access::RestoreCandidates);
        assert_eq!(w.call(METHOD, json!({}))["data"], result);
        let rpc = w.call(METHOD, json!({"snapshot":old}));
        if missing == receipt {
            assert_eq!(rpc["data"], fixed)
        } else {
            assert_eq!(rpc, false)
        }
        w.finish();
        assert!(before == macaron_state(config(&m), false));
        assert!(objects == files(&m.store));
        fs::write(missing, &stored[missing]).unwrap();
        mode(missing, 0o600);
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn same_version_restore() {
    same_version(false, Scenario::Same)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn same_version_sync() {
    same_version(true, Scenario::Same)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn single_source_with_unrelated_project() {
    same_version(false, Scenario::Single)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn primary_restore() {
    same_version(false, Scenario::Primary)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn primary_sync() {
    same_version(true, Scenario::Primary)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn interrupted_primary_restore() {
    same_version(false, Scenario::Interrupted)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn interrupted_primary_sync() {
    same_version(true, Scenario::Interrupted)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn changed_target_restore() {
    same_version(false, Scenario::Occupied)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn changed_target_sync() {
    same_version(true, Scenario::Occupied)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn independent_restore() {
    same_version(false, Scenario::Independent)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn independent_sync() {
    same_version(true, Scenario::Independent)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn two_choices_restore() {
    same_version(false, Scenario::TwoChoices)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn two_choices_sync() {
    same_version(true, Scenario::TwoChoices)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn together_restore() {
    for order in [true, false] {
        same_version(false, Scenario::Together(order))
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn together_sync() {
    for order in [true, false] {
        same_version(true, Scenario::Together(order))
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn together_shorthand_restore() {
    for order in [true, false] {
        same_version(false, Scenario::Short(order))
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn pending_adoption_sync() {
    same_version(true, Scenario::Pending)
}
enum Scenario {
    Pending,
    Short(bool),
    Together(bool),
    TwoChoices,
    Independent,
    Same,
    Single,
    Primary,
    Interrupted,
    Occupied,
}
pub(super) fn unattended(machine: &Machine, cmd: &[&str]) -> Value {
    let report = unattended_exit(machine, cmd, 1);
    assert_eq!(report["data"]["baselineAdvanced"], false);
    report
}
pub(super) fn unattended_exit(machine: &Machine, cmd: &[&str], code: i32) -> Value {
    use std::{
        process::Stdio,
        time::{Duration, Instant},
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = machine.command("/usr/bin/sandbox-exec");
        c.args([
            "-p",
            r#"(version 1)(allow default)(deny process-exec (literal "/usr/bin/open"))"#,
        ])
        .arg(binary());
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut command = machine.command(binary());
    let mut child = command
        .args(cmd)
        .args(["--non-interactive", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("unattended sync timed out");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty());
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["schemaVersion"], 1);
    assert_eq!(report["success"], code == 0);
    assert!(report.get("confirmations").is_none());
    report
}
fn same_version(sync: bool, scenario: Scenario) {
    let pending = matches!(scenario, Scenario::Pending);
    let dual = pending || matches!(scenario, Scenario::TwoChoices);
    let together = matches!(scenario, Scenario::Together(_) | Scenario::Short(_));
    let independent = together || dual || matches!(scenario, Scenario::Independent);
    let mut common = Uuid::new_v4().to_string();
    let single = matches!(scenario, Scenario::Single);
    let mixed = matches!(scenario, Scenario::Interrupted);
    let choose = !matches!(scenario, Scenario::Same | Scenario::Single);
    let tmp = Temp(rpc_temp());
    let (a, s, p, local) = Machine::new(&tmp.0.join("target"));
    drop(s);
    let policy = Policy::load(macaron_adapters::PLATFORM, &config(&a)).unwrap();
    let x = Uuid::new_v4().to_string();
    let mut thread = Uuid::new_v4().to_string();
    if let Scenario::Together(first) | Scenario::Short(first) = scenario {
        if (thread < common) != first {
            std::mem::swap(&mut thread, &mut common)
        }
    }
    let turn_id = Uuid::new_v4().to_string();
    let mut updates = std::collections::BTreeMap::new();
    let mut snapshots = vec![];
    let mut ids = vec![];
    for (i, word) in ["B1", "B1", "A1", "A1", "unrelated", "D1", "B1", "B1", "Z1"]
        .into_iter()
        .enumerate()
    {
        let branch = tmp.0.join(format!("b{i}"));
        private_dir(&branch);
        let x = if i == 4 {
            Uuid::new_v4().to_string()
        } else {
            x.clone()
        };
        let device = if i == 3 {
            usize::from(ids[1] > ids[0])
        } else {
            i
        };
        let identity = tmp.0.join(format!("d{device}"));
        let d = if i == 3 {
            Device::open(macaron_adapters::PLATFORM.open(identity).unwrap()).unwrap()
        } else {
            private_dir(&identity);
            Device::initialize(macaron_adapters::PLATFORM.open(identity).unwrap()).unwrap()
        };
        let native = &p;
        let remote = tmp.0.join(format!("remote-{i}"));
        let root = if mixed && matches!(i, 2 | 5) {
            &remote
        } else {
            &a.root
        };
        // The alternate must not coalesce with the selected A1 during recovery.
        let word = if mixed && i == 3 { "ALT" } else { word };
        let mut members = vec![thread.as_str()];
        let item = json!({"type":"userMessage","id":"u","content":[{"type":"text","text":word,"text_elements":[]}]});
        let reply =
            json!({"type":"agentMessage","id":"a","text":"fixture reply","phase":"final_answer"});
        let mut sample = Project {
            metadata: json!({"id":native,"name":"fixture","roots":[root]}),
            requested_sources: SOURCES,
            threads: vec![History {
                raw_entries: None,
                verification: Verification::BidirectionalPages,
                archived: Some(false),
                metadata: json!({"id":thread,"projectId":native,"cwd":root}),
                turns: vec![json!({"id":turn_id,"status":"completed","items":[item,reply]})],
                entries: vec![vec![
                    json!({"turnId":turn_id,"item":item}),
                    json!({"turnId":turn_id,"item":reply}),
                ]],
            }],
        };
        if independent {
            members.push(&common);
            let mut shared = item.clone();
            shared["content"][0]["text"] = if dual && i == 2 {
                json!("OTHER")
            } else {
                json!("COMMON")
            };
            sample.threads.push(History {
                raw_entries: None,
                verification: Verification::BidirectionalPages,
                archived: Some(false),
                metadata: json!({"id":common,"projectId":native,"cwd":root}),
                turns: vec![json!({"id":turn_id,"status":"completed","items":[shared,reply]})],
                entries: vec![vec![
                    json!({"turnId":turn_id,"item":shared}),
                    json!({"turnId":turn_id,"item":reply}),
                ]],
            });
        }
        if i == 6 {
            sample.metadata["name"] = json!("different");
        }
        if i == 7 {
            let h = &mut sample.threads[0];
            let next = Uuid::new_v4().to_string();
            h.turns
                .push(json!({"id":next,"status":"completed","items":[item,reply]}));
            h.entries.push(vec![
                json!({"turnId":next,"item":item}),
                json!({"turnId":next,"item":reply}),
            ]);
        }
        if i == 8 {
            sample.threads[0].turns[0]["status"] = json!("interrupted");
        }
        let change = matches!(scenario, Scenario::Independent) && matches!(i, 0 | 2);
        let mut prior = files(&branch);
        for generation in 1..=if change { 3 } else { 1 } {
            if generation > 1 {
                let h = &mut sample.threads[3 - generation as usize];
                h.entries[0][0]["item"]["content"][0]["text"] = json!("NEW");
                h.turns[0]["items"][0] = h.entries[0][0]["item"].clone();
            }
            let req = backup::Request {
                scope: backup::Scope {
                    dataset: policy.dataset(),
                    device: d.source().id(),
                    sync_id: &x,
                    native_project: text(native),
                    threads: &members,
                },
                device: &d,
                destination: "synthetic",
                comparison_key: &[17 + i as u8; 32],
                snapshot: Uuid::new_v4(),
                expected: (generation > 1).then_some(generation - 1),
            };
            let version = backup::publish(
                macaron_adapters::PLATFORM,
                &mut macaron_adapters::PLATFORM.open(&branch).unwrap(),
                req,
                &sample,
                &mut Empty,
                |_| true,
                |_| Decision::Confirm,
            )
            .unwrap()
            .version
            .unwrap();
            // Low-level synthetic publications need the formal completion record.
            use macaron_runtime::{
                objects::ObjectRef,
                storage::{Key, ObjectStore},
            };
            let mut store = macaron_adapters::PLATFORM.open(&branch).unwrap();
            let hash = ObjectRef::seal(policy.dataset().as_bytes())
                .sha256
                .map(|b| format!("{b:02x}"))
                .concat();
            let name = format!("device:{}:{hash}", d.source().id());
            let head = store.read_ref(&name).unwrap();
            let catalog = ObjectRef::seal(&store.get(&head.object).unwrap());
            let snap = version.snapshot.clone();
            if generation == 1 {
                snapshots.push(snap.clone());
            }
            let marker = json!({"version":version,"generation":generation,"catalog":catalog,"sync":x,"native":native});
            store
                .put(
                    &Key::Named(format!("published-v1:{snap}")),
                    &serde_json::to_vec(&marker).unwrap(),
                )
                .unwrap();
            if !single || i == 0 || i == 4 {
                copy_objects(&branch, &a.store);
            }
            if change {
                let next = files(&branch);
                if generation > 1 {
                    let changed = next
                        .iter()
                        .filter(|(p, b)| prior.get(*p).is_some_and(|v| v != *b))
                        .map(|(p, b)| (a.store.join(p.file_name().unwrap()), b.clone()))
                        .collect::<Vec<_>>();
                    assert_eq!(changed.len(), 1);
                    updates.insert((i, generation), changed);
                }
                prior = next;
            }
        }
        ids.push(d.source().id().to_string());
    }
    let authorize = |i: usize| {
        a.confirm(&["setup", "--authorize-device", &ids[i]], "save");
        if sync {
            a.confirm(&["init", "--project", &local], "initialize");
        }
    };
    let revoke = |i: usize| {
        a.confirm(&["setup", "--revoke-device", &ids[i]], "save");
    };
    let root = a.root.to_str().unwrap();
    let short = format!("{x}={root}");
    let cmd = if sync {
        vec!["sync", "--project", &local]
    } else if matches!(scenario, Scenario::Short(_)) {
        vec!["restore", "--project", &x, "--map", &short]
    } else {
        vec!["restore", "--project", &x, "--map", &x, root, root]
    };
    if independent {
        authorize(0);
        authorize(2);
        let status = |source: Option<usize>| {
            if !sync || dual || together {
                return;
            }
            let r = a.run(&["status", "--offline"], 0);
            let data = &r["data"];
            if let Some(i) = source {
                assert_eq!(data["remoteScope"], json!({"device":ids[i],"project":x}));
                assert_eq!(data["remoteVersion"], snapshots[i]);
                assert_eq!(data["threads"]["total"], 2);
                assert!(data["threads"]["synced"].is_null());
                assert_eq!(data["threads"]["unverified"], 2);
                let rows = super::initial::recount(&a);
                assert_eq!(rows.len(), 2);
                for t in [&thread, &common] {
                    assert_eq!(rows[t]["unverified"], true);
                }
            } else {
                assert!(data["remoteScope"].is_null() && data["remoteVersion"].is_null())
            }
            assert!(super::initial::common_rows(&a).is_empty());
        };
        if !sync && dual {
            let dry = a.run(&[cmd.as_slice(), &["--dry-run"]].concat(), 0);
            let rows = dry["results"].as_array().unwrap();
            let mut expected = [&thread, &common];
            expected.sort();
            assert_eq!(rows.len(), 2);
            for (row, id) in rows.iter().zip(expected) {
                assert_eq!(row["threadId"], *id);
                assert_eq!(row["decision"], "choiceRequired");
                assert_eq!(row["versions"].as_array().unwrap().len(), 2);
            }
        }
        if !sync && !dual {
            let before = macaron_state(config(&a), false);
            let missing = a.run(&["restore", "--project", &x, "--dry-run"], 1);
            assert_eq!(missing["data"]["mappingRequired"], true, "{missing}");
            let dry = a.run(&[cmd.as_slice(), &["--dry-run"]].concat(), 0);
            let data = &dry["data"];
            assert_eq!(data["preview"], true);
            assert_eq!(data["projects"], 1);
            assert_eq!(data["threads"], 2);
            assert_eq!(data["projectId"], x);
            assert!(data["sourceDevice"].is_string() && data["snapshotId"].is_string());
            assert_eq!(data["mappings"][root], root);
            assert_eq!(data["targetRoots"], json!([root]));
            assert_eq!(data["actions"], 1);
            assert!(dry.get("confirmations").is_none());
            assert!(dry["results"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["threadId"] == thread
                    && r["decision"] == "choiceRequired"
                    && r["versions"].as_array().unwrap().len() == 2));
            assert_eq!(before, macaron_state(config(&a), false));
        }
        let automatic = sync && matches!(scenario, Scenario::Independent);
        if automatic {
            let before = macaron_state(config(&a), false);
            let store = files(&a.store);
            let r = unattended(&a, &cmd);
            let items = r["data"]["pending"].as_array().unwrap();
            assert_eq!(items.len(), 2);
            assert!(items
                .iter()
                .all(|i| i["decision"] == "deferred" && i["next"] == "sync"));
            assert!(items
                .iter()
                .any(|i| i["threadId"] == thread && i["subject"] == "primary"));
            assert!(items.iter().any(|i| i["threadId"] == common));
            assert_eq!(before, macaron_state(config(&a), false));
            assert!(store == files(&a.store));
            status(None);
        }
        let preview = a.run(&cmd, 1);
        status(None);
        let prompts = preview["confirmations"]
            .as_array()
            .unwrap_or_else(|| panic!("{preview}"));
        assert_eq!(prompts.len(), 2);
        let primary = prompts
            .iter()
            .position(|q| q["threadId"] == thread && q["subject"] == "primary")
            .unwrap();
        let unique = 1 - primary;
        assert_eq!(prompts[unique]["threadId"], common);
        let run = |args: &[&str]| a.run(&[cmd.as_slice(), args].concat(), 1);
        let defer = answer(&preview, primary, "defer");
        let choose_source = |i: usize, source: usize| {
            let opt = prompts[i]["options"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["locations"][0]["source"] == ids[source])
                .unwrap();
            answer(&preview, i, text(&opt["value"]))
        };
        let receive = if dual {
            assert_eq!(prompts[unique]["subject"], "primary");
            choose_source(unique, 0)
        } else {
            answer(&preview, unique, "restore")
        };
        let before = macaron_state(config(&a), false);
        run(&["--confirm", &defer]);
        status(None);
        assert_eq!(before, macaron_state(config(&a), false));
        let representative = if ids[0] < ids[2] { 0 } else { 2 };
        let r = if together {
            let picked = choose_source(primary, representative);
            a.run(
                &[
                    cmd.as_slice(),
                    &["--confirm", &picked, "--confirm", &receive],
                ]
                .concat(),
                i32::from(sync),
            )
        } else if pending {
            let picked = choose_source(primary, 2);
            let first = run(&["--confirm", &picked]);
            let dir = config(&a);
            let find = |ext: &str| {
                fs::read_dir(&dir)
                    .unwrap()
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| p.extension().is_some_and(|v| v == ext))
                    .unwrap()
            };
            let adopted = find("intent").with_extension("");
            let receipt = fs::read(&adopted).unwrap();
            let id = serde_json::from_slice::<Value>(&receipt).unwrap()["target"].clone();
            assert!(
                id.is_string() && first.to_string().contains(text(&id)) && find("ready").is_file()
            );
            // Reopen exactly the ready-without-adoption state.
            fs::rename(&adopted, tmp.0.join("held-adoption")).unwrap();
            let inspect = || {
                let mut host = a.start();
                let page = rpc(
                    &mut host,
                    41,
                    "thread/list",
                    json!({"projectId":p,"modelProviders":[],"sourceKinds":SOURCES,"limit":40}),
                );
                assert!(page["nextCursor"].is_null());
                // The server omits prepared zero-turn targets from thread/list.
                assert_eq!(page["data"], json!([]));
                assert_eq!(
                    fs::read_dir(&dir)
                        .unwrap()
                        .flatten()
                        .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
                        .count(),
                    1
                );
                assert_eq!(
                    serde_json::from_slice::<Value>(&fs::read(find("created")).unwrap()).unwrap(),
                    id
                );
                let t = rpc(
                    &mut host,
                    42,
                    "thread/read",
                    json!({"threadId":id,"includeTurns":true}),
                );
                assert_eq!(t["thread"]["turns"], json!([]));
            };
            inspect();
            let state = macaron_state(dir.clone(), false);
            let store = files(&a.store);
            let observation = || {
                let mut data = a.run(&["status", "--offline"], 0)["data"].clone();
                data.as_object_mut().unwrap().remove("checkedAt");
                data
            };
            let observed = observation();
            let unknown = format!("{}=restore", "0".repeat(64));
            for stale in [&unknown, &picked] {
                run(&["--confirm", &receive, "--confirm", stale]);
                assert!(!adopted.exists());
                assert_eq!(macaron_state(dir.clone(), false), state);
                assert!(files(&a.store) == store);
                assert_eq!(observation(), observed);
                inspect();
            }
            let mut written = None;
            let mut adopted_observation = None;
            for _ in 0..2 {
                let recovered = run(&[]);
                assert!(
                    recovered["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["threadId"] == thread
                            && r["targetThreadId"] == id
                            && r["decision"] == "unchangedVerified"),
                    "{recovered}"
                );
                assert_eq!(recovered["confirmations"].as_array().unwrap().len(), 1);
                assert_eq!(recovered["confirmations"][0]["threadId"], common);
                assert_eq!(fs::read(&adopted).unwrap(), receipt);
                let stamp = fs::metadata(&adopted).unwrap().modified().unwrap();
                assert_eq!(*written.get_or_insert(stamp), stamp);
                let current = observation();
                assert!(current["observationId"].is_string());
                assert_ne!(current["observationId"], observed["observationId"]);
                let saved = adopted_observation.get_or_insert(current.clone());
                assert_eq!(current["observationId"], saved["observationId"]);
                assert_eq!(current["remoteObservedAt"], saved["remoteObservedAt"]);
                inspect();
            }
            let r = run(&["--confirm", &receive]);
            assert_eq!(fs::read(&adopted).unwrap(), receipt);
            r
        } else if dual {
            let picked = choose_source(primary, 2);
            let wrong = answer(&preview, unique, picked.split_once('=').unwrap().1);
            run(&["--confirm", &picked, "--confirm", &wrong]);
            assert_eq!(before, macaron_state(config(&a), false));
            a.run(
                &[
                    cmd.as_slice(),
                    &["--confirm", &receive, "--confirm", &picked],
                ]
                .concat(),
                i32::from(sync),
            )
        } else {
            let args = ["--confirm", defer.as_str(), "--confirm", receive.as_str()];
            if sync {
                let out = a.command(binary()).args(&cmd).args(args).output().unwrap();
                assert_eq!(out.status.code(), Some(1));
                let rows = String::from_utf8(out.stdout)
                    .unwrap()
                    .lines()
                    .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                    .filter(|r| r["threadId"].is_string())
                    .collect::<Vec<_>>();
                assert_eq!(rows.len(), 2);
                assert!(rows
                    .iter()
                    .any(|r| r["threadId"] == thread && r["decision"] == "deferred"));
                assert!(rows.iter().any(|r| r["threadId"] == common
                    && r["prepared"] == true
                    && r["targetThreadId"].is_string()));
                json!({"results":rows})
            } else {
                run(&args)
            }
        };
        let target = |r: &Value, t: &str| {
            r["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["threadId"] == t)
                .unwrap()["targetThreadId"]
                .clone()
        };
        let shared = target(&r, &common);
        assert!(shared.is_string(), "{r}");
        if !dual && !together {
            assert!(target(&r, &thread).is_null());
        }
        let created = || {
            fs::read_dir(config(&a))
                .unwrap()
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
                .count()
        };
        let selected = if together {
            representative
        } else if dual || ids[0] < ids[2] {
            2
        } else {
            0
        };
        let adopted =
            if dual || together {
                r
            } else {
                assert_eq!(created(), 1);
                status(Some(representative));
                if automatic {
                    let store = files(&a.store);
                    let r = unattended(&a, &cmd);
                    let items = r["data"]["pending"].as_array().unwrap();
                    assert_eq!(items.len(), 1);
                    assert_eq!(items[0]["threadId"], thread);
                    assert_eq!(items[0]["decision"], "deferred");
                    assert_eq!(target(&r, &common), shared);
                    assert!(r["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|row| row["threadId"] == common
                            && row["decision"] == "unchangedVerified"));
                    assert!(target(&r, &thread).is_null());
                    assert_eq!(created(), 1);
                    assert!(store == files(&a.store));
                    status(Some(representative));
                }
                let r = a.run(&cmd, 1);
                let qs = r["confirmations"].as_array().unwrap();
                let pos = qs
                    .iter()
                    .position(|q| q["subject"] == "primary" && q["threadId"] == thread)
                    .unwrap();

                let option = qs[pos]["options"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|o| o["locations"][0]["source"] == ids[selected])
                    .unwrap();
                let token = answer(&r, pos, text(&option["value"]));
                a.run(&[cmd.as_slice(), &["--confirm", &token]].concat(), 1)
            };
        let chosen = target(&adopted, &thread);
        assert!(chosen.is_string() && chosen != shared, "{adopted}");
        assert_eq!(created(), 2);
        status(Some(selected));
        let retry = a.run(&cmd, 1);
        status(Some(selected));
        assert!(!retry.to_string().contains("\"primary\""));
        let verified = if sync {
            retry
        } else {
            let answers = [answer(&retry, 0, "restore"), answer(&retry, 1, "restore")];
            a.run(
                &[
                    cmd.as_slice(),
                    &["--confirm", &answers[0], "--confirm", &answers[1]],
                ]
                .concat(),
                0,
            )
        };
        assert_eq!(target(&verified, &thread), chosen);
        assert_eq!(target(&verified, &common), shared);
        assert_eq!(created(), 2);
        if !updates.is_empty() {
            for generation in [2, 3] {
                for (path, data) in &updates[&(selected, generation)] {
                    fs::write(path, data).unwrap();
                }
                let mut r = run(&[]);
                if generation == 2 {
                    if !sync {
                        let qs = r["confirmations"]
                            .as_array()
                            .unwrap_or_else(|| panic!("{r}"));
                        let pos = qs
                            .iter()
                            .position(|q| q["threadId"] == thread && q["subject"] != "primary")
                            .unwrap_or_else(|| panic!("{r}"));
                        r = run(&["--confirm", &answer(&r, pos, "restore")]);
                    }
                    assert_eq!(target(&r, &thread), chosen, "{r}");
                } else {
                    assert!(target(&r, &thread).is_null(), "{r}");
                    assert!(!r["confirmations"]
                        .as_array()
                        .is_some_and(|qs| qs.iter().any(|q| q["threadId"] == thread)));
                }
                assert_eq!(created(), 2);
            }
        }
        for (id, word) in [
            (&shared, "COMMON"),
            (&chosen, if selected == 2 { "A1" } else { "B1" }),
        ] {
            let mut host = a.start();
            let row = rpc(
                &mut host,
                42,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            assert_eq!(row["thread"]["projectId"], p);
            let (tx, rx) = std::sync::mpsc::channel();
            rpc(
                &mut host,
                43,
                "thread/resume",
                json!({"threadId":id,"cwd":a.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(false,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
            );
            turn(&mut host, 44, id, "CONTINUE");
            drop(host);
            let input =
                rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()["input"].to_string();
            for w in ["A1", "B1", "COMMON", "OTHER"] {
                assert_eq!(
                    input.matches(&format!("\"{w}\"")).count(),
                    usize::from(w == word)
                );
            }
        }
        let mut host = a.start();
        let page = rpc(
            &mut host,
            350,
            "thread/list",
            json!({"projectId":p,"modelProviders":[],"sourceKinds":SOURCES,"limit":40}),
        );
        assert!(page["nextCursor"].is_null());
        assert_eq!(page["data"].as_array().unwrap().len(), 2);
        return;
    }
    if single {
        let mut host = a.start();
        let existing = scope::add(&mut host, 10, &a.root, &p);
        drop(host);
        authorize(0);
        authorize(4);
        let result = a.confirm(&cmd, "restore");
        let target = &result["results"][0]["targetThreadId"];
        assert!(target.is_string() && *target != existing);
        let mut host = a.start();
        for id in [&existing, target] {
            let row = rpc(
                &mut host,
                50,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            assert_eq!(row["thread"]["projectId"], p);
            assert_eq!(
                row["thread"]["turns"].as_array().unwrap().is_empty(),
                id == target
            );
        }
        return;
    }
    let read = || {
        let mut host = a.start();
        let page = rpc(
            &mut host,
            350,
            "thread/list",
            json!({"projectId":p,"modelProviders":[],"sourceKinds":SOURCES,"limit":40}),
        );
        assert!(page["nextCursor"].is_null());
        let rows = page["data"].as_array().unwrap();
        if rows.is_empty() {
            return None;
        }
        assert_eq!(rows.len(), 1);
        let id = &rows[0]["id"];
        let history = rpc(
            &mut host,
            351,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert!(history["thread"]["turns"].to_string().contains("CONTINUE"));
        Some(id.clone())
    };
    authorize(0);
    authorize(1);
    let permit = || {
        let q = a.run(&cmd, 1);
        assert_eq!(q["results"][0]["decision"], "prepare");
        answer(&q, 0, "restore")
    };
    let apply = |token: &str, code| a.run(&[cmd.as_slice(), &["--confirm", token]].concat(), code);
    // Replace only the non-representative ref with a valid alternate head.
    // The policy and the chosen B1 snapshot stay unchanged.
    let alternate = files(&tmp.0.join("b3"))
        .into_iter()
        .find(|(path, _)| {
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("ref-")
        })
        .unwrap();
    let path = a.store.join(alternate.0.file_name().unwrap());
    let original = fs::read(&path).unwrap();
    let no_write = || {
        assert!(!fs::read_dir(config(&a)).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|s| s == "created")));
        assert_eq!(read(), None);
    };
    let old = permit();
    fs::write(&path, &alternate.1).unwrap();
    let refused = apply(&old, 1);
    assert_eq!(refused["data"]["reason"], "primaryRequired");
    no_write();
    fs::write(&path, &original).unwrap();
    let mut expected = "B1";
    let token = if choose {
        for i in [6, 7, 8] {
            authorize(i);
            let r = a.run(&cmd, 1);
            assert_eq!(r["data"]["reason"], "ambiguousSources", "{i} {r}");
            assert!(r.get("confirmations").is_none());
            no_write();
            revoke(i);
        }
        authorize(2);
        authorize(5);
        let ask = || {
            let r = a.run(&cmd, 1);
            assert_eq!(r["confirmations"].as_array().map(Vec::len), Some(1), "{r}");
            let q = &r["confirmations"][0];
            assert_eq!(q["subject"], "primary");
            let options = q["options"].as_array().unwrap();
            assert_eq!(options.len(), 4);
            let b = options
                .iter()
                .find(|o| {
                    o["locations"].as_array().is_some_and(|l| {
                        l.len() == 2
                            && l.iter()
                                .all(|p| p["source"] == ids[0] || p["source"] == ids[1])
                    })
                })
                .unwrap();
            answer(&r, 0, text(&b["value"]))
        };
        let before = macaron_state(config(&a), false);
        let objects = files(&a.store);
        let old = ask();
        if matches!(scenario, Scenario::Occupied) {
            let existing = scope::add(&mut a.start(), 10, &a.root, &p);
            let inspect = || {
                let mut host = a.start();
                for archived in [false, true] {
                    let page = rpc(
                        &mut host,
                        30 + u64::from(archived),
                        "thread/list",
                        json!({"projectId":p,"archived":archived,"modelProviders":[],"sourceKinds":SOURCES,"limit":40}),
                    );
                    assert!(page["nextCursor"].is_null());
                    let rows = page["data"].as_array().unwrap();
                    assert_eq!(rows.len(), usize::from(!archived));
                    if !archived {
                        assert_eq!(rows[0]["id"], existing)
                    }
                }
                let turns = rpc(
                    &mut host,
                    32,
                    "thread/read",
                    json!({"threadId":existing,"includeTurns":true}),
                )["thread"]["turns"]
                    .clone();
                assert!(turns.to_string().contains("SCOPE_TEST"));
                turns
            };
            let initial = inspect();
            let rejected = apply(&old, 1);
            assert_eq!(rejected["success"], false);
            assert!(rejected.get("confirmations").is_none());
            assert_eq!(inspect(), initial);
            assert_eq!(macaron_state(config(&a), false), before);
            assert!(files(&a.store) == objects);
            assert!(!fs::read_dir(config(&a)).unwrap().flatten().any(|e| e
                .file_name()
                .to_string_lossy()
                .starts_with("primary-")
                || e.path()
                    .extension()
                    .is_some_and(|x| x == "created" || x == "ready" || x == "intent")));
            return;
        }
        let key = old.split_once('=').unwrap().0;
        apply(&format!("{key}=defer"), 1);
        assert_eq!(macaron_state(config(&a), false), before);
        assert!(files(&a.store) == objects);
        apply(&format!("{key}=1"), 1);
        no_write();
        fs::write(&path, &alternate.1).unwrap();
        apply(&old, 1);
        no_write();
        fs::write(&path, &original).unwrap();
        let old = ask();
        revoke(5);
        let revoked = macaron_state(config(&a), false);
        apply(&old, 1);
        assert_eq!(macaron_state(config(&a), false), revoked);
        no_write();
        authorize(5);
        if mixed {
            authorize(7);
            let r = a.run(&cmd, 1);
            let options = r["confirmations"][0]["options"].as_array().unwrap();
            assert_eq!(options.len(), 4);
            assert!(options
                .iter()
                .all(|o| o["locations"].as_array().is_none_or(|l| l.len() == 1
                    && l[0]["source"] != ids[0]
                    && l[0]["source"] != ids[1])));
            let first = [0, 1, 2, 5, 7]
                .into_iter()
                .min_by_key(|i| &ids[*i])
                .unwrap();
            let picked = if first == 2 { 5 } else { 2 };
            expected = if picked == 2 { "A1" } else { "D1" };
            let option = options
                .iter()
                .find(|o| o["locations"][0]["source"] == ids[picked])
                .unwrap();
            assert!(text(&option["label"]).contains(&format!("remote-{picked}")));

            let scope = json!([policy.dataset(), ids[picked], snapshots[picked], thread]);
            let key = macaron_runtime::objects::ObjectRef::seal(scope.to_string().as_bytes())
                .sha256
                .map(|b| format!("{b:02x}"))
                .concat();
            let blocker = config(&a).join(format!("primary-{key}.scope"));
            fs::create_dir(&blocker).unwrap();
            let first_token = answer(&r, 0, text(&option["value"]));
            let failed = apply(&first_token, 1);
            assert!(
                fs::read_dir(config(&a))
                    .unwrap()
                    .flatten()
                    .any(|e| e.path().extension().is_some_and(|x| x == "intent")),
                "{failed}"
            );
            no_write();
            let unchanged = a.run(&cmd, 1);
            assert_ne!(unchanged["confirmations"][0]["subject"], "primary");
            let resume = answer(&unchanged, 0, "restore");
            fs::write(&path, &alternate.1).unwrap();
            apply(&resume, 1);
            apply(&first_token, 1);
            no_write();
            let changed = a.run(&cmd, 1);
            assert_eq!(
                changed["confirmations"][0]["subject"], "primary",
                "{changed}"
            );
            let chosen = changed["confirmations"][0]["options"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["locations"][0]["source"] == ids[picked])
                .unwrap();
            apply(&answer(&changed, 0, text(&chosen["value"])), 1);
            no_write();
            fs::remove_dir(&blocker).unwrap();
            fs::write(&blocker, b"{").unwrap();
            mode(&blocker, 0o600);
            no_write();
            let retry = a.run(&cmd, 1);
            assert_eq!(
                retry["confirmations"].as_array().map(Vec::len),
                Some(1),
                "{retry}"
            );
            assert_ne!(retry["confirmations"][0]["subject"], "primary");
            answer(&retry, 0, "restore")
        } else {
            ask()
        }
    } else {
        let old = permit();
        authorize(2);
        apply(&old, 1);
        for order in [[0, 1, 2], [2, 1, 0]] {
            let mut args = vec![];
            for i in order {
                args.extend(["--from", ids[i].as_str()])
            }
            let data = candidates(&a, &args, 0);
            assert_eq!(
                data["projects"][0]["threads"][0]["versions"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
            let r = if sync {
                a.run(&[cmd.as_slice(), &args].concat(), 1)
            } else {
                a.run(&cmd, 1)
            };
            assert_eq!(r["data"]["projects"], data["projects"]);
            assert_eq!(r["data"]["reason"], "primaryRequired");
            no_write();
        }
        revoke(2);
        let old = permit();
        revoke(usize::from(ids[1] > ids[0]));
        apply(&old, 1);
        no_write();
        authorize(usize::from(ids[1] > ids[0]));
        if !sync {
            authorize(4);
            let preview = candidates(&a, &["--project", &x], 0);
            assert_eq!(
                preview["projects"][0]["threads"][0]["versions"][0]["locations"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
            assert!(!preview.to_string().contains(&ids[4]));
        }
        permit()
    };
    let record = |ext: &str| {
        fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|s| s == ext))
    };
    let primary = || record("intent").unwrap().with_extension("");
    let id = &if mixed {
        // Fail the final adoption write only, after the decision has been pinned.
        let mut child = a
            .command(binary())
            .args(&cmd)
            .args(["--json", "--confirm", &token])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        while record("scope").is_none_or(|p| {
            !p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("restore-")
        }) {
            assert!(child.try_wait().unwrap().is_none());
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let path = primary();
        fs::create_dir(&path).unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(1));
        fs::remove_dir(path).unwrap();
        let stage = fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.extension().is_some_and(|x| x == "stage")
                    && p.with_extension("").with_extension("") == primary()
            })
            .unwrap();
        let staged: Value = serde_json::from_slice(&fs::read(&stage).unwrap()).unwrap();
        assert_eq!(
            staged["target"],
            serde_json::from_slice::<Value>(&fs::read(record("created").unwrap()).unwrap())
                .unwrap()
        );
        fs::write(stage, b"{").unwrap();
        let ready = record("ready").unwrap();
        let proof = tmp.0.join("held-ready");
        fs::rename(&ready, &proof).unwrap();
        let unknown = a.run(&cmd, 1);
        assert!(unknown.get("confirmations").is_none() && !primary().exists());
        fs::rename(proof, ready).unwrap();
        let created = record("created").unwrap();
        let target = fs::read(&created).unwrap();
        fs::write(&created, json!(Uuid::new_v4()).to_string()).unwrap();
        let rejected = a.run(&cmd, 1);
        assert!(rejected.get("confirmations").is_none() && !primary().exists());
        fs::write(created, &target).unwrap();
        serde_json::from_slice::<Value>(&target).unwrap()
    } else {
        let result = apply(&token, if sync { 1 } else { 0 });
        result["results"][0]["targetThreadId"].clone()
    };
    assert!(id.is_string());
    let verify = || {
        let files = fs::read_dir(config(&a))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|s| s == "created"))
            .collect::<Vec<_>>();
        assert_eq!(files.len(), 1);
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&files[0]).unwrap()).unwrap(),
            *id
        );
        let mut host = a.start();
        let thread = rpc(
            &mut host,
            42,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(thread["thread"]["projectId"], p);
        assert_eq!(thread["thread"]["turns"], json!([]));
    };
    verify();
    let mut reverse = cmd.clone();
    if choose && sync {
        if mixed {
            reverse.extend(["--from", ids[7].as_str()]);
        }
        for i in [5, 2, 1, 0] {
            reverse.extend(["--from", ids[i].as_str()]);
        }
    }
    let retry = a.run(&reverse, 1);
    if choose {
        assert!(!retry.to_string().contains("\"primary\""));
        apply(&token, 1);
    }
    if sync {
        assert_eq!(retry["results"][0]["targetThreadId"], *id, "{retry}");
        assert_eq!(retry["data"]["changed"], 0);
        let rows = super::initial::recount(&a);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[&thread]["unverified"], true);
    } else {
        assert_eq!(retry["results"][0]["decision"], "verifyExisting", "{retry}");
        let repeated = apply(&answer(&retry, 0, "restore"), 0);
        assert_eq!(repeated["results"][0]["targetThreadId"], *id);
        assert_eq!(repeated["results"][0]["reused"], true);
    }
    verify();
    if choose {
        let saved: Value = serde_json::from_slice(&fs::read(primary()).unwrap()).unwrap();
        assert_eq!(saved["target"], *id);
        let other = if sync {
            vec!["restore", "--project", &x, "--map", &x, root, root]
        } else {
            a.confirm(&["init", "--project", &local], "initialize");
            vec!["sync", "--project", &local]
        };
        let cross = a.run(&other, 1);
        assert!(!cross.to_string().contains("\"primary\""));
        let checked = if sync {
            assert_eq!(cross["results"][0]["decision"], "verifyExisting", "{cross}");
            let result = a.run(
                &[
                    other.as_slice(),
                    &["--confirm", &answer(&cross, 0, "restore")],
                ]
                .concat(),
                0,
            );
            assert_eq!(result["results"][0]["reused"], true);
            result
        } else {
            assert_eq!(cross["data"]["changed"], 0, "{cross}");
            cross
        };
        assert_eq!(checked["results"][0]["targetThreadId"], *id);
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(primary()).unwrap()).unwrap(),
            saved
        );
        verify();
        if mixed {
            let again = a.run(&cmd, 1);
            assert!(!again.to_string().contains("\"primary\""));
            revoke(7);
            let r = a.run(&cmd, 1);
            assert!(r.get("confirmations").is_none() && r["results"].is_null());
            verify();
        }
    }
    let mut host = a.start();
    let (tx, rx) = std::sync::mpsc::channel();
    rpc(
        &mut host,
        43,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(false,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
    );
    turn(&mut host, 44, id, "CONTINUE");
    drop(host);
    let input = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()["input"].to_string();
    for word in ["A1", "D1", "B1", "ALT"] {
        assert_eq!(
            input.matches(&format!("\"{word}\"")).count(),
            usize::from(word == expected)
        );
    }
    assert_eq!(read().as_ref(), Some(id));
}
