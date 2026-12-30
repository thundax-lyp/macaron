use super::*;
use crate::authorization::*;
use macaron_app_server::local::data::Access;
use macaron_core::sync::sources::Policy;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_join_publication_probe() {
    for batch in [false, true] {
        let tmp = Temp(rpc_temp());
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
        scope::add(&mut host, 10, &a.root, &p);
        drop(host);
        if batch {
            a.confirm(&["backup", "--redaction", "original"], "original");
        } else {
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            );
        }
        let (b, mut host, p, _) = Machine::new(&tmp.0.join("b"));
        scope::add(&mut host, 10, &b.root, &p);
        drop(host);
        let local = join(&b, &a.store, &p);
        let device = list(&a)["device"].clone();
        b.confirm(&["setup", "--authorize-device", text(&device)], "save");
        assert_eq!(preview(&b, &["--project", &sync], 0)["threads"], 1);
        let before = files(&a.store);
        let prompt = b.run(
            &["backup", "--project", &local, "--redaction", "original"],
            1,
        );
        assert!(before == files(&a.store));

        let answer = answer(&prompt, 0, "original");
        let args = [
            "backup",
            "--project",
            &local,
            "--redaction",
            "original",
            "--confirm",
            &answer,
        ];
        if batch {
            let before_local = macaron_state(config(&b), false);
            let rejected = || {
                let broken = files(&a.store);
                assert!(b.run(&args, 1)["confirmations"].is_null());
                assert!(
                    files(&a.store) == broken && before_local == macaron_state(config(&b), false)
                );
            };
            for field in ["intent", "catalog", "source_tag"] {
                let (path, raw) = before
                    .iter()
                    .find(|(_, r)| {
                        serde_json::from_slice::<Value>(r).is_ok_and(|v| {
                            if field == "intent" {
                                v[0].get(field).is_some()
                            } else {
                                v.get(field).is_some()
                            }
                        })
                    })
                    .unwrap();
                fs::write(path, b"broken").unwrap();
                rejected();
                fs::write(path, raw).unwrap();
                if field == "intent" {
                    fs::remove_file(path).unwrap();
                    rejected();
                    fs::write(path, raw).unwrap();
                    mode(path, 0o600);
                }
            }
            let foreign = a.store.join("obj-unknown");
            fs::write(&foreign, b"unknown").unwrap();
            mode(&foreign, 0o600);
            rejected();
            fs::remove_file(foreign).unwrap();
        }
        let saved = b.run(&args, 0);
        let after = files(&a.store);
        let again = b.run(&args, 0);
        assert_eq!(again["data"]["snapshotId"], saved["data"]["snapshotId"]);
        assert!(after == files(&a.store));
        assert!(before.iter().all(|(p, v)| after.get(p) == Some(v)));
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_roundtrip() {
    roundtrip(None)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_pairs() {
    for last_mask in [true, false] {
        roundtrip(Some(last_mask))
    }
}
fn verify_created(b: &Machine, row: &Value) {
    let created = fs::read_dir(config(b))
        .unwrap()
        .filter_map(|e| {
            let path = e.unwrap().path();
            if path.extension()? != "created"
                || serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).ok()?
                    != row["targetThreadId"]
            {
                return None;
            }
            Some(
                path.file_stem()?
                    .to_str()?
                    .strip_prefix("restore-")?
                    .to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(created.len(), 1);
    b.verify_handoff(
        &json!({"data":{"operationId":created[0],"targetThreadId":row["targetThreadId"]}}),
    );
}
fn scope_fields(data: &Value, selected: Value, excluded: Value, pending: Value) {
    assert_eq!(data["sourceDeviceIds"], selected);
    assert_eq!(data["excluded"], excluded);
    assert_eq!(data["pendingAuthorization"], pending);
    assert!(data.get("sourceReason").is_some());
}
fn roundtrip(pair: Option<bool>) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let cmd = ["sync", "--project", &sync];
    let before = files(&a.store);
    let empty = a.run(&cmd, 0);
    assert_eq!(empty["data"]["changed"], 0);
    scope_fields(&empty["data"], json!([]), json!([]), json!([]));
    assert_eq!(empty["data"]["sourceReason"], "noOtherDevices");
    assert!(before == files(&a.store));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let mut original = Value::Null;
    let mut lost = None;
    let report = if let Some(last_mask) = pair {
        let mask = ["backup", "--project", &sync];
        if !last_mask {
            a.confirm(&mask, "mask");
        }
        original = a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        )["results"][0]["snapshotId"]
            .clone();
        assert!(original.is_string());
        if last_mask {
            a.confirm(&mask, "mask");
            let journal = config(&a).join("publication.journal");
            let full = fs::read(&journal).unwrap();
            fs::write(&journal, &full[..full.len() - 129]).unwrap();
            lost = Some((journal, full));
        }
        let before = files(&a.store);
        let r = a.run(&cmd, 0);
        if let Some((path, full)) = lost {
            assert!(fs::read(path).unwrap() == full);
        }
        assert_eq!(r["data"]["commonVersions"][0]["snapshotId"], original);
        assert!(before == files(&a.store));
        r
    } else {
        a.confirm(&cmd, "original")
    };
    assert_eq!(report["data"]["commonVersions"][0]["threadId"], id);
    let before = files(&a.store);
    assert_eq!(a.run(&cmd, 0)["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store));
    let source_project = p;
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let (excluded, pending) = if pair.is_none() {
        let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
        let cid = list(&c)["device"].clone();
        b.confirm(
            &[
                "setup",
                "--authorize-device",
                text(&cid),
                "--exclude-device",
                text(&cid),
            ],
            "save",
        );
        let (d, _, _) = publish(&tmp.0.join("d"), Some(&a.store));
        (json!([cid]), json!([list(&d)["device"]]))
    } else {
        (json!([]), json!([]))
    };
    let before = files(&a.store);
    let check = |r: &Value| {
        scope_fields(
            &r["data"],
            json!([device]),
            excluded.clone(),
            pending.clone(),
        )
    };
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);

    let permit = answer(&q, 0, "restore");
    let received = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);

    check(&q);
    check(&received);
    assert_eq!(received["results"][0]["prepared"], true);
    assert!(before == files(&a.store));
    let q = b.run(&cmd, 1);

    let permit = answer(&q, 0, "original");
    let result = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 0);
    check(&q);
    check(&result);
    assert_eq!(result["data"]["commonVersions"][0]["threadId"], id);
    assert_eq!(
        result["data"]["commonVersions"][0]["targetThreadId"],
        received["results"][0]["targetThreadId"]
    );
    // Reopen both publications and local baselines independently of the CLI.
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let store = Local::open(&a.store).unwrap();
    let inspect = |m: &Machine, project: &str| {
        let path = config(m).join("identity");
        let identity = Local::open(&path).unwrap();
        let ns = Device::open(Local::open(&path).unwrap())
            .unwrap()
            .namespace(Policy::load(&config(m)).unwrap().dataset())
            .unwrap();
        let head = store.read_ref(&ns.device_ref()).unwrap();
        let paired = pair.is_some() && project == sync;
        assert_eq!(head.version, if paired { 2 } else { 1 });
        let raw = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let catalog: Value = serde_json::from_slice(&raw).unwrap();
        let name = files(&path)
            .values()
            .filter_map(|r| serde_json::from_slice::<Value>(r).ok())
            .find_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|s| s.starts_with(&ns.baseline()))
                    .map(String::from)
            })
            .unwrap();
        assert_eq!(catalog["sync_id"], project);
        let record = identity.read_ref(&name).unwrap();
        assert_eq!(record.version, 1);
        let baseline: Value =
            serde_json::from_slice(&identity.get(&record.object).unwrap()).unwrap();
        assert_eq!(baseline[1], id);
        let i = usize::from(paired && pair == Some(false));
        assert_eq!(baseline[2], catalog["versions"][i]);
        if paired {
            assert_eq!(baseline[2]["snapshot"], original);
            let read = |n: usize| {
                let obj: ObjectRef =
                    serde_json::from_value(catalog["versions"][n]["manifest"].clone()).unwrap();
                let bytes = store.get(&obj.key()).unwrap();
                assert!(ObjectRef::seal(&bytes) == obj);
                serde_json::from_slice::<Value>(&bytes).unwrap()
            };
            let raw = read(i);
            let mask = read(1 - i);
            assert_eq!(raw["publication"], "original");
            assert_eq!(raw["snapshot"], original);
            assert_eq!(mask["publication"], "mask");
            assert_eq!(
                raw["members"][0]["business"],
                mask["members"][0]["business"]
            );
            assert!(!raw["members"][0]["original"].is_null());
            assert_eq!(catalog["versions"].as_array().unwrap().len(), 2);
            assert_ne!(catalog["versions"][1 - i]["snapshot"], original);
        }
        baseline
    };
    let left = inspect(&a, &sync);
    let right = inspect(&b, &local);
    assert_ne!(left[2], right[2]);
    assert!(left[4].is_null());
    assert_eq!(
        right[4],
        json!([left[2], received["results"][0]["targetThreadId"]])
    );
    let before = files(&a.store);
    let target = &received["results"][0]["targetThreadId"];
    assert_ne!(target, &id);
    let read = || {
        for (m, t, project, n) in [(&a, &id, &source_project, 1), (&b, target, &p, 0)] {
            let mut host = m.start();
            let r = rpc(
                &mut host,
                80,
                "thread/read",
                json!({"threadId":t,"includeTurns":true}),
            );
            let h = &r["thread"];
            assert_eq!(h["id"], *t);
            assert_eq!(h["projectId"], *project);
            assert_eq!(h["turns"].as_array().unwrap().len(), n);
            if n == 1 {
                assert!(h["turns"].to_string().contains("SCOPE_TEST"));
            }
        }
        verify_created(&b, &received["results"][0]);
    };
    read();
    for (m, project) in [(&a, &sync), (&b, &local)] {
        let plan = preview(m, &["--project", project], 0);
        assert_eq!(plan["unchanged"], 1, "{:?}", plan["actions"]);
        assert_eq!(plan["changed"], 0);
        let source = project == &sync;
        let r = m.run(&["sync", "--project", project], 0);
        assert_eq!(r["data"]["baselineAdvanced"], false);
        for key in [
            "sourceDeviceIds",
            "excluded",
            "pendingAuthorization",
            "sourceReason",
        ] {
            assert_eq!(r["data"][key], plan[key]);
        }
        if source {
            assert_eq!(r["data"]["sourceDeviceIds"], json!([]));
            assert!(r["data"]["pendingAuthorization"]
                .as_array()
                .unwrap()
                .contains(&list(&b)["device"]));
        } else {
            check(&r);
        }
    }
    read();
    assert_eq!(inspect(&b, &local), right);
    assert_eq!(inspect(&a, &sync), left);
    assert!(before == files(&a.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_independent() {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let aid = list(&a)["device"].clone();
    let (b, mut host, p, _) = Machine::new(&tmp.0.join("b"));
    let id = scope::add(&mut host, 10, &b.root, &p);
    let local = join(&b, &a.store, &p);
    let cmd = ["sync", "--project", &local];
    let before = files(&a.store);
    let refused = b.run(&[&cmd[..], &["--from", text(&aid)]].concat(), 1);
    assert!(refused["confirmations"].is_null());
    assert!(before == files(&a.store));
    let first = b.confirm(&cmd, "original");
    scope_fields(&first["data"], json!([]), json!([]), json!([aid]));
    b.confirm(&["setup", "--exclude-device", text(&aid)], "save");
    turn(&mut host, 33, &id, "LOCAL_ONLY");
    drop(host);
    let next = b.confirm(&cmd, "original");
    assert_ne!(first["data"]["snapshotId"], next["data"]["snapshotId"]);
    assert_eq!(next["data"]["commonVersions"][0]["threadId"], id);
    scope_fields(&next["data"], json!([]), json!([aid]), json!([aid]));
    b.confirm(&["setup", "--authorize-device", text(&aid)], "save");
    let stable = files(&a.store);
    let base = files(&config(&b).join("identity"));
    let again = b.run(&cmd, 0);
    scope_fields(&again["data"], json!([]), json!([aid]), json!([]));
    assert_eq!(again["data"]["sourceReason"], "allExcluded");
    assert!(stable == files(&a.store) && base == files(&config(&b).join("identity")));
    assert!(before
        .iter()
        .all(|(path, bytes)| fs::read(path).unwrap() == *bytes));
    assert_eq!(b.host_threads().len(), 1);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_rename() {
    for published in [false, true] {
        renamed_target(published)
    }
}
fn renamed_target(published: bool) {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let done = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    let id = &done["results"][0]["targetThreadId"];
    let pending = answer(&b.run(&cmd, 1), 0, "original");
    if published {
        b.run(&[&cmd[..], &["--confirm", &pending]].concat(), 0);
    }
    let before = files(&a.store);
    let base = files(&config(&b).join("identity"));
    let mut host = b.start();
    rpc(
        &mut host,
        31,
        "thread/name/set",
        json!({"threadId":id,"name":"LOCAL_NAME"}),
    );
    drop(host);
    if published {
        let plan = preview(&b, &["--project", &local], 1);
        assert!(plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["reason"] == "observationFailed"));
    }
    for args in [cmd.to_vec(), [&cmd[..], &["--confirm", &pending]].concat()] {
        let r = b.run(&args, 1);
        assert_eq!(r["data"]["reason"], "dependencyReview");
        scope_fields(
            &r["data"],
            json!([list(&a)["device"]]),
            json!([]),
            json!([]),
        );
        assert_eq!(r["data"]["baselineAdvanced"], false);
    }
    let mut host = b.start();
    let h = rpc(
        &mut host,
        32,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(h["thread"]["name"], "LOCAL_NAME");
    assert_eq!(h["thread"]["turns"], json!([]));
    assert!(before == files(&a.store) && base == files(&config(&b).join("identity")));
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_rpc() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let mut w = wire(&a, &a.store, &sync, Access::Sync);
    let q = w.call("Sync", json!({}));
    assert_eq!(q["success"], false);
    let token = &q["confirmations"][0]["id"];
    let r = w.call("Sync", json!({"confirmation":token,"choice":"original"}));
    assert_eq!(r["data"]["commonVersions"][0]["threadId"], id);
    w.finish();
    let mut w = wire(&a, &a.store, &sync, Access::SyncPreview);
    assert!(w.call("Sync", json!({})).is_null());
    w.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_missing_and_restore() {
    changed_source();
    for restore_only in [true, false] {
        missing(restore_only)
    }
}

fn latest_version(store: &macaron_core::local::Local, m: &Machine) -> Value {
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let ns = Device::open(Local::open(config(m).join("identity")).unwrap())
        .unwrap()
        .namespace(Policy::load(&config(m)).unwrap().dataset())
        .unwrap();
    let head = store.read_ref(&ns.device_ref()).unwrap();
    let raw = store.get(&head.object).unwrap();
    assert_eq!(ObjectRef::seal(&raw).key(), head.object);
    let dir: Value = serde_json::from_slice(&raw).unwrap();
    let catalog = dir.get("projects").map_or(&dir, |p| &p[0]);
    catalog["versions"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone()
}

// TEST-21: the source continues the received conversation after A sees the prompt.
fn changed_source() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    let saved = a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    rpc(&mut host, 42, "thread/delete", json!({"threadId":id}));
    drop(host);
    let (b, host, q, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &q);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let target = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1)["results"][0]
        ["targetThreadId"]
        .clone();
    b.confirm(&cmd, "original");
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &sync];
    let plan = a.run(&cmd, 1);
    assert_eq!(plan["data"]["recoverThreadId"], id, "{plan}");
    let permit = answer(&plan, 0, "restore");
    let targets = a.host_threads();
    let identity = config(&a).join("identity");
    let before = files(&identity);
    let read = [
        "restore",
        "--snapshot",
        text(&saved["data"]["snapshotId"]),
        "--thread",
        text(&id),
    ];
    let grant = b.run(&read, 1);
    assert_eq!(
        grant["confirmations"][1]["subject"], "offlineRead",
        "{grant}"
    );
    let reused = b.run(
        &[
            &read[..],
            &[
                "--confirm",
                &answer(&grant, 0, "restore"),
                "--confirm",
                &answer(&grant, 1, "grant"),
            ],
        ]
        .concat(),
        0,
    );
    assert_eq!(reused["data"]["targetThreadId"], target);
    let mut host = b.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":target,"cwd":b.root,"projectId":q,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, &target, "DEL_CHANGED");
    drop(host);
    let publish = ["backup", "--project", &local, "--redaction", "original"];
    let preview = b.run(&publish, 1);
    assert!(preview["confirmations"].is_array(), "{preview}");
    let changed = b.run(
        &[
            &publish[..],
            &["--confirm", &answer(&preview, 0, "original")],
        ]
        .concat(),
        1,
    );
    assert_eq!(changed["data"]["published"], true, "{changed}");
    use macaron_core::{local::Local, storage::ObjectStore};
    let store = Local::open(&a.store).unwrap();
    let v = latest_version(&store, &b);
    assert_ne!(v["snapshot"], plan["data"]["snapshotId"]);
    let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
    let raw = store.get(&manifest.key()).unwrap();
    assert!(ObjectRef::seal(&raw) == manifest);
    let snapshot: Value = serde_json::from_slice(&raw).unwrap();
    let members = snapshot["members"].as_array().unwrap();
    let continued = members.iter().find(|m| m["thread"] == target).unwrap();
    let turns = continued["info"]["turns"].as_array().unwrap();
    assert_eq!(turns.len(), 2);
    assert_eq!(turns[0]["inherited"]["thread"], id);
    assert_eq!(
        turns[0]["inherited"]["snapshot"],
        saved["data"]["snapshotId"]
    );
    assert!(turns[1]["inherited"].is_null());
    let denied = a.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert_ne!(denied["data"]["baselineAdvanced"], true);
    let next = a.run(&cmd, 1);
    assert!(
        next["data"]["recoverThreadId"].is_null() && next["confirmations"].is_null(),
        "{next}"
    );
    assert!(before == files(&identity));
    assert_eq!(targets, a.host_threads());
}
fn sync_time(m: &Machine, project: &str) -> Value {
    let synced = m.run(&["sync", "--project", project], 0);
    let status = m.run(&["status", "--offline"], 0);
    assert_eq!(status["data"]["lastResult"]["success"], synced["success"]);
    assert!(status["data"]["lastSyncAt"].is_string());
    status["data"]["lastSyncAt"].clone()
}

fn check_pending(m: &Machine, report: &Value, time: &Value, pending: Value) {
    assert_eq!(report["success"], false);
    for _ in 0..2 {
        let status = m.run(&["status", "--offline"], 0);
        let latest = &status["data"]["lastResult"];
        assert_eq!(latest["operation"], "sync");
        assert_eq!(latest["success"], report["success"]);
        assert_eq!(latest["pending"], pending);
        assert_eq!(status["data"]["lastSyncAt"], *time);
    }
}

fn missing(restore_only: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let time = sync_time(&a, &sync);
    let ids = [10, 20, 30].map(|n| scope::add(&mut host, n, &a.root, &p));

    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    rpc(&mut host, 42, "thread/delete", json!({"threadId":ids[0]}));
    drop(host);
    assert!(!a.host_threads().iter().any(|(_, t)| ids[0] == *t));
    let missing = a.run(&["sync", "--project", &sync], 1);
    assert!(missing.get("results").is_none());
    assert_eq!(missing["data"]["paused"], json!([ids[0]]));
    check_pending(&a, &missing, &time, json!([ids[0]]));
    let (b, mut host, q, _) = Machine::new(&tmp.0.join("b"));
    let d = scope::add(&mut host, 12, &b.root, &q);
    drop(host);
    let local = join(&b, &a.store, &q);
    let q_project = q;
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let start = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert!(start["results"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["prepared"] == true));
    let saved = b.confirm(&cmd, "original");
    assert_eq!(saved["data"]["commonVersions"].as_array().unwrap().len(), 4);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let before = files(&a.store);
    let restore = [
        "restore",
        "--from",
        text(&bid),
        "--map",
        &local,
        b.root.to_str().unwrap(),
        a.root.to_str().unwrap(),
    ];
    let bases = [&a, &b].map(|m| files(&config(m).join("identity")));
    let plan = a.run(&restore, 1);
    let held = |v: &Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == ids[0])
            .unwrap()["decision"]
            .clone()
    };
    assert_eq!(held(&plan), "localMissing");
    let cmd = ["sync", "--project", &sync];
    let action = if restore_only { &restore[..] } else { &cmd[..] };
    let q = a.run(action, 1);
    let permit = answer(&q, 0, "restore");
    let received = a.run(&[action, &["--confirm", &permit]].concat(), 1);
    if restore_only {
        assert_eq!(held(&received), "localMissing");
    } else {
        assert_eq!(received["data"]["paused"], json!([ids[0]]));
        check_pending(&a, &received, &time, json!([ids[0]]));
    }
    assert_eq!(
        received["results"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["prepared"] == true)
            .count(),
        1
    );
    let target = received["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["threadId"] == d)
        .unwrap()["targetThreadId"]
        .clone();
    assert_ne!(target, d);
    let paused = a.run(&cmd, 1);
    assert_eq!(paused["data"]["paused"], json!([ids[0]]));
    assert_eq!(paused["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store));
    assert!(bases == [&a, &b].map(|m| files(&config(m).join("identity"))));
    assert_eq!(
        fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
            .count(),
        1
    );
    assert!(!a.host_threads().iter().any(|(_, t)| ids[0] == *t));
    let mut host = a.start();
    for (i, id) in ids.iter().chain([&target]).enumerate().skip(1) {
        let t = rpc(
            &mut host,
            i as u64 + 50,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        )["thread"]
            .clone();
        assert_eq!(t["projectId"], p);
        assert_eq!(t["turns"].as_array().unwrap().len(), usize::from(i != 3));
    }
    drop(host);
    let mut peer = b.start();
    for (n, item) in saved["data"]["commonVersions"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let tid = if item["threadId"] == d {
            &d
        } else {
            &item["targetThreadId"]
        };
        let t = rpc(
            &mut peer,
            80 + n as u64,
            "thread/read",
            json!({"threadId":tid,"includeTurns":true}),
        )["thread"]
            .clone();
        assert_eq!(t["projectId"], q_project);
        assert_eq!(t["turns"].as_array().unwrap().len(), usize::from(*tid == d));
    }
    drop(peer);
    assert!(before == files(&a.store));
    assert_eq!(paused["data"]["recoverThreadId"], ids[0], "{paused}");
    let apply = |q: &Value, choice: &str| {
        assert!(q["confirmations"][0]["id"].is_string(), "{q}");
        a.run(
            &[&cmd[..], &["--confirm", &answer(q, 0, choice)]].concat(),
            1,
        )
    };
    let cancelled = apply(&paused, "cancel");
    assert_eq!(cancelled["data"]["baselineAdvanced"], false);
    assert!(bases == [&a, &b].map(|m| files(&config(m).join("identity"))));
    let q = a.run(&cmd, 1);
    if restore_only {
        let mut host = b.start();
        scope::add(&mut host, 10, &b.root, &q_project);
        drop(host);
        let changed = b.confirm(&["sync", "--project", &local], "original");
        assert_ne!(changed["data"]["snapshotId"], q["data"]["snapshotId"]);
        let targets = a.host_threads();
        let rejected = apply(&q, "restore");
        assert_ne!(rejected["data"]["baselineAdvanced"], true);
        assert!(targets == a.host_threads());
        assert!(bases[0] == files(&config(&a).join("identity")));
        return;
    }
    let received = apply(&q, "restore");
    let row = received["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["threadId"] == ids[0])
        .unwrap();
    assert_eq!(row["prepared"], true, "{received}");
    check_pending(&a, &received, &time, Value::Null);
    verify_created(&a, row);
    let targets = a.host_threads();
    let ready = fs::read_dir(config(&a))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.extension().is_some_and(|s| s == "ready")
                && serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap()[1]
                    == row["targetThreadId"]
        })
        .unwrap();
    let held = tmp.0.join("held");
    fs::rename(&ready, &held).unwrap();
    let interrupted = a.run(&cmd, 1);
    assert_ne!(interrupted["data"]["baselineAdvanced"], true);
    assert!(before == files(&a.store));
    assert_eq!(targets, a.host_threads());
    fs::rename(&held, &ready).unwrap();
    assert!(bases == [&a, &b].map(|m| files(&config(m).join("identity"))));
    let published = a.confirm(&cmd, "original");
    assert_eq!(published["data"]["baselineAdvanced"], true);
    assert_eq!(a.run(&cmd, 0)["data"]["baselineAdvanced"], false);
    // Reopen the two device heads and the coordination reference independently.
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let store = Local::open(&a.store).unwrap();
    let ns = |m: &Machine| {
        Device::open(Local::open(config(m).join("identity")).unwrap())
            .unwrap()
            .namespace(Policy::load(&config(m)).unwrap().dataset())
            .unwrap()
    };
    let path = config(&a).join("identity");
    let identity = Local::open(&path).unwrap();
    let records: Vec<_> = files(&path)
        .values()
        .filter_map(|raw| {
            let v: Value = serde_json::from_slice(raw).ok()?;
            let name = v["name"]
                .as_str()
                .filter(|s| s.starts_with(&ns(&a).baseline()))?;
            let reference = identity.read_ref(name).unwrap();
            let raw = identity.get(&reference.object).unwrap();
            assert_eq!(ObjectRef::seal(&raw).key(), reference.object);
            let item: Value = serde_json::from_slice(&raw).unwrap();
            (item[1] == ids[0]).then_some((reference.version, item))
        })
        .collect();
    assert_eq!(records.len(), 1);
    let (generation, record) = &records[0];
    assert_eq!(*generation, 1);
    assert_eq!(record[0], sync);
    assert_eq!(record[2], latest_version(&store, &a));
    assert_eq!(
        record[4],
        json!([latest_version(&store, &b), row["targetThreadId"]])
    );
    assert_eq!(record[4][0]["snapshot"], q["data"]["snapshotId"]);
    let manifest: ObjectRef = serde_json::from_value(record[2]["manifest"].clone()).unwrap();
    let raw = store.get(&manifest.key()).unwrap();
    assert!(ObjectRef::seal(&raw) == manifest);
    let snapshot: Value = serde_json::from_slice(&raw).unwrap();
    let member = snapshot["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == ids[0])
        .unwrap();
    assert_eq!(record[3], member["business"]);
    assert!(!record[3].is_null());
    assert_eq!(targets, a.host_threads());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_lost_receipt() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let cmd = ["sync", "--project", &sync];
    let token = answer(&a.run(&cmd, 1), 0, "original");
    let apply = [&cmd[..], &["--confirm", &token]].concat();
    let saved = a.run(&apply, 0);
    let before = files(&a.store);
    let journal = config(&a).join("publication.journal");
    let full = fs::read(&journal).unwrap();
    assert_eq!(scope::points(&journal).last(), Some(&4));
    fs::write(&journal, &full[..full.len() - 129]).unwrap();
    let repaired = a.run(&apply, 0);
    assert_eq!(repaired["data"]["publicationStatus"], "verified");
    assert_eq!(repaired["data"]["snapshotId"], saved["data"]["snapshotId"]);
    assert_eq!(repaired["data"]["changed"], false);
    assert_eq!(repaired["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store) && fs::read(&journal).unwrap() == full);
    let mut host = a.start();
    rpc(
        &mut host,
        12,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 13, &id, "SYNTHETIC_UPDATE");
    drop(host);
    let updated = a.confirm(&cmd, "original");
    assert_ne!(updated["data"]["snapshotId"], saved["data"]["snapshotId"]);
    assert_eq!(updated["data"]["baselineAdvanced"], true);
    assert_eq!(preview(&a, &["--project", &sync], 0)["changed"], 0);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_masked_and_revoked() {
    for old in [None, Some(true), Some(false)] {
        masked(old)
    }
}
fn masked(old: Option<bool>) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    if old == Some(true) {
        a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        );
    }
    turn(&mut host, 13, &id, "password=RISK_TEST_VALUE");
    drop(host);
    let risk = if old == Some(false) {
        Some(
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            )["results"][0]["snapshotId"]
                .clone(),
        )
    } else {
        None
    };
    let saved = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(saved["results"][0]["queryOnly"], true);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);
    if let Some(original) = risk {
        assert!(original.is_string());
        assert_eq!(q["data"]["snapshotId"], original);
        assert_eq!(q["results"][0]["decision"], "risk");
    } else {
        assert_eq!(q["data"]["reason"], "queryOnly");
    }
    assert!(b.host_threads().is_empty());
    assert!(before == files(&a.store) && state == macaron_state(config(&b), false));
    if old.is_some() {
        return;
    }
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let cid = list(&c)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&cid)], "save");
    assert_eq!(b.run(&cmd, 1)["data"]["reason"], "ambiguousSources");
    let selected = [&cmd[..], &["--from", text(&cid)]].concat();
    let permit = answer(&b.run(&selected, 1), 0, "restore");
    b.confirm(&["setup", "--revoke-device", text(&cid)], "save");
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    b.run(&[&selected[..], &["--confirm", &permit]].concat(), 1);
    assert!(b.host_threads().is_empty());
    assert!(before == files(&a.store) && state == macaron_state(config(&b), false));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_partial_retry() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let short = scope::add(&mut host, 10, &a.root, &p);
    let long = scope::add(&mut host, 20, &a.root, &p);
    turn(&mut host, 24, &long, &"SYNTHETIC ".repeat(250));
    drop(host);
    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (b, host, q, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &q);
    let time = sync_time(&b, &local);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let before = files(&a.store);
    let baseline = files(&config(&b).join("identity"));
    let budget = config(&b).join("context-budget.json");
    let full = fs::read(&budget).unwrap();
    let mut limits: Value = serde_json::from_slice(&full).unwrap();
    limits["reserve"] = json!(999000);
    fs::write(&budget, limits.to_string()).unwrap();
    let cmd = ["sync", "--project", &local];
    let receive = || {
        let permit = answer(&b.run(&cmd, 1), 0, "restore");
        b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1)
    };
    let first = receive();
    let item = |r: &Value, id: &Value| {
        r["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["threadId"] == *id)
            .unwrap()
            .clone()
    };
    let held = item(&first, &short);
    assert_eq!(held["prepared"], true);
    assert_eq!(item(&first, &long)["prepared"], false);
    assert_eq!(item(&first, &long)["decision"], "paused");
    check_pending(&b, &first, &time, json!([long]));
    assert_eq!(first["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store) && baseline == files(&config(&b).join("identity")));
    fs::write(&budget, full).unwrap();
    let second = receive();
    assert_eq!(
        item(&second, &short)["targetThreadId"],
        held["targetThreadId"]
    );
    assert_eq!(item(&second, &short)["reused"], true);
    assert_eq!(item(&second, &long)["prepared"], true);
    check_pending(&b, &second, &time, Value::Null);
    for row in second["results"].as_array().unwrap() {
        verify_created(&b, row);
    }
    assert!(before == files(&a.store) && baseline == files(&config(&b).join("identity")));
    let saved = b.confirm(&cmd, "original");
    assert_eq!(saved["data"]["commonVersions"].as_array().unwrap().len(), 2);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_unknown_before_receive() {
    use macaron_core::{
        contracts::{Action, Failure, Item, LogicalThreadId, Revision, Task},
        journal::{Error, Intent, Journal},
    };
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let cmd = ["sync", "--project", &sync];
    a.confirm(&cmd, "original");
    let (b, _, _) = publish(&tmp.0.join("b"), Some(&a.store));
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    let permit = answer(&a.run(&cmd, 1), 0, "restore");
    let task = Task {
        action: Action::Sync,
        selected: vec![Item {
            operation_id: sync.clone(),
            target_thread_id: None,
            revision: Revision {
                logical_thread_id: LogicalThreadId(text(&id).into()),
                source_revision: "pending".into(),
            },
        }],
    };
    let i = Intent::new("pending", a.store.to_str().unwrap(), "test", &task).unwrap();
    let journal = config(&a).join("publication.journal");
    assert_eq!(
        Journal::run(
            &journal,
            &i,
            |_| None,
            |_| Err(Failure::Unknown("lost".into()))
        ),
        Err(Error::Unknown)
    );
    let state = macaron_state(config(&a), false);
    let before = files(&a.store);
    let threads = a.host_threads();
    for args in [cmd.to_vec(), [&cmd[..], &["--confirm", &permit]].concat()] {
        let denied = a.run(&args, 1);
        assert_eq!(denied["data"]["reason"], "verifyCurrentBatch");
        assert!(denied["confirmations"].is_null());
        assert!(state == macaron_state(config(&a), false) && before == files(&a.store));
        assert_eq!(threads, a.host_threads());
    }
}

// SYN-01
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sensitive_input_requires_confirmation() {
    {
        let tmp = Temp(rpc_temp());
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
        let root = a.store.clone();

        let id = scope::add(&mut host, 10, &a.root, &p);
        turn(&mut host, 14, &id, "password=RISK_TEST_VALUE");
        drop(host);
        let args = ["sync", "--project", &sync];
        let run = |extra: &[&str], code: u8| {
            let full = [&args[..], extra].concat();
            a.run(&full, code.into())
        };
        let before = files(&root);
        let q = run(&[], 1);
        assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        let cancel = answer(&q, 0, "cancel");
        let token = answer(&q, 0, "original");
        run(&["--confirm", &cancel], 1);
        run(&["--confirm", &token], 1);
        assert!(before == files(&root));
        let q = run(&[], 1);
        let r = run(&["--confirm", &answer(&q, 0, "original")], 0);
        assert!(r["results"][0].get("encrypted").is_none());
        assert_eq!(r["results"][0]["originalVerified"], true);
        assert_eq!(r["data"]["commonVersions"][0]["verified"], true);
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_images() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let raw = STANDARD.decode(png).unwrap();
    let image = a.root.join("allowed.png");
    fs::write(&image, &raw).unwrap();
    mode(&image, 0o600);
    rpc(
        &mut host,
        12,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"SECOND_IMAGE"},{"type":"localImage","path":image}]}),
    );
    wait_turn(&mut host, &id);
    drop(host);
    let published = a.confirm(
        &[
            "backup",
            "--project",
            &sync,
            "--redaction",
            "original",
            "--allow-image",
            image.to_str().unwrap(),
        ],
        "original",
    );
    let snap = &published["data"]["snapshotId"];
    fs::remove_file(image).unwrap();
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    let authorize = || {
        b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    };
    authorize();
    let cmd = ["sync", "--project", &local];
    let targets = || {
        let page = rpc(
            &mut b.start(),
            75,
            "thread/list",
            json!({"projectId":p,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":10}),
        );
        assert!(page["nextCursor"].is_null());
        page["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].clone())
            .collect::<Vec<_>>()
    };
    let path = config(&b).join("identity");
    let identity = Local::open(&path).unwrap();
    let namespace = |m: &Machine| {
        Device::open(Local::open(config(m).join("identity")).unwrap())
            .unwrap()
            .namespace(Policy::load(&config(m)).unwrap().dataset())
            .unwrap()
    };
    let ns = namespace(&b);
    let baselines = || {
        files(&path)
            .values()
            .filter_map(|r| serde_json::from_slice::<Value>(r).ok())
            .filter_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|s| s.starts_with(&ns.baseline()))
                    .map(String::from)
            })
            .collect::<Vec<_>>()
    };
    let rejected = || {
        assert!(targets().is_empty());
        assert!(baselines().is_empty());
        // The intent owns the attachment key. No intent, creation or handoff
        // receipt may exist after a failed authorization or media check.
        for entry in fs::read_dir(config(&b)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            let name = name.to_str().unwrap();
            assert!(
                !name.starts_with("restore-")
                    && !name.ends_with(".created")
                    && !name.ends_with(".handed")
                    && !name.ends_with(".ready")
            );
        }
    };
    let before = files(&a.store);
    let blob = before.iter().find(|(_, v)| **v == raw).unwrap().0;
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let apply = [&cmd[..], &["--confirm", &permit]].concat();
    fs::write(blob, b"broken").unwrap();
    b.run(&apply, 1);
    rejected();
    fs::write(blob, &raw).unwrap();
    b.confirm(&["setup", "--revoke-device", text(&device)], "save");
    b.run(&apply, 1);
    rejected();
    assert!(before == files(&a.store));
    authorize();
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let received = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    let row = &received["results"][0];
    assert_eq!(row["prepared"], true);
    verify_created(&b, row);
    let target = &row["targetThreadId"];
    assert!(baselines().is_empty());
    let read = |m: &Machine, t: &Value| {
        rpc(
            &mut m.start(),
            80,
            "thread/read",
            json!({"threadId":t,"includeTurns":true}),
        )["thread"]
            .clone()
    };
    let original = read(&a, &id);
    assert_eq!(original["turns"].as_array().unwrap().len(), 2);
    let native = read(&b, target);
    assert_eq!(native["projectId"], p);
    assert_eq!(native["turns"], json!([]));
    let permit = answer(&b.run(&cmd, 1), 0, "original");
    fs::write(blob, b"corrupt after handoff").unwrap();
    b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert!(baselines().is_empty());
    fs::write(blob, &raw).unwrap();
    assert!(before == files(&a.store));
    let publish = b.confirm(&cmd, "original");
    assert_eq!(
        publish["data"]["commonVersions"][0]["targetThreadId"],
        *target
    );
    let store = Local::open(&a.store).unwrap();
    let version = |m: &Machine| {
        let head = store.read_ref(&namespace(m).device_ref()).unwrap();
        assert_eq!(head.version, 1);
        let bytes = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&bytes).key(), head.object);
        serde_json::from_slice::<Value>(&bytes).unwrap()["versions"][0].clone()
    };
    let left = version(&a);
    let right = version(&b);
    assert_eq!(left["snapshot"], *snap);
    // Project offline search excludes original publications. Authorize exact
    // single-thread exports, then query each independently after reopening.
    for (m, version) in [(&a, &left), (&b, &right)] {
        let snapshot = text(&version["snapshot"]);
        let out = tmp.0.join(snapshot);
        m.confirm(
            &[
                "backup",
                "--thread",
                text(&id),
                "--snapshot",
                snapshot,
                "--output",
                out.to_str().unwrap(),
                "--redaction",
                "original",
            ],
            "original",
        );
        let package = macaron_core::restore::single::inspect(&fs::read(out).unwrap()).unwrap();
        let history = package.query(text(&id)).unwrap();
        let records = history["records"].as_array().unwrap();
        let media = &history["resources"];
        assert_eq!(media.as_array().unwrap().len(), 1);
        assert_eq!(media[0]["record"], 2);
        assert_eq!(media[0]["slot"], 0);
        assert_eq!(media[0]["missing"], false);
        assert_eq!(media[0]["url"], format!("data:image/png;base64,{png}"));
        assert_eq!(media[0]["blob"], json!(ObjectRef::seal(&raw)));
        assert_eq!(records.len(), 4);
        for (n, t) in original["turns"].as_array().unwrap().iter().enumerate() {
            let pair = &records[2 * n..2 * n + 2];
            for (i, r) in pair.iter().enumerate() {
                assert_eq!(r["event"]["turnId"], t["id"]);
                assert_eq!(r["event"]["item"]["id"], t["items"][i]["id"]);
            }
            assert_eq!(
                pair[0]["event"]["item"]["content"][0]["text"],
                t["items"][0]["content"][0]["text"]
            );
            assert_eq!(pair[1]["event"]["item"]["text"], t["items"][1]["text"]);
            assert_eq!(pair[0]["assets"].as_array().unwrap().len(), n);
        }
    }
    let names = baselines();
    assert_eq!(names.len(), 1);
    let record = identity.read_ref(&names[0]).unwrap();
    let baseline: Value = serde_json::from_slice(&identity.get(&record.object).unwrap()).unwrap();
    assert_eq!(baseline[1], id);
    assert_eq!(baseline[2], right);
    assert_eq!(baseline[4], json!([left, target]));
    assert_eq!(b.run(&cmd, 0)["data"]["baselineAdvanced"], false);
    verify_created(&b, row);
    assert_eq!(version(&b), right);
    assert!(targets().iter().all(|t| t == target));
    assert_eq!(
        fs::read_dir(config(&b))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "created"))
            .count(),
        1
    );
    assert_eq!(read(&b, target)["turns"], json!([]));
    assert_eq!(identity.read_ref(&names[0]).unwrap().object, record.object);
    assert_eq!(identity.read_ref(&names[0]).unwrap().version, 1);

    // Probe only the outgoing request, never infer model behavior from fixture replies.
    // Disconnect the shared store and restart the official host before resuming.
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    let listed = targets();
    assert!(listed.iter().all(|t| t == target));
    let offline = read(&b, target);
    assert_eq!(offline["id"], *target);
    assert_eq!(offline["projectId"], p);
    assert_eq!(offline["cwd"], json!(b.root));
    assert_eq!(offline["turns"], json!([]));
    verify_created(&b, row);
    let (tx, rx) = std::sync::mpsc::channel();
    let endpoint = observed_fixture(false, Some(tx));
    let mut host = b.start();
    let resumed = rpc(
        &mut host,
        81,
        "thread/resume",
        json!({"threadId":target,"projectId":p,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
    );
    assert_eq!(resumed["thread"]["id"], *target);
    assert_eq!(resumed["thread"]["cwd"], json!(b.root));
    assert_eq!(resumed["thread"]["turns"], json!([]));
    assert_eq!(resumed["thread"]["projectId"], offline["projectId"]);
    let after = targets();
    assert!(after.iter().all(|t| t == target));
    eprintln!(
        "offline listed before={} after={}",
        listed.len(),
        after.len()
    );
    assert_eq!(read(&b, target)["turns"], offline["turns"]);
    turn(&mut host, 82, target, "B_PROBE");
    let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let input = request["input"].as_array().unwrap();
    let messages = input
        .iter()
        .filter(|m| matches!(m["role"].as_str(), Some("user" | "assistant")))
        .collect::<Vec<_>>();
    let start = messages
        .iter()
        .position(|m| m["content"][0]["text"] == "SCOPE_TEST")
        .unwrap();
    let inherited = &messages[start..];
    assert_eq!(inherited.len(), 5);
    for (n, t) in original["turns"].as_array().unwrap().iter().enumerate() {
        let user = inherited[2 * n];
        assert_eq!(user["role"], "user");
        assert_eq!(
            user["content"][0]["text"],
            t["items"][0]["content"][0]["text"]
        );
        assert_eq!(user["content"].as_array().unwrap().len(), n + 1);
        assert_eq!(inherited[2 * n + 1]["role"], "assistant");
        assert_eq!(
            inherited[2 * n + 1]["content"][0]["text"],
            t["items"][1]["text"]
        );
    }
    assert!(inherited[2]["content"][1]["image_url"] == format!("data:image/png;base64,{png}"));
    assert_eq!(request["input"].to_string().matches(png).count(), 1);
    assert_eq!(inherited[4]["content"][0]["text"], "B_PROBE");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union() {
    union_sample(false, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union_images() {
    union_sample(true, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union_masked_project() {
    union_sample(false, true)
}

fn union_sample(images: bool, masked_project: bool) {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let raw = STANDARD.decode(png).unwrap();
    let tmp = Temp(rpc_temp());
    let (a, mut ha, pa, sa) = Machine::new(&tmp.0.join("a"));
    let (b, mut hb, pb, _) = Machine::new(&tmp.0.join("b"));
    let image = a.root.join("allowed.png");
    let another = a.root.join("another.png");
    let second="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGPY8h8AAmoBtHh2bkwAAAAASUVORK5CYII=";
    let other_bytes = STANDARD.decode(second).unwrap();
    let mut expected = vec![];
    for (i, (m, h, p)) in [(&a, &mut ha, &pa), (&b, &mut hb, &pb)]
        .into_iter()
        .enumerate()
    {
        for j in [0, 2] {
            let id = scope::add(h, 10 + j * 10, &m.root, p);
            if images && i == 0 && j == 0 {
                fs::write(&image, &raw).unwrap();
                mode(&image, 0o600);
                fs::write(&another, &other_bytes).unwrap();
                mode(&another, 0o600);
                rpc(
                    h,
                    14,
                    "turn/start",
                    json!({"threadId":id,"input":[{"type":"text","text":"T1"},{"type":"localImage","path":image},{"type":"localImage","path":another}]}),
                );
                wait_turn(h, &id);
            } else {
                turn(h, 14 + j * 10, &id, &format!("T{}", i + 1 + j as usize));
            }
            let history = rpc(
                h,
                15 + j * 10,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            expected.push((id, history["thread"]["turns"].clone()));
        }
    }
    drop(hb);
    if masked_project {
        rpc(
            &mut ha,
            60,
            "project/update",
            json!({"projectId":pa,"name":"password=RISK_TEST_VALUE"}),
        );
        a.confirm(
            &["backup", "--project", &sa, "--redaction", "original"],
            "original",
        );
        a.confirm(&["backup", "--project", &sa], "mask");
        assert!(files(&a.store)
            .values()
            .any(
                |bytes| serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["publication"]
                    == "mask"
                    && v["members"].as_array().is_some_and(
                        |rows| rows.len() == 2 && rows.iter().all(|m| m["original"].is_null())
                    ))
            ));
    } else if images {
        a.confirm(
            &[
                "backup",
                "--project",
                &sa,
                "--redaction",
                "original",
                "--allow-image",
                image.to_str().unwrap(),
                "--allow-image",
                another.to_str().unwrap(),
            ],
            "original",
        );
        fs::remove_file(&image).unwrap();
        fs::remove_file(&another).unwrap();
    } else {
        a.confirm(&["sync", "--project", &sa], "original");
    }
    let sb = join(&b, &a.store, &pb);
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let members = |m: &Machine| {
        let mut all = m.host_threads();
        let mut count = 0;
        for entry in fs::read_dir(config(m)).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "created") {
                count += 1;
                all.insert((
                    false,
                    serde_json::from_slice(&fs::read(path).unwrap()).unwrap(),
                ));
            }
        }
        assert_eq!(count, 2);
        all
    };
    let mut endpoints = vec![];
    for (m, other, s) in [(&b, &a, &sb), (&a, &b, &sa)] {
        m.confirm(
            &["setup", "--authorize-device", text(&list(other)["device"])],
            "save",
        );
        let cmd = ["sync", "--project", s];
        if images && std::ptr::eq(m, &a) {
            let before = files(&a.store);
            let blob = before.iter().find(|(_, v)| **v == other_bytes).unwrap().0;
            let base = files(&config(m).join("identity"));
            let permit = answer(&m.run(&cmd, 1), 0, "restore");
            let attempt = [&cmd[..], &["--confirm", &permit]].concat();
            for corrupt in [true, false] {
                if corrupt {
                    fs::write(blob, b"broken").unwrap();
                } else {
                    fs::remove_file(blob).unwrap();
                }
                let damaged = files(&a.store);
                let refusal = m.run(&attempt, 1);
                assert!(refusal["error"].is_string());
                assert_eq!(refusal["data"]["reason"], "mediaReview");
                assert_eq!(refusal["data"]["paused"], json!([expected[0].0]));
                assert_eq!(
                    refusal["data"]["mediaIssues"],
                    json!([{"thread":expected[0].0,"slots":[1]}])
                );
                assert!(damaged == files(&a.store));
                fs::write(blob, &other_bytes).unwrap();
                mode(blob, 0o600);
            }
            assert!(before == files(&a.store) && base == files(&config(m).join("identity")));
            let device = list(other)["device"].clone();
            m.confirm(&["setup", "--revoke-device", text(&device)], "save");
            let base = files(&config(m).join("identity"));
            m.run(&attempt, 1);
            assert!(before == files(&a.store) && base == files(&config(m).join("identity")));
            assert!(!fs::read_dir(config(m))
                .unwrap()
                .flatten()
                .any(|e| e.path().extension().is_some_and(|s| s == "created")));
            m.confirm(&["setup", "--authorize-device", text(&device)], "save");
        }
        let permit = answer(&m.run(&cmd, 1), 0, "restore");
        m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
        if images && std::ptr::eq(m, &a) {
            let permit = answer(&m.run(&cmd, 1), 0, "original");
            let stable = files(&a.store);
            let blob = stable.iter().find(|(_, v)| **v == raw).unwrap().0;
            let base = files(&config(m).join("identity"));
            fs::write(blob, b"corrupt").unwrap();
            let damaged = files(&a.store);
            let refusal = m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(refusal["data"]["reason"], "mediaReview");
            assert_eq!(
                refusal["data"]["mediaIssues"],
                json!([{"thread":expected[0].0,"slots":[0]}])
            );
            assert!(files(&a.store) == damaged && base == files(&config(m).join("identity")));
            fs::write(blob, &raw).unwrap();
            assert!(stable == files(&a.store));
        }
        let prompt = m.run(&cmd, 1);
        assert!(
            prompt["confirmations"][0]["id"].is_string(),
            "{:?} {:?}",
            prompt["error"],
            prompt["data"]["reason"]
        );
        let result = m.run(
            &[&cmd[..], &["--confirm", &answer(&prompt, 0, "original")]].concat(),
            0,
        );
        scope_fields(
            &result["data"],
            json!([list(other)["device"]]),
            json!([]),
            json!([list(&c)["device"]]),
        );
        let mut ids = std::collections::BTreeSet::new();
        let mut h = m.start();
        for (n, (id, turns)) in expected.iter().enumerate() {
            let row = result["data"]["commonVersions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["threadId"] == *id)
                .unwrap();
            let tid = row
                .get("targetThreadId")
                .filter(|v| v.is_string())
                .unwrap_or(id);
            assert!(ids.insert((false, text(tid).to_owned())));
            let actual = rpc(
                &mut h,
                100 + n as u64,
                "thread/read",
                json!({"threadId":tid,"includeTurns":true}),
            );
            assert_eq!(
                actual["thread"]["projectId"],
                if std::ptr::eq(m, &a) {
                    pa.clone()
                } else {
                    pb.clone()
                }
            );
            if tid == id {
                assert_eq!(actual["thread"]["turns"], *turns);
            } else {
                verify_created(m, row);
            }
            let snapshot = text(&result["data"]["snapshotId"]);
            let out = tmp.0.join(format!("{snapshot}-{n}"));
            m.confirm(
                &[
                    "backup",
                    "--thread",
                    text(id),
                    "--snapshot",
                    snapshot,
                    "--output",
                    out.to_str().unwrap(),
                    "--redaction",
                    "original",
                ],
                "original",
            );
            let package = macaron_core::restore::single::inspect(&fs::read(out).unwrap()).unwrap();
            let history = package.query(text(id)).unwrap();
            let records = history["records"].as_array().unwrap();
            assert_eq!(records.len(), 4);
            if images && n == 0 {
                assert_eq!(history["resources"].as_array().unwrap().len(), 2);
                assert_eq!(
                    history["resources"][1]["blob"],
                    json!(ObjectRef::seal(&other_bytes))
                );
                assert_eq!(
                    history["resources"][1]["url"],
                    format!("data:image/png;base64,{second}")
                );
                assert_eq!(
                    history["resources"][0]["blob"],
                    json!(ObjectRef::seal(&raw))
                );
                assert_eq!(
                    history["resources"][0]["url"],
                    format!("data:image/png;base64,{png}")
                );
            }
            for k in 0..4 {
                let event = &records[k]["event"];
                assert_eq!(event["turnId"], turns[k / 2]["id"]);
                let source = &turns[k / 2]["items"][k % 2];
                for key in ["id", "type", "content", "text"] {
                    if images && n == 0 && k == 2 && key == "content" {
                        assert_eq!(event["item"][key][0]["text"], source[key][0]["text"]);
                        continue;
                    }
                    assert!(event["item"][key] == source[key], "item mismatch {k} {key}");
                }
            }
        }
        assert_eq!(
            result["data"]["commonVersions"].as_array().unwrap().len(),
            4
        );
        assert_eq!(members(m), ids);
        assert_eq!(m.run(&cmd, 0)["data"]["baselineAdvanced"], false);
        assert_eq!(members(m), ids);
        endpoints.push((m, s, ids, result, files(&config(m).join("identity"))));
    }

    let stable = files(&a.store);
    for &(m, s, ref ids, ref result, ref identity) in &endpoints {
        assert_eq!(
            m.run(&["sync", "--project", s], 0)["data"]["baselineAdvanced"],
            false
        );
        assert!(stable == files(&a.store));
        assert_eq!(members(m), *ids);
        assert!(*identity == files(&config(m).join("identity")));
        let mut host = m.start();
        for row in result["data"]["commonVersions"].as_array().unwrap() {
            let id = &row["threadId"];
            let target = if row["targetThreadId"].is_string() {
                verify_created(m, row);
                &row["targetThreadId"]
            } else {
                id
            };
            let read = rpc(
                &mut host,
                110,
                "thread/read",
                json!({"threadId":target,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["id"], *target);
            if target != id {
                assert_eq!(read["thread"]["turns"], json!([]));
            }
        }
    }

    let base = files(&config(&a).join("identity"));
    turn(&mut ha, 90, &expected[0].0, "LOCAL_NEW_TURN");
    drop(ha);
    let paused = a.run(&["sync", "--project", &sa], 1);
    assert_eq!(
        paused["data"]["reason"],
        if images {
            "mediaReview"
        } else {
            "noCommonVersion"
        }
    );
    assert!(stable == files(&a.store) && base == files(&config(&a).join("identity")));
    let read = rpc(
        &mut a.start(),
        99,
        "thread/read",
        json!({"threadId":expected[0].0,"includeTurns":true}),
    );
    assert_eq!(
        read["thread"]["turns"][2]["items"][0]["content"][0]["text"],
        "LOCAL_NEW_TURN"
    );

    // Only after the retry checks, disconnect storage and inspect each native
    // target's outgoing history. No model response is evidence of delivery.
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    for (m, _, _, result, _) in endpoints {
        let mut count = 0;
        for row in result["data"]["commonVersions"].as_array().unwrap() {
            let target = &row["targetThreadId"];
            if target.is_null() {
                continue;
            }
            count += 1;
            let (_, turns) = expected
                .iter()
                .find(|(id, _)| *id == row["threadId"])
                .unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let endpoint = observed_fixture(false, Some(tx));
            let mut host = m.start();
            let project = if std::ptr::eq(m, &a) { &pa } else { &pb };
            let resumed = rpc(
                &mut host,
                120,
                "thread/resume",
                json!({"threadId":target,"projectId":project,"cwd":m.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
            );
            assert_eq!(resumed["thread"]["id"], *target);
            assert_eq!(resumed["thread"]["projectId"], *project);
            turn(&mut host, 121, target, "UNION_PROBE");
            let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let messages = request["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| matches!(v["role"].as_str(), Some("user" | "assistant")))
                .collect::<Vec<_>>();
            let first = messages
                .iter()
                .position(|v| v["content"][0]["text"] == "SCOPE_TEST")
                .unwrap();
            let inherited = &messages[first..];
            assert_eq!(inherited.len(), 5);
            for n in 0..2 {
                assert_eq!(inherited[2 * n]["role"], "user");
                assert_eq!(
                    inherited[2 * n]["content"][0]["text"],
                    turns[n]["items"][0]["content"][0]["text"]
                );
                assert_eq!(inherited[2 * n + 1]["role"], "assistant");
                assert_eq!(
                    inherited[2 * n + 1]["content"][0]["text"],
                    turns[n]["items"][1]["text"]
                );
            }
            if images && row["threadId"] == expected[0].0 {
                assert_eq!(
                    inherited[2]["content"][1]["image_url"],
                    format!("data:image/png;base64,{png}")
                );
                assert_eq!(request["input"].to_string().matches(png).count(), 1);
                assert_eq!(
                    inherited[2]["content"][2]["image_url"],
                    format!("data:image/png;base64,{second}")
                );
                assert_eq!(request["input"].to_string().matches(second).count(), 1);
            } else {
                assert!(!request["input"].to_string().contains(png));
                assert!(!request["input"].to_string().contains(second));
            }
            assert_eq!(inherited[4]["content"][0]["text"], "UNION_PROBE");
        }
        assert_eq!(count, 2);
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-02-06 TEST-25
fn initial_archive() {
    archive_case(None, false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_append() {
    archive_case(Some(true), false);
    archive_case(Some(false), false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_new_peer_member() {
    archive_case(Some(false), true)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_new_local_backup() {
    archive_case(Some(true), true)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_verified_backup() {
    archive_case(None, true);
}
fn archive_case(append: Option<bool>, extra: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let left = ["sync", "--project", &sync];
    a.confirm(&left, "original");
    let (b, host, q, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &q);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let right = ["sync", "--project", &local];
    let permit = answer(&b.run(&right, 1), 0, "restore");
    let done = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    let target = &done["results"][0]["targetThreadId"];
    b.confirm(&right, "original");
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    a.run(&left, 0);
    let baseline = |m: &Machine| {
        use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
        let path = config(m).join("identity");
        let identity = Local::open(&path).unwrap();
        let prefix = Device::open(Local::open(&path).unwrap())
            .unwrap()
            .namespace(Policy::load(&config(m)).unwrap().dataset())
            .unwrap()
            .baseline();
        let name = files(&path)
            .values()
            .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
            .find_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|n| n.starts_with(&prefix))
                    .map(str::to_owned)
            })
            .unwrap();
        let head = identity.read_ref(&name).unwrap();
        let raw = identity.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let row: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(row[1], id);
        if std::ptr::eq(m, &b) {
            assert_eq!(row[4][1], *target)
        }
        row
    };
    let read = |archive: bool| {
        assert!(a.host_threads().contains(&(archive, text(&id).into())));
        let mut state = vec![];
        for (m, native, project, n) in [(&a, &id, &p, 1), (&b, target, &q, 0)] {
            let mut host = m.start();
            let t = rpc(
                &mut host,
                51,
                "thread/read",
                json!({"threadId":native,"includeTurns":true}),
            );
            let thread = &t["thread"];
            assert_eq!(thread["id"], *native);
            assert_eq!(thread["projectId"], *project);
            assert_eq!(thread["turns"].as_array().unwrap().len(), n);
            if n == 0 {
                let links = rpc(
                    &mut host,
                    52,
                    "thread/attachment/list",
                    json!({"threadId":native}),
                );
                let link = &links["data"][0];
                let owners = rpc(
                    &mut host,
                    53,
                    "thread/attachmentOwner/list",
                    json!({"attachmentType":link["attachmentType"],"identityKey":link["identityKey"]}),
                );
                assert_eq!(owners["data"].as_array().unwrap().len(), 1);
                assert_eq!(owners["data"][0]["threadId"], *native);
                assert_eq!(owners["data"][0]["archived"], archive);
            } else {
                assert!(thread["turns"].to_string().contains("SCOPE_TEST"))
            }
            let projects = rpc(&mut host, 54, "project/list", json!({}));
            let project = projects["data"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["id"] == *project)
                .unwrap();
            state.push(json!([
                thread["turns"],
                project["archived"],
                project["archivedAt"],
                project["metadata"]
            ]));
        }
        state
    };
    if let Some(left_receives) = append {
        if extra {
            let other = scope::add(&mut a.start(), 200, &a.root, &p);
            let (src, send, t, dst, recv) = if left_receives {
                (&b, right, target, &a, left)
            } else {
                (&a, left, &id, &b, right)
            };
            rpc(
                &mut src.start(),
                65,
                "thread/archive",
                json!({"threadId":t}),
            );
            src.confirm(&send, "original");
            if left_receives {
                a.confirm(
                    &["backup", "--project", &sync, "--redaction", "original"],
                    "original",
                );
            }
            let before = baseline(dst);
            let created = || {
                fs::read_dir(config(&b))
                    .unwrap()
                    .flatten()
                    .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
                    .count()
            };
            assert_eq!(created(), 1);
            let store = files(&a.store);
            let prompt = dst.run(&recv, 1);
            assert_eq!(prompt["data"]["reason"], "archiveConfirmation");
            let permit = answer(&prompt, 0, "archive");
            let done = dst.run(&[&recv[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(done["data"]["reason"], "archiveVerified");
            let after = baseline(dst);
            assert_eq!(
                &before.as_array().unwrap()[..5],
                &after.as_array().unwrap()[..5]
            );
            assert_eq!(after[5][1], true);
            assert!(store == files(&a.store));
            assert!(a.host_threads().contains(&(false, text(&other).into())));
            assert_eq!(b.host_threads().len(), 1);
            assert_eq!(created(), 1);
            assert_eq!(read(true)[0][0].as_array().unwrap().len(), 1);
            return;
        }
        let (src, send, t, dst, recv, native, project) = if left_receives {
            (&b, right, target, &a, left, &id, &p)
        } else {
            (&a, left, &id, &b, right, target, &q)
        };
        rpc(
            &mut src.start(),
            60,
            "thread/archive",
            json!({"threadId":t}),
        );
        src.confirm(&send, "original");
        let old = answer(&dst.run(&recv, 1), 0, "archive");
        let mut host = dst.start();
        let endpoint = observed_fixture(false, None);
        rpc(
            &mut host,
            120,
            "thread/resume",
            json!({"threadId":native,"projectId":project,"cwd":dst.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        turn(&mut host, 121, native, "APPEND_LOCAL");
        drop(host);
        let before = baseline(dst);
        let stale = dst.run(&[&recv[..], &["--confirm", &old]].concat(), 1);
        assert_eq!(
            stale["data"]["reason"], "archiveChanged",
            "left={left_receives}"
        );
        assert_eq!(before, baseline(dst));
        for (archived, choice) in [(true, "archive"), (false, "unarchive")] {
            if !archived {
                rpc(
                    &mut src.start(),
                    61,
                    "thread/unarchive",
                    json!({"threadId":t}),
                );
                src.confirm(&send, "original");
            }
            let permit = answer(&dst.run(&recv, 1), 0, choice);
            let done = dst.run(&[&recv[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(done["data"]["reason"], "archiveVerified");
            let after = baseline(dst);
            assert_eq!(after[5][1], archived);
            assert_eq!(before[2], after[2]);
            assert!(dst
                .host_threads()
                .contains(&(archived, text(native).into())));
            let r = rpc(
                &mut dst.start(),
                122,
                "thread/read",
                json!({"threadId":native,"includeTurns":true}),
            );
            assert!(r["thread"]["turns"].to_string().contains("APPEND_LOCAL"));
        }
        return;
    }
    let initial = read(false);
    let apply = |m: &Machine, cmd: &[&str], archive: bool| {
        let request = m.run(cmd, 1);
        assert_eq!(request["data"]["reason"], "archiveConfirmation");
        let permit = answer(&request, 0, if archive { "archive" } else { "unarchive" });
        let base = baseline(m);
        let args = [cmd, &["--confirm", &permit]].concat();
        let done = m.run(&args, 1);
        assert_eq!(done["data"]["reason"], "archiveVerified");
        let after = baseline(m);
        assert_eq!(
            &base.as_array().unwrap()[..5],
            &after.as_array().unwrap()[..5]
        );
        assert_eq!(after[5][1], archive);
        assert_eq!(done["data"]["archiveBaselineAdvanced"], true);
        assert_eq!(read(archive), initial);
        assert_eq!(m.run(&args, 1)["data"]["reason"], "archiveChanged");
        assert_eq!(baseline(m), after);
    };
    if extra {
        let publish = |method: &str| {
            rpc(&mut b.start(), 80, method, json!({"threadId":target}));
            let r = b.confirm(&right, "original");
            assert_eq!(r["data"]["commonVersions"][0]["threadId"], id);
        };
        let backup = ["backup", "--project", &sync, "--redaction", "original"];
        let store = macaron_core::local::Local::open(&a.store).unwrap();
        let original = baseline(&a);
        let mut saved = original[2].clone();
        for archived in [true, false, true, false] {
            publish(if archived {
                "thread/archive"
            } else {
                "thread/unarchive"
            });
            let prior = baseline(&a);
            let before = files(&a.store);
            apply(&a, &left, archived);
            let verified = baseline(&a);
            assert_eq!(verified[5][3], saved);
            let parent: ObjectRef = serde_json::from_value(verified[5][4].clone()).unwrap();
            use macaron_core::storage::ObjectStore;
            let identity = macaron_core::local::Local::open(config(&a).join("identity")).unwrap();
            let raw = identity.get(&parent.key()).unwrap();
            assert_eq!(ObjectRef::seal(&raw), parent);
            assert_eq!(serde_json::from_slice::<Value>(&raw).unwrap(), prior);
            assert_eq!(verified[2], original[2]);
            assert_eq!(latest_version(&store, &a), saved);
            assert!(before == files(&a.store));
            a.confirm(&backup, "original");
            let next = latest_version(&store, &a);
            assert_ne!(next, saved);
            saved = next;
            assert_eq!(baseline(&a), verified);
            assert_eq!(read(archived), initial);
        }

        // An unverified detour must not be hidden by equal endpoint values.
        let verified = baseline(&a);
        for method in ["thread/archive", "thread/unarchive"] {
            rpc(&mut a.start(), 83, method, json!({"threadId":id}));
            a.confirm(&backup, "original");
            let next = latest_version(&store, &a);
            assert_ne!(next, saved);
            saved = next;
            assert_eq!(baseline(&a), verified);
        }
        publish("thread/archive");
        let before = files(&a.store);
        let refused = a.run(&left, 1);
        assert_eq!(refused["data"]["reason"], "archiveUnknown");
        assert!(refused["confirmations"].is_null());
        assert!(before == files(&a.store));
        assert_eq!(baseline(&a), verified);
        assert!(a.host_threads().contains(&(false, text(&id).into())));
        rpc(
            &mut a.start(),
            81,
            "thread/name/set",
            json!({"threadId":id,"name":"PROTECTED_NAME"}),
        );
        a.confirm(&backup, "original");
        let before = files(&a.store);
        let base = baseline(&a);
        let refused = a.run(&left, 1);
        assert_eq!(refused["data"]["reason"], "noCommonVersion");
        assert!(refused["confirmations"].is_null());
        assert_eq!(base, baseline(&a));
        assert!(before == files(&a.store));
        assert!(a.host_threads().contains(&(false, text(&id).into())));
        let read = rpc(
            &mut a.start(),
            82,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["name"], "PROTECTED_NAME");
        assert_eq!(read["thread"]["turns"], initial[0][0]);
        return;
    }
    for (src, t, send, dst, recv) in [(&a, &id, left, &b, right), (&b, target, right, &a, left)] {
        for archive in [true, false] {
            rpc(
                &mut src.start(),
                40,
                if archive {
                    "thread/archive"
                } else {
                    "thread/unarchive"
                },
                json!({"threadId":t}),
            );
            for (m, cmd) in [(src, send), (dst, recv)] {
                if std::ptr::eq(m, dst) {
                    apply(m, &cmd, archive)
                }
                let before = baseline(m);
                let prompt = m.run(&cmd, 1);
                assert_eq!(before, baseline(m));
                assert!(
                    prompt["confirmations"].is_array(),
                    "{:?} {:?}",
                    prompt["data"]["reason"],
                    prompt["error"]
                );
                let permit = answer(&prompt, 0, "original");
                let result = m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 0);
                assert_eq!(result["data"]["commonVersions"][0]["threadId"], id);
            }
            for (m, cmd) in [(src, send), (dst, recv)] {
                m.run(&cmd, 0);
                assert_eq!(baseline(m)[5][1], archive);
                let before = files(&a.store);
                let base = baseline(m);
                assert_eq!(m.run(&cmd, 0)["data"]["baselineAdvanced"], false);
                assert!(before == files(&a.store));
                assert_eq!(base, baseline(m));
                assert_eq!(read(archive), initial);
            }
        }
    }

    rpc(&mut a.start(), 60, "thread/archive", json!({"threadId":id}));
    a.confirm(&left, "original");
    apply(&b, &right, true);
    b.confirm(&right, "original");
    assert_eq!(read(true), initial);
    rpc(
        &mut b.start(),
        60,
        "thread/unarchive",
        json!({"threadId":target}),
    );
    b.confirm(&right, "original");
    apply(&a, &left, false);
    a.confirm(&left, "original");
    assert_eq!(read(false), initial);
    b.run(&right, 0);
    rpc(&mut a.start(), 60, "thread/archive", json!({"threadId":id}));
    a.confirm(&left, "original");
    let request = b.run(&right, 1);
    let permit = answer(&request, 0, "archive");
    let cancel = answer(&request, 0, "cancel");
    assert_eq!(
        b.run(&[&right[..], &["--confirm", &cancel]].concat(), 1)["data"]["reason"],
        "archiveCancelled"
    );
    assert_eq!(
        b.run(&[&right[..], &["--confirm", &permit]].concat(), 1)["data"]["reason"],
        "archiveChanged"
    );
    let permit = answer(&b.run(&right, 1), 0, "archive");
    let before = baseline(&b);
    rpc(
        &mut b.start(),
        61,
        "thread/name/set",
        json!({"threadId":target,"name":"changed"}),
    );
    let refused = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    assert_eq!(refused["data"]["reason"], "dependencyReview");
    assert_eq!(before, baseline(&b));
    assert!(!b.host_threads().contains(&(true, text(target).into())));
}
