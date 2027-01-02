use super::*;
#[path = "initial/organization.rs"]
mod organization;

#[path = "initial/archive.rs"]
mod archive;
#[path = "initial/images.rs"]
mod images;
#[path = "initial/incremental.rs"]
mod incremental;
#[path = "initial/missing_target.rs"]
mod missing_target;
#[path = "initial/offline_status.rs"]
mod offline_status;
#[path = "initial/union.rs"]
mod union;

use crate::authorization::*;
use macaron_app_server::local::data::Access;
use macaron_runtime::sync::{relationship::Request, sources::Policy};

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn joined_project_publication_retries_without_overwrite() {
    join_publication(false)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn joined_batch_rejects_damaged_history_before_retry() {
    join_publication(true)
}
fn join_publication(batch: bool) {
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
            assert!(files(&a.store) == broken && before_local == macaron_state(config(&b), false));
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
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_roundtrip() {
    roundtrip(None)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_pairs_mask_last_repairs_journal() {
    roundtrip(Some(true))
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_pairs_original_last() {
    roundtrip(Some(false))
}
fn verify_created(b: &Machine, row: &Value) -> PathBuf {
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
    config(b).join(format!("restore-{}.created", created[0]))
}
fn scope_fields(data: &Value, selected: Value, excluded: Value, pending: Value) {
    assert_eq!(data["sourceDeviceIds"], selected);
    assert_eq!(data["excluded"], excluded);
    assert_eq!(data["pendingAuthorization"], pending);
    assert!(data.get("sourceReason").is_some());
}
fn initialized_receiver(tmp: &Temp, source: &Machine) -> (Machine, Value, String, Value) {
    let (b, host, project, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &source.store, &project);
    let device = list(source)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    b.confirm(&["init", "--project", &local], "initialize");
    (b, project, local, device)
}

fn roundtrip(pair: Option<bool>) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let cmd = ["sync", "--project", &sync];
    if pair.is_none() {
        let before = files(&a.store);
        let empty = a.run(&cmd, 0);
        assert_eq!(empty["data"]["changed"], 0);
        scope_fields(&empty["data"], json!([]), json!([]), json!([]));
        assert_eq!(empty["data"]["sourceReason"], "noOtherDevices");
        assert!(before == files(&a.store));
    }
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
    let (b, p, local, device) = initialized_receiver(&tmp, &a);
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
    let counts = b.run(&["status", "--offline"], 0)["data"]["threads"].clone();
    assert_eq!(counts["total"], 1);
    assert_eq!(counts["synced"], 1);
    assert_eq!(counts["queryOnly"], 0);
    // Reopen both publications and local baselines independently of the CLI.
    use macaron_runtime::storage::ObjectStore;
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let inspect = |m: &Machine, project: &str| {
        let ns = namespace(m);
        let head = store.read_ref(&ns.device_ref()).unwrap();
        let paired = pair.is_some() && project == sync;
        let raw = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let catalog: Value = serde_json::from_slice(&raw).unwrap();
        let catalog = if let Some(projects) = catalog["projects"].as_array() {
            assert_eq!(head.version, 2);
            assert_eq!(projects.len(), 2);
            assert!(projects.iter().any(|c| c["sync_id"] == "default"));
            projects.iter().find(|c| c["sync_id"] == project).unwrap()
        } else {
            assert_eq!(head.version, if paired { 2 } else { 1 });
            &catalog
        };
        assert_eq!(catalog["sync_id"], project);
        let (generation, baseline) = baseline_for(m, &id);
        assert_eq!(generation, 1);
        let i = usize::from(paired && pair == Some(false));
        assert_eq!(baseline["publication"], catalog["versions"][i]);
        let read = |n: usize| {
            let obj: ObjectRef =
                serde_json::from_value(catalog["versions"][n]["manifest"].clone()).unwrap();
            let bytes = store.get(&obj.key()).unwrap();
            assert!(ObjectRef::seal(&bytes) == obj);
            serde_json::from_slice::<Value>(&bytes).unwrap()
        };
        let raw = read(i);
        assert_eq!(raw["snapshot"], baseline["publication"]["snapshot"]);
        if !paired {
            assert_eq!(catalog["versions"].as_array().unwrap().len(), 1);
        }
        if paired {
            assert_eq!(baseline["publication"]["snapshot"], original);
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
    if pair.is_none() {
        let published = files(&a.store);
        let state = macaron_state(config(&b), false);
        let diff = b.run(&["diff", "--project", &local], 0);
        assert_eq!(diff["data"]["items"][0]["threadId"], id);
        assert_eq!(inspect(&a, &sync), left);
        assert_eq!(inspect(&b, &local), right);
        assert!(published == files(&a.store));
        assert!(state == macaron_state(config(&b), false));
        assert_eq!(diff["data"]["items"].as_array().unwrap().len(), 1);
        b.confirm(&["setup", "--exclude-device", text(&device)], "save");
        let state = macaron_state(config(&b), false);
        let excluded = b.run(&["diff", "--project", &local], 0);
        let members = excluded["data"]["items"].as_array().unwrap();
        assert_eq!(members.len(), 1);
        let row = &members[0];
        assert_eq!(row["threadId"], id);
        assert_eq!(row["reason"], "dependencyReview");
        assert_eq!(row["change"], "unknown");
        assert_eq!(row["direction"], "blocked");
        assert_eq!(row["localObserved"], false);
        let mut host = b.start();
        let actual = &received["results"][0]["targetThreadId"];
        let live = rpc(
            &mut host,
            80,
            "thread/read",
            json!({"threadId":actual,"includeTurns":true}),
        );
        assert_eq!(live["thread"]["id"], *actual);
        assert_eq!(live["thread"]["projectId"], p);
        drop(host);
        assert_eq!(inspect(&b, &local), right);
        assert!(published == files(&a.store));
        assert!(state == macaron_state(config(&b), false));
        b.confirm(&["setup", "--include-device", text(&device)], "save");
    }
    assert_ne!(left["publication"], right["publication"]);
    assert!(left["handoff"].is_null());
    assert_eq!(
        right["handoff"],
        json!([
            left["publication"],
            received["results"][0]["targetThreadId"]
        ])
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
    if pair.is_none() {
        let receiver = || {
            let stable = files(&a.store);
            let state = [&a, &b].map(|m| macaron_state(config(m), false));
            read();
            let diff = b.run(&["diff", "--project", &local], 0);
            let mut service = wire(&b, &a.store, &local, Access::SyncPreview);
            assert_eq!(service.call("SyncDiff", json!({}))["data"], diff["data"]);
            let plan = service.call("SyncPreview", json!({}));
            service.finish();
            let items = &diff["data"]["items"];
            assert_eq!(items.as_array().unwrap().len(), 1);
            assert_eq!(items[0]["threadId"], id);
            assert_eq!(items[0]["reason"], "sameObservedHistory");
            assert_eq!(items[0]["direction"], "none");
            assert_eq!(items[0]["change"], "unchanged");
            let actions = &plan["data"]["actions"];
            assert_eq!(actions.as_array().unwrap().len(), 1);
            assert_eq!(actions[0]["threadId"], id);
            assert_eq!(actions[0]["action"], "unchanged");
            assert_eq!(actions[0]["reason"], items[0]["reason"]);
            assert_eq!(inspect(&a, &sync), left);
            assert_eq!(inspect(&b, &local), right);
            read();
            assert!(stable == files(&a.store));
            assert!(state == [&a, &b].map(|m| macaron_state(config(m), false)));
            (items.clone(), actions.clone())
        };
        let original_rows = receiver();
        scope::add(&mut a.start(), 10, &a.root, &Value::Null);
        a.confirm(&["backup", "--project", "default"], "mask");
        assert_eq!(receiver(), original_rows);
        a.confirm(
            &["setup", "--authorize-device", text(&list(&b)["device"])],
            "save",
        );
        let mut host = a.start();
        rpc(
            &mut host,
            2,
            "thread/resume",
            json!({"threadId":id,"cwd":a.root,"projectId":source_project,"modelProvider":"fixture"}),
        );
        turn(&mut host, 3, &id, "SOURCE_ONLY");
        drop(host);
        let single = check_diff(&a, &b, &sync, &id, target, 2);
        scope::add(&mut b.start(), 10, &b.root, &Value::Null);
        b.confirm(&["backup", "--project", "default"], "mask");
        assert_eq!(check_diff(&a, &b, &sync, &id, target, 2), single);
    }
}

fn check_diff(a: &Machine, b: &Machine, sync: &str, id: &Value, peer: &Value, n: usize) -> Value {
    let read = || {
        [(a, id), (b, peer)].map(|(m, t)| {
            let params = json!({"threadId":t,"includeTurns":true});
            let r = rpc(&mut m.start(), 99, "thread/read", params);
            assert_eq!(r["thread"]["id"], *t);
            (
                r["thread"]["turns"].clone(),
                files(&config(m).join("identity")),
            )
        })
    };
    let prior = read();
    assert_eq!(prior[0].0.as_array().unwrap().len(), n);
    assert_eq!(prior[1].0, json!([]));
    let stable = files(&a.store);
    let diff = a.run(&["diff", "--project", sync], 0);
    let mut service = wire(a, &a.store, sync, Access::SyncPreview);
    assert_eq!(service.call("SyncDiff", json!({}))["data"], diff["data"]);
    service.finish();
    let row = by_thread(&diff["data"]["items"], id);
    assert_eq!(row["direction"], "blocked");
    assert_eq!(row["change"], "unknown");
    assert_eq!(row["reason"], "noCommonVersion");
    let versions = row["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    for m in [a, b] {
        let v = latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), m);
        assert!(versions.contains(&json!({"device":v["device"],"snapshotId":v["snapshot"]})));
    }
    assert!(read() == prior && stable == files(&a.store));
    diff["data"]["items"].clone()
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
fn initial_rename_before_publication() {
    renamed_target(false)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_rename_after_publication() {
    renamed_target(true)
}
fn renamed_target(published: bool) {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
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
        if published && args == cmd {
            assert!(r["confirmations"][0]["id"].is_string());
        } else if !published {
            assert_eq!(r["data"]["reason"], "dependencyReview");
        }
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

fn namespace(m: &Machine) -> macaron_runtime::identity::Namespace {
    macaron_runtime::identity::Device::open(
        macaron_adapters::PLATFORM
            .open(config(m).join("identity"))
            .unwrap(),
    )
    .unwrap()
    .namespace(
        Policy::load(macaron_adapters::PLATFORM, &config(m))
            .unwrap()
            .dataset(),
    )
    .unwrap()
}
fn latest_version(store: &macaron_runtime::local::Local, m: &Machine) -> Value {
    use macaron_runtime::storage::ObjectStore;
    let ns = namespace(m);
    let head = store.read_ref(&ns.device_ref()).unwrap();
    let raw = store.get(&head.object).unwrap();
    assert_eq!(ObjectRef::seal(&raw).key(), head.object);
    let dir: Value = serde_json::from_slice(&raw).unwrap();
    let catalog = dir.get("projects").map_or(&dir, |p| {
        p.as_array()
            .unwrap()
            .iter()
            .find(|c| c["sync_id"] != "default")
            .unwrap()
    });
    catalog["versions"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone()
}

fn created_count(a: &Machine) -> usize {
    fs::read_dir(config(a))
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
        .count()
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
    let status = m.run(&["status", "--offline"], 0);
    let latest = &status["data"]["lastResult"];
    assert_eq!(latest["operation"], "sync");
    assert_eq!(latest["success"], report["success"]);
    assert_eq!(latest["pending"], pending);
    assert_eq!(status["data"]["lastSyncAt"], *time);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_lost_receipt() {
    for backup in [true, false] {
        let tmp = Temp(rpc_temp());
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
        let id = scope::add(&mut host, 10, &a.root, &p);
        let (op, stamp) = if backup {
            ("backup", "lastBackupAt")
        } else {
            ("sync", "lastSyncAt")
        };
        let mut cmd = vec![op, "--project", &sync];
        if backup {
            cmd.extend(["--redaction", "original"]);
        }
        let saved = a.confirm(&cmd, "original");
        let read = || a.run(&["status", "--offline"], 0)["data"].clone();
        let before = read();
        assert!(before[stamp].is_string());
        turn(&mut host, 14, &id, "MARKER_FAILURE");
        drop(host);
        let q = a.run(&cmd, 1);
        let token = text(&q["confirmations"][0]["id"]);
        let state = || (macaron_state(config(&a), false), files(&a.store));
        let clean = state();
        a.run(&[&cmd[..], &["--confirm", "invalid=original"]].concat(), 1);
        assert!(clean == state());
        use macaron_runtime::{
            contracts::{Action, Item, LogicalThreadId, Revision, Task},
            journal::Intent,
            storage::{Key, ObjectStore},
        };
        let task = Task {
            action: Action::Backup,
            selected: vec![Item {
                operation_id: sync.clone(),
                revision: Revision {
                    logical_thread_id: LogicalThreadId(text(&id).into()),
                    source_revision: token.into(),
                },
                target_thread_id: None,
            }],
        };
        let intent = Intent::new(token, a.store.to_str().unwrap(), token, &task).unwrap();
        let snap = uuid::Builder::from_random_bytes(intent.identity()[..16].try_into().unwrap())
            .into_uuid()
            .to_string();
        let mut store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        assert_eq!(
            latest_version(&store, &a)["snapshot"],
            saved["data"]["snapshotId"]
        );
        let key = Key::Named(format!("published-v1:{snap}"));
        store.put(&key, b"collision").unwrap();
        let path = config(&a).join(format!(
            "recent-{}-{}.json",
            text(&before["device"]),
            text(&before["dataset"])
        ));
        let mut expected: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        expected["latest"] = json!([op, false, null]);
        a.run(
            &[&cmd[..], &["--confirm", &answer(&q, 0, "original")]].concat(),
            1,
        );
        // Local stages the completion marker before CAS. A collision must
        // preserve both the published snapshot and the foreign marker.
        assert_ne!(saved["data"]["snapshotId"], snap);
        assert_eq!(
            latest_version(&store, &a)["snapshot"],
            saved["data"]["snapshotId"]
        );
        assert_eq!(store.get(&key).unwrap(), b"collision");
        assert_eq!(
            fs::read(path).unwrap(),
            serde_json::to_vec(&expected).unwrap()
        );
        let stable = state();
        let after = read();
        assert_eq!(after[stamp], before[stamp]);
        assert_eq!(after["lastResult"]["operation"], op);
        assert_eq!(after["lastResult"]["success"], false);
        assert_eq!(after["lastResult"]["pending"], Value::Null);
        assert!(stable == state());
    }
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
fn query_only_then_revocation_invalidates_consent() {
    masked(None)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn older_original_cannot_replace_masked_tip() {
    masked(Some(true))
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn paired_original_requires_risk_review() {
    masked(Some(false))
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
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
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
    let status = b.run(&["status", "--offline"], 0);
    let data = &status["data"];
    let path = config(&b).join(format!(
        "observation-{}-{}.json",
        text(&data["device"]),
        text(&data["dataset"])
    ));
    let mut after = macaron_state(config(&b), false);
    assert!(after.remove(&path).is_some());
    let tip = latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), &a);
    assert_eq!(data["remoteVersion"], tip["snapshot"]);
    if old == Some(false) {
        assert_ne!(data["remoteVersion"], q["data"]["snapshotId"]);
    }
    assert!(before == files(&a.store) && state == after);
    assert_eq!(data["threads"]["total"], 1);
    assert_eq!(
        data["threads"]["queryOnly"],
        usize::from(old != Some(false))
    );
    assert_ne!(data["threads"]["synced"], 1);
    assert!(common_rows(&b).is_empty());
    if old != Some(false) {
        assert_eq!(q["data"]["baselineAdvanced"], false);
        assert_eq!(data["threads"]["synced"], 0);
    }
    if old.is_some() {
        return;
    }
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let cid = list(&c)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&cid)], "save");
    b.confirm(&["init", "--project", &local], "initialize");
    assert_eq!(b.run(&cmd, 1)["data"]["reason"], "ambiguousSources");
    let selected = [&cmd[..], &["--from", text(&cid)]].concat();
    let permit = answer(&b.run(&selected, 1), 0, "restore");
    b.confirm(&["setup", "--revoke-device", text(&cid)], "save");
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    b.run(&[&selected[..], &["--confirm", &permit]].concat(), 1);
    assert!(b.host_threads().is_empty());
    assert!(before == files(&a.store) && state == macaron_state(config(&b), false));
    b.confirm(&["setup", "--authorize-device", text(&cid)], "save");
    assert_eq!(b.run(&selected, 1)["data"]["code"], "INIT_REQUIRED");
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
    b.confirm(&["init", "--project", &local], "initialize");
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
    use macaron_runtime::{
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
    a.confirm(&["init", "--project", &sync], "initialize");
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
        Journal(&macaron_adapters::journal::Disk).run(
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
    images::verify_image_transfer()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union() {
    union::union_sample(false, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union_images() {
    union::union_sample(true, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_union_masked_project() {
    union::union_sample(false, true)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-02-06 TEST-25
fn initial_archive() {
    archive::archive_direction(None, false, None, false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_append_received_on_left() {
    archive::archive_direction(Some(true), false, None, false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_append_received_on_right() {
    archive::archive_direction(Some(false), false, None, false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_new_peer_member() {
    archive::archive_direction(Some(false), true, None, false)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_new_local_backup() {
    archive::archive_direction(Some(true), true, None, false)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn initial_archive_verified_backup() {
    archive::archive_direction(None, true, None, false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_archive_named() {
    archive::archive_direction(None, false, Some(true), false);
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_archive_renamed() {
    archive::archive_direction(None, false, Some(false), false);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn archived_target_on_uncertain_change() {
    archive::archive_direction(None, true, None, true);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn offline_status() {
    offline_status::verify_disconnected_status()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-02-04 / TEST-16
fn sync_increment() {
    incremental::incremental("roundtrip")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_stale() {
    incremental::incremental("stale")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_continuous() {
    incremental::incremental("continuous")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_behind() {
    incremental::incremental("behind")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_fork() {
    incremental::incremental("fork")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_before_publish() {
    incremental::incremental("target")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_partial() {
    incremental::incremental("partial")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_missing_echo() {
    incremental::incremental("missing_echo")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_source_changed() {
    incremental::incremental("source_changed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_pending() {
    incremental::incremental("pending")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_mixed() {
    incremental::incremental("mixed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_batch() {
    incremental::incremental("batch")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_batch_missing_prior() {
    incremental::incremental("batch_missing_prior")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_peer() {
    incremental::incremental("new_peer")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_local() {
    incremental::incremental("new_local")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_local_changed() {
    incremental::incremental("new_local_changed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_left() {
    incremental::incremental("title_left");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_right() {
    incremental::incremental("title_right");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_left_append() {
    incremental::incremental("title_left_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_right_append() {
    incremental::incremental("title_right_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_conflict() {
    incremental::incremental("title_conflict");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_race() {
    incremental::incremental("title_race");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_active() {
    incremental::incremental("title_window_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_independent() {
    incremental::incremental("title_window_right_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pending_remote() {
    incremental::incremental("remote_name");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pending_local() {
    incremental::incremental("local_name");
}

fn assert_only_field_changed(before: &Value, after: &Value, field: &str) {
    let mut expected = before.clone();
    let value = expected.get_mut(field).unwrap();
    let updated = after.get(field).unwrap();
    assert_ne!(value, updated);
    *value = updated.clone();
    assert_eq!(&expected, after);
}

type CommonRow = (PathBuf, Vec<u8>, Value, u64);

fn baseline_for(m: &Machine, id: &Value) -> (u64, Value) {
    let mut rows = common_rows(m).into_iter().filter(|r| r.2["thread"] == *id);
    let (_, _, row, generation) = rows.next().unwrap();
    assert!(rows.next().is_none());
    (generation, row)
}

pub(super) fn common_rows(m: &Machine) -> Vec<CommonRow> {
    use macaron_runtime::storage::ObjectStore;
    let path = config(m).join("identity");
    let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
    let prefix = namespace(m).baseline();
    files(&path)
        .into_iter()
        .filter_map(|(path, bytes)| {
            let item: Value = serde_json::from_slice(&bytes).ok()?;
            let name = item["name"].as_str().filter(|n| n.starts_with(&prefix))?;
            let r = identity.read_ref(name).unwrap();
            let raw = identity.get(&r.object).unwrap();
            assert_eq!(ObjectRef::seal(&raw).key(), r.object);
            let row = serde_json::from_slice(&raw).unwrap();
            Some((path, bytes, row, r.version))
        })
        .collect()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// MNT-02-03 requires 80 coordinated originals and 20 query-only members.
fn status_mixed_coordination() {
    use std::collections::BTreeSet;
    let tmp = Temp(rpc_temp());
    let (a, mut source, p, sync) = Machine::new(&tmp.0.join("a"));
    let ids = (0..80)
        .map(|n| text(&scope::add(&mut source, 10 + n * 10, &a.root, &p)).to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), 80);
    drop(source);
    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
    let read = || b.run(&["status", "--offline"], 0)["data"]["threads"].clone();
    assert!(read().as_object().unwrap().values().all(Value::is_null));
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    assert!(read()["synced"].is_null());
    b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert!(common_rows(&b).is_empty());
    b.confirm(&cmd, "original");
    let baseline = || {
        common_rows(&b)
            .into_iter()
            .map(|(_, _, r, _)| text(&r["thread"]).to_owned())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(baseline(), ids);
    let mut source = a.start();
    let mut masked = BTreeSet::new();
    for n in 0..20 {
        let id = scope::add(&mut source, 10 + n * 10, &a.root, &p);
        turn(&mut source, 13 + n * 10, &id, "password=RISK_TEST_VALUE");
        assert!(masked.insert(text(&id).to_owned()));
    }
    drop(source);
    assert!(ids.is_disjoint(&masked));
    let saved = a.confirm(&["backup", "--project", &sync], "mask");
    let rows = saved["results"].as_array().unwrap();
    let group = |query: bool| {
        rows.iter()
            .filter(|m| m["queryOnly"] == query)
            .map(|m| text(&m["threadId"]).to_owned())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(group(true), masked);
    assert_eq!(group(false), ids);
    let identity = config(&b).join("identity");
    let before = files(&identity);
    let paused = b.run(&cmd, 1);
    assert_eq!(paused["data"]["reason"], "queryOnly");
    assert_eq!(paused["data"]["baselineAdvanced"], false);
    assert!(files(&identity) == before);
    let counts = read();
    assert_eq!(counts["total"], ids.union(&masked).count());
    assert_eq!(counts["queryOnly"], masked.len());
    assert_eq!(counts["synced"], ids.len());
    assert_eq!(read(), counts);
    let rows = recount(&b);
    for id in &ids {
        assert_eq!(rows[id]["synced"], true);
    }
    for id in &masked {
        assert_eq!(rows[id]["queryOnly"], true);
    }
    let page = b.run(&["status", "--offline", "--limit", "1"], 0);
    let cursor = text(&page["data"]["nextCursor"]);
    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    b.run(&cmd, 1);
    let fresh = b.run(&["status", "--offline"], 0);
    let counts = &fresh["data"]["threads"];
    assert_eq!(counts["total"], 100);
    assert_eq!(counts["queryOnly"], 0);
    assert_eq!(counts["synced"], 80);
    assert_eq!(counts["unverified"], 20);
    let rejected = b.run(&["status", "--offline", "--cursor", cursor], 1);
    assert!(text(&rejected["error"]).contains("重新查询"));
    assert!(rejected.get("data").is_none());
    assert_ne!(
        page["data"]["remoteVersion"],
        fresh["data"]["remoteVersion"]
    );
    assert_ne!(
        page["data"]["observationId"],
        fresh["data"]["observationId"]
    );
    assert_eq!(
        recount(&b).keys().cloned().collect::<BTreeSet<_>>(),
        ids.union(&masked).cloned().collect()
    );
    assert!(files(&identity) == before);
    assert_eq!(baseline(), ids);
}

// TEST-30. Reopen the CLI for every page and independently count each set.
pub(super) fn recount(m: &Machine) -> std::collections::BTreeMap<String, Value> {
    let snapshot = m.run(&["status", "--offline"], 0);
    let summary = &snapshot["data"];
    assert_eq!(summary["remoteStatus"], "stale");
    assert!(summary["observationId"].is_string());
    let mut members = std::collections::BTreeMap::new();
    let mut cursor = None::<String>;
    loop {
        let mut args = vec!["status", "--offline", "--limit", "17"];
        if let Some(c) = &cursor {
            args.extend(["--cursor", c]);
        }
        let result = m.run(&args, 0);
        let page = &result["data"];
        for field in [
            "observationId",
            "remoteVersion",
            "remoteScope",
            "remoteObservedAt",
            "threads",
        ] {
            assert_eq!(page[field], summary[field]);
        }
        let rows = page["members"].as_array().unwrap();
        assert!(rows.len() <= 17);
        for row in rows {
            assert!(members
                .insert(text(&row["threadId"]).to_owned(), row.clone())
                .is_none());
        }
        if page["nextCursor"].is_null() {
            break;
        }
        assert_eq!(rows.len(), 17);
        cursor = Some(text(&page["nextCursor"]).to_owned());
    }
    let counts = &summary["threads"];
    assert_eq!(counts["total"], members.len());
    for key in [
        "synced",
        "queryOnly",
        "localChanged",
        "remoteChanged",
        "conflicts",
        "pendingDeletion",
        "unverified",
    ] {
        assert!(members.values().all(|row| row.get(key).is_some()));
        let expected = if members.values().any(|row| row[key].is_null()) {
            Value::Null
        } else {
            json!(members
                .values()
                .filter(|row| row[key].as_bool().unwrap())
                .count())
        };
        assert_eq!(counts[key], expected, "{key}");
    }
    members
}

#[path = "initial/movement.rs"]
mod movement;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01-02 / SYN-01-04
fn init_is_separate_from_data_exchange() {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let init = ["init", "--project", &local];
    let sync = ["sync", "--project", &local];
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    let pair = Request {
        home: &b.home,
        source: &b.host,
        project: Some(&local),
        second: Some("foreign"),
        from: None,
        channel: "cli",
        binding: None,
        run_id: None,
        recover_thread: None,
    };
    let platform = macaron_adapters::PLATFORM;
    assert!(!pair.open(platform).unwrap().verify_only());
    reject_invalid_pair_requests(pair);
    assert_eq!(
        b.run(&["init", "--dry-run"], 0)["data"]["initialized"],
        false
    );
    assert!(state == macaron_state(config(&b), false));
    assert_eq!(b.run(&sync, 0)["data"]["changed"], 0);
    let saved = macaron_state(config(&b), false);
    assert_eq!(b.run(&init, 0)["data"]["initialized"], true);
    assert!(saved == macaron_state(config(&b), false));
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    assert!(pair.open(platform).unwrap().verify_only());
    let state = macaron_state(config(&b), false);
    let plan = preview(&b, &["--project", &local], 0);
    assert_eq!(plan["initialization"][&local], "INIT_REQUIRED");
    assert_eq!(plan["next"], "init");
    let blocked = b.run(&sync, 1);
    assert_eq!(blocked["data"]["code"], "INIT_REQUIRED", "{blocked}");
    assert!(blocked["confirmations"].is_null());
    let q = b.run(&init, 1);
    let cancel = answer(&q, 0, "cancel");
    assert_eq!(
        b.run(&["init", "--confirm", &cancel], 1)["data"]["code"],
        "INIT_CANCELLED"
    );
    assert_eq!(
        b.run(&["init", "--confirm", "invalid=initialize"], 1)["data"]["code"],
        "INIT_STALE"
    );
    assert!(state == macaron_state(config(&b), false));
    let mut rpc = wire(&b, &a.store, &local, Access::Sync);
    assert_eq!(rpc.call("Sync", json!({}))["data"]["code"], "INIT_REQUIRED");
    let prompt = rpc.call("Init", json!({}));
    let token = &prompt["confirmations"][0]["id"];
    assert!(token.is_string(), "{prompt}");
    assert_ne!(token, &q["confirmations"][0]["id"]);
    let wrong = rpc.call(
        "Init",
        json!({"confirmation":q["confirmations"][0]["id"],"choice":"initialize"}),
    );
    assert_eq!(wrong["data"]["code"], "INIT_STALE");
    assert!(state == macaron_state(config(&b), false));
    let done = rpc.call("Init", json!({"confirmation":token,"choice":"initialize"}));
    assert_eq!(done["data"]["initialized"], true, "{done}");
    assert_eq!(done["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store));
    assert!(common_rows(&b).is_empty());
    assert_eq!(
        preview(&b, &["--project", &local], 0)["initialization"][&local],
        "ready"
    );
    let next = b.run(&sync, 1);
    assert_eq!(
        next["confirmations"][0]["options"][0]["value"], "restore",
        "{next}"
    );
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01-06 / TEST-21
fn init_missing_history_requires_current_consent() {
    let tmp = Temp(rpc_temp());
    let (m, project, id) = publish(&tmp.0.join("local"), None);
    let mut host = m.start();
    rpc(&mut host, 42, "thread/delete", json!({"threadId":id}));
    drop(host);
    let before = files(&m.store);
    let state = macaron_state(config(&m), false);
    let sync = ["sync", "--project", &project];
    let init = ["init", "--project", &project];
    let blocked = m.run(&sync, 1);
    assert_eq!(blocked["data"]["code"], "INIT_REQUIRED", "{blocked}");
    assert_eq!(blocked["data"]["review"][0]["missing"], json!([id]));
    let prompt = m.run(&init, 1);
    let token = answer(&prompt, 0, "initialize");
    assert_eq!(
        m.run(&["sync", "--confirm", &token], 1)["data"]["code"],
        "INIT_REQUIRED"
    );
    assert!(state == macaron_state(config(&m), false));
    let mut host = m.start();
    let p = rpc(&mut host, 50, "project/list", json!({"limit":100}));
    let native = &p["data"][0]["id"];
    assert!(native.is_string());
    scope::add(&mut host, 60, &m.root, native);
    drop(host);
    let stale = m.run(&["init", "--confirm", &token], 1);
    assert_eq!(stale["data"]["code"], "INIT_STALE");
    m.confirm(&init, "initialize");
    assert!(common_rows(&m).is_empty());
    assert!(before == files(&m.store));
    assert!(!m.host_threads().iter().any(|(_, t)| id == *t));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01-04 / TEST-15
fn init_corruption_is_not_an_empty_relationship() {
    let tmp = Temp(rpc_temp());
    let (m, host, _, project) = Machine::new(&tmp.0.join("local"));
    drop(host);
    let before = files(&m.store);
    let init = ["init", "--project", &project];
    assert_eq!(m.run(&init, 0)["data"]["initialized"], true);
    let (object, raw) = files(&config(&m).join("identity"))
        .into_iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw)
                .ok()
                .is_some_and(|row| {
                    row["name"]
                        .as_str()
                        .is_some_and(|name| name.starts_with("init:v1:"))
                        && row["peers"].is_object()
                })
        })
        .unwrap();
    fs::write(&object, b"invalid").unwrap();
    let damaged = macaron_state(config(&m), false);
    assert_eq!(
        preview(&m, &["--project", &project], 1)["code"],
        "INIT_STATE_INVALID"
    );
    let diff = m.run(&["diff", "--project", &project], 1);
    assert_eq!(diff["data"]["items"], json!([]));
    assert_eq!(diff["data"]["notices"][0]["reason"], "INIT_STATE_INVALID");
    assert!(damaged == macaron_state(config(&m), false));
    for cmd in ["sync", "init"] {
        let r = m.run(&[cmd, "--project", &project], 1);
        assert_eq!(r["data"]["code"], "INIT_STATE_INVALID", "{r}");
        assert!(damaged == macaron_state(config(&m), false));
    }
    assert!(before == files(&m.store));
    fs::write(object, raw).unwrap();
    assert_eq!(m.run(&init, 0)["data"]["initialized"], true);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01-02: select one project on an authorized device, then grow its catalog.
fn init_pins_remote_project() {
    let tmp = Temp(rpc_temp());
    let (a, chosen, thread) = publish(&tmp.0.join("a"), None);
    let unrelated = |n| {
        let mut host = a.start();
        let (native, extra, path) = scope::bind(&a, &mut host, n);
        let id = scope::add(&mut host, n + 2, &path, &native);
        drop(host);
        a.confirm(
            &["backup", "--project", &extra, "--redaction", "original"],
            "original",
        );
        id
    };
    let excluded = unrelated(40);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let init = ["init", "--project", &local];
    let sync = ["sync", "--project", &local];
    let state = macaron_state(config(&b), false);
    assert_eq!(b.run(&sync, 1)["data"]["code"], "INIT_REQUIRED");
    let q = b.run(&init, 1);
    let choice = format!("initialize:{chosen}");
    assert!(q["confirmations"][0]["options"]
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["value"] == choice));
    for wrong in ["initialize", "initialize:unknown"] {
        let token = answer(&q, 0, wrong);
        assert_eq!(
            b.run(&["init", "--confirm", &token], 1)["data"]["code"],
            "INIT_STALE"
        );
    }
    assert!(state == macaron_state(config(&b), false));
    b.confirm(&init, &choice);
    let another = unrelated(70);
    assert_ne!(local, chosen);
    let before = macaron_state(config(&b), false);
    assert_eq!(b.run(&init, 0)["data"]["initialized"], true);
    let plan = preview(&b, &["--project", &local], 0);
    assert_eq!(plan["threads"], 1);
    assert_eq!(plan["actions"][0]["threadId"], thread);
    let diff = b.run(&["diff", "--project", &local], 0);
    let items = diff["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    for key in ["threadId", "action", "reason"] {
        assert_eq!(items[0][key], plan["actions"][0][key]);
    }
    assert_eq!(items[0]["direction"], "incoming");
    let mut service = wire(&b, &a.store, &local, Access::SyncPreview);
    assert_eq!(service.call("SyncDiff", json!({}))["data"], diff["data"]);
    service.finish();
    assert!(before == macaron_state(config(&b), false));
    let ask = b.run(&sync, 1);
    let permit = answer(&ask, 0, "restore");
    let received = b.run(&[&sync[..], &["--confirm", &permit]].concat(), 1);
    assert_eq!(received["results"][0]["threadId"], thread, "{received}");
    assert_eq!(received["results"].as_array().unwrap().len(), 1);
    verify_created(&b, &received["results"][0]);
    for other in [excluded, another] {
        assert!(!received.to_string().contains(text(&other)));
    }
    b.confirm(&sync, "original");
    assert_eq!(b.run(&sync, 0)["data"]["baselineAdvanced"], false);
}

fn reject_invalid_pair_requests(pair: Request<'_>) {
    for invalid in [
        Request {
            project: None,
            ..pair
        },
        Request {
            second: pair.project,
            ..pair
        },
        Request {
            channel: "rpc",
            ..pair
        },
        Request {
            recover_thread: Some("thread"),
            ..pair
        },
    ] {
        assert!(invalid.open(macaron_adapters::PLATFORM).is_none());
    }
}

#[path = "initial/ownership.rs"]
mod ownership;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_conflict_right_append() {
    incremental::incremental("title_conflict_right_append");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_independent_local_right_append() {
    incremental::incremental("title_window_independent_local_right_append");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_independent_remote_right_append() {
    incremental::incremental("title_window_independent_remote_right_append");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_conflict_history_left_append() {
    incremental::incremental("title_conflict_history_left_append");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_conflict_history_right_append() {
    incremental::incremental("title_conflict_history_right_append");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_evidence() {
    incremental::incremental("title_evidence");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pair_conflict_first() {
    incremental::incremental("title_pair_first");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pair_conflict_last() {
    incremental::incremental("title_pair_last");
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn unattended_access() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = Temp(rpc_temp());
    let (a, sync, _) = publish(&tmp.0.join("a"), None);
    let cmd = ["sync", "--project", &sync];
    crate::candidates::unattended_exit(&a, &cmd, 0);
    let denied = || {
        let before = files(&a.store);
        let identity = config(&a).join("identity");
        let state = files(&identity);
        let blocked = crate::candidates::unattended(&a, &cmd);
        assert_eq!(blocked["data"]["code"], "STORAGE_ACCESS_DENIED");
        assert_eq!(blocked["data"]["published"], false);
        assert!(text(&blocked["error"]).contains("执行账户权限"));
        assert!(!blocked.to_string().contains(a.store.to_str().unwrap()));
        assert!(before == files(&a.store) && state == files(&identity));
    };
    fs::set_permissions(&a.store, fs::Permissions::from_mode(0o500)).unwrap();
    denied();
    fs::set_permissions(&a.store, fs::Permissions::from_mode(0o700)).unwrap();
    crate::candidates::unattended_exit(&a, &cmd, 0);
    #[cfg(target_os = "macos")]
    {
        let chmod = |args: &[&str]| {
            assert!(std::process::Command::new("/bin/chmod")
                .args(args)
                .arg(&a.store)
                .status()
                .unwrap()
                .success());
        };
        chmod(&["+a", "everyone deny add_file,delete_child"]);
        let result = std::panic::catch_unwind(|| {
            assert_eq!(
                a.store.metadata().unwrap().permissions().mode() & 0o777,
                0o700
            );
            denied();
        });
        chmod(&["-N"]);
        result.unwrap();
        crate::candidates::unattended_exit(&a, &cmd, 0);
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "LA03_CODEX 0.180.0, Node 24"]
fn unattended_plugin() {
    plugin_task(false);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "LA03_CODEX 0.180.0, Node 24"]
fn unattended_plugin_revoked() {
    plugin_task(true);
}

#[cfg(target_os = "macos")]
fn plugin_task(revoke: bool) {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let (b, project, local, device) = initialized_receiver(&tmp, &a);
    let args = ["sync", "--project", &local, "--from", text(&device)];
    let permit = answer(&b.run(&args, 1), 0, "restore");
    b.run(&[&args[..], &["--confirm", &permit]].concat(), 1);
    b.confirm(&args, "original");
    let status = || b.run(&["status", "--offline"], 0)["data"].clone();
    let initial = status();
    let version = || latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), &b);
    let tip = version();
    let run = |code: i64, account: &str| {
        let before = files(&a.store);
        let output = std::process::Command::new("node")
            .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .args(["scripts/tests/plugin.mjs", "--test-32"])
            .arg(&tmp.0)
            .arg(binary())
            .arg(account)
            .args([
                text(&initial["dataset"]),
                text(&initial["device"]),
                &local,
                text(&device),
            ])
            .env("ENT_HOST", &b.program)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        let r = &result["report"];
        assert_eq!(result["code"], code, "{:?}", r["error"]);
        assert!(before == files(&a.store));
        assert_eq!(version(), tip);
        if code == 78 {
            assert!(r.is_null());
            return Value::Null;
        }
        if !matches!(account, "current" | "mismatch") {
            assert_eq!(r["outcome"], "unknown", "{r}");
            assert_eq!(r["message"], "结果无法确认，请核实本次任务。");
            assert_eq!(
                r["cliExit"],
                i32::from(matches!(account, "contradiction" | "stale" | "misdirected"))
            );
            let after = status();
            let last = &after["lastResult"];
            assert_eq!(after["dataset"], initial["dataset"]);
            assert_eq!(after["device"], initial["device"]);
            assert_eq!(last["operation"], "sync");
            assert_eq!(last["success"], true);
            assert_eq!(last["run"]["project"], local);
            assert_eq!(last["run"]["sources"], json!([device]));
            assert!(after["lastSyncAt"].is_string());
            if matches!(account, "overlap" | "stale" | "misdirected") {
                assert_eq!(r["receipt"], "unverified");
                assert!(r["lastSyncAt"].is_null());
                assert_ne!(last["run"]["id"], r["runId"]);
                if account == "overlap" {
                    assert_eq!(last["run"]["id"], result["other"]);
                }
            } else {
                assert_eq!(r["receipt"], "recorded");
                assert_eq!(last["run"]["id"], r["runId"]);
                assert_eq!(after["lastSyncAt"], r["lastSyncAt"]);
            }
            return after;
        }
        assert_eq!(r["schemaVersion"], 1);
        assert_eq!(r["success"], code == 0);
        r.clone()
    };
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let other = list(&c)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&other)], "save");
    let state = macaron_state(config(&b), false);
    run(78, "mismatch");
    assert!(state == macaron_state(config(&b), false));
    if !revoke {
        let mut prior = initial.clone();
        for fault in [
            "drop",
            "broken",
            "contradiction",
            "reverse",
            "schema",
            "wrong",
            "overlap",
        ] {
            let after = run(1, fault);
            assert_ne!(
                after["lastResult"]["run"]["id"],
                prior["lastResult"]["run"]["id"]
            );
            assert_ne!(after["lastSyncAt"], prior["lastSyncAt"]);
            prior = after;
        }
    }
    let success = run(0, "current");
    let reused = &success["data"];
    assert_eq!(reused["projectId"], local);
    assert_eq!(reused["published"], false);
    assert_eq!(reused["changed"], false);
    assert_eq!(reused["sourceDeviceIds"], json!([device]));
    assert_eq!(reused["snapshotId"], tip["snapshot"]);
    let reopened = status();
    assert_eq!(reopened["lastResult"]["run"], success["run"]);
    assert_eq!(reopened["lastResult"]["success"], true);
    assert!(reopened["lastSyncAt"].is_string());
    assert_ne!(reopened["lastSyncAt"], initial["lastSyncAt"]);
    assert_eq!(reopened["lastResult"]["operation"], "sync");
    if revoke {
        // Only authorization changes between a successful run and the refusal.
        assert_eq!(reopened["lastResult"]["pending"], json!([]));
        b.confirm(&["setup", "--revoke-device", text(&device)], "save");
        assert_eq!(list(&b)["authorized"], json!([other]));
        let state = macaron_state(config(&b), false);
        let denied = run(1, "current");
        assert_eq!(
            denied["error"],
            "未核实初始化或同步状态，请检查授权、来源和本机状态，结果未知时先查批次。"
        );
        assert!(denied.get("data").is_none() && denied.get("confirmations").is_none());
        assert!(state == macaron_state(config(&b), false));
        assert_eq!(list(&b)["authorized"], json!([other]));
        return;
    }
    let mut host = b.start();
    scope::add(&mut host, 10, &b.root, &project);
    drop(host);
    for fault in ["stale", "misdirected"] {
        let stale = run(1, fault);
        assert_eq!(stale["lastResult"], reopened["lastResult"]);
        assert_eq!(stale["lastSyncAt"], reopened["lastSyncAt"]);
    }
    let pending = &run(1, "current")["data"];
    assert_eq!(pending["sourceDeviceIds"], json!([device]));
    assert_eq!(pending["published"], false);
    assert!(!pending["pending"].as_array().unwrap().is_empty());
    let deferred = status();
    assert_eq!(deferred["lastResult"], reopened["lastResult"]);
    assert_eq!(deferred["lastSyncAt"], reopened["lastSyncAt"]);
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn masked_publication() {
    masked_task(false, false)
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn masked_repeat() {
    masked_task(true, false)
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn masked_batch() {
    masked_task(true, true)
}

#[cfg(unix)]
fn masked_task(repeat: bool, batch: bool) {
    use std::os::unix::fs::PermissionsExt;
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    if batch {
        a.confirm(&["backup", "--redaction", "original"], "original");
        a.run(&["sync", "--project", &sync], 0);
    } else if repeat {
        a.confirm(&["sync", "--project", &sync], "original");
    }
    turn(&mut host, 14, &id, "password=RISK_TEST_VALUE");
    drop(host);
    let cmd = ["sync", "--project", &sync, "--non-interactive"];
    let prior = a.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].clone();
    let baseline = common_rows(&a);
    let status = || a.run(&["status", "--offline"], 0)["data"].clone();
    let run = |alert: bool| {
        let r = a.run(&cmd, 0);
        assert_eq!(r["success"], true);
        assert_eq!(r["data"]["restrictionAlert"], alert);
        assert_eq!(r["data"]["baselineAdvanced"], false);
        assert!(r["data"]["commonVersions"].is_null());
        assert_eq!(r["data"]["publicationStatus"], "verified");
        assert_eq!(r["results"][0]["queryOnly"], true);
        assert_eq!(r["results"][0]["restorable"], false);
        assert!(
            r["data"]["restrictions"][text(&id)]["maskedCount"]
                .as_u64()
                .unwrap()
                > 0
        );
        assert!(text(&r["data"]["notice"]).contains("仅供查询"));
        assert!(baseline == common_rows(&a));
        r["data"].clone()
    };
    assert_eq!(prior.is_string(), repeat);
    assert_eq!(baseline.len(), usize::from(repeat));
    let first = run(true);
    assert_eq!(first["published"], true);
    let state = status();
    assert!(state["lastSyncAt"].is_string());
    assert_ne!(state["lastSyncAt"], prior);
    assert_eq!(state["lastResult"]["success"], true);
    let saved = files(&a.store);
    if repeat {
        let second = run(false);
        assert_eq!(first["restrictions"], second["restrictions"]);
        assert_eq!(second["published"], false);
        assert_eq!(first["snapshotId"], second["snapshotId"]);
        assert!(saved == files(&a.store));
        let mut host = a.start();
        let other = scope::add(&mut host, 20, &a.root, &p);
        turn(&mut host, 24, &other, "password=RISK_TEST_VALUE");
        drop(host);
        let changed = run(true);
        assert_eq!(changed["queryOnly"], 2);
        if !batch {
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            );
            let paired = run(false);
            assert_eq!(paired["snapshotId"], changed["snapshotId"]);
            assert_eq!(paired["published"], false);
        }
        let saved = files(&a.store);
        fs::set_permissions(&a.store, fs::Permissions::from_mode(0o500)).unwrap();
        let denied = a.run(&cmd, 1);
        assert_eq!(denied["data"]["code"], "STORAGE_ACCESS_DENIED");
        assert_ne!(denied["data"]["restrictionAlert"], false);
        assert!(saved == files(&a.store));
        fs::set_permissions(&a.store, fs::Permissions::from_mode(0o700)).unwrap();
    } else {
        let (b, _, local, _) = initialized_receiver(&tmp, &a);
        let paused = b.run(&["sync", "--project", &local, "--non-interactive"], 1);
        assert_eq!(paused["data"]["reason"], "queryOnly");
        assert!(b.host_threads().is_empty());
        assert!(b.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].is_null());
        assert!(saved == files(&a.store));
        let target = saved
            .iter()
            .find(|(_, b)| b.windows(8).any(|w| w == b"\"masked\""))
            .unwrap()
            .0;
        fs::write(target, b"damaged").unwrap();
        let failed = a.run(&cmd, 1);
        assert_eq!(failed["success"], false);
        assert_ne!(failed["data"]["restrictionAlert"], false);
        assert_eq!(status()["lastSyncAt"], state["lastSyncAt"]);
    }
    assert!(baseline == common_rows(&a));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn masked_project_risks() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    rpc(
        &mut host,
        60,
        "project/update",
        json!({"projectId":p,"name":"password=RISK_TEST_VALUE"}),
    );
    let run = |alert: bool| {
        let r = a.run(&["sync", "--project", &sync, "--non-interactive"], 0);
        let d = &r["data"];
        assert_eq!(d["cutoffs"][0]["threadId"], id);
        assert_eq!(d["cutoffs"][0]["unstableTail"], false);
        assert!(d["cutoffs"][0]["saved"].is_null());
        assert_eq!(d["restrictionAlert"], alert);
        assert_eq!(d["baselineAdvanced"], false);
        assert!(common_rows(&a).is_empty());
        assert_eq!(r["results"][0]["queryOnly"], true);
        let restriction = &d["restrictions"][text(&id)];
        assert_eq!(r["results"][0]["maskedCount"], restriction["maskedCount"]);
        restriction.clone()
    };
    let project = run(true);
    assert_eq!(project, json!({"maskedCount":1,"risks":"{Password: 1}"}));
    assert_eq!(run(false), project);
    turn(&mut host, 61, &id, "api_key=RISK_TEST_VALUE");
    drop(host);
    let mixed = run(true);
    assert_eq!(
        mixed,
        json!({"maskedCount":2,"risks":"{ApiKey: 1, Password: 1}"})
    );
    assert_eq!(run(false), mixed);
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn masked_revocation() {
    use macaron_adapters::provider::{Client, StdioServer};
    use std::os::unix::fs::PermissionsExt;
    for reuse in [false, true] {
        // Reconnect after planning for publication, then independently for readback.
        for revoke_at in [2, 3] {
            let tmp = Temp(rpc_temp());
            let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
            let id = scope::add(&mut host, 10, &a.root, &p);
            let cmd = ["sync", "--project", &sync];
            a.confirm(&cmd, "original");
            turn(&mut host, 14, &id, "password=RISK_TEST_VALUE");
            drop(host);
            if reuse {
                let r = a.run(&[&cmd[..], &["--non-interactive"]].concat(), 0);
                assert_eq!(r["data"]["restrictionAlert"], true);
            }
            let stamp = || a.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].clone();
            let snapshot = || {
                (
                    latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), &a),
                    files(&a.store),
                )
            };
            let before = snapshot();
            let rows = common_rows(&a);
            assert_eq!(rows.len(), 1);
            let time = stamp();
            assert!(time.is_string());
            let request = Request {
                home: &a.home,
                source: &a.host,
                project: Some(&sync),
                second: None,
                run_id: None,
                recover_thread: None,
                from: None,
                channel: "cli",
                binding: None,
            };
            let mut calls = 0;
            let mut at_revocation = None;
            let result = macaron_runtime::sync::Sync::unattended(
                request.open(macaron_adapters::PLATFORM).unwrap(),
                macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                None,
                |write| {
                    assert!(!write);
                    calls += 1;
                    if calls == revoke_at {
                        at_revocation = Some(snapshot());
                        fs::set_permissions(&a.store, fs::Permissions::from_mode(0o500)).unwrap();
                    }
                    Client::connect_capture(StdioServer::spawn(&a.program, &a.host).ok()?).ok()
                },
            );
            fs::set_permissions(&a.store, fs::Permissions::from_mode(0o700)).unwrap();
            let frozen = at_revocation.unwrap();
            if reuse || revoke_at == 2 {
                assert!(before == frozen);
            } else {
                assert_ne!(before.0["snapshot"], frozen.0["snapshot"]);
            }
            assert!(
                result.is_none_or(
                    |r| r["success"] == false && r["data"]["restrictionAlert"].is_null()
                ),
                "reuse={reuse} phase={revoke_at}"
            );
            assert!(frozen == snapshot());
            assert!(rows == common_rows(&a));
            assert_eq!(stamp(), time);
        }
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn stable_save() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, sync) = Machine::new(&tmp.0);
    let active = scope::add(&mut host, 10, &m.root, &p);
    let ordinary = scope::add(&mut host, 20, &m.root, &p);
    let caller = scope::add(&mut host, 30, &m.root, &p);
    for (n, id) in [&active, &ordinary, &caller].into_iter().enumerate() {
        rpc(
            &mut host,
            40 + n as u64,
            "thread/name/set",
            json!({"threadId":id,"name":"AUTOMATION"}),
        );
    }
    drop(host);
    let args = ["sync", "--project", &sync];
    m.confirm(&args, "original");
    let inspect = |r: &Value, count: usize, ordinary_count: usize| {
        use macaron_runtime::{
            backup::Scope, redaction, repository, segments::Source, storage::ObjectStore,
        };
        let store = macaron_adapters::PLATFORM.open(&m.store).unwrap();
        let policy = Policy::load(macaron_adapters::PLATFORM, &config(&m)).unwrap();
        let scope = Scope {
            dataset: policy.dataset(),
            device: policy.device(),
            sync_id: &sync,
            native_project: text(&p),
            threads: &[text(&active), text(&caller), text(&ordinary)],
        };
        let versions = repository::versions(&store, &scope).unwrap();
        let v = versions.last().unwrap();
        let bytes = store.get(&v.manifest.key()).unwrap();
        assert!(ObjectRef::seal(&bytes) == v.manifest);
        let manifest: Value = serde_json::from_slice(&bytes).unwrap();
        let members = manifest["members"].as_array().unwrap();
        assert_eq!(members.len(), 3);
        for id in [&active, &ordinary, &caller] {
            let member = members.iter().find(|x| x["thread"] == *id).unwrap();
            let turns = member["info"]["turns"].as_array().unwrap();
            let n = if id == &ordinary {
                ordinary_count
            } else if id == &caller {
                count.min(2)
            } else {
                count
            };
            if count == 3 && id == &active {
                assert_eq!(turns[2]["status"], "interrupted");
            }
            assert_eq!(turns.len(), n);
            let saved = &r["data"]["cutoffs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["threadId"] == *id)
                .unwrap()["saved"];
            assert_eq!(saved["snapshotId"], v.snapshot);
            assert_eq!(saved["turnId"], turns[n - 1]["id"]);
            let source = Source {
                thread: text(id).into(),
                revision: v.snapshot.clone(),
                snapshot: v.snapshot.clone(),
            };
            let receipt = serde_json::from_value(member["receipt"].clone()).unwrap();
            let copy = redaction::reopen(&store, &receipt, &source).unwrap();
            let records = copy.native_candidate().unwrap();
            let messages = records
                .iter()
                .filter(|r| r.event["item"]["type"] == "userMessage")
                .map(|r| text(&r.event["item"]["content"][0]["text"]))
                .collect::<Vec<_>>();
            let expected = if id == &ordinary {
                ["SCOPE_TEST", "ORDINARY_NEW", "AFTER_INTERRUPT"]
            } else {
                ["SCOPE_TEST", "IN_FLIGHT", "IN_FLIGHT"]
            };
            assert!(messages == expected[..n]);
        }
    };
    let auto = |code| {
        let out = m
            .command(binary())
            .env("CODEX_THREAD_ID", text(&caller))
            .args(args)
            .args(["--non-interactive", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let before = files(&m.store);
    for _ in 0..3 {
        inspect(&auto(0), 1, 1);
        assert!(before == files(&m.store));
    }
    let (mut writer, release) = active_turn(&m, &p, &active);
    let (mut invocation, finish) = active_turn(&m, &p, &caller);
    let mut observer = m.start();
    let read = rpc(
        &mut observer,
        1,
        "thread/read",
        json!({"threadId":active,"includeTurns":true}),
    );
    let turns = rpc(
        &mut observer,
        2,
        "thread/turns/list",
        json!({"threadId":active,"sortDirection":"asc","itemsView":"full"}),
    );
    assert_eq!(read["thread"]["status"]["type"], "notLoaded");
    assert_eq!(turns["data"][1]["status"], "interrupted");
    assert!(turns["data"][1]["completedAt"].is_null());
    let row = |r: &Value, id: &Value| {
        r["data"]["cutoffs"]
            .as_array()
            .unwrap_or_else(|| panic!("missing: {}", r["error"]))
            .iter()
            .find(|x| x["threadId"] == *id)
            .unwrap()
            .clone()
    };
    let r = auto(1);
    inspect(&r, 1, 1);
    let implicit = m.run(&["sync", "--non-interactive"], 1);
    assert_eq!(implicit["data"]["cutoffs"], r["data"]["cutoffs"]);
    assert_eq!(row(&r, &caller)["unstableTail"], true);
    assert_eq!(row(&r, &ordinary)["unstableTail"], false);
    assert_eq!(r["data"]["baselineAdvanced"], false);
    assert!(r["results"].is_null());
    assert_eq!(r["data"]["reason"], "unstableTail", "{}", r["error"]);
    assert_eq!(row(&r, &active)["saved"]["turnId"], turns["data"][0]["id"]);
    assert_eq!(row(&r, &ordinary)["saved"]["turnCount"], 1);
    assert_eq!(row(&r, &caller)["saved"]["turnCount"], 1);
    assert_eq!(row(&r, &active)["unstableTail"], true);
    assert!(before == files(&m.store));
    release.send(()).unwrap();
    finish.send(()).unwrap();
    wait_turn(&mut writer, &active);
    wait_turn(&mut invocation, &caller);
    drop((writer, invocation));
    let q = auto(1);
    inspect(&q, 1, 1);
    assert_eq!(row(&q, &caller)["candidate"]["turnCount"], 2);
    assert_eq!(row(&q, &active)["candidate"]["turnCount"], 2);
    assert_eq!(row(&q, &active)["saved"]["turnCount"], 1);
    assert!(q["data"]["pending"].is_array() && before == files(&m.store));
    m.confirm(&args, "original");
    let after = files(&m.store);
    for _ in 0..2 {
        let r = auto(0);
        inspect(&r, 2, 1);
        assert_eq!(row(&r, &active)["saved"]["turnCount"], 2);
        assert!(after == files(&m.store));
    }
    let (mut writer, release) = active_turn(&m, &p, &active);
    let read = |s: &mut StdioServer| {
        rpc(
            s,
            10,
            "thread/turns/list",
            json!({"threadId":active,"sortDirection":"asc","itemsView":"full"}),
        )["data"][2]
            .clone()
    };
    let append_ordinary = |msg| {
        let mut other = m.start();
        rpc(
            &mut other,
            1,
            "thread/resume",
            json!({"threadId":ordinary,"projectId":p,"cwd":m.root,"modelProvider":"fixture"}),
        );
        turn(&mut other, 2, &ordinary, msg);
    };
    append_ordinary("ORDINARY_NEW");
    let busy = auto(1);
    assert_eq!(busy["data"]["reason"], "unstableTail");
    assert_eq!(
        busy["data"]["pending"],
        json!([{"decision":"deferred","next":"sync","threadId":ordinary}])
    );
    assert_eq!(row(&busy, &active)["saved"]["turnCount"], 2);
    assert!(row(&busy, &active)["candidate"].is_null());
    assert_eq!(row(&busy, &ordinary)["candidate"]["turnCount"], 2);
    assert!(after == files(&m.store));
    let current = read(&mut writer);
    assert_eq!(current["status"], "inProgress");
    rpc(
        &mut writer,
        11,
        "turn/interrupt",
        json!({"threadId":active,"turnId":current["id"]}),
    );
    drop((writer, release));
    let interrupted = read(&mut m.start());
    assert_eq!(interrupted["status"], "interrupted");
    assert!(interrupted["completedAt"].is_number());
    let pending = auto(1);
    assert_eq!(row(&pending, &active)["candidate"]["turnCount"], 3);
    assert_eq!(row(&pending, &active)["unstableTail"], false);
    assert_eq!(row(&pending, &active)["saved"]["turnCount"], 2);
    assert!(pending["data"]["pending"].is_array());
    assert_eq!(row(&pending, &ordinary)["candidate"]["turnCount"], 2);
    assert!(after == files(&m.store));
    m.confirm(&args, "original");
    let archived = files(&m.store);
    for _ in 0..2 {
        let r = auto(0);
        inspect(&r, 3, 2);
        assert_eq!(row(&r, &active)["saved"]["turnId"], interrupted["id"]);
        assert_eq!(row(&r, &active)["unstableTail"], false);
        assert!(archived == files(&m.store));
    }
    append_ordinary("AFTER_INTERRUPT");
    let next = auto(1);
    inspect(&next, 3, 2);
    assert!(row(&next, &active)["candidate"].is_null());
    assert_eq!(row(&next, &ordinary)["candidate"]["turnCount"], 3);
    assert!(next["data"]["pending"].is_array() && archived == files(&m.store));
    m.confirm(&args, "original");
    let final_store = files(&m.store);
    inspect(&auto(0), 3, 3);
    assert!(final_store == files(&m.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn busy_apply() {
    incremental::incremental("busy_auto")
}

fn active_turn(m: &Machine, p: &Value, id: &Value) -> (StdioServer, std::sync::mpsc::Sender<()>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate);
    let url = controlled_fixture(false, Some(tx), "", "DELAYED", move || {
        let _ = gate
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(90));
    });
    let mut writer = m.start();
    rpc(
        &mut writer,
        1,
        "thread/resume",
        json!({"threadId":id,"cwd":m.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0}}}}),
    );
    rpc(
        &mut writer,
        2,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"IN_FLIGHT"}]}),
    );
    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    (writer, release)
}
