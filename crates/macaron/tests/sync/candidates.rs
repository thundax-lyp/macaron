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
