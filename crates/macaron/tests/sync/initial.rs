use super::*;
use crate::authorization::*;
use macaron_app_server::local::data::Access;
use macaron_runtime::sync::sources::Policy;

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
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let inspect = |m: &Machine, project: &str| {
        let path = config(m).join("identity");
        let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
        let ns = Device::open(macaron_adapters::PLATFORM.open(&path).unwrap())
            .unwrap()
            .namespace(
                Policy::load(macaron_adapters::PLATFORM, &config(m))
                    .unwrap()
                    .dataset(),
            )
            .unwrap();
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
        let read = |n: usize| {
            let obj: ObjectRef =
                serde_json::from_value(catalog["versions"][n]["manifest"].clone()).unwrap();
            let bytes = store.get(&obj.key()).unwrap();
            assert!(ObjectRef::seal(&bytes) == obj);
            serde_json::from_slice::<Value>(&bytes).unwrap()
        };
        let raw = read(i);
        assert_eq!(raw["snapshot"], baseline[2]["snapshot"]);
        if !paired {
            assert_eq!(catalog["versions"].as_array().unwrap().len(), 1);
        }
        if paired {
            assert_eq!(baseline[2]["snapshot"], original);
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

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-01
fn initial_missing_and_restore() {
    changed_source();
    missing(false, true);
    for restore_only in [true, false] {
        missing(restore_only, false)
    }
}

fn latest_version(store: &macaron_runtime::local::Local, m: &Machine) -> Value {
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let ns = Device::open(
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
    .unwrap();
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
    let deferred = a.run(
        &[&cmd[..], &["--confirm", &answer(&plan, 0, "defer")]].concat(),
        1,
    );
    assert_eq!(deferred["results"][0]["decision"], "deferred");
    let plan = a.run(&cmd, 1);
    assert_eq!(plan["data"]["recoverThreadId"], id);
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
    use macaron_runtime::storage::ObjectStore;
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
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
    assert_eq!(created_count(&a), 0);
    let denied = a.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert_ne!(denied["data"]["baselineAdvanced"], true);
    assert!(
        denied["results"].is_null()
            || denied["results"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["prepared"] == false && r["targetThreadId"].is_null())
    );
    assert_eq!(created_count(&a), 0);
    let next = a.run(&cmd, 1);
    assert_eq!(next["data"]["snapshotId"], v["snapshot"], "{next}");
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

fn missing(restore_only: bool, two: bool) {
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
    if two {
        rpc(
            &mut a.start(),
            43,
            "thread/delete",
            json!({"threadId":ids[1]}),
        );
        return deferred_pair(&a, &b, &sync, &ids, &d, &saved);
    }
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
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let ns = |m: &Machine| {
        Device::open(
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
    };
    let path = config(&a).join("identity");
    let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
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
        for _ in 0..2 {
            let after = read();
            assert_eq!(after[stamp], before[stamp]);
            assert_eq!(after["lastResult"]["operation"], op);
            assert_eq!(after["lastResult"]["success"], false);
            assert_eq!(after["lastResult"]["pending"], Value::Null);
        }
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
    use base64::{engine::general_purpose::STANDARD, Engine};
    use macaron_runtime::{identity::Device, storage::ObjectStore};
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
            json!({"projectId":p,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":10}),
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
    let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
    let namespace = |m: &Machine| {
        Device::open(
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
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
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
        let package = macaron_runtime::restore::single::inspect(
            macaron_adapters::PLATFORM,
            &fs::read(out).unwrap(),
        )
        .unwrap();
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
            let package = macaron_runtime::restore::single::inspect(
                macaron_adapters::PLATFORM,
                &fs::read(out).unwrap(),
            )
            .unwrap();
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
    if !images && !masked_project {
        let id = &expected[0].0;
        let peer = &by_thread(&endpoints[0].3["data"]["commonVersions"], id)["targetThreadId"];
        check_diff(&a, &b, &sa, id, peer, 3);
    }
    let paused = a.run(&["sync", "--project", &sa], 1);
    if images {
        assert_eq!(paused["data"]["reason"], "mediaReview");
    } else {
        // A proved text append is not a same-version echo. Require a new
        // publication decision, and retain the missing-evidence refusal.
        assert!(!answer(&paused, 0, "original").is_empty());
        let file = common_rows(&a)
            .into_iter()
            .find(|x| x.2[1] == expected[0].0)
            .unwrap()
            .0;
        let path = &file;
        let away = tmp.0.join("missing-baseline");
        fs::rename(path, &away).unwrap();
        let denied = a.run(&["sync", "--project", &sa], 1);
        fs::rename(away, path).unwrap();
        assert_eq!(denied["data"]["reason"], "noCommonVersion");
        assert!(denied["confirmations"].is_null());
    }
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
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_archive_named() {
    named_archive(None, false, Some(true));
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_archive_renamed() {
    named_archive(None, false, Some(false));
}
fn archive_case(append: Option<bool>, extra: bool) {
    named_archive(append, extra, None);
}
fn named_archive(append: Option<bool>, extra: bool, named: Option<bool>) {
    archive_direction(append, extra, named, false);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn archived_target_on_uncertain_change() {
    archive_direction(None, true, None, true);
}

fn archive_direction(append: Option<bool>, extra: bool, named: Option<bool>, reverse: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let rename = || {
        rpc(
            &mut a.start(),
            31,
            "thread/name/set",
            json!({"threadId":id,"name":"ARCHIVE_TITLE"}),
        );
    };
    if named == Some(true) {
        rename();
    }
    let masked = (extra && append.is_none() && !reverse)
        .then(|| a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone());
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
    if let Some(first) = named {
        if !first {
            rename();
            a.confirm(&left, "original");
        }
        assert_eq!(b.run(&right, 1)["data"]["reason"], "titleVerified");
        if first {
            b.run(&right, 0);
        } else {
            b.confirm(&right, "original");
        }
        // Archive before the sender has synchronized the acknowledgement.
    }
    let baseline = |m: &Machine| {
        use macaron_runtime::{identity::Device, storage::ObjectStore};
        let path = config(m).join("identity");
        let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
        let prefix = Device::open(macaron_adapters::PLATFORM.open(&path).unwrap())
            .unwrap()
            .namespace(
                Policy::load(macaron_adapters::PLATFORM, &config(m))
                    .unwrap()
                    .dataset(),
            )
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
    let read_pair = |archive: bool, peer_archive: bool| {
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
            if named.is_some() {
                assert_eq!(thread["name"], "ARCHIVE_TITLE");
            }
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
                assert_eq!(owners["data"][0]["archived"], peer_archive);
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
    let read = |archive| read_pair(archive, archive);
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
            if left_receives {
                let permit = answer(&b.run(&right, 1), 0, "restore");
                b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
                rpc(
                    &mut b.start(),
                    70,
                    "thread/unarchive",
                    json!({"threadId":target}),
                );
                b.confirm(&right, "original");
                rpc(
                    &mut a.start(),
                    71,
                    "thread/delete",
                    json!({"threadId":other}),
                );
                let before = files(&a.store);
                let select = ["sync", "--project", &sync, "--recover-thread", text(&other)];
                let prompt = a.run(&select, 1);
                assert_eq!(prompt["data"]["recoverThreadId"], other, "{prompt}");
                assert_eq!(
                    prompt["data"]["snapshotId"],
                    latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), &b)
                        ["snapshot"]
                );
                let _ = answer(&prompt, 0, "restore");
                assert_eq!(baseline(&a), after);
                assert!(before == files(&a.store));
                assert!(a.host_threads().contains(&(true, text(&id).into())));
                let permit = answer(&a.run(&left, 1), 0, "unarchive");
                let done = a.run(&[&left[..], &["--confirm", &permit]].concat(), 1);
                assert_eq!(done["data"]["reason"], "archiveVerified");
                assert_eq!(baseline(&a)[5][1], false);
                assert!(a.host_threads().contains(&(false, text(&id).into())));
            }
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
        let status = || m.run(&["status", "--offline"], 0)["data"].clone();
        let previous = status();
        let request = m.run(cmd, 1);
        assert_eq!(request["data"]["reason"], "archiveConfirmation");
        assert_eq!(status()["lastResult"], previous["lastResult"]);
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
        assert_eq!(after[8], base[8]);
        assert_eq!(done["data"]["archiveBaselineAdvanced"], true);
        let pending = status();
        assert_eq!(pending["lastSyncAt"], previous["lastSyncAt"]);
        assert_eq!(pending["lastResult"]["operation"], "sync");
        assert_eq!(pending["lastResult"]["success"], false);
        assert_eq!(read(archive), initial);
        assert_eq!(m.run(&args, 1)["data"]["reason"], "archiveChanged");
        assert_eq!(status()["lastResult"], pending["lastResult"]);
        assert_eq!(baseline(m), after);
    };
    if extra {
        let publish = |method: &str| {
            rpc(&mut b.start(), 80, method, json!({"threadId":target}));
            let r = b.confirm(&right, "original");
            assert_eq!(r["data"]["commonVersions"][0]["threadId"], id);
        };
        let backup = ["backup", "--project", &sync, "--redaction", "original"];
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let preview = |same: bool| {
            let before = files(&a.store);
            let base = [baseline(&a), baseline(&b)];
            let diff = a.run(&["diff", "--project", &sync], 0);
            let row = by_thread(&diff["data"]["items"], &id);
            let versions = row["versions"].as_array().unwrap();
            assert_eq!(versions.len(), 2);
            for m in [&a, &b] {
                let v = latest_version(&store, m);
                assert!(
                    versions.contains(&json!({"device":v["device"],"snapshotId":v["snapshot"]}))
                );
            }
            let mut service = wire(&a, &a.store, &sync, Access::SyncPreview);
            let plan = service.call("SyncPreview", json!({}));
            service.finish();
            let action = by_thread(&plan["data"]["actions"], &id);
            assert_eq!(row["change"], if same { "unchanged" } else { "unknown" });
            assert_eq!(action["action"], if same { "unchanged" } else { "pause" });
            assert_eq!(base, [baseline(&a), baseline(&b)]);
            assert!(before == files(&a.store));
        };
        preview(true);
        let original = baseline(&a);
        let mut saved = original[2].clone();
        if let Some(masked) = masked {
            use macaron_adapters::storage::local::try_directory_lock;
            use macaron_runtime::local::LockMode;
            let before = files(&a.store);
            let mut consent = wire(&a, &a.store, &sync, Access::Both);
            let request = consent.call("Consent", json!({}));
            let grant = consent.call(
                "Consent",
                json!({"confirmation":request["confirmations"][0]["id"],"choice":"grant"}),
            );
            assert_eq!(grant["data"]["offlineRead"], "granted");
            consent.finish();
            let local = latest_version(&store, &a);
            let lookup = ["thread", "read", text(&id), "--snapshot", text(&masked)];
            assert!(a
                .run(
                    &[
                        "thread",
                        "read",
                        text(&id),
                        "--snapshot",
                        text(&local["snapshot"])
                    ],
                    1
                )
                .get("data")
                .is_none());
            let expected = a.run(&lookup, 0);
            assert_eq!(expected["data"]["threadId"], id);
            let mut service = wire(&a, &a.store, &sync, Access::Sync);
            let guard = try_directory_lock(&a.store, LockMode::Shared).unwrap();
            assert_eq!(service.call("Sync", json!({})), false);
            service.finish();
            let denied = a.run(&left, 1);
            assert!(denied["confirmations"].is_null());
            assert_eq!(a.run(&lookup, 0)["data"], expected["data"]);
            drop(guard);
            assert!(before == files(&a.store));
            assert_eq!(baseline(&a), original);
            let mut service = wire(&a, &a.store, &sync, Access::Sync);
            assert_eq!(service.call("Sync", json!({}))["success"], true);
            service.finish();
            a.run(&left, 0);
        }
        for archived in [true, false, true, false]
            .into_iter()
            .take(if reverse { 1 } else { 4 })
        {
            publish(if archived {
                "thread/archive"
            } else {
                "thread/unarchive"
            });
            preview(false);
            let prior = baseline(&a);
            let before = files(&a.store);
            apply(&a, &left, archived);
            let verified = baseline(&a);
            assert_eq!(verified[5][3], saved);
            let parent: ObjectRef = serde_json::from_value(verified[5][4].clone()).unwrap();
            use macaron_runtime::storage::ObjectStore;
            let identity = macaron_adapters::PLATFORM
                .open(config(&a).join("identity"))
                .unwrap();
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
            preview(true);
            assert_eq!(baseline(&a), verified);
            assert_eq!(read(archived), initial);
        }

        // An unverified detour must not be hidden by equal endpoint values.
        let verified = baseline(&a);
        let mut detour = ["thread/archive", "thread/unarchive"];
        if reverse {
            detour.reverse();
        }
        for method in detour {
            rpc(&mut a.start(), 83, method, json!({"threadId":id}));
            a.confirm(&backup, "original");
            let next = latest_version(&store, &a);
            assert_ne!(next, saved);
            saved = next;
            assert_eq!(baseline(&a), verified);
        }
        publish(detour[0]);
        let before = files(&a.store);
        let refused = a.run(&left, 1);
        assert_eq!(refused["data"]["reason"], "archiveUnknown");
        assert!(refused["confirmations"].is_null());
        assert!(before == files(&a.store));
        assert_eq!(baseline(&a), verified);
        if reverse {
            assert_eq!(read_pair(true, false), initial);
            return;
        }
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
    let live = rpc(
        &mut b.start(),
        62,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(live["thread"]["name"], "changed");
    assert!(!b.host_threads().contains(&(true, text(target).into())));
}

// TEST-30. The trusted launcher issues a separate service credential.
fn status_wire(m: &Machine, status: bool) -> Wire {
    use macaron_app_server::local::{Local, Server};
    let local = Local {
        host: macaron_app_server::in_process::Host {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            connect: macaron_adapters::provider::connect,
            diagnose: macaron_adapters::provider::diagnose,
        },
        home: m.home.clone(),
        source: m.host.clone(),
        target: m.store.clone(),
        program: m.program.clone(),
    };
    let bind = if status {
        Server::bind_status
    } else {
        Server::bind
    };
    let (service, addr, key) = bind(local, Default::default()).unwrap();
    let mut w = Wire::connect(addr, key, "", move || service.serve_one().unwrap());
    w.init();
    w
}

fn request(w: &mut Wire, method: &str) -> Value {
    use std::io::{BufRead, Write};
    let params = if method == "Status" {
        json!({"offline":true})
    } else {
        json!({})
    };
    let frame = json!({"token":w.token,"host":w.addr,"origin":format!("http://{}",w.addr),"rpc":{"id":4,"jsonrpc":"2.0","method":method,"params":params}});
    writeln!(w.socket.get_mut(), "{frame}").unwrap();
    let mut line = String::new();
    if w.socket.read_line(&mut line).unwrap() == 0 {
        return Value::Null;
    }
    serde_json::from_str(&line).unwrap()
}

fn set_proxy(command: &mut Command, proxy: &str) {
    for key in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ] {
        command.env(key, proxy);
    }
}

// Only the parent makes the RPC connection. The server may initiate connections
// solely to the parent's counting socket. Pass the token over a private socket pair.
#[cfg(target_os = "macos")]
fn sandbox_status(m: &Machine) -> Wire {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
        os::{fd::OwnedFd, unix::net::UnixStream},
    };
    let (parent, client) = UnixStream::pair().unwrap();
    let counter = TcpListener::bind("127.0.0.1:0").unwrap();
    counter.set_nonblocking(true).unwrap();
    let blocked = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = counter.local_addr().unwrap();
    let profile = format!(
        r#"(version 1)(allow default)(deny file-write*)(deny network-outbound)(allow network-outbound (remote ip "localhost:{}"))"#,
        addr.port()
    );
    let mut command = m.command("/usr/bin/sandbox-exec");
    set_proxy(&mut command, &format!("http://{addr}"));
    let mut child = command
        .args(["-p", &profile])
        .arg(env::current_exe().unwrap())
        .args(["--exact", "initial::offline_status", "--ignored"])
        .env(
            "MNT_STATUS_CONTROL",
            blocked.local_addr().unwrap().to_string(),
        )
        .stdin(OwnedFd::from(client))
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(parent).read_line(&mut line).unwrap();
    let (endpoint, key) = line.trim().split_once(' ').unwrap();
    // Drain exactly the positive control before Initialize.
    drop(counter.accept().unwrap());
    let mut wire = Wire::connect(endpoint.parse().unwrap(), key.into(), "", move || {
        assert!(child.wait().unwrap().success());
        assert_eq!(
            counter.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    });
    wire.init();
    wire
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn offline_status() {
    #[cfg(target_os = "macos")]
    if let Ok(blocked) = env::var("MNT_STATUS_CONTROL") {
        use macaron_app_server::local::{Local, Server};
        use std::net::TcpStream;
        assert_eq!(
            TcpStream::connect(blocked).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        drop(
            TcpStream::connect(
                env::var("HTTP_PROXY")
                    .unwrap()
                    .strip_prefix("http://")
                    .unwrap(),
            )
            .unwrap(),
        );
        let local = Local {
            host: macaron_app_server::in_process::Host {
                platform: macaron_adapters::PLATFORM,
                log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                connection: None,
                connect: macaron_adapters::provider::connect,
                diagnose: macaron_adapters::provider::diagnose,
            },
            home: env::var_os("HOME").unwrap().into(),
            source: env::var_os("CODEX_HOME").unwrap().into(),
            program: PathBuf::new(),
            target: PathBuf::new(),
        };
        let (service, addr, key) = Server::bind_status(local, Default::default()).unwrap();
        use std::{
            io::Write,
            os::{fd::AsFd, unix::net::UnixStream},
        };
        let mut private = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned().unwrap());
        writeln!(private, "{addr} {key}").unwrap();
        service.serve_one().unwrap();
        return;
    }
    let tmp = Temp(rpc_temp());
    let (a, mut source, project, sync) = Machine::new(&tmp.0.join("a"));
    scope::add(&mut source, 10, &a.root, &project);
    let publish = || {
        a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        )
    };
    publish();
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let read = || b.run(&["status", "--offline"], 0)["data"].clone();
    let unknown = |v: Value| {
        assert_eq!(v["remoteStatus"], "unknown");
        assert!(v["remoteObservedAt"].is_null() && v["remoteVersion"].is_null());
        let counts = v["threads"].as_object().unwrap();
        assert_eq!(counts.len(), 8);
        assert!(counts.values().all(Value::is_null));
    };
    let disconnected = |expected: &Value| {
        let detached = tmp.0.join("offline");
        fs::rename(&a.store, &detached).unwrap();
        let before = macaron_state(config(&b), false);
        #[cfg(target_os = "macos")]
        for _ in 0..2 {
            let out = b
                .command("/usr/bin/sandbox-exec")
                .args([
                    "-p",
                    "(version 1)(allow default)(deny network*)(deny file-write*)",
                    &binary(),
                    "status",
                    "--offline",
                    "--json",
                ])
                .output()
                .unwrap();
            assert!(out.status.success());
            assert_eq!(
                serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"]["remoteVersion"],
                expected["remoteVersion"]
            );
        }
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let proxy = format!("http://{}", listener.local_addr().unwrap());
        for _ in 0..2 {
            let mut command = b.command(binary());
            set_proxy(&mut command, &proxy);
            let out = command
                .args(["status", "--offline", "--json"])
                .output()
                .unwrap();
            assert!(out.status.success());
            let cli: Value = serde_json::from_slice(&out.stdout).unwrap();
            #[cfg(target_os = "macos")]
            let mut w = sandbox_status(&b);
            #[cfg(not(target_os = "macos"))]
            let mut w = status_wire(&b, true);
            let rpc = request(&mut w, "Status");
            w.finish();
            assert!(before == macaron_state(config(&b), false));
            assert_eq!(rpc["result"]["data"]["lastResult"]["pending"], Value::Null);
            for v in [&cli["data"], &rpc["result"]["data"]] {
                if expected["remoteVersion"].is_null() {
                    unknown(v.clone());
                    continue;
                }
                assert_eq!(v["remoteStatus"], "stale");
                assert_eq!(v["remoteVersion"], expected["remoteVersion"]);
                assert_eq!(v["remoteObservedAt"], expected["remoteObservedAt"]);
                assert_ne!(v["checkedAt"], v["remoteObservedAt"]);
                assert_eq!(v["threads"]["total"], 1);
                assert!(v["threads"]["synced"].is_null());
            }
        }
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(before == macaron_state(config(&b), false));
        fs::rename(detached, &a.store).unwrap();
    };
    let empty = read();
    disconnected(&empty);
    unknown(read());
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);
    let first = read();
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let version = latest_version(&store, &a)["snapshot"].clone();
    assert!(version.is_string());
    assert_eq!(first["lastResult"], empty["lastResult"]);
    assert_eq!(first["remoteVersion"], version);
    assert_eq!(
        first["remoteScope"],
        json!({"device":device,"project":sync})
    );
    assert!(first["remoteObservedAt"].is_string() && first["lastSyncAt"].is_null());
    let permit = answer(&q, 0, "restore");
    let result = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert_eq!(result["results"][0]["prepared"], true);
    let old = read();
    assert_ne!(old["remoteObservedAt"], first["remoteObservedAt"]);
    assert_eq!(old["remoteVersion"], version);
    let observation = config(&b).join(format!(
        "observation-{}-{}.json",
        text(&old["device"]),
        text(&old["dataset"])
    ));
    let bytes = fs::read(&observation).unwrap();
    b.run(&["backup", "--project", &Uuid::new_v4().to_string()], 1);
    let failed = read();
    assert_eq!(failed["lastResult"]["operation"], "backup");
    assert_eq!(failed["lastResult"]["success"], false);
    assert_ne!(failed["lastResult"], old["lastResult"]);
    assert_eq!(failed["remoteObservedAt"], old["remoteObservedAt"]);
    assert!(bytes == fs::read(&observation).unwrap());
    disconnected(&old);
    let before = macaron_state(config(&b), false);
    for (status, method, bad) in [
        (true, "Status", true),
        (true, "Doctor", false),
        (false, "Status", false),
    ] {
        let mut w = status_wire(&b, status);
        if bad {
            w.token = "wrong".into()
        }
        assert!(request(&mut w, method).is_null());
        w.finish();
    }
    assert!(before == macaron_state(config(&b), false));

    let mut w = status_wire(&b, true);
    b.configure(&b.store);
    assert_ne!(read()["dataset"], old["dataset"]);
    unknown(read());
    assert_eq!(request(&mut w, "Status")["error"]["code"], -32000);
    w.finish();
    b.configure(&a.store);
    assert_eq!(read()["remoteVersion"], version);
    scope::add(&mut source, 20, &a.root, &project);
    drop(source);
    publish();
    let next = latest_version(&store, &a)["snapshot"].clone();
    assert_ne!(version, next);
    b.run(&cmd, 1);
    let new = read();
    assert_eq!(new["remoteVersion"], next);
    assert_ne!(old["remoteObservedAt"], new["remoteObservedAt"]);
    assert_eq!(new["threads"]["total"], 2);
    let path = observation;
    let saved = fs::read(&path).unwrap();
    fs::write(&path, b"{}").unwrap();
    unknown(read());
    fs::write(path, saved).unwrap();
    let mut w = status_wire(&b, true);
    b.confirm(&["setup", "--revoke-device", text(&device)], "save");
    assert_eq!(request(&mut w, "Status")["error"]["code"], -32000);
    w.finish();
    unknown(read());
}

fn deferred_pair(
    a: &Machine,
    b: &Machine,
    sync: &str,
    ids: &[Value],
    normal: &Value,
    saved: &Value,
) {
    use macaron_runtime::storage::ObjectStore;
    let evidence = || {
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let refs = [a, b].map(|m| {
            let v = latest_version(&store, m);
            let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
            let bytes = store.get(&manifest.key()).unwrap();
            assert!(ObjectRef::seal(&bytes) == manifest);
            let s: Value = serde_json::from_slice(&bytes).unwrap();
            for id in &ids[..2] {
                assert!(s["members"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|m| m["thread"] == *id));
            }
            (v, s["members"].clone(), files(&config(m).join("identity")))
        });
        (refs, files(&a.store))
    };
    let peer_targets = || {
        let mut host = b.start();
        for (i, row) in saved["data"]["commonVersions"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let tid = if row["threadId"] == *normal {
                normal
            } else {
                &row["targetThreadId"]
            };
            let t = rpc(
                &mut host,
                80 + i as u64,
                "thread/read",
                json!({"threadId":tid,"includeTurns":true}),
            );
            assert_eq!(t["thread"]["id"], *tid);
            assert_eq!(
                t["thread"]["turns"].as_array().unwrap().len(),
                usize::from(tid == normal)
            );
        }
    };
    peer_targets();
    assert_eq!(created_count(a), 0);
    let before = evidence();
    let cmd = ["sync", "--project", sync];
    let expected = a.host_threads();
    let peer = b.host_threads();
    assert_eq!(expected.len(), 1);
    let q = a.run(&cmd, 1);
    let apply = |args: &[&str], plan: &Value, choice: &str| {
        a.run(
            &[args, &["--confirm", &answer(plan, 0, choice)]].concat(),
            1,
        )
    };
    let received = apply(&cmd, &q, "restore");
    let rows = received["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["prepared"] == true)
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1, "{received}");
    assert_eq!(rows[0]["threadId"], *normal);
    // A prepared, empty native target may be readable before listing.
    let read = |row: &Value| {
        let id = &row["targetThreadId"];
        let t = rpc(
            &mut a.start(),
            51,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(t["thread"]["id"], *id);
        assert_eq!(t["thread"]["turns"], json!([]));
    };
    read(rows[0]);
    let listed = a.host_threads();
    assert!(expected.is_subset(&listed));
    assert!(listed
        .difference(&expected)
        .all(|(_, id)| rows[0]["targetThreadId"] == *id));
    let unchanged = || {
        peer_targets();
        assert_eq!(created_count(a), 1);
        read(rows[0]);
        assert_eq!(a.host_threads(), listed);
        assert_eq!(b.host_threads(), peer);
        assert!(before == evidence());
    };
    unchanged();
    let plan = a.run(&cmd, 1);
    let first = &plan["data"]["recoverThreadId"];
    assert!(ids[..2].contains(first));
    let other = ids[..2].iter().find(|id| *id != first).unwrap();
    assert!(plan["confirmations"][0]["options"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["value"] == "defer"));
    let time = a.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].clone();
    assert!(time.is_string());
    let held = apply(&cmd, &plan, "defer");
    check_pending(a, &held, &time, plan["data"]["paused"].clone());
    assert_eq!(held["data"]["baselineAdvanced"], false);
    assert_eq!(held["data"]["published"], false);
    assert!(held["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["threadId"] == *first && r["decision"] == "deferred" && r["prepared"] == false));
    let rejected = apply(&cmd, &plan, "restore");
    assert!(rejected["results"].is_null(), "{rejected}");
    unchanged();
    let select = ["sync", "--project", sync, "--recover-thread", text(other)];
    let second = a.run(&select, 1);
    assert_eq!(second["data"]["recoverThreadId"], *other, "{second}");
    let pending = second["data"]["paused"].as_array().unwrap();
    assert_eq!(pending.len(), 2);
    assert!(pending.contains(first) && pending.contains(other));
    let wrong = apply(&select, &a.run(&cmd, 1), "restore");
    assert!(wrong["results"].is_null(), "{wrong}");
    unchanged();
    let restored = apply(&select, &second, "restore");
    let target = restored["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["threadId"] == *other)
        .unwrap();
    assert_eq!(target["prepared"], true, "{restored}");
    read(target);
    assert_eq!(created_count(a), 2);
    peer_targets();
    let next = a.run(&cmd, 1);
    assert_eq!(next["data"]["paused"], json!([first]), "{next}");
    assert_eq!(next["data"]["recoverThreadId"], *first);
    read(rows[0]);
    let after = a.host_threads();
    assert!(listed.is_subset(&after));
    assert!(after
        .difference(&listed)
        .all(|(_, id)| target["targetThreadId"] == *id));
    assert_eq!(b.host_threads(), peer);
    assert!(before == evidence());
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
// SYN-02-04 / TEST-16
fn sync_increment() {
    incremental("roundtrip")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_stale() {
    incremental("stale")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_continuous() {
    incremental("continuous")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_behind() {
    incremental("behind")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_fork() {
    incremental("fork")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_before_publish() {
    incremental("target")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_partial() {
    incremental("partial")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_missing_echo() {
    incremental("missing_echo")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_source_changed() {
    incremental("source_changed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_pending() {
    incremental("pending")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_mixed() {
    incremental("mixed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_batch() {
    incremental("batch")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_batch_missing_prior() {
    incremental("batch_missing_prior")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_peer() {
    incremental("new_peer")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_local() {
    incremental("new_local")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_increment_new_local_changed() {
    incremental("new_local_changed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_left() {
    incremental("title_left");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_right() {
    incremental("title_right");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_left_append() {
    incremental("title_left_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_right_append() {
    incremental("title_right_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_conflict() {
    incremental("title_conflict");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_race() {
    incremental("title_race");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_active() {
    incremental("title_window_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_window_independent() {
    incremental("title_window_right_append");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pending_remote() {
    incremental("remote_name");
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn sync_title_pending_local() {
    incremental("local_name");
}
fn incremental(case: &str) {
    #[track_caller]
    fn publish_sync(m: &Machine, cmd: &[&str]) {
        let q = m.run(cmd, 1);
        assert!(
            q["confirmations"][0]["id"].is_string(),
            "publish {:?} {:?} {:?}",
            q["error"],
            q["data"]["reason"],
            q["data"]["paused"].as_array().map(Vec::len)
        );
        let token = answer(&q, 0, "original");
        m.run(&[cmd, &["--confirm", &token]].concat(), 0);
    }
    let tmp = Temp(rpc_temp());
    let (a, mut host, ap, left) = Machine::new(&tmp.0.join("a"));
    let first = scope::add(&mut host, 10, &a.root, &ap);
    let sibling = (matches!(case, "pending" | "mixed" | "remote_name" | "local_name"))
        .then(|| scope::add(&mut host, 20, &a.root, &ap));
    drop(host);
    let ac = ["sync", "--project", &left];
    publish_sync(&a, &ac);
    let (b, host, bp, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let right = join(&b, &a.store, &bp);
    let bc = ["sync", "--project", &right];
    let allow = |m: &Machine, peer: &Machine| {
        m.confirm(
            &["setup", "--authorize-device", text(&list(peer)["device"])],
            "save",
        );
    };
    fn received<'a>(r: &'a Value, id: &Value) -> &'a Value {
        let rows = r["results"].as_array().unwrap();
        rows.iter().find(|x| x["threadId"] == *id).unwrap()
    }
    let receive_id = |m: &Machine, cmd: &[&str], id: &Value| {
        let token = answer(&m.run(cmd, 1), 0, "restore");
        let r = m.run(&[cmd, &["--confirm", &token]].concat(), 1);
        let row = received(&r, id);
        assert_eq!(
            row["prepared"], true,
            "{:?} {:?}",
            r["error"], row["reason"]
        );
        verify_created(m, row);
        row["targetThreadId"].clone()
    };
    let receive = |m: &Machine, cmd: &[&str]| receive_id(m, cmd, &first);
    let append = |m: &Machine, p: &Value, id: &Value, msg: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        let endpoint = observed_fixture(false, Some(tx));
        let mut s = m.start();
        let resumed = rpc(
            &mut s,
            2,
            "thread/resume",
            json!({"threadId":id,"cwd":m.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        assert_eq!(resumed["thread"]["id"], *id);
        turn(&mut s, 3, id, msg);
        if case == "roundtrip" && matches!(msg, "A_TWO" | "B_PROBE") {
            let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let messages = request["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| matches!(v["role"].as_str(), Some("user" | "assistant")))
                .collect::<Vec<_>>();
            let start = messages
                .iter()
                .position(|v| v["content"][0]["text"] == "SCOPE_TEST")
                .unwrap();
            let history = &messages[start..];
            let expected = ["SCOPE_TEST", "B_ONE", "A_TWO", "B_PROBE"];
            let n = if msg == "A_TWO" { 3 } else { 4 };
            assert_eq!(history.len(), 2 * n - 1);
            for (index, item) in history.iter().enumerate() {
                if index % 2 == 0 {
                    assert_eq!(item["role"], "user");
                    assert_eq!(item["content"][0]["text"], expected[index / 2]);
                } else {
                    assert_eq!(item["role"], "assistant");
                }
            }
        }
    };
    allow(&b, &a);
    let added = std::cell::OnceCell::new();
    let unchanged = std::cell::RefCell::new(None::<Vec<Value>>);
    let inspect = |m: &Machine, project: &Value, sync: &str, expected: &[&str]| {
        use macaron_runtime::{
            backup::Scope, redaction, repository, segments::Source, storage::ObjectStore,
        };
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let policy = Policy::load(macaron_adapters::PLATFORM, &config(m)).unwrap();
        let scope = Scope {
            dataset: policy.dataset(),
            device: policy.device(),
            sync_id: sync,
            native_project: text(project),
            threads: &[text(&first)],
        };
        let versions = repository::versions(&store, &scope).unwrap();
        let v = versions.last().unwrap();
        let bytes = store.get(&v.manifest.key()).unwrap();
        assert!(ObjectRef::seal(&bytes) == v.manifest);
        let manifest: Value = serde_json::from_slice(&bytes).unwrap();
        let members = manifest["members"].as_array().unwrap();
        let companion = sibling.as_ref().or_else(|| added.get());
        assert_eq!(members.len(), if companion.is_some() { 2 } else { 1 });
        let member = members.iter().find(|x| x["thread"] == first).unwrap();
        let events = |id: &Value| {
            let row = members.iter().find(|x| x["thread"] == *id).unwrap();
            let receipt = serde_json::from_value(row["receipt"].clone()).unwrap();
            let source = Source {
                thread: text(id).into(),
                revision: v.snapshot.clone(),
                snapshot: v.snapshot.clone(),
            };
            let copy = redaction::reopen(&store, &receipt, &source).unwrap();
            copy.native_candidate()
                .unwrap()
                .iter()
                .map(|r| r.event.clone())
                .collect::<Vec<_>>()
        };
        if let Some(other) = companion {
            let events = events(other);
            if case == "batch" {
                let users = events
                    .iter()
                    .filter(|e| e["item"]["type"] == "userMessage")
                    .map(|e| text(&e["item"]["content"][0]["text"]))
                    .collect::<Vec<_>>();
                assert!(users == ["SCOPE_TEST"] || users == ["SCOPE_TEST", "Y_MORE"]);
            }
            let mut saved = unchanged.borrow_mut();
            let extra = events
                .iter()
                .filter(|e| e["item"]["content"][0]["text"] == "Y_MORE")
                .count();
            if matches!(case, "mixed" | "batch") && extra > 0 {
                assert_eq!(extra, 1);
                let prior = saved.as_ref().unwrap();
                if (project == &bp) == (case == "mixed") {
                    assert!(prior == &events)
                }
                assert!(events.starts_with(prior));
                *saved = Some(events);
            } else {
                assert!(
                    !events.is_empty() && *saved.get_or_insert_with(|| events.clone()) == events
                );
            }
        }
        if case == "continuous" && project == &ap && expected.len() >= 3 {
            let turns = member["info"]["turns"].as_array().unwrap();
            let origin = &turns[1]["inherited"];
            assert_eq!(origin["device"], list(&b)["device"]);
            assert_eq!(origin["snapshot"], turns[2]["inherited"]["snapshot"]);
            let b_policy = Policy::load(macaron_adapters::PLATFORM, &config(&b)).unwrap();
            let bs = Scope {
                dataset: b_policy.dataset(),
                device: b_policy.device(),
                sync_id: &right,
                native_project: text(&bp),
                threads: &[text(&first)],
            };
            assert_eq!(
                origin["snapshot"],
                repository::versions(&store, &bs)
                    .unwrap()
                    .last()
                    .unwrap()
                    .snapshot
            );
        }
        let records = events(&first);
        let users = records
            .iter()
            .filter(|e| e["item"]["type"] == "userMessage")
            .map(|e| text(&e["item"]["content"][0]["text"]))
            .collect::<Vec<_>>();
        assert!(users == expected);
        records
    };
    let targets_and_receipts = |m: &Machine| {
        // thread/list may omit empty targets. Include every creation receipt.
        let receipts = fs::read_dir(config(m))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "created"))
            .map(|path| {
                let id: String = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                (path, Uuid::parse_str(&id).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        (m.host_threads(), receipts)
    };
    let refused = |r: &Value| {
        assert!(r["data"]["targetThreadId"].is_null());
        assert!(r["results"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|x| x["prepared"] != true && x["targetThreadId"].is_null()));
    };
    let retry = |m: &Machine, cmd: &[&str]| {
        let before = files(&a.store);
        let refs = files(&config(m).join("identity"));
        let targets = targets_and_receipts(m);
        let r = m.run(cmd, 0);
        let status = m.run(&["status", "--offline"], 0);
        let last = &status["data"]["lastResult"];
        assert_eq!(last["operation"], "sync");
        assert_eq!(last["success"], true);
        assert!(status["data"]["lastSyncAt"].is_string());
        assert!(targets == targets_and_receipts(m));
        assert_eq!(r["data"]["baselineAdvanced"], false);
        assert!(before == files(&a.store) && refs == files(&config(m).join("identity")));
    };
    let prefix = inspect(&a, &ap, &left, &["SCOPE_TEST"]);
    let b1 = receive(&b, &bc);
    publish_sync(&b, &bc);

    allow(&a, &b);

    let targets = || (targets_and_receipts(&a), targets_and_receipts(&b));
    let state = || (files(&a.store), targets());
    let partial = |m: &Machine, cmd: &[&str], id: &Value| {
        let time = m.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].clone();
        assert!(time.is_string());
        let r = m.run(cmd, 1);
        assert_eq!(r["data"]["baselineAdvanced"], true);
        assert_eq!(r["data"]["paused"], json!([id]));
        check_pending(m, &r, &time, json!([id]));
        r
    };
    if matches!(case, "remote_name" | "local_name") {
        let y = sibling.as_ref().unwrap();
        let y_target = common_rows(&b)
            .into_iter()
            .find(|r| r.2[1] == *y)
            .unwrap()
            .2[4][1]
            .clone();
        let (path, old, _) = common_rows(&a)
            .into_iter()
            .find(|r| r.2[1] == first)
            .unwrap();
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let saved = common_rows(&a);
        let remote = case == "remote_name";
        let (source, native) = if remote {
            receive(&b, &bc);
            (&b, &y_target)
        } else {
            (&a, y)
        };
        rpc(
            &mut source.start(),
            60,
            "thread/name/set",
            json!({"threadId":native,"name":"Y_NAME"}),
        );
        if remote {
            publish_sync(&b, &bc);
        }
        fs::write(path, old).unwrap();
        let read = |m: &Machine, id: &Value| {
            rpc(
                &mut m.start(),
                61,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            )["thread"]
                .clone()
        };
        let before = [read(&a, y), read(&b, &y_target)];
        let original = state();
        let report = partial(&a, &ac, y);
        assert_eq!(
            report["data"]["commonVersions"].as_array().unwrap().len(),
            1
        );
        assert_eq!(report["data"]["commonVersions"][0]["threadId"], first);
        assert!(common_rows(&a) == saved && state() == original);
        assert!([read(&a, y), read(&b, &y_target)] == before);
        if remote {
            assert_eq!(a.run(&ac, 1)["data"]["reason"], "titleVerified");
        }
        publish_sync(&a, &ac);
        assert_eq!(read(&a, y)["name"], "Y_NAME");
        assert!(read(&a, y)["turns"] == before[0]["turns"]);
        retry(&a, &ac);
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]).starts_with(&prefix));
        return;
    }
    if case.starts_with("title_") {
        let reverse = case.contains("right");
        let (src, sc, sid, dst, dc, did, project, sync) = if reverse {
            (&b, &bc, &b1, &a, &ac, &first, &ap, &left)
        } else {
            (&a, &ac, &first, &b, &bc, &b1, &bp, &right)
        };
        let rename = |m: &Machine, id: &Value, name: &str| {
            rpc(
                &mut m.start(),
                31,
                "thread/name/set",
                json!({"threadId":id,"name":name}),
            );
        };
        let read = |m: &Machine, id: &Value| {
            let t = rpc(
                &mut m.start(),
                32,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            assert_eq!(t["thread"]["id"], *id);
            assert!(!m.host_threads().contains(&(true, text(id).into())));
            t["thread"].clone()
        };
        let more = case.ends_with("append");
        let window = case.contains("window");
        if more && !window {
            append(dst, project, did, "TITLE_MORE");
        }
        let before = read(dst, did);
        rename(src, sid, "NEW_TITLE");
        publish_sync(src, sc);
        let rows = common_rows(dst);
        let original = targets();
        if case == "title_conflict" {
            rename(dst, did, "OTHER");
            for _ in 0..2 {
                assert_eq!(dst.run(dc, 1)["data"]["reason"], "titleConflict");
                assert!(rows == common_rows(dst));
                assert_eq!(read(dst, did)["name"], "OTHER");
                assert_eq!(read(src, sid)["name"], "NEW_TITLE");
            }
            return;
        }
        if case == "title_race" {
            use macaron_adapters::provider::{Client, StdioServer, Transport};
            use std::io;
            struct Reject(StdioServer);
            impl Transport for Reject {
                fn local_capture(&self) -> bool {
                    true
                }
                fn send(&mut self, frame: Value) -> io::Result<()> {
                    if frame["method"] == "thread/name/set" {
                        return Err(io::Error::other("synthetic write failure"));
                    }
                    self.0.send(frame)
                }
                fn receive(&mut self) -> io::Result<Value> {
                    self.0.receive()
                }
                fn take_frame(&mut self) -> Option<String> {
                    self.0.take_frame()
                }
                fn close(&mut self) {
                    self.0.close()
                }
            }
            for race in [false, true] {
                let result = macaron_runtime::sync::Sync {
                    log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                    connection: None,
                    home: &dst.home,
                    source: &dst.host,
                    project: Some(sync),
                    from: None,
                    recover_thread: None,
                    channel: "cli",
                    binding: None,
                }
                .execute(macaron_adapters::PLATFORM, &[], |write| {
                    if write && race {
                        rename(dst, did, "RACE");
                    }
                    let server = Reject(StdioServer::spawn(&dst.program, &dst.host).ok()?);
                    if write {
                        Client::connect_restore(server).ok()
                    } else {
                        Client::connect_capture(server).ok()
                    }
                })
                .unwrap();
                assert_eq!(
                    result["data"]["reason"],
                    if race {
                        "titleChanged"
                    } else {
                        "titleReceiptUnknown"
                    }
                );
                assert!(rows == common_rows(dst));
                let actual = read(dst, did);
                assert_eq!(
                    actual["name"],
                    if race { json!("RACE") } else { Value::Null }
                );
                assert!(actual["turns"] == before["turns"]);
            }
            return;
        }
        let outcome = dst.run(dc, 1);
        assert_eq!(outcome["data"]["reason"], "titleVerified");
        assert_eq!(outcome["data"]["titleBaselineAdvanced"], true);
        let saved = common_rows(dst);
        assert!(saved[0].2.as_array().unwrap()[..8] == rows[0].2.as_array().unwrap()[..8]);
        assert_ne!(saved[0].2[8], rows[0].2[8]);
        let after = read(dst, did);
        assert_eq!(after["name"], "NEW_TITLE");
        assert!(after["turns"] == before["turns"]);
        publish_sync(dst, dc);
        retry(dst, dc);
        assert!(original == targets());
        assert_eq!(read(dst, did)["name"], "NEW_TITLE");
        if window {
            src.run(sc, 0);
            assert_eq!(common_rows(src)[0].2[8], common_rows(dst)[0].2[8]);
            append(dst, project, did, "TITLE_MORE");
            publish_sync(dst, dc);
        }
        let expected = if more {
            vec!["SCOPE_TEST", "TITLE_MORE"]
        } else {
            vec!["SCOPE_TEST"]
        };
        assert!(inspect(dst, project, sync, &expected).starts_with(&prefix));
        assert_ne!(common_rows(dst)[0].2[8], rows[0].2[8]);
        if more {
            let successor = receive(src, sc);
            let start = common_rows(src);
            assert_eq!(src.run(sc, 1)["data"]["reason"], "titleVerified");
            let next = read(src, &successor);
            assert_eq!(next["name"], "NEW_TITLE");
            if window {
                let active = read(src, sid);
                let peer = read(dst, did);
                let pending = common_rows(src);
                let proof = &pending[0].2[9];
                assert_eq!(proof[0], common_rows(dst)[0].2[2]);
                assert_eq!(proof[1], successor);
                assert_eq!(proof[2], start[0].2[8][0]);
                assert!(
                    pending[0].2.as_array().unwrap()[..9] == start[0].2.as_array().unwrap()[..9]
                );
                let snapshot = targets();
                rename(src, sid, "SECOND_TITLE");
                if reverse {
                    rename(src, &successor, "INDEPENDENT");
                }
                for _ in 0..if reverse { 2 } else { 1 } {
                    let r = src.run(sc, 1);
                    assert_eq!(
                        r["data"]["reason"],
                        if reverse {
                            "titleChanged"
                        } else {
                            "titleVerified"
                        }
                    );
                    let old = read(src, sid);
                    let current = read(src, &successor);
                    let remote = read(dst, did);
                    assert_eq!(old["name"], "SECOND_TITLE");
                    assert_eq!(
                        current["name"],
                        if reverse {
                            "INDEPENDENT"
                        } else {
                            "SECOND_TITLE"
                        }
                    );
                    assert_eq!(remote["name"], "NEW_TITLE");
                    assert!(
                        active["turns"] == old["turns"]
                            && next["turns"] == current["turns"]
                            && peer["turns"] == remote["turns"]
                    );
                    assert!(snapshot == targets());
                    assert_eq!(common_rows(src)[0].2[8], start[0].2[8]);
                }
                if reverse {
                    assert!(pending == common_rows(src));
                    return;
                }
                let changed = common_rows(src);
                assert_eq!(changed[0].2[9][0], proof[0]);
                assert_eq!(changed[0].2[9][1], proof[1]);
                assert_ne!(changed[0].2[9][2], proof[2]);
            }
            publish_sync(src, sc);
            retry(src, sc);
            if window {
                let saved = common_rows(src);
                assert!(saved[0].2.get(9).is_none());
                assert_eq!(saved[0].2[4][1], successor);
                assert_eq!(saved[0].2[8][0], start[0].2[8][0]);
                assert_eq!(read(src, &successor)["name"], "SECOND_TITLE");
                assert_eq!(dst.run(dc, 1)["data"]["reason"], "titleVerified");
                assert_eq!(read(dst, did)["name"], "SECOND_TITLE");
                publish_sync(dst, dc);
                src.run(sc, 0);
                assert_eq!(common_rows(src)[0].2[8], common_rows(dst)[0].2[8]);
                assert_ne!(common_rows(src)[0].2[8][0], start[0].2[8][0]);
                retry(src, sc);
                assert!(inspect(dst, project, sync, &expected).starts_with(&prefix));
            }
            assert!(
                inspect(src, if reverse { &bp } else { &ap }, sc[2], &expected)
                    .starts_with(&prefix)
            );
        } else {
            // The first sender has not yet seen acknowledgement of NEW_TITLE.
            rename(dst, did, "RETURN_TITLE");
            publish_sync(dst, dc);
            assert_eq!(src.run(sc, 1)["data"]["reason"], "titleVerified");
            assert_eq!(read(src, sid)["name"], "RETURN_TITLE");
            publish_sync(src, sc);
            retry(src, sc);
        }
        return;
    }
    if matches!(case, "pending" | "mixed") {
        let refs = |m: &Machine| {
            let rows = common_rows(m);
            assert_eq!(rows.len(), 2);
            rows
        };
        let record = |m: &Machine| refs(m).into_iter().find(|x| x.2[1] == first).unwrap().2;
        let recover = |m: &Machine, cmd: &[&str]| {
            let old = refs(m);
            publish_sync(m, cmd);
            let new = refs(m);
            let repair = || {
                if cmd == bc {
                    partial(m, cmd, &first)
                } else {
                    m.run(cmd, 0)
                }
            };
            let before = state();
            for (path, bytes, row) in &old {
                fs::write(path, bytes).unwrap();
                let r = repair();
                assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 1);
                assert!(refs(m) == new);
                if cmd == ac && row[1] == first {
                    let y = sibling.as_ref().unwrap();
                    let args = json!({"threadId":y});
                    rpc(&mut a.start(), 60, "thread/archive", args.clone());
                    fs::write(path, bytes).unwrap();
                    let archived = state();
                    partial(m, cmd, y);
                    assert!(refs(m) == new && archived == state());
                    rpc(&mut a.start(), 61, "thread/unarchive", args);
                }
            }
            for (path, bytes, _) in old {
                assert!(fs::read(&path).unwrap() != bytes);
                fs::write(path, bytes).unwrap();
            }
            let r = repair();
            assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
            assert!(refs(m) == new && before == state());
        };
        append(&a, &ap, &first, "A_MORE");
        recover(&a, &ac);
        let a2 = record(&a)[2].clone();
        let two = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        assert!(two.starts_with(&prefix));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        if case == "mixed" {
            append(&b, &bp, &b2, "B_ONE");
            let other = sibling.as_ref().unwrap();
            append(&a, &ap, other, "Y_MORE");
            publish_sync(&a, &ac);
            assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]) == two);
            receive_id(&b, &bc, other);
            let ids = b.host_threads();
            publish_sync(&b, &bc);
            assert_eq!(record(&b)[4], json!([a2, b2]));
            assert_eq!(record(&b)[7], 2);
            let expected = ["SCOPE_TEST", "A_MORE", "B_ONE"];
            let full = inspect(&b, &bp, &right, &expected);
            assert!(full.starts_with(&two) && ids == b.host_threads());
            receive(&a, &ac);
            publish_sync(&a, &ac);
            let ids = targets();
            retry(&a, &ac);
            retry(&b, &bc);
            assert!(ids == targets() && inspect(&a, &ap, &left, &expected) == full);
            return;
        }
        append(&a, &ap, &first, "A_THREE");
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "A_MORE", "A_THREE"];
        let full = inspect(&a, &ap, &left, &expected);
        assert!(full.starts_with(&two));
        let ids = b.host_threads();
        recover(&b, &bc);
        assert_eq!(record(&b)[4], json!([a2, b2]));
        assert!(
            ids == b.host_threads() && inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE"]) == two
        );
        let b3 = receive(&b, &bc);
        assert_ne!(b3, b2);
        publish_sync(&b, &bc);
        assert_eq!(record(&b)[4], json!([record(&a)[2], b3]));
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(ids == targets() && inspect(&b, &bp, &right, &expected) == full);
        return;
    }
    let interrupt = |m: &Machine, cmd: &[&str]| {
        let (file, old, _) = common_rows(m).pop().unwrap();
        publish_sync(m, cmd);
        let current = fs::read(&file).unwrap();
        assert!(current != old);
        fs::write(&file, &old).unwrap();
        let before = state();
        assert_eq!(m.run(cmd, 0)["data"]["baselineAdvanced"], true);
        assert!(before == state() && fs::read(&file).unwrap() == current);
        (file, old, current)
    };
    if matches!(
        case,
        "batch" | "batch_missing_prior" | "partial" | "missing_echo" | "source_changed"
    ) {
        let (file, old, _) = common_rows(&a).pop().unwrap();
        append(&a, &ap, &first, "A_MORE");
        let other = scope::add(&mut a.start(), 10, &a.root, &ap);
        added.set(other.clone()).unwrap();
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "A_MORE"];
        let two = inspect(&a, &ap, &left, &expected);
        assert!(two.starts_with(&prefix));
        let rows = common_rows(&a);
        assert_eq!(rows.len(), 2);
        let y = rows.iter().find(|x| x.2[1] == other).unwrap();
        let x = rows.iter().find(|x| x.2[1] == first).unwrap();
        assert!(x.2[2] == y.2[2] && y.2[4].is_null());
        if matches!(case, "partial" | "missing_echo" | "source_changed") {
            fs::remove_file(&y.0).unwrap();
            let args = json!({"threadId":other});
            let delete = || rpc(&mut a.start(), 42, "thread/delete", args.clone());
            if case == "partial" {
                fs::write(&file, &old).unwrap();
                delete();
                let before = state();
                let r = partial(&a, &ac, &other);
                assert_eq!(r["data"]["commonVersions"][0]["threadId"], first);
                assert!(common_rows(&a) == [x.clone()] && before == state());
            }
            receive_id(&b, &bc, &other);
            publish_sync(&b, &bc);
            assert!(inspect(&b, &bp, &right, &expected) == two);
            if case != "partial" {
                delete();
            }
            let before = targets();
            let refs = common_rows(&a);
            let store = files(&a.store);
            let preview = a.run(&ac, 1);
            assert_eq!(preview["data"]["recoverThreadId"], other);
            assert_eq!(preview["data"]["paused"], json!([other]));
            assert!(before == targets() && refs == common_rows(&a) && store == files(&a.store));
            let token = answer(&preview, 0, "restore");
            let confirm = [&ac[..], &["--confirm", &token]].concat();
            if case == "source_changed" {
                let rows = common_rows(&b);
                let x = rows.iter().find(|x| x.2[1] == first).unwrap();
                append(&b, &bp, &x.2[4][1], "B_ONE");
                publish_sync(&b, &bc);
                let store = files(&a.store);
                refused(&a.run(&confirm, 1));
                assert!(
                    before.0 == targets().0 && refs == common_rows(&a) && store == files(&a.store)
                );
                return;
            }
            let result = a.run(&confirm, 1);
            let row = received(&result, &other);
            assert_eq!(row["prepared"], true);
            verify_created(&a, row);
            assert_eq!(created_count(&a), 1);
            refused(&a.run(&confirm, 1));
            publish_sync(&a, &ac);
            let repaired = common_rows(&a);
            assert_eq!(repaired.len(), 2);
            for id in [&first, &other] {
                assert_eq!(repaired.iter().filter(|x| x.2[1] == *id).count(), 1);
            }
            assert!(repaired
                .iter()
                .any(|x| x.2[1] == other && x.2[4][1] == row["targetThreadId"]));
            retry(&a, &ac);
            retry(&b, &bc);
            assert_eq!(created_count(&a), 1);
            assert!(
                inspect(&a, &ap, &left, &expected) == two
                    && inspect(&b, &bp, &right, &expected) == two
            );
            return;
        }
        if case == "batch_missing_prior" {
            append(&a, &ap, &first, "A_THREE");
            publish_sync(&a, &ac);
            fs::write(&file, &x.1).unwrap();
            fs::remove_file(&y.0).unwrap();
            let refs = common_rows(&a);
            let before = state();
            for _ in 0..2 {
                let r = a.run(&ac, 1);
                assert_eq!(r["data"]["reason"], "noCommonVersion");
                assert_eq!(r["data"]["baselineAdvanced"], false);
                assert!(common_rows(&a) == refs && before == state());
            }
            return;
        }
        fs::write(&file, &old).unwrap();
        fs::remove_file(&y.0).unwrap();
        let before = state();
        let r = a.run(&ac, 0);
        assert!(common_rows(&a) == rows);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
        assert!(before == state());
        fs::remove_file(&y.0).unwrap();
        let r = a.run(&ac, 0);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 1);
        assert_eq!(r["data"]["commonVersions"][0]["threadId"], other);
        assert!(common_rows(&a) == rows && before == state());
        let target = receive_id(&b, &bc, &other);
        publish_sync(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        append(&b, &bp, &target, "Y_MORE");
        publish_sync(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        // Replay the interruption with the peer already ahead on Y.
        fs::write(&file, old).unwrap();
        fs::remove_file(&y.0).unwrap();
        let before = state();
        let r = partial(&a, &ac, &other);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
        assert!(common_rows(&a) == rows && before == state());
        let next = receive_id(&a, &ac, &other);
        publish_sync(&a, &ac);
        let refs = common_rows(&a);
        assert_eq!(refs.len(), 2);
        assert!(refs.iter().any(|x| x.2[1] == other && x.2[4][1] == next));
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(targets() == ids && inspect(&a, &ap, &left, &expected) == two);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        return;
    }
    if matches!(case, "new_local" | "new_local_changed" | "new_peer") {
        append(&a, &ap, &first, "A_MORE");
        let (file, old, current) = interrupt(&a, &ac);
        fs::write(&file, old).unwrap();
        let mut expected = vec!["SCOPE_TEST", "A_MORE"];
        let mut full = inspect(&a, &ap, &left, &expected);
        assert!(full.starts_with(&prefix));
        let peer = case == "new_peer";
        let other = if peer {
            receive(&b, &bc);
            scope::add(&mut b.start(), 10, &b.root, &bp)
        } else {
            scope::add(&mut a.start(), 10, &a.root, &ap)
        };
        added.set(other.clone()).unwrap();
        if peer {
            publish_sync(&b, &bc);
            assert!(inspect(&b, &bp, &right, &expected) == full);
        }
        if case == "new_local_changed" {
            rpc(
                &mut a.start(),
                31,
                "thread/name/set",
                json!({"threadId":first,"name":"LOCAL_NAME"}),
            );
            let refs = common_rows(&a);
            let before = state();
            for _ in 0..2 {
                let r = a.run(&ac, 1);
                assert_eq!(r["data"]["baselineAdvanced"], false);
                assert!(common_rows(&a) == refs && before == state());
            }
            return;
        }
        let before = state();
        let r = partial(&a, &ac, &other);
        assert_eq!(r["data"]["commonVersions"][0]["threadId"], first);
        assert!(before == state() && fs::read(file).unwrap() == current);
        assert_eq!(common_rows(&a).len(), 1);
        let (m, cmd) = if peer {
            (&a, &ac)
        } else {
            append(&a, &ap, &first, "A_THREE");
            publish_sync(&a, &ac);
            expected.push("A_THREE");
            let latest = inspect(&a, &ap, &left, &expected);
            assert!(latest.starts_with(&full));
            full = latest;
            (&b, &bc)
        };
        let count = created_count(m);
        let target = receive_id(m, cmd, &other);
        publish_sync(m, cmd);
        let rows = common_rows(m);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|x| x.2[1] == other && x.2[4][1] == target));
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        if peer {
            assert_eq!(created_count(m), count + 1);
        }
        assert!(
            ids == targets()
                && inspect(&a, &ap, &left, &expected) == full
                && inspect(&b, &bp, &right, &expected) == full
        );
        return;
    }
    if case == "target" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let two = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        append(&b, &bp, &b2, "B_ONE");
        publish_sync(&b, &bc);
        retry(&b, &bc);
        let three = inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE", "B_ONE"]);
        assert!(two.starts_with(&prefix) && three.starts_with(&two));
        let a3 = receive(&a, &ac);
        append(&a, &ap, &a3, "A_TWO");
        publish_sync(&a, &ac);
        retry(&a, &ac);
        for (m, id, count) in [(&a, &a3, 3), (&b, &b2, 2)] {
            let row = common_rows(m).pop().unwrap().2;
            assert_eq!(row[4][1], *id);
            assert_eq!(row[7], count);
        }
        let expected = ["SCOPE_TEST", "A_MORE", "B_ONE", "A_TWO"];
        let four = inspect(&a, &ap, &left, &expected);
        assert!(four.starts_with(&three));
        let b4 = receive(&b, &bc);
        assert_ne!(b2, b4);
        publish_sync(&b, &bc);
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == four);
        return;
    }
    if case == "fork" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let b2 = receive(&b, &bc);
        append(&b, &bp, &b2, "B_ONE");
        append(&a, &ap, &first, "A_THREE");
        publish_sync(&a, &ac);
        let refs = files(&a.store);
        let common = files(&config(&b).join("identity"));
        let ids = targets_and_receipts(&b);
        for _ in 0..2 {
            let denied = b.run(&bc, 1);
            assert!(denied["confirmations"].is_null());
            refused(&denied);
            assert!(
                refs == files(&a.store)
                    && common == files(&config(&b).join("identity"))
                    && ids == targets_and_receipts(&b)
            );
        }
        assert!(inspect(&b, &bp, &right, &["SCOPE_TEST"]) == prefix);
        return;
    }
    if case == "behind" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        retry(&a, &ac);
        let updated = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        assert!(updated.starts_with(&prefix));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        publish_sync(&b, &bc);
        retry(&b, &bc);
        retry(&a, &ac);
        assert!(inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE"]) == updated);
        return;
    }
    append(&b, &bp, &b1, "B_ONE");

    publish_sync(&b, &bc);
    let second = inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE"]);
    assert!(second.starts_with(&prefix));
    if case == "stale" {
        let old = answer(&a.run(&ac, 1), 0, "restore");
        append(&b, &bp, &b1, "SOURCE_CHANGED");
        publish_sync(&b, &bc);
        let reject = |token: &str| {
            let before = files(&a.store);
            let state = macaron_state(config(&a), false);
            let ids = targets_and_receipts(&a);
            let r = a.run(&[&ac[..], &["--confirm", token]].concat(), 1);
            refused(&r);
            assert!(
                before == files(&a.store)
                    && state == macaron_state(config(&a), false)
                    && ids == targets_and_receipts(&a)
            );
        };
        reject(&old);
        let latest = answer(&a.run(&ac, 1), 0, "restore");
        assert_ne!(latest, old);
        let reference = common_rows(&a).pop().unwrap().0;
        let aside = tmp.0.join("missing");
        fs::rename(&reference, &aside).unwrap();
        reject(&latest);
        fs::rename(aside, &reference).unwrap();
        append(&a, &ap, &first, "LOCAL_CHANGED");
        reject(&latest);
        let conflict = a.run(&ac, 1);
        assert!(conflict["confirmations"].is_null());
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST"]) == prefix);
        return;
    }
    if case == "continuous" {
        append(&b, &bp, &b1, "B_TWO");
        publish_sync(&b, &bc);
        retry(&b, &bc);
        let full = inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE", "B_TWO"]);
        assert!(full.starts_with(&second));
        let a2 = receive(&a, &ac);
        let created = verify_created(&a, &json!({"targetThreadId":a2}));
        let handed = created.with_extension("handed");
        let ready = created.with_extension("ready");

        let targets = targets_and_receipts(&a);
        fs::remove_file(&handed).unwrap();
        let lost = tmp.0.join("lost-ready");
        fs::rename(&ready, &lost).unwrap();
        let denied = a.run(&ac, 1);
        assert!(denied["confirmations"].is_null());
        refused(&denied);
        assert!(targets == targets_and_receipts(&a) && !handed.exists());
        fs::rename(lost, &ready).unwrap();
        let reused = receive(&a, &ac);
        assert_eq!(reused, a2);
        assert!(targets == targets_and_receipts(&a) && handed.exists());
        publish_sync(&a, &ac);
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE", "B_TWO"]) == full);
        append(&a, &ap, &a2, "A_TWO");
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "B_ONE", "B_TWO", "A_TWO"];
        let latest = inspect(&a, &ap, &left, &expected);
        assert!(latest.starts_with(&full));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        publish_sync(&b, &bc);
        retry(&b, &bc);
        retry(&a, &ac);
        assert!(inspect(&b, &bp, &right, &expected) == latest);
        return;
    }
    let a2 = receive(&a, &ac);
    assert_ne!(first, a2);
    publish_sync(&a, &ac);
    retry(&a, &ac);
    retry(&b, &bc);
    assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE"]) == second);
    append(&a, &ap, &a2, "A_TWO");
    publish_sync(&a, &ac);
    let third = inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE", "A_TWO"]);
    assert!(third.starts_with(&second));
    let b2 = receive(&b, &bc);
    assert_ne!(b1, b2);
    publish_sync(&b, &bc);
    retry(&b, &bc);
    retry(&a, &ac);
    assert!(inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE", "A_TWO"]) == third);
    // Read the persisted consumption boundary after both peers have retried.
    for (m, active, retired, count) in [(&a, &a2, &first, 2), (&b, &b2, &b1, 3)] {
        let rows = common_rows(m);
        assert_eq!(rows.len(), 1);
        let row = &rows[0].2;
        assert_eq!(row[1], first);
        assert_eq!(row[4][1], *active);
        assert!(row[6][text(retired)].is_string());
        assert_eq!(row[7], count);
        let read = rpc(
            &mut m.start(),
            6,
            "thread/read",
            json!({"threadId":active,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["id"], *active);
        if active == &b2 {
            assert_eq!(read["thread"]["turns"], json!([]));
        }
    }
    for (m, id, p, msg) in [
        (&a, &first, &ap, "SCOPE_TEST"),
        (&b, &b1, &bp, "B_ONE"),
        (&a, &a2, &ap, "A_TWO"),
    ] {
        let read = rpc(
            &mut m.start(),
            7,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["projectId"], *p);
        let turns = read["thread"]["turns"].as_array().unwrap();
        assert_eq!(turns.len(), 1);
        assert!(turns[0].to_string().matches(msg).count() == 1);
    }
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    append(&b, &bp, &b2, "B_PROBE");
}

fn common_rows(m: &Machine) -> Vec<(PathBuf, Vec<u8>, Value)> {
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let path = config(m).join("identity");
    let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
    let prefix = Device::open(macaron_adapters::PLATFORM.open(&path).unwrap())
        .unwrap()
        .namespace(
            Policy::load(macaron_adapters::PLATFORM, &config(m))
                .unwrap()
                .dataset(),
        )
        .unwrap()
        .baseline();
    files(&path)
        .into_iter()
        .filter_map(|(path, bytes)| {
            let item: Value = serde_json::from_slice(&bytes).ok()?;
            let name = item["name"].as_str().filter(|n| n.starts_with(&prefix))?;
            let r = identity.read_ref(name).unwrap();
            let row = serde_json::from_slice(&identity.get(&r.object).unwrap()).unwrap();
            Some((path, bytes, row))
        })
        .collect()
}
