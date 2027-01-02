use super::*;
#[test]
#[ignore = "LA03_CODEX 0.180.0 and isolated Local replicas"]
// SYN-04
fn exchange_preserves_local_main() {
    exchange(false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0 and isolated Local replicas"]
fn publish_sides() {
    exchange(true)
}

fn exchange(sync_sides: bool) {
    let temp = Temp(rpc_temp());
    let (a, mut host, ap, sa) = Machine::new(&temp.0.join("a"));
    let ta = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);

    let base = publish(&a, &sa);
    let (b, host, bp, _) = Machine::new(&temp.0.join("b"));
    drop(host);
    b.configure(&a.store);
    let sb = b.confirm(
        &["project", "bind", text(&bp), b.root.to_str().unwrap()],
        "bind",
    )["data"]["syncId"]
        .clone();

    authorize(&b, &a);
    let external = temp.0.join("external");
    private_dir(&external);
    let fail_save = std::cell::Cell::new(false);
    let mapped = std::cell::Cell::new(false);
    let restore = |m: &Machine, from: &Machine, sync: &str, snap: &Value, id: &Value| {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(id),
            "--map",
            sync,
            from.root.to_str().unwrap(),
            m.root.to_str().unwrap(),
        ];
        let mut args = args.to_vec();
        if m.home == a.home && mapped.get() {
            args.truncate(5);
        }
        if snap != &base || m.home == b.home {
            for (path, bytes) in files(&a.store) {
                let file = external.join(path.file_name().unwrap());
                fs::write(&file, bytes).unwrap();
                mode(&file, 0o600);
            }
            args.extend(["--replica", external.to_str().unwrap()]);
        }
        let q = m.run(&args, 1);
        assert!(
            q["confirmations"].is_array(),
            "preview {:?} {:?}",
            q["error"],
            q["data"]["frozen"]
        );
        let questions = q["confirmations"].as_array().unwrap();
        assert_eq!(questions[0]["subject"], "restore");
        assert!(!questions[0]["question"].as_str().unwrap().contains("分叉"));
        assert!(questions[1..].iter().all(|q| q["subject"] == "offlineRead"));
        let yes = answer(&q, 0, "restore");
        let mut cmd = args.to_vec();
        cmd.extend(["--confirm", &yes]);
        let grant;
        if q["data"]["readGranted"] != true {
            grant = answer(&q, 1, "grant");
            cmd.extend(["--confirm", &grant]);
        }
        if fail_save.get() {
            let block = m.home.join(".macaron/received");
            assert!(!block.exists());
            fs::write(&block, b"blocked").unwrap();
            let result = m.run(&cmd, 1);
            fs::remove_file(&block).unwrap();
            return result;
        }
        m.run(&cmd, 0)["data"].clone()
    };
    let initial = restore(&b, &a, &sa, &base, &ta);
    let tb = initial["targetThreadId"].clone();
    let verify_native_continuations = || {
        // Each append and read starts a new official App Server for the original host.
        append(&a, &ap, &ta, "A_RESTART");
        append(&b, &bp, &tb, "B_RESTART");
        for (m, id, own, other) in [
            (
                &a,
                &ta,
                ["MAIN_A1", "A_RESTART"],
                &["SIDE_B1", "SIDE_B2", "B_RESTART"][..],
            ),
            (
                &b,
                &tb,
                ["SIDE_B1", "B_RESTART"],
                &["MAIN_A1", "A_RESTART"][..],
            ),
        ] {
            let read = rpc(
                &mut m.start(),
                2,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["id"], *id);
            let turns = read["thread"]["turns"].as_array().unwrap();
            assert!(turns.last().unwrap().to_string().contains(own[1]));
            let events = json!(turns).to_string();
            assert!(events.contains(own[0]));
            assert!(other.iter().all(|text| !events.contains(text)));
        }
    };

    append(&b, &bp, &tb, "SIDE_B1");
    if sync_sides {
        rpc(
            &mut b.start(),
            31,
            "thread/name/set",
            json!({"threadId":tb,"name":"password=RISK_TEST_VALUE"}),
        );
    }
    let before_b = files(&a.store);
    let b1 = publish(&b, text(&sb));
    let peer_files = files(&a.store)
        .into_keys()
        .filter(|p| !before_b.contains_key(p))
        .collect::<Vec<_>>();

    append(&a, &ap, &ta, "MAIN_A1");
    let a1 = publish(&a, &sa);
    if !sync_sides {
        let (c, mut host, cp, _) = Machine::new(&temp.0.join("c"));
        let other = scope::add(&mut host, 10, &c.root, &cp);
        drop(host);
        c.configure(&a.store);
        let sc = c.confirm(
            &["project", "bind", text(&cp), c.root.to_str().unwrap()],
            "bind",
        )["data"]["syncId"]
            .clone();
        authorize(&c, &a);
        publish(&c, text(&sc));
        let prior = restore(&c, &a, &sa, &base, &ta)["targetThreadId"].clone();
        let next = restore(&c, &a, &sa, &a1, &ta)["targetThreadId"].clone();
        assert_ne!(prior, next);
        for t in [&prior, &next, &other] {
            let read = rpc(
                &mut c.start(),
                2,
                "thread/read",
                json!({"threadId":t,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["id"], *t);
        }
    }
    for (m, id, snap) in [(&a, &ta, &base), (&a, &ta, &a1), (&b, &tb, &b1)] {
        let args = ["restore", "--snapshot", text(snap), "--thread", text(id)];
        let q = m.run(&args, 1);
        let grant = answer(&q, 1, "grant");
        m.run(&[&args[..], &["--confirm", &grant]].concat(), 1);
        if !sync_sides && snap == &a1 {
            let q = m.run(&args, 1);
            let revoke = answer(&q, 1, "revoke");
            let result = m.run(&[args.as_slice(), &["--confirm", &revoke]].concat(), 0);
            assert_eq!(result["data"]["frozen"], false);
            assert_eq!(result["data"]["readGranted"], false);
            let q = m.run(&args, 1);
            m.run(
                &[args.as_slice(), &["--confirm", &answer(&q, 1, "grant")]].concat(),
                1,
            );
        }
    }
    let denied = [
        "restore",
        "--snapshot",
        text(&b1),
        "--thread",
        text(&tb),
        "--map",
        text(&sb),
        b.root.to_str().unwrap(),
        a.root.to_str().unwrap(),
    ];
    let dir = a.home.join(".macaron");
    if !sync_sides {
        let before = macaron_state(dir.clone(), false);
        assert!(a.run(&denied, 1)["confirmations"].is_null());
        assert!(before == macaron_state(dir.clone(), false));
    }
    authorize(&a, &b);
    let dataset = serde_json::from_slice::<Value>(&fs::read(dir.join("setup.json")).unwrap())
        .unwrap()["dataset"]
        .clone();
    let missing = |path: &Path| {
        let bytes = fs::read(path).unwrap();
        fs::remove_file(path).unwrap();
        let before = macaron_state(dir.clone(), false);
        let host = a.host_threads();
        assert!(a.run(&denied, 1)["confirmations"].is_null());
        assert!(before == macaron_state(dir.clone(), false) && host == a.host_threads());
        target_state(&a, text(&dataset));
        fs::write(path, bytes).unwrap();
        mode(path, 0o600);
    };
    if !sync_sides {
        for root in [&dir, &a.store] {
            let locator = fs::read_dir(root)
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|p| {
                    let Some(v) = fs::read(p)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    else {
                        return false;
                    };
                    v["selection"][1]["version"]["snapshot"] == base
                        || v["version"]["snapshot"] == base
                })
                .unwrap();
            missing(&locator);
        }
    }
    let roots = || {
        fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("roots-")
            })
            .map(|p| {
                let bytes = fs::read(&p).unwrap();
                (p, bytes)
            })
            .collect::<Vec<_>>()
    };
    assert!(roots().is_empty());
    if !sync_sides {
        fail_save.set(true);
        restore(&a, &b, text(&sb), &b1, &tb);
        assert!(roots().is_empty());
        fail_save.set(false);
    }
    let one = restore(&a, &b, text(&sb), &b1, &tb);
    if sync_sides {
        use macaron_runtime::repository::{published::Published, versions, Scope};
        let cmd = ["sync", "--project", &sa];
        a.confirm(&["init", "--project", &sa], "initialize");
        let q = a.run(&cmd, 1);
        assert_eq!(
            q["data"]["projectVersions"][0]["sideVersions"][0]["snapshot"], b1,
            "{} {}",
            q["error"], q["data"]["reason"]
        );
        let check_risk = |q: &Value| {
            let project = &q["data"]["projectVersions"][0];
            let side = &project["sideVersions"][0];
            assert_eq!(project["mainRisks"], "{}");
            assert_eq!(side["risks"], "{Password: 1}");
            assert_eq!(side["unchecked"], "{}");
            assert_eq!(project["risks"], side["risks"]);
            assert_eq!(q["data"]["risks"][0], project["risks"]);
            assert_eq!(q["data"]["unchecked"][0], project["unchecked"]);
            assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        };
        check_risk(&q);
        let before = files(&a.store);
        let cancel = answer(&q, 0, "cancel");
        let cancelled = a.run(&[&cmd[..], &["--confirm", &cancel]].concat(), 1);
        assert_eq!(cancelled["data"]["published"], false);
        assert!(files(&a.store) == before);
        let stale = answer(&q, 0, "original");
        let q = a.run(&[&cmd[..], &["--confirm", &stale]].concat(), 1);
        assert!(files(&a.store) == before);
        check_risk(&q);
        assert_ne!(cancel, answer(&q, 0, "cancel"));
        let yes = answer(&q, 0, "original");
        let apply = [&cmd[..], &["--confirm", &yes]].concat();
        let record = dir.join(format!("restore-{}", text(&one["operationId"])));
        let saved = fs::read(&record).unwrap();
        let mut broken: Value = serde_json::from_slice(&saved).unwrap();
        broken["side"]["manifest"]["length"] = json!(0);
        fs::write(&record, broken.to_string()).unwrap();
        a.run(&apply, 1);
        assert!(files(&a.store) == before);
        fs::write(&record, saved).unwrap();
        let args = [
            "restore",
            "--snapshot",
            text(&b1),
            "--thread",
            text(&tb),
            "--replica",
            external.to_str().unwrap(),
        ];
        let revoke = answer(&a.run(&args, 1), 1, "revoke");
        a.run(&[&args[..], &["--confirm", &revoke]].concat(), 0);
        a.run(&apply, 1);
        assert!(files(&a.store) == before);
        restore(&a, &b, text(&sb), &b1, &tb);
        let done = a.confirm(&cmd, "original");
        assert_eq!(done["data"]["verifiedSides"], 1);
        let first = text(&done["data"]["versions"][0]["snapshot"]);
        let own = ["restore", "--snapshot", first, "--thread", text(&ta)];
        let grant = answer(&a.run(&own, 1), 1, "grant");
        a.run(&[&own[..], &["--confirm", &grant]].concat(), 1);
        mapped.set(true);
        append(&b, &bp, &tb, "SIDE_B2");
        let b2 = publish(&b, text(&sb));
        restore(&a, &b, text(&sb), &b2, &tb);
        let extended = a.confirm(&cmd, "original");
        assert_eq!(extended["data"]["verifiedSides"], 2);
        let snap = text(&extended["data"]["versions"][0]["snapshot"]);
        assert_ne!(first, snap);
        let committed = files(&a.store);
        let retry = a.run(&cmd, 0);
        assert_eq!(retry["data"]["verifiedSides"], 2);
        assert!(files(&a.store) == committed);

        let device = a.run(&["device", "list"], 0)["data"]["device"].clone();
        let peer = b.run(&["device", "list"], 0)["data"]["device"].clone();
        fs::remove_dir_all(&external).unwrap();
        fs::remove_dir_all(dir.join("received")).unwrap();
        let mut removed = 0;
        for path in peer_files {
            if path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("ref-")
            {
                fs::remove_file(path).unwrap();
                removed += 1;
            }
        }
        assert_eq!(removed, 1);
        a.confirm(
            &["backup", "--project", &sa, "--offline-read", "grant"],
            "grant",
        );
        // Project browsing permission excludes original publications, even for Verify.
        assert!(a.run(&["verify", "--snapshot", snap], 1)["data"].is_null());
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let scope = Scope {
            dataset: text(&dataset),
            device: text(&device).parse().unwrap(),
            sync_id: &sa,
            native_project: text(&ap),
            threads: &[text(&ta), text(&tb)],
        };
        let history = versions(&store, &scope).unwrap();
        assert_eq!(history.last().unwrap().snapshot, snap);
        use macaron_runtime::{objects::ObjectRef, storage::ObjectStore};
        let version = history.last().unwrap();
        let manifest: Value =
            serde_json::from_slice(&store.get(&version.manifest.key()).unwrap()).unwrap();
        assert_eq!(manifest["members"].as_array().unwrap().len(), 1);
        assert_eq!(manifest["sides"].as_array().unwrap().len(), 2);
        let receipt: ObjectRef =
            serde_json::from_value(manifest["sides"][0]["member"]["receipt"].clone()).unwrap();
        let main_only = [text(&ta)];
        let limited = Published::new(
            &store,
            Scope {
                threads: &main_only,
                ..scope
            },
            &[],
            &|| true,
        );
        let gap = limited.verify(snap, None, None).unwrap();
        assert_eq!(gap["data"]["complete"], false);
        assert_eq!(gap["data"]["impact"]["unknown"], true);
        assert!(!gap.to_string().contains(text(&tb)));
        let view = Published::new(&store, scope, &[], &|| true);
        let verify = |complete: bool| {
            let before = files(&a.store);
            for thread in [None, Some(text(&ta))] {
                let result = view.verify(snap, Some(&sa), thread).unwrap();
                assert_eq!(result["success"], complete);
                assert_eq!(result["data"]["complete"], complete);
                if !complete {
                    let issue = &result["data"]["impact"]["issues"][0];
                    assert_eq!(issue["threadId"], ta);
                    assert_eq!(issue["kind"], "sideDependency");
                    assert!(!result.to_string().contains(text(&tb)));
                }
            }
            assert!(files(&a.store) == before);
        };
        verify(true);
        let (handle, main) = view.open(text(&ta), snap).ok().unwrap();
        assert!(view.open(text(&tb), snap).is_err());
        assert!(handle
            .read_side(text(&b1), text(&tb), |_, _| false)
            .is_err());
        let side = handle
            .read_side(text(&b1), text(&tb), |v, t| v.device == peer && t == tb)
            .ok()
            .unwrap();
        let latest = handle
            .read_side(text(&b2), text(&tb), |v, t| v.device == peer && t == tb)
            .ok()
            .unwrap();
        assert!(main.origin.is_none() && side.origin.is_none() && latest.origin.is_none());
        let events = json!(latest.reading.records).to_string();
        assert!(
            events.contains("SIDE_B1") && events.contains("SIDE_B2") && !events.contains("MAIN_A1")
        );
        assert!(side.info.name.as_deref() == Some("password=RISK_TEST_VALUE"));
        assert!(!json!(main.info).to_string().contains("RISK_TEST_VALUE"));
        assert!(!json!(main.reading.records)
            .to_string()
            .contains("RISK_TEST_VALUE"));
        assert!(!json!(side.reading.records).to_string().contains("SIDE_B2"));
        for (h, expected, other) in [(main, "MAIN_A1", "SIDE_B1"), (side, "SIDE_B1", "MAIN_A1")] {
            let records = json!(h.reading.records).to_string();
            assert!(records.contains(expected) && !records.contains(other));
        }
        verify_native_continuations();
        let path = committed
            .into_iter()
            .find(|(_, raw)| ObjectRef::seal(raw) == receipt)
            .unwrap()
            .0;
        fs::remove_file(path).unwrap();
        verify(false);
        assert!(a.run(&["verify", "--snapshot", snap], 1)["data"].is_null());
        assert!(handle.read_side(text(&b1), text(&tb), |_, _| true).is_err());
        assert!(handle.read().is_ok());
        assert!(handle.read_side(text(&b2), text(&tb), |_, _| true).is_ok());
        return;
    }
    let saved_roots = roots();
    assert_eq!(saved_roots.len(), 1);
    assert_eq!(
        serde_json::from_slice::<Value>(&saved_roots[0].1).unwrap()["pairs"],
        one["mappings"]
    );
    mapped.set(true);
    assert_eq!(one["targetThreadId"], ta);
    {
        let args = [
            "restore",
            "--snapshot",
            text(&a1),
            "--thread",
            text(&ta),
            "--map",
            &sa,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let q = b.run(&args, 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let (path, bytes) = files(&a.store)
            .into_iter()
            .find(|(_, bytes)| {
                serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["version"]["snapshot"] == b1)
            })
            .unwrap();
        fs::remove_file(&path).unwrap();
        let before = files_for_intent(&b.home);
        let ids = b.host_threads();
        assert!(b.run(&args, 1)["confirmations"].is_null());
        b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            1,
        );
        assert!(files_for_intent(&b.home) == before && b.host_threads() == ids);
        fs::write(&path, bytes).unwrap();
        mode(&path, 0o600);
        let original = temp.0.join("original");
        fs::rename(&external, &original).unwrap();
        private_dir(&external);
        for (path, bytes) in files(&original) {
            let copy = external.join(path.file_name().unwrap());
            fs::write(&copy, bytes).unwrap();
            mode(&copy, 0o600);
        }
        assert!(b.run(&args, 1)["confirmations"].is_null());
        b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            1,
        );
        assert!(files_for_intent(&b.home) == before && b.host_threads() == ids);
        fs::remove_dir_all(&external).unwrap();
        fs::rename(&original, &external).unwrap();
    }
    let back = restore(&b, &a, &sa, &a1, &ta);
    assert_eq!(back["targetThreadId"], tb);
    assert_eq!(one["logicalThreadId"], ta);
    assert_eq!(back["logicalThreadId"], ta);
    target_state(&a, text(&one["dataset"]));
    target_state(&b, text(&one["dataset"]));
    let ancestor = [
        "restore",
        "--snapshot",
        text(&base),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
        "--replica",
        external.to_str().unwrap(),
    ];
    let old = b.run(&ancestor, 1);
    assert_eq!(old["data"]["newThread"], false);
    let old_state = files_for_intent(&b.home);
    let old_threads = b.host_threads();
    b.run(
        &[&ancestor[..], &["--confirm", &answer(&old, 0, "restore")]].concat(),
        1,
    );
    assert!(old_state == files_for_intent(&b.home) && old_threads == b.host_threads());
    append(&b, &bp, &tb, "SIDE_B2");
    let b2 = publish(&b, text(&sb));
    for _ in 0..2 {
        let two = restore(&a, &b, text(&sb), &b2, &tb);
        assert_eq!(two["targetThreadId"], ta);
        assert_eq!(two["logicalThreadId"], ta);
        assert_eq!(two["previousMappings"], one["mappings"]);
        assert!(saved_roots == roots());
        for snap in [&b1, &b2] {
            assert!(two["sideVersions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["snapshotId"] == *snap));
        }
        assert_eq!(two["sideVersions"].as_array().unwrap().len(), 2);
    }
    let preview = |code| {
        let state = macaron_state(dir.clone(), false);
        let original = files(&a.store);
        let r = a.run(&["sync", "--dry-run", "--project", text(&sb)], code);
        assert!(original == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert_eq!(r["data"]["changed"], 0);
        r["data"]["actions"][0]["reason"].clone()
    };
    assert_eq!(preview(0), "dependencyReview");
    let record = dir.join(format!("restore-{}", text(&one["operationId"])));
    let original = fs::read(&record).unwrap();
    for kind in [Value::Null, json!("unknown"), json!({})] {
        let mut broken: Value = serde_json::from_slice(&original).unwrap();
        broken["side"] = kind;
        fs::write(&record, broken.to_string()).unwrap();
        assert_eq!(preview(1), "observationFailed");
    }
    fs::write(&record, original).unwrap();
    assert_eq!(preview(0), "dependencyReview");
    {
        use macaron_app_server::{
            local::{
                data::{Access, DataServer},
                Local,
            },
            parent::Parent,
        };
        let cfg = b.home.join(".macaron");
        let before = macaron_state(cfg.clone(), false);
        let original = files(&a.store);
        let host = Local {
            host: macaron_app_server::in_process::Host {
                platform: macaron_adapters::PLATFORM,
                log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                connection: None,
                connect: macaron_adapters::provider::connect,
                diagnose: macaron_adapters::provider::diagnose,
            },
            home: b.home.clone(),
            source: b.host.clone(),
            program: b.program.clone(),
            target: a.store.clone(),
        };
        let (service, addr, token) = DataServer::bind(
            host,
            Parent::default(),
            text(&sb).into(),
            Access::SyncPreview,
            std::time::Duration::from_secs(180),
        )
        .unwrap();
        let mut w = Wire::connect(addr, token, text(&sb), move || {
            let _ = service.serve_one();
        });
        w.init();
        let report = w.call("SyncPreview", json!({}));
        w.finish();
        let cli = b.run(&["sync", "--dry-run", "--project", text(&sb)], 0);
        assert_eq!(report["data"], cli["data"]);
        assert_eq!(report["data"]["actions"][0]["reason"], "dependencyReview");
        assert!(original == files(&a.store) && before == macaron_state(cfg, false));
    }
    let bid = b.run(&["device", "list"], 0)["data"]["device"].clone();
    let change = |op| a.confirm(&["setup", op, text(&bid)], "save");
    let read_old = |code| {
        let state = macaron_state(dir.clone(), false);
        let result = a.run(
            &[
                "thread",
                "read",
                text(&tb),
                "--snapshot",
                text(&b1),
                "--replica",
                external.to_str().unwrap(),
            ],
            code,
        );
        assert_eq!(result.to_string().contains("SIDE_B1"), code == 0);
        assert!(state == macaron_state(dir.clone(), false));
    };
    let args = [
        "restore",
        "--snapshot",
        text(&b1),
        "--thread",
        text(&tb),
        "--replica",
        external.to_str().unwrap(),
    ];
    let revoke = || {
        let q = a.run(&args, 1);
        let i = q["confirmations"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c["subject"] == "offlineRead")
            .unwrap();
        a.run(
            &[args.as_slice(), &["--confirm", &answer(&q, i, "revoke")]].concat(),
            0,
        )
    };
    let revoked = revoke();
    assert_eq!(revoked["data"]["frozen"], false);
    assert_eq!(revoked["data"]["readGranted"], false);
    read_old(1);
    for (missing, offline, whole) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, true, false),
        (true, true, true),
    ] {
        restore(&a, &b, text(&sb), &b1, &tb);
        let original = fs::read(&record).unwrap();
        let mut broken: Value = serde_json::from_slice(&original).unwrap();
        broken["side"] = json!({});
        if missing {
            fs::remove_file(&record).unwrap();
            assert!(record.with_extension("scope").exists());
        } else if offline {
            fs::write(&record, b"{").unwrap();
        } else {
            fs::write(&record, broken.to_string()).unwrap();
        }
        let scope = record.with_extension("scope");
        let scope_bytes = fs::read(&scope).unwrap();
        if whole {
            fs::remove_file(&scope).unwrap();
        }
        let detached = temp.0.join("detached");
        if offline {
            fs::rename(&external, &detached).unwrap();
        }
        let revoked = revoke();
        if offline {
            fs::rename(&detached, &external).unwrap();
        }
        assert_eq!(revoked["data"]["frozen"], true);
        assert_eq!(revoked["data"]["readGranted"], false);
        read_old(1);
        let before = macaron_state(dir.clone(), false);
        let paused = a.run(&args, 1);
        assert_eq!(paused["data"]["frozen"], true);
        assert!(before == macaron_state(dir.clone(), false));
        fs::write(&record, original).unwrap();
        mode(&record, 0o600);
        if whole {
            fs::write(&scope, scope_bytes).unwrap();
            mode(&scope, 0o600);
        }
        read_old(1);
    }
    let state = macaron_state(dir.clone(), false);
    let wrong = a.run(&denied, 1);
    assert!(wrong["confirmations"].is_null() && state == macaron_state(dir.clone(), false));
    let limited = restore(&a, &b, text(&sb), &b2, &tb);
    assert_eq!(limited["sideVersions"].as_array().unwrap().len(), 1);
    assert_eq!(limited["sideVersions"][0]["snapshotId"], b2);
    let again = restore(&a, &b, text(&sb), &b1, &tb);
    assert_eq!(again["sideVersions"].as_array().unwrap().len(), 2);
    change("--exclude-device");
    read_old(0);
    let replay = restore(&a, &b, text(&sb), &b2, &tb);
    assert_eq!(replay["sideVersions"].as_array().unwrap().len(), 2);
    change("--revoke-device");
    read_old(1);
    let state = macaron_state(dir.clone(), false);
    let stale = a.run(
        &[&denied[..], &["--replica", external.to_str().unwrap()]].concat(),
        1,
    );
    assert!(
        stale["data"]["sideVersions"].is_null()
            && stale["confirmations"]
                .as_array()
                .is_none_or(|q| q.iter().all(|c| c["subject"] == "offlineRead"))
    );
    assert!(state == macaron_state(dir.clone(), false));
    change("--authorize-device");
    read_old(1);
    let renew = |snap: &Value| {
        let mut cmd = args;
        cmd[2] = text(snap);
        let q = a.run(&cmd, 1);
        assert_eq!(q["data"]["readGranted"], false);
        let grant = answer(&q, 1, "grant");
        let done = a.run(&[&cmd[..], &["--confirm", &grant]].concat(), 1);
        assert_eq!(done["data"]["readGranted"], true);
    };
    renew(&b1);
    read_old(0);
    renew(&b2);
    scope::add(&mut b.start(), 10, &b.root, &bp);
    let b3 = publish(&b, text(&sb));
    assert_ne!(b3, b2);
    let ids = a.host_threads();
    for _ in 0..2 {
        let same = restore(&a, &b, text(&sb), &b3, &tb);
        assert_eq!(same["targetThreadId"], ta);
        assert_eq!(same["sideVersions"].as_array().unwrap().len(), 3);
        assert_eq!(ids, a.host_threads());
    }
    let disconnected = temp.0.join("disconnected");
    fs::rename(&external, &disconnected).unwrap();
    read_old(0);
    change("--revoke-device");
    read_old(1);
    change("--authorize-device");
    read_old(1);
    fs::rename(&disconnected, &external).unwrap();
    for snap in [&b1, &b2, &b3] {
        renew(snap);
    }
    fs::rename(&external, &disconnected).unwrap();
    read_old(0);
    for (m, id, snap, expected) in [
        (&a, &tb, &b1, "SIDE_B1"),
        (&a, &tb, &b2, "SIDE_B2"),
        (&a, &tb, &b3, "SIDE_B2"),
        (&b, &ta, &a1, "MAIN_A1"),
    ] {
        let read = m.run(
            &[
                "thread",
                "read",
                text(id),
                "--snapshot",
                text(snap),
                "--replica",
                external.to_str().unwrap(),
            ],
            0,
        );
        assert!(read.to_string().contains(expected));
        if snap == &b1 {
            assert!(!read.to_string().contains("SIDE_B2"))
        }
        assert!(!read
            .to_string()
            .contains(if id == &tb { "MAIN_A1" } else { "SIDE_B1" }));
    }
    let revoked = revoke();
    assert_eq!(revoked["data"]["frozen"], false);
    assert_eq!(revoked["data"]["readGranted"], false);
    read_old(1);
    // A missing earlier manifest must not hide the later received version.
    let (first_manifest, _) = files(&dir.join("received"))
        .into_iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw).is_ok_and(|v| v[0]["version"]["snapshot"] == b1)
        })
        .unwrap();
    let later = dir.join(format!("restore-{}", text(&replay["operationId"])));
    let handed = b
        .home
        .join(".macaron")
        .join(format!("restore-{}.handed", text(&initial["operationId"])));
    for (m, id, snap, missing) in [
        (
            &a,
            &tb,
            &b2,
            vec![first_manifest, later.clone(), later.with_extension("scope")],
        ),
        (&b, &ta, &base, vec![handed]),
    ] {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(id),
            "--replica",
            external.to_str().unwrap(),
        ];
        let originals = missing
            .iter()
            .map(|p| fs::read(p).unwrap())
            .collect::<Vec<_>>();
        for path in &missing {
            fs::remove_file(path).unwrap();
        }
        let result = m.confirm(&args, "revoke");
        assert_eq!(result["data"]["frozen"], true);
        assert_eq!(result["data"]["readGranted"], false);
        fs::rename(&disconnected, &external).unwrap();
        let state = macaron_state(m.home.join(".macaron"), false);
        let paused = m.run(&args, 1);
        if snap == &base {
            assert_eq!(paused["data"]["newThread"], false);
            assert!(!missing[0].exists());
        } else {
            assert_eq!(paused["data"]["frozen"], true);
        }
        assert!(state == macaron_state(m.home.join(".macaron"), false));
        for (path, bytes) in missing.iter().zip(originals) {
            fs::write(path, bytes).unwrap();
            mode(path, 0o600);
        }

        m.run(
            &[
                "thread",
                "read",
                text(id),
                "--snapshot",
                text(snap),
                "--replica",
                external.to_str().unwrap(),
            ],
            1,
        );
        fs::rename(&external, &disconnected).unwrap();
    }

    fs::remove_dir_all(&disconnected).unwrap();
    verify_native_continuations();
    check_archived_side(&temp.0, &external);
}

fn publish(m: &Machine, sync: &str) -> Value {
    m.confirm(
        &["backup", "--project", sync, "--redaction", "original"],
        "original",
    )["data"]["snapshotId"]
        .clone()
}

fn authorize(m: &Machine, other: &Machine) {
    let device = other.run(&["device", "list"], 0)["data"]["device"].clone();
    m.confirm(&["setup", "--authorize-device", text(&device)], "save");
}

fn append(m: &Machine, p: &Value, t: &Value, msg: &str) {
    let mut s = m.start();
    let r = rpc(
        &mut s,
        2,
        "thread/resume",
        json!({"threadId":t,"cwd":m.root,"projectId":p,"modelProvider":"fixture"}),
    );
    assert_eq!(r["thread"]["id"], *t);
    turn(&mut s, 3, t, msg);
}

fn check_archived_side(root: &Path, external: &Path) {
    let (a, mut host, ap, sa) = Machine::new(&root.join("archived"));
    let ta = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);
    let a1 = publish(&a, &sa);
    let (d, host, dp, _) = Machine::new(&root.join("d"));
    drop(host);
    d.configure(&a.store);
    d.confirm(
        &["project", "bind", text(&dp), d.root.to_str().unwrap()],
        "bind",
    );
    authorize(&d, &a);
    let (e, host, ep, _) = Machine::new(&root.join("e"));
    drop(host);
    e.configure(&a.store);
    let se = e.confirm(
        &["project", "bind", text(&ep), e.root.to_str().unwrap()],
        "bind",
    )["data"]["syncId"]
        .clone();
    authorize(&e, &a);
    let first = [
        "restore",
        "--snapshot",
        text(&a1),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        e.root.to_str().unwrap(),
    ];
    let q = e.run(&first, 1);
    let te = e.run(
        &[
            first.as_slice(),
            &[
                "--confirm",
                &answer(&q, 0, "restore"),
                "--confirm",
                &answer(&q, 1, "grant"),
            ],
        ]
        .concat(),
        0,
    )["data"]["targetThreadId"]
        .clone();
    append(&e, &ep, &te, "LOCAL_BEFORE_ARCHIVE");
    let saved = publish(&e, text(&se));
    let own = ["restore", "--snapshot", text(&saved), "--thread", text(&te)];
    let q = e.run(&own, 1);
    e.run(
        &[own.as_slice(), &["--confirm", &answer(&q, 1, "grant")]].concat(),
        1,
    );
    append(&a, &ap, &ta, "ARCHIVED_SIDE");
    let later = publish(&a, &sa);
    a.confirm(&["project", "archive", &sa], "archive");
    let args = [
        "restore",
        "--snapshot",
        text(&a1),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        d.root.to_str().unwrap(),
    ];
    let state = || {
        (
            macaron_state(d.home.join(".macaron"), false),
            d.host_threads(),
            files(&a.store),
        )
    };
    let before = state();
    assert!(d.run(&args, 1)["confirmations"].is_null());
    assert!(before == state());
    let included = [args.as_slice(), &["--include-archived"]].concat();
    let q = d.run(&included, 1);
    let yes = answer(&q, 0, "restore");
    let read = answer(&q, 1, "grant");
    let answers = ["--confirm", &yes, "--confirm", &read];
    d.run(&[args.as_slice(), &answers].concat(), 1);
    assert!(before == state());
    let done = d.run(&[included.as_slice(), &answers].concat(), 0);
    assert_eq!(done["data"]["association"], "verified");
    let target = &done["data"]["targetThreadId"];
    let t = rpc(
        &mut d.start(),
        2,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(t["thread"]["id"], *target);
    assert_eq!(t["thread"]["projectId"], dp);
    assert_eq!(t["thread"]["turns"], json!([]));
    private_dir(external);
    for (path, bytes) in files(&a.store) {
        let copy = external.join(path.file_name().unwrap());
        fs::write(&copy, bytes).unwrap();
        mode(&copy, 0o600);
    }
    let mut args = first.to_vec();
    args[2] = text(&later);
    args.extend(["--replica", external.to_str().unwrap()]);
    let state = || {
        (
            macaron_state(e.home.join(".macaron"), false),
            e.host_threads(),
            files(&a.store),
            files(external),
        )
    };
    let before = state();
    assert!(e.run(&args, 1)["confirmations"].is_null());
    let included = [args.as_slice(), &["--include-archived"]].concat();
    let q = e.run(&included, 1);
    let yes = answer(&q, 0, "restore");
    let read = answer(&q, 1, "grant");
    let answers = ["--confirm", &yes, "--confirm", &read];
    e.run(&[args.as_slice(), &answers].concat(), 1);
    assert!(before == state());
    let done = e.run(&[included.as_slice(), &answers].concat(), 0);
    assert_eq!(done["data"]["targetThreadId"], te);
    assert_eq!(done["data"]["logicalThreadId"], ta);
    fs::remove_dir_all(external).unwrap();
    let side = e
        .run(
            &[
                "thread",
                "read",
                text(&ta),
                "--snapshot",
                text(&later),
                "--replica",
                external.to_str().unwrap(),
            ],
            0,
        )
        .to_string();
    assert!(side.contains("ARCHIVED_SIDE") && !side.contains("LOCAL_BEFORE_ARCHIVE"));
    let t = rpc(
        &mut e.start(),
        2,
        "thread/read",
        json!({"threadId":te,"includeTurns":true}),
    );
    let turns = t["thread"]["turns"].to_string();
    assert!(turns.contains("LOCAL_BEFORE_ARCHIVE") && !turns.contains("ARCHIVED_SIDE"));
}
