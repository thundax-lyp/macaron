use super::*;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn changed_and_default() {
    let tmp = Temp(rpc_temp());
    let (a, mut s, p, sync) = Machine::new(&tmp.0.join("a"));
    let thread = scope::add(&mut s, 10, &a.root, &p);
    let free = scope::add(&mut s, 12, &a.root, &Value::Null);
    drop(s);
    let named = preview(&a, &["--project", "fixture"], 0);
    assert_eq!(named["projects"], json!([sync]));
    assert!(!named.to_string().contains(text(&free)));
    preview(&a, &["--project", &sync, "--project", "no-such-project"], 1);
    let fixed = preview(
        &a,
        &[
            "--project",
            &sync,
            "--project",
            "default",
            "--project",
            &sync,
        ],
        0,
    );
    assert_eq!(fixed["projects"].as_array().unwrap().len(), 2);
    assert_eq!(fixed["changed"], 2);
    let backup = a.confirm(&["backup"], "mask");
    assert_eq!(backup["results"].as_array().unwrap().len(), 2);
    let mut s = a.start();
    rpc(
        &mut s,
        2,
        "thread/resume",
        json!({"threadId":thread,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut s, 3, &thread, "SEL03_FOLLOWUP");
    drop(s);
    let before = files(&a.store);
    let threads = a.host_threads();
    let plan = preview(&a, &[], 0);
    assert_eq!(plan["threads"], 2);
    assert!(!plan.to_string().contains("SEL03_FOLLOWUP"));
    let check = plan["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["threadId"] == thread)
        .unwrap();
    assert!(check["reason"] == "localChanged" || check["reason"] == "queryOnly");
    let response = a
        .command(binary())
        .args(["sync", "--dry-run"])
        .output()
        .unwrap();
    assert!(response.status.success());
    let rendered = String::from_utf8(response.stdout).unwrap();
    assert!(
        rendered.contains(&sync) && rendered.contains("参与来源") && rendered.contains("reason")
    );
    assert!(a.host_threads() == threads && files(&a.store) == before);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn imported_dependency() {
    let tmp = Temp(rpc_temp());
    let (b, mut s, p, sync) = Machine::new(&tmp.0.join("b"));
    let original = scope::add(&mut s, 10, &b.root, &p);
    drop(s);
    let saved = b.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (a, host, ap, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    let target = join(&a, &b.store, &ap);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let restored = a.confirm(
        &[
            "restore",
            "--snapshot",
            text(&saved["data"]["snapshotId"]),
            "--project",
            &sync,
            "--map",
            &sync,
            b.root.to_str().unwrap(),
            a.root.to_str().unwrap(),
        ],
        "restore",
    );
    let id = &restored["results"][0]["targetThreadId"];
    let mut host = a.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":ap,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, id, "AFTER_HANDOFF");
    drop(host);
    let threads = a.host_threads();
    let archive = files(&b.store);
    let records = files_for_intent(&a.home);
    let base = records
        .keys()
        .find(|p| p.extension().is_none() && p.with_extension("created").exists())
        .unwrap();
    let opts = ["--project", &sync];
    let source = preview(&a, &opts, 0);
    assert_eq!(source["changed"], 0);
    assert_eq!(source["actions"][0]["threadId"], original);
    assert_eq!(source["actions"][0]["reason"], "dependencyReview");
    assert!(!source.to_string().contains(text(id)));
    assert!(
        records == files_for_intent(&a.home)
            && threads == a.host_threads()
            && archive == files(&b.store)
    );
    for path in [
        base.clone(),
        base.with_extension("created"),
        base.with_extension("ready"),
    ] {
        fs::remove_file(&path).unwrap();
        let damaged = files_for_intent(&a.home);
        let failure = preview(&a, &opts, 1);
        assert_eq!(failure["changed"], 0);
        assert_eq!(
            failure["actions"],
            json!([{"projectId":sync,"action":"pause","reason":"observationFailed"}])
        );
        assert!(
            damaged == files_for_intent(&a.home)
                && threads == a.host_threads()
                && archive == files(&b.store)
        );
        fs::write(&path, &records[&path]).unwrap();
        mode(&path, 0o600);
    }
    assert_eq!(preview(&a, &opts, 0), source);
    a.confirm(&["setup", "--revoke-device", text(&bid)], "save");
    let before = files(&b.store);
    let report = preview(&a, &["--project", &target], 0);
    assert_eq!(report["sourceDeviceIds"], json!([]));
    assert_eq!(report["changed"], 0);
    assert_eq!(report["actions"][0]["threadId"], *id);
    assert_eq!(report["actions"][0]["reason"], "dependencyReview");
    assert!(before == files(&b.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn restored_default_is_not_new() {
    let tmp = Temp(rpc_temp());
    let (b, mut host, _, _) = Machine::new(&tmp.0.join("b"));
    let original = scope::add(&mut host, 10, &b.root, &Value::Null);
    drop(host);
    b.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    let (a, host, p, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let map = format!("default={}", a.root.display());
    let args = ["restore", "--project", "default", "--map", &map];
    let before = preview(&a, &["--project", "default"], 0);
    assert_eq!(before["actions"][0]["action"], "restore");
    let done = a.confirm(&args, "restore");
    assert_ne!(done["results"][0]["targetThreadId"], original);
    let files_before = files(&b.store);
    let threads = a.host_threads();
    for opts in [&[][..], &["--project", "default"][..]] {
        let plan = preview(&a, opts, 0);
        assert_eq!(plan["sourceDeviceIds"], json!([bid]));
        let source = plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == original)
            .unwrap();
        assert_eq!(source["reason"], "dependencyReview");
        assert_eq!(source["action"], "pause");
        assert_eq!(plan["changed"], 0);
        assert!(a.host_threads() == threads && files_before == files(&b.store));
    }
    let mut host = a.start();
    let target = &done["results"][0]["targetThreadId"];
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":target,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, target, "AFTER_HANDOFF");
    let (q, other, path) = scope::bind(&a, &mut host, 50);
    let independent = scope::add(&mut host, 51, &path, &q);
    drop(host);
    let threads = a.host_threads();
    let intent = files_for_intent(&a.home);
    let base = intent
        .keys()
        .find(|p| p.extension().is_none() && p.with_extension("created").exists())
        .unwrap();
    let v2: Value = serde_json::from_slice(&intent[base]).unwrap();
    let legacy = &v2["association"];
    let ready = base.with_extension("ready");
    let write = |value: &Value| {
        fs::write(base, value.to_string()).unwrap();
        fs::write(&ready, json!([value, target]).to_string()).unwrap();
    };
    let registration = |prefix: &str| {
        fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_str().unwrap().starts_with(prefix))
            .unwrap()
            .path()
    };
    let series = registration("confirmation-series-");
    let slot = registration("confirmation-local-");
    let check_damage = || {
        let failed = preview(&a, &["--project", "default"], 1);
        assert_eq!(failed["changed"], 0);
        assert_eq!(failed["actions"][0]["reason"], "observationFailed");
        assert_eq!(preview(&a, &["--project", &other], 0)["changed"], 1);
        assert!(threads == a.host_threads() && files_before == files(&b.store));
    };
    let created = base.with_extension("created");
    let saved = fs::read(&created).unwrap();
    for invalid in ["null", "{}", "[]", "false", "42", "invalid"] {
        fs::write(&created, invalid).unwrap();
        check_damage();
    }
    fs::write(&created, saved).unwrap();
    for (file, wrong) in [
        (&ready, json!([v2, independent])),
        (&created, independent.clone()),
    ] {
        let bytes = fs::read(file).unwrap();
        fs::write(file, wrong.to_string()).unwrap();
        check_damage();
        fs::write(file, bytes).unwrap();
    }
    for path in [&series, &slot, &base.with_extension("scope")] {
        let saved = fs::read(path).unwrap();
        fs::remove_file(path).unwrap();
        check_damage();
        fs::write(path, saved).unwrap();
        mode(path, 0o600);
    }
    for path in intent.keys() {
        fs::remove_file(path).unwrap();
    }
    check_damage();
    for (path, bytes) in &intent {
        fs::write(path, bytes).unwrap();
        mode(path, 0o600);
    }
    for record in [&v2, legacy] {
        if record.is_array() {
            fs::remove_file(base.with_extension("handed")).unwrap();
            write(record);
            check_damage();
            fs::remove_file(&series).unwrap();
            fs::remove_file(base.with_extension("scope")).unwrap();
            check_damage();
            fs::remove_file(&slot).unwrap();
        }
        write(record);
        let before = files_for_intent(&a.home);
        let plan = preview(&a, &[], 0);
        let rows = plan["actions"].as_array().unwrap();
        for id in [&original, target] {
            assert!(rows.iter().any(|row| row["threadId"] == *id
                && row["action"] == "pause"
                && row["reason"] == "dependencyReview"));
        }
        assert_eq!(plan["changed"], 1);
        assert!(rows
            .iter()
            .any(|row| row["threadId"] == independent && row["action"] == "publish"));
        assert_eq!(preview(&a, &["--project", &other], 0)["changed"], 1);
        assert!(
            before == files_for_intent(&a.home)
                && threads == a.host_threads()
                && files_before == files(&b.store)
        );
        for missing in [base.with_extension("created"), ready.clone(), base.clone()] {
            let bytes = fs::read(&missing).unwrap();
            fs::remove_file(&missing).unwrap();
            let damaged = files_for_intent(&a.home);
            let failed = preview(&a, &["--project", "default"], 1);
            assert_eq!(failed["changed"], 0);
            assert_eq!(
                failed["actions"],
                json!([{"projectId":"default","action":"pause","reason":"observationFailed"}])
            );
            assert!(
                damaged == files_for_intent(&a.home)
                    && threads == a.host_threads()
                    && files_before == files(&b.store)
            );
            fs::write(&missing, bytes).unwrap();
            mode(&missing, 0o600);
        }
        assert!(before == files_for_intent(&a.home));
    }
    let mut invalid = v2.clone();
    invalid["v"] = json!(3);
    for record in [invalid, json!([legacy[0]]), legacy.clone()] {
        write(&record);
        if record == *legacy {
            fs::write(&ready, json!([legacy, original]).to_string()).unwrap();
        }
        let before = files_for_intent(&a.home);
        let failed = preview(&a, &["--project", "default"], 1);
        assert_eq!(failed["changed"], 0);
        assert_eq!(failed["actions"][0]["reason"], "observationFailed");
        assert!(
            before == files_for_intent(&a.home)
                && threads == a.host_threads()
                && files_before == files(&b.store)
        );
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn source_switch() {
    let tmp = Temp(rpc_temp());
    let (mut a, mut host, _, _) = Machine::new(&tmp.0.join("a"));
    let first = scope::add(&mut host, 10, &a.root, &Value::Null);
    drop(host);
    a.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    let (b, mut host, _, _) = Machine::new(&tmp.0.join("b"));
    let second = scope::add(&mut host, 10, &b.root, &Value::Null);
    drop(host);
    let before = files(&a.store);
    let state = macaron_state(config(&a), false);
    let threads = (a.host_threads(), b.host_threads());
    let opts = ["--project", "default"];
    let expected = preview(&a, &opts, 0);
    assert_eq!(expected["unchanged"], 1);
    let original = std::mem::replace(&mut a.host, b.host.clone());
    let plain = a
        .command(binary())
        .args(["sync", "--dry-run"])
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(plain.stdout).unwrap().trim(),
        "同步预演暂停，当前采集来源与已有批次不一致。请核对 CODEX_HOME。"
    );
    assert!(plain.stderr.is_empty());
    let blocked = a.run(&["diff", "--project", "default"], 1);
    let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
    assert_eq!(w.call("SyncDiff", json!({}))["data"], blocked["data"]);
    w.finish();
    assert_eq!(blocked["data"]["items"], json!([]));
    assert_eq!(blocked["data"]["notices"][0]["reason"], "sourceMismatch");
    assert_eq!(blocked["data"].get("nextCursor"), Some(&Value::Null));
    let report = preview(&a, &opts, 1);
    assert_eq!(report["changed"], 0);
    assert_eq!(
        report["actions"],
        json!([{"action":"pause","reason":"sourceMismatch"}])
    );
    for id in [&first, &second] {
        assert!(!report.to_string().contains(text(id)));
    }
    let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
    let response = w.call("SyncPreview", json!({}));
    w.finish();
    assert_eq!(response["success"], false);
    assert_eq!(response["data"], report);
    a.host = original;
    assert_eq!(preview(&a, &opts, 0), expected);
    assert!(before == files(&a.store) && state == macaron_state(config(&a), false));
    assert!(threads == (a.host_threads(), b.host_threads()));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn project_moves() {
    use macaron_runtime::storage::ObjectStore;
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, old) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &m.root, &p);
    let (q, new, path) = scope::bind(&m, &mut host, 15);
    scope::add(&mut host, 16, &path, &q);
    let (r, other, root) = scope::bind(&m, &mut host, 20);
    let stable = scope::add(&mut host, 21, &root, &r);
    m.confirm(&["backup", "--redaction", "original"], "original");
    rpc(
        &mut host,
        25,
        "thread/metadata/update",
        json!({"threadId":id,"projectId":q}),
    );
    drop(host);
    let before = files(&m.store);
    let threads = m.host_threads();
    let origin = preview(&m, &["--project", &old], 0);
    assert_eq!(origin["changed"], 0);
    assert_eq!(origin["actions"][0]["threadId"], id);
    assert_eq!(origin["actions"][0]["action"], "pause");
    assert_eq!(origin["actions"][0]["reason"], "moveNeedsBoth");
    assert!(!origin.to_string().contains(&new));
    assert!(before == files(&m.store) && threads == m.host_threads());
    for (opts, reason) in [
        (vec!["--project", new.as_str()], "moveNeedsBoth"),
        (vec!["--project", &new, "--project", &old], "moveReview"),
        (vec![], "moveReview"),
    ] {
        let plan = preview(&m, &opts, 0);
        let moved: Vec<_> = plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["threadId"] == id)
            .collect();
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0]["projectId"], new);
        assert_eq!(moved[0]["action"], "pause");
        assert_eq!(moved[0]["reason"], reason);
        if opts.len() == 2 {
            assert!(!plan.to_string().contains(&old));
        }
        assert!(before == files(&m.store));
    }
    // Simulate a surviving pending-move entry in a sealed, private test
    // directory. It concerns P and Q, not R. Do not change version members.
    let name = before
        .values()
        .filter_map(|v| serde_json::from_slice::<Value>(v).ok())
        .find(|v| v["name"].as_str().is_some_and(|n| n.starts_with("device:")))
        .unwrap()["name"]
        .as_str()
        .unwrap()
        .to_string();
    let mut store = macaron_adapters::PLATFORM.open(&m.store).unwrap();
    let head = store.read_ref(&name).unwrap();
    let mut directory: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    directory["pending_moves"] = json!({("a".repeat(64)):[old,new]});
    let mut encoded = directory.to_string().into_bytes();
    let key = ObjectRef::seal(&encoded).key();
    store.put(&key, &encoded).unwrap();
    let macaron_runtime::storage::Key::Named(hash) = key else {
        panic!()
    };
    let (path, raw) = before
        .iter()
        .find(|(_, v)| serde_json::from_slice::<Value>(v).is_ok_and(|v| v["name"] == name))
        .unwrap();
    let mut record: Value = serde_json::from_slice(raw).unwrap();
    let target = record["target"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .next()
        .unwrap();
    *target = json!(hash);
    encoded = record.to_string().into_bytes();
    fs::write(path, encoded).unwrap();
    let changed = files(&m.store);
    let plan = preview(&m, &["--project", &other], 0);
    assert_eq!(plan["actions"][0]["threadId"], stable);
    assert_eq!(plan["actions"][0]["action"], "unchanged");
    assert!(changed == files(&m.store) && threads == m.host_threads());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn project_rename() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("m"));
    scope::add(&mut s, 10, &m.root, &p);
    let args = ["backup", "--project", &x, "--redaction", "original"];
    let first = m.confirm(&args, "original");
    let select = ["--project", x.as_str()];
    let before = files(&m.store);
    let threads = m.host_threads();
    assert_eq!(preview(&m, &select, 0)["changed"], 0);
    rpc(
        &mut s,
        15,
        "project/update",
        json!({"projectId":p,"name":"RENAMED_FIXTURE"}),
    );
    drop(s);
    let changed = preview(&m, &select, 0);
    assert_eq!(changed["changed"], 1);
    assert_eq!(changed["actions"][0]["reason"], "projectMetadataChanged");
    assert!(before == files(&m.store) && threads == m.host_threads());
    let second = m.confirm(&args, "original");
    assert_ne!(first["data"]["snapshotId"], second["data"]["snapshotId"]);
    let after = files(&m.store);
    assert!(after
        .values()
        .any(|bytes| serde_json::from_slice::<Value>(bytes)
            .is_ok_and(|v| v["project"]["name"] == "RENAMED_FIXTURE"
                && v["snapshot"] == second["data"]["snapshotId"])));
    assert_eq!(preview(&m, &select, 0)["changed"], 0);
    assert!(after == files(&m.store) && threads == m.host_threads());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn first_move() {
    use macaron_runtime::{local::LockMode, sync::sources};
    let tmp = Temp(rpc_temp());
    for (outside, diff) in [(false, false), (true, false), (true, true)] {
        let (m, mut host, p, sync) = Machine::new(&tmp.0.join(format!("{outside}-{diff}")));
        let (q, next, path) = scope::bind(&m, &mut host, 20);
        let (hidden, unselected, _) = scope::bind(&m, &mut host, 30);
        let mut pair = [(sync, p, m.root.clone()), (next, q, path)];
        pair.sort_by(|a, b| a.0.cmp(&b.0));
        let [(old, first, root), (new, second, _)] = pair;
        let id = scope::add(&mut host, 40, &root, &first);
        drop(host);
        let before = files(&m.store);
        let state = macaron_state(config(&m), false);
        let threads = m.host_threads();
        let args = ["--project", &old, "--project", &new];
        let stable = preview(&m, &args, 0);
        assert_eq!(stable["changed"], 1);
        let target = if outside { &hidden } else { &second };
        let captures = std::rc::Rc::new(std::cell::Cell::new(0));
        let adapter = Between {
            captures: captures.clone(),
            actor: m.start(),
            server: StdioServer::spawn(&m.program, &m.host).unwrap(),
            change: Some(json!({"threadId":id,"projectId":target})),
        };
        let dir = config(&m);
        let report = {
            let _lock =
                (macaron_adapters::PLATFORM.files.try_directory_lock)(&dir, LockMode::Shared)
                    .unwrap();
            let connect = || Client::connect_capture(adapter).ok();
            let platform = macaron_adapters::PLATFORM;
            if diff {
                sources::diff(platform, &dir, &m.host, &old, None, (1, None), connect)
            } else {
                sources::preview(platform, &dir, &m.host, Some(&[&old, &new]), None, connect)
            }
            .unwrap()
        };
        assert_eq!(captures.get(), if outside { 1 } else { 2 });
        assert_eq!(report["success"], true, "{:?}", report["data"]["actions"]);
        let data = &report["data"];
        assert_eq!(data["changed"], 0);
        assert_eq!(data["threads"], 1);
        assert_eq!(data["skipped"], 1);
        if diff {
            assert!(data.get("actions").is_none());
            assert_eq!(data["items"].as_array().unwrap().len(), 1);
            assert_eq!(data["nextCursor"], Value::Null);
            let row = &data["items"][0];
            assert_eq!(row["threadId"], id);
            assert_eq!(row["projectId"], old);
            assert_eq!(row["localObserved"], true);
            assert_eq!(row["versions"], json!([]));
            assert_eq!(row["direction"], "blocked");
            assert_eq!(row["change"], "unknown");
            assert_eq!(row["reason"], "ownershipUnknown");
        } else {
            assert!(
                data["actions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| *r
                        == json!({"threadId":id,"action":"pause","reason":"ownershipUnknown"}))
            );
        }
        for value in [&unselected, text(&hidden)] {
            assert!(!report.to_string().contains(value));
        }
        let mut host = m.start();
        let row = rpc(
            &mut host,
            5,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(row["thread"]["projectId"], *target);
        drop(host);
        assert!(
            threads == m.host_threads()
                && state == macaron_state(config(&m), false)
                && before == files(&m.store)
        );
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn project_sync_diff() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, sync) = Machine::new(&tmp.0.join("diff"));
    let same = scope::add(&mut host, 10, &m.root, &p);
    let changed = scope::add(&mut host, 12, &m.root, &p);
    let missing = scope::add(&mut host, 14, &m.root, &p);
    let (q, other, path) = scope::bind(&m, &mut host, 16);
    let hidden = scope::add(&mut host, 20, &path, &q);
    let saved = m.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    rpc(
        &mut host,
        25,
        "thread/metadata/update",
        json!({"threadId":missing,"projectId":q}),
    );
    drop(host);
    let mut host = m.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":changed,"cwd":m.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, &changed, "UPDATED_SYNTHETIC");
    let added = scope::add(&mut host, 5, &m.root, &p);
    drop(host);
    let (peer, private, secret) = publish(&tmp.0.join("peer"), Some(&m.store));
    let denied = list(&peer)["device"].clone();
    let before = files(&m.store);
    let state = macaron_state(config(&m), false);
    let threads = m.host_threads();
    let mut w = wire(&m, &m.store, &sync, Access::SyncPreview);
    for bad in [
        json!({"project":other}),
        json!({"sourceDeviceIds":[denied]}),
        json!({"sourceDeviceIds":null}),
        json!({"limit":0}),
        json!({"cursor":"invalid"}),
    ] {
        assert_eq!(w.call("SyncDiff", bad), false);
    }
    m.run(&["diff", "--project", &private], 1);
    m.run(&["diff", "--project", &sync, "--from", text(&denied)], 1);
    let query = ["diff", "--project", &sync];
    let report = m.run(&query, 0);
    let data = &report["data"];
    assert_eq!(w.call("SyncDiff", json!({}))["data"], *data);
    for excluded in [
        &other,
        &private,
        text(&hidden),
        text(&secret),
        "UPDATED_SYNTHETIC",
    ] {
        assert!(!data.to_string().contains(excluded));
    }
    let items = data["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    for (id, direction, change, reason) in [
        (&added, "outgoing", "added", "localOnly"),
        (&same, "none", "unchanged", "sameObservedHistory"),
        (&changed, "outgoing", "modified", "localChanged"),
        (&missing, "blocked", "missing", "moveNeedsBoth"),
    ] {
        let row = items.iter().find(|r| r["threadId"] == *id).unwrap();
        assert_eq!(row["projectId"], sync);
        assert_eq!(row["direction"], direction);
        assert_eq!(row["change"], change);
        assert_eq!(row["reason"], reason);
        assert_eq!(row["localObserved"], id != &missing);
        if id == &added {
            assert_eq!(row["versions"], json!([]));
        } else {
            assert_eq!(
                row["versions"],
                json!([{"device":data["device"],"snapshotId":saved["data"]["snapshotId"]}])
            );
        }
    }
    let first = w.call("SyncDiff", json!({"limit":2}));
    let cursor = text(&first["data"]["nextCursor"]);
    assert_eq!(first["data"]["items"], json!(items[..2]));
    let page = ["--limit", "2", "--cursor", cursor];
    let last = m.run(&[&query[..], &page].concat(), 0);
    assert_eq!(last["data"]["items"], json!(items[2..]));
    assert!(last["data"]["nextCursor"].is_null());
    assert_eq!(
        w.call("SyncDiff", json!({"limit":1,"cursor":cursor})),
        false
    );
    let preview = w.call("SyncPreview", json!({}));
    for row in items {
        let action = by_thread(&preview["data"]["actions"], &row["threadId"]);
        assert_eq!(action["action"], row["action"]);
        assert_eq!(action["reason"], row["reason"]);
    }
    #[cfg(unix)]
    {
        let bin = m.home.join("fault");
        private_dir(&bin);
        let exe = bin.join("codex");
        std::os::unix::fs::symlink(&m.program, bin.join("official")).unwrap();
        fs::write(
            &exe,
            r#"#!/bin/sh
while IFS= read -r frame; do
    case "$frame" in
        *includedThreadIds*"ABSENT_ID"*) exit 0 ;;
    esac
    printf '%s\n' "$frame"
done | "${0%/*}/official" "$@"
"#
            .replace("ABSENT_ID", text(&missing)),
        )
        .unwrap();
        mode(&exe, 0o700);
        let out = m
            .command(binary())
            .env("PATH", &bin)
            .args(["diff", "--project", &sync, "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        let failed: Value = serde_json::from_slice(&out.stdout).unwrap();
        let row = by_thread(&failed["data"]["items"], &missing);
        assert_eq!(row["direction"], "blocked");
        assert_eq!(row["change"], "missing");
        assert_eq!(row["reason"], "ownershipUnknown");
        assert_eq!(m.run(&query, 0)["data"], *data);
    }
    w.finish();
    assert!(before == files(&m.store));
    assert!(state == macaron_state(config(&m), false));
    assert!(threads == m.host_threads());
}

use macaron_adapters::provider::Client;
