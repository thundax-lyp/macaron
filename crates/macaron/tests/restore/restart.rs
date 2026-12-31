use super::*;
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn restart() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let source_only = "not-an-attachment.rs";
    fs::write(
        a.root.join("nested").join(source_only),
        b"fn source_only() {}",
    )
    .unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"), format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 3, &id, "FIRST_RST");
    turn(&mut s, 4, &id, "SECOND_RST");
    let backup = ["backup", "--project", &sync, "--redaction", "original"];
    // A clean default-mask capture is eligible only with the new provenance.
    let old = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(old["results"][0]["originalVerified"], true);
    let clean_original = a.confirm(&backup, "original");
    assert_ne!(
        old["data"]["snapshotId"],
        clean_original["data"]["snapshotId"]
    );
    let portable = tmp.0.join("portable");
    private_dir(&portable);
    let file = portable.join("portable.bin");
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&id),
            "--output",
            file.to_str().unwrap(),
            "--redaction",
            "original",
        ],
        "original",
    );
    let snap = text(&old["data"]["snapshotId"]);
    turn(&mut s, 5, &id, "password=RISK_TEST_VALUE");
    let masked = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(masked["results"][0]["queryOnly"], true);
    assert_eq!(masked["results"][0]["originalVerified"], false);
    a.confirm(
        &["backup", "--project", &sync, "--offline-read", "grant"],
        "grant",
    );
    let before = files(&a.store);
    let pending = a.run(&backup, 1);
    assert!(pending["data"]["risks"].as_str().is_some_and(|v| v != "{}"));
    a.run(&[&backup[..], &["--non-interactive"]].concat(), 1);
    let cancelled = answer(&pending, 0, "original");
    let cancel = answer(&pending, 0, "cancel");
    a.run(&[&backup[..], &["--confirm", &cancel]].concat(), 1);
    assert!(files(&a.store) == before);
    a.run(&[&backup[..], &["--confirm", &cancelled]].concat(), 1);
    assert!(files(&a.store) == before);
    let stale = answer(&a.run(&backup, 1), 0, "original");
    turn(&mut s, 6, &id, "CHANGED_RST");
    a.run(&[&backup[..], &["--confirm", &stale]].concat(), 1);
    assert!(files(&a.store) == before);
    let live = answer(&a.run(&backup, 1), 0, "original");
    let elsewhere = tmp.0.join("moved");
    fs::rename(&a.store, &elsewhere).unwrap();
    private_dir(&a.store);
    a.run(&[&backup[..], &["--confirm", &live]].concat(), 1);
    assert!(
        files(&a.store).is_empty()
            && files(&elsewhere).into_values().collect::<Vec<_>>()
                == before.into_values().collect::<Vec<_>>()
    );
    fs::remove_dir(&a.store).unwrap();
    fs::rename(elsewhere, &a.store).unwrap();
    let new = a.confirm(&backup, "original");
    assert_ne!(new["data"]["snapshotId"], snap);
    let original = text(&new["data"]["snapshotId"]);
    let ordinary = ["thread", "read", text(&id), "--snapshot", original];
    a.run(&ordinary, 1);
    a.run(
        &[
            "thread",
            "read",
            text(&id),
            "--snapshot",
            text(&clean_original["data"]["snapshotId"]),
        ],
        1,
    );
    let visible = a.run(&["snapshot", "list"], 0);
    assert_eq!(visible["data"]["items"].as_array().unwrap().len(), 2);
    assert!(!visible.to_string().contains(original));
    a.run(&["thread", "list", "--snapshot", original], 1);
    a.run(&["thread", "turns", text(&id), "--snapshot", original], 1);
    let safe = a.run(
        &[
            "thread",
            "read",
            text(&id),
            "--snapshot",
            text(&masked["data"]["snapshotId"]),
        ],
        0,
    );
    assert!(!safe.to_string().contains("RISK_TEST_VALUE"));
    let request = ["restore", "--snapshot", original, "--thread", text(&id)];
    let personal = [&ordinary[..], &["--replica", a.store.to_str().unwrap()]].concat();
    a.run(&personal, 1);
    let permit = answer(&a.run(&request, 1), 1, "grant");
    a.run(&[&request[..], &["--confirm", &permit]].concat(), 1);
    assert!(a.run(&personal, 0).to_string().contains("RISK_TEST_VALUE"));
    a.run(&ordinary, 1);
    let withdraw = answer(&a.run(&request, 1), 1, "revoke");
    a.run(&[&request[..], &["--confirm", &withdraw]].concat(), 0);
    a.run(&personal, 1);
    drop(s);
    let replica = tmp.0.join("copy");
    private_dir(&replica);
    for (p, bytes) in files(&a.store) {
        let copy = replica.join(p.file_name().unwrap());
        fs::copy(p, &copy).unwrap();
        mode(&copy, 0o600);
        assert!(fs::read(copy).unwrap() == bytes)
    }
    fs::rename(tmp.0.join("a"), tmp.0.join("offline")).unwrap();
    let copy = replica.to_str().unwrap();
    let read = [
        "thread",
        "read",
        text(&id),
        "--snapshot",
        snap,
        "--replica",
        copy,
    ];
    b.run(&read, 1);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--thread",
        text(&id),
        "--replica",
        copy,
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let mut second = args;
    second[2] = text(&masked["data"]["snapshotId"]);
    b.run(&second, 1);
    second[2] = text(&new["data"]["snapshotId"]);
    let latest = b.run(&second, 1);
    assert_eq!(latest["data"]["messages"], 8);
    let access = answer(&latest, 1, "grant");
    b.run(&[&second[..], &["--confirm", &access]].concat(), 1);
    let mut latest_read = read;
    latest_read[4] = second[2];
    let saved = b.run(&latest_read, 0);
    assert!(saved.to_string().contains("RISK_TEST_VALUE"));
    b.run(&read, 1);
    let latest = b.run(&second, 1);
    let refused = answer(&latest, 0, "restore");
    assert_eq!(
        b.run(&[&second[..], &["--confirm", &refused]].concat(), 1)["data"]["prepared"],
        false
    );
    let revoke = answer(&latest, 1, "revoke");
    b.run(&[&second[..], &["--confirm", &revoke]].concat(), 0);
    b.run(&latest_read, 1);
    b.run(&[&second[..], &["--confirm", &access]].concat(), 1);
    b.run(&latest_read, 1);
    let mut unknown = args;
    let missing = Uuid::new_v4().to_string();
    unknown[2] = &missing;
    b.run(&unknown, 1);
    let archive = files(&replica);
    let (marker, raw) = archive
        .iter()
        .find(|(_, bytes)| {
            serde_json::from_slice::<Value>(bytes)
                .is_ok_and(|v| v["version"]["snapshot"] == snap && v["generation"] == 1)
        })
        .unwrap();
    fs::remove_file(marker).unwrap();
    b.run(&args, 1);
    fs::write(marker, raw).unwrap();
    mode(marker, 0o600);
    // Compare a detached read-only replica with the same bytes after
    // joining that repository under an independent target device.
    let (c, c_server, c_project, _) = Machine::new(&tmp.0.join("joined"));
    drop(c_server);
    let original_config = c.run(&["setup"], 0)["data"].clone();
    let mut external = args;
    external[10] = c.root.to_str().unwrap();
    let first = c.run(&external, 1);
    let permit = answer(&first, 1, "grant");
    c.run(&[&external[..], &["--confirm", &permit]].concat(), 1);
    c.run(&read, 0);
    assert_eq!(c.run(&["setup"], 0)["data"], original_config);
    assert!(archive == files(&replica));
    let previous = c.run(&external, 1);
    let stale = answer(&previous, 0, "restore");
    let stale_revoke = answer(&previous, 1, "revoke");
    {
        let (d, host, p, _) = Machine::new(&tmp.0.join("reader"));
        drop(host);
        d.configure(&replica);
        d.confirm(
            &["project", "bind", text(&p), d.root.to_str().unwrap()],
            "bind",
        );
        let source = text(&first["data"]["sourceDevice"]);
        let authorize = ["setup", "--authorize-device", source];
        d.confirm(&authorize, "save");
        let old = tmp.0.join("old");
        let moved = tmp.0.join("moved");
        private_dir(&old);
        for path in archive.keys() {
            let target = old.join(path.file_name().unwrap());
            fs::copy(path, &target).unwrap();
            mode(&target, 0o600);
        }
        let mut cmd = args;
        cmd[10] = d.root.to_str().unwrap();
        cmd[6] = old.to_str().unwrap();
        let mut view = read;
        view[6] = cmd[6];
        let grant = |cmd: &[&str]| {
            let yes = answer(&d.run(cmd, 1), 1, "grant");
            d.run(&[cmd, &["--confirm", &yes]].concat(), 1);
        };
        let targets = d.host_threads();
        grant(&cmd);
        d.run(&view, 0);
        d.confirm(&["setup", "--revoke-device", source], "save");
        fs::rename(&old, &moved).unwrap();
        d.confirm(&authorize, "save");
        view[6] = moved.to_str().unwrap();
        d.run(&view, 1);
        let offline = tmp.0.join("unavailable");
        fs::rename(&d.host, &offline).unwrap();
        let preview = d.run(&cmd, 1);
        assert_eq!(preview["data"]["readGranted"], false);
        let remove = answer(&preview, 0, "revoke");
        d.run(&[&cmd[..], &["--confirm", &remove]].concat(), 0);
        fs::rename(&offline, &d.host).unwrap();
        d.run(&view, 1);
        cmd[6] = view[6];
        grant(&cmd);
        d.run(&view, 0);
        assert_eq!(targets, d.host_threads());
        assert!(files_for_intent(&d.home).is_empty());
    }
    let joined = c.configure(&replica);
    assert_eq!(joined["device"], original_config["device"]);
    assert_ne!(joined["device"], first["data"]["sourceDevice"]);
    assert_eq!(joined["repository"], first["data"]["dataset"]);
    assert_ne!(joined["repository"], original_config["repository"]);
    assert_eq!(joined["bound"], false);
    c.run(&read, 1);
    c.run(&["snapshot", "list"], 1);
    let local = [&external[..5], &external[7..]].concat();
    c.run(&[&local[..], &["--dry-run"]].concat(), 1);
    c.confirm(
        &[
            "project",
            "bind",
            text(&c_project),
            c.root.to_str().unwrap(),
        ],
        "bind",
    );
    c.run(&read, 1);
    c.run(&read[..5], 1);
    c.run(&[&local[..5], &["--dry-run"]].concat(), 1);
    let preview = c.run(&[&local[..], &["--dry-run"]].concat(), 0);
    assert_eq!(preview["data"]["readGranted"], false);
    assert_eq!(preview["data"]["targetProject"], c_project);
    c.run(&[&external[..], &["--confirm", &stale]].concat(), 1);
    c.run(&[&external[..], &["--confirm", &permit]].concat(), 1);
    assert!(files_for_intent(&c.home).is_empty());
    let q = c.run(&local, 1);
    let accept = answer(&q, 0, "restore");
    let allow = answer(&q, 1, "grant");
    let restored = c.run(
        &[&local[..], &["--confirm", &accept, "--confirm", &allow]].concat(),
        0,
    );
    let check_recent = |success: &Value| {
        let read = || {
            let mut data = c.run(&["status", "--offline"], 0)["data"].clone();
            data.as_object_mut().unwrap().remove("checkedAt");
            data
        };
        let data = read();
        assert_eq!(data, read());
        assert_eq!(data["lastResult"]["operation"], "restore");
        assert_eq!(data["lastResult"]["success"], *success);
        assert!(data["lastRestoreAt"].is_string());
        data["lastRestoreAt"].clone()
    };
    let time = check_recent(&restored["success"]);
    let current = || {
        (
            macaron_state(c.home.join(".macaron"), false),
            files(&replica),
            c.host_threads(),
        )
    };
    let stable = current();
    let failed = c.run(&[&local[..], &["--confirm", "invalid=restore"]].concat(), 1);
    assert_eq!(failed["success"], false);
    assert!(stable == current());
    assert_eq!(check_recent(&restored["success"]), time);
    recent::fail_restore(&c, &local, &replica, false, Value::Null);
    assert_eq!(check_recent(&json!(false)), time);
    assert_eq!(
        c.run(&["status", "--offline"], 0)["data"]["lastResult"]["pending"],
        Value::Null
    );
    let joined_id = &restored["data"]["targetThreadId"];
    assert!(joined_id.is_string());
    // Joining the dataset brings its source policy into force.
    c.run(&read, 1);
    c.confirm(
        &[
            "setup",
            "--authorize-device",
            text(&first["data"]["sourceDevice"]),
        ],
        "save",
    );
    c.run(&read, 0);
    c.run(&read[..5], 1);
    c.run(&[&local[..], &["--confirm", &stale_revoke]].concat(), 1);
    c.run(&read, 0);
    let intent = files_for_intent(&c.home);
    assert_eq!(c.configure(&c.store), original_config);
    c.run(&read, 0);
    c.run(&[&local[..], &["--dry-run"]].concat(), 1);
    let collision = c.run(&external, 1);
    assert_eq!(collision["data"]["frozen"], true);
    let withdraw = answer(&collision, 0, "revoke");
    c.run(&[&external[..], &["--confirm", &withdraw]].concat(), 0);
    c.run(&read, 1);
    assert_eq!(files_for_intent(&c.home), intent);
    c.configure(&replica);
    c.run(&read, 0);
    let source = text(&first["data"]["sourceDevice"]);
    let targets = c.host_threads();
    c.confirm(&["setup", "--revoke-device", source], "save");
    c.run(&read, 1);
    c.confirm(&["setup", "--authorize-device", source], "save");
    c.run(&read, 1);
    let renewal = c.run(&local, 1);
    assert_eq!(renewal["data"]["readGranted"], false);
    let regrant = answer(&renewal, 1, "grant");
    c.run(&[&local[..], &["--confirm", &regrant]].concat(), 1);
    c.run(&read, 0);
    assert_eq!(targets, c.host_threads());
    let repeated = c.confirm(&local, "restore");
    assert_eq!(repeated["data"]["targetThreadId"], *joined_id);
    assert_eq!(files_for_intent(&c.home), intent);
    assert!(archive == files(&replica));
    // Reproduce #62's local layout on an isolated, already prepared target.
    let base = intent.keys().find(|p| p.extension().is_none()).unwrap();
    let v2: Value = serde_json::from_slice(&intent[base]).unwrap();
    let old = &v2["association"];
    fs::write(base, old.to_string()).unwrap();
    fs::write(
        base.with_extension("ready"),
        json!([old, joined_id]).to_string(),
    )
    .unwrap();
    fs::remove_file(base.with_extension("handed")).unwrap();
    // A rewritten intent with its current registration still present is not
    // a legacy handoff. Remove later additions to reproduce #62.
    assert_eq!(c.run(&local, 1)["data"]["frozen"], true);
    let records: Vec<_> = fs::read_dir(c.home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("confirmation-series-")
        })
        .collect();
    assert_eq!(records.len(), 1);
    fs::remove_file(records[0].path()).unwrap();
    fs::remove_file(base.with_extension("scope")).unwrap();
    assert_eq!(c.run(&local, 1)["data"]["frozen"], true);
    let slots: Vec<_> = fs::read_dir(c.home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("confirmation-local-")
        })
        .collect();
    assert_eq!(slots.len(), 1);
    fs::remove_file(slots[0].path()).unwrap();
    let old_files = files_for_intent(&c.home);
    let old_result = c.confirm(&local, "restore");
    assert_eq!(old_result["data"]["association"], "legacyReadOnly");
    assert_eq!(old_result["data"]["targetThreadId"], *joined_id);
    assert_eq!(files_for_intent(&c.home), old_files);
    fs::write(base.with_extension("ready"), json!([old, id]).to_string()).unwrap();
    let damaged = files_for_intent(&c.home);
    let retry = answer(&c.run(&local, 1), 0, "restore");
    assert_eq!(
        c.run(&[&local[..], &["--confirm", &retry]].concat(), 1)["data"]["frozen"],
        true
    );
    assert_eq!(files_for_intent(&c.home), damaged);
    let nested = b.root.join("nested");
    let stale = answer(&b.run(&args, 1), 0, "restore");
    fs::remove_dir(&nested).unwrap();
    b.run(&args, 1);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&portable, &nested).unwrap();
        b.run(&args, 1);
        fs::remove_file(&nested).unwrap();
    }
    private_dir(&nested);
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert!(!fs::read_dir(b.home.join(".macaron"))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("restore-")));
    let preview = b.run(&[&args[..], &["--dry-run"]].concat(), 0);
    assert_eq!(preview["data"]["cwd"], json!(nested));
    assert!(!fs::read_dir(b.home.join(".macaron"))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("restore-")));
    let q = b.run(&args, 1);
    let yes = answer(&q, 0, "restore");
    let grant = answer(&q, 1, "grant");
    let local_config = fs::read(b.host.join("config.toml")).unwrap();
    let local_files = files(&nested);
    let applied = b.run(
        &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
        0,
    );
    let target = &applied["data"]["targetThreadId"];
    assert_ne!(target, &id);
    let history = b.run(&read, 0);
    assert_eq!(
        history["data"]["versions"][0]["turns"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let retry = b.confirm(&args, "restore");
    assert_eq!(retry["data"]["targetThreadId"], *target);
    assert!(archive == files(&replica));
    assert!(local_files == files(&nested));
    assert!(!nested.join(source_only).exists());
    assert!(local_config == fs::read(b.host.join("config.toml")).unwrap());
    assert!(rx.try_recv().is_err());
    let mut restarted = b.start();
    let r = rpc(
        &mut restarted,
        10,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["projectId"], dest);
    assert_eq!(r["thread"]["cwd"], json!(nested));
    assert_eq!(r["thread"]["turns"], json!([]));
    let resumed = rpc(
        &mut restarted,
        11,
        "thread/resume",
        json!({"threadId":target,"projectId":dest,"cwd":nested,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    assert_eq!(resumed["thread"]["id"], *target);
    turn(&mut restarted, 12, target, "NEW_RST");
    let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let actual: Vec<_> = request["input"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| {
            let t = i["content"][0]["text"].as_str()?;
            matches!(t, "FIRST_RST" | "SECOND_RST" | "LA05_CANARY" | "NEW_RST")
                .then(|| (text(&i["role"]), t))
        })
        .collect();
    assert_eq!(
        actual,
        [
            ("user", "FIRST_RST"),
            ("assistant", "LA05_CANARY"),
            ("user", "SECOND_RST"),
            ("assistant", "LA05_CANARY"),
            ("user", "NEW_RST")
        ]
    );
    let r = rpc(
        &mut restarted,
        13,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["turns"].as_array().unwrap().len(), 1);

    let receipts = files_for_intent(&b.home);
    let paused = b.run(
        &[
            &args[..],
            &["--confirm", &answer(&b.run(&args, 1), 0, "restore")],
        ]
        .concat(),
        1,
    );
    assert_eq!(paused["data"]["frozen"], true);
    drop(restarted);
    let paused = b.run(
        &[
            &args[..],
            &["--confirm", &answer(&b.run(&args, 1), 0, "restore")],
        ]
        .concat(),
        1,
    );
    assert_eq!(paused["data"]["frozen"], true);
    assert_eq!(files_for_intent(&b.home), receipts);
    let mut after = b.start();
    let user = rpc(
        &mut after,
        1,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(user["thread"]["turns"], r["thread"]["turns"]);
    drop(after);
    let package = b.confirm(&["restore", "--source", file.to_str().unwrap()], "restore");
    assert_ne!(package["data"]["threadId"], *target);
    // Deliver a real write but drop the reply between Transport and Provider.
    for (case, method) in [
        "thread/start",
        "thread/inject_items",
        "thread/attachment/add",
    ]
    .into_iter()
    .flat_map(|m| [(true, m), (false, m)])
    {
        let (m, host, _, _) =
            Machine::new(&tmp.0.join(format!("{}-{case}", method.replace('/', "-"))));
        drop(host);
        let mut input = args;
        input[10] = m.root.to_str().unwrap();
        let prompt = m.run(&input, 1);
        let token = text(&prompt["confirmations"][0]["id"]);
        use macaron_runtime::restore::{Replica, Restore};
        let restore = Restore {
            from_default: false,
            home: &m.home,
            host: &m.host,
            replica: Replica {
                connection: None,
                root: &replica,
                snapshot: snap,
                thread: text(&id),
            },
            map: &[(&sync, Some(input[9]), input[10])],
        };
        let lost = std::rc::Rc::new(std::cell::Cell::new(false));
        let read_id = text(&prompt["confirmations"][1]["id"]);
        let outcome = restore
            .execute(
                macaron_adapters::PLATFORM,
                &[(token, "restore"), (read_id, "grant")],
                false,
                || {
                    let concurrent = restore
                        .execute::<macaron_adapters::provider::Client<Lost>>(
                            macaron_adapters::PLATFORM,
                            &[(token, "restore")],
                            false,
                            || panic!("locked operation must not connect"),
                        )
                        .unwrap();
                    assert_eq!(concurrent["data"]["frozen"], true);
                    let host = StdioServer::spawn(&m.program, &m.host).ok()?;
                    Client::connect_restore(Lost {
                        host,
                        method,
                        before: case,
                        drop_id: None,
                        observed: lost.clone(),
                    })
                    .ok()
                },
            )
            .unwrap();
        assert!(lost.get());
        assert_eq!(outcome["data"]["frozen"], true);
        m.run(&read, 0);
        let before = || files_for_intent(&m.home);
        let intent = before();
        assert!(!intent.is_empty());
        if method == "thread/attachment/add" {
            let created = intent
                .keys()
                .find(|p| p.extension().is_some_and(|e| e == "created"))
                .unwrap();
            let dest: Value = serde_json::from_slice(&intent[created]).unwrap();
            let mut other = m.start();
            let links = |s: &mut StdioServer, n| {
                rpc(s, n, "thread/attachment/list", json!({"threadId":dest}))["data"]
                    .as_array()
                    .unwrap()
                    .clone()
            };
            let original = links(&mut other, 1);
            assert_eq!(original.len(), usize::from(!case));
            let params = json!({"threadId":dest,"includeTurns":true});
            assert_eq!(
                rpc(&mut other, 2, "thread/read", params.clone())["thread"]["turns"],
                json!([])
            );
            if case {
                rpc(&mut other, 3, "thread/resume", json!({"threadId":dest}));
                let mut observer = m.start();
                assert_eq!(
                    rpc(&mut observer, 1, "thread/read", params.clone())["thread"]["status"]
                        ["type"],
                    "notLoaded"
                );
                let answer = answer(&m.run(&input, 1), 0, "restore");
                let stopped = m.run(&[&input[..], &["--confirm", &answer]].concat(), 1);
                assert_eq!(stopped["data"]["frozen"], true);
                assert_eq!(before(), intent);
                assert!(links(&mut other, 4).is_empty());
            }
            drop(other);
            if case {
                let q = m.run(&input, 1);
                let mut connections = 0;
                let interrupted = restore
                    .execute(
                        macaron_adapters::PLATFORM,
                        &[(text(&q["confirmations"][0]["id"]), "restore")],
                        false,
                        || {
                            connections += 1;
                            if connections == 2 {
                                return None;
                            }
                            Client::connect_restore(StdioServer::spawn(&m.program, &m.host).ok()?)
                                .ok()
                        },
                    )
                    .unwrap();
                assert_eq!(connections, 2);
                assert_eq!(interrupted["data"]["frozen"], true);
                assert!(before().contains_key(&created.with_extension("handed")));
            }
            let done = m.confirm(&input, "restore");
            assert_eq!(done["data"]["targetThreadId"], dest);
            assert_eq!(done["data"]["operationId"], prompt["data"]["operationId"]);
            assert_eq!(done["data"]["listed"], false);
            assert_eq!(done["data"]["association"], "verified");
            assert_eq!(done["data"]["reused"], true);
            let mut probe = m.start();
            let after = links(&mut probe, 1);
            assert_eq!(after.len(), 1);
            if !case {
                assert_eq!(after, original)
            }
            let owners = rpc(
                &mut probe,
                2,
                "thread/attachmentOwner/list",
                json!({"attachmentType":after[0]["attachmentType"],"identityKey":after[0]["identityKey"]}),
            );
            assert_eq!(owners["data"], json!([{"threadId":dest,"archived":false}]));
            assert_eq!(
                rpc(&mut probe, 3, "thread/read", params)["thread"]["turns"],
                json!([])
            );
            let final_state = before();
            assert_eq!(final_state.len(), intent.len() + 1);
            assert_eq!(m.confirm(&input, "restore")["data"]["targetThreadId"], dest);
            assert_eq!(before(), final_state);
            assert_eq!(links(&mut probe, 4), after);
            if !case {
                let other = rpc(
                    &mut probe,
                    5,
                    "thread/start",
                    json!({"cwd":m.root,"ephemeral":false}),
                )["thread"]["id"]
                    .clone();
                rpc(
                    &mut probe,
                    6,
                    "thread/inject_items",
                    json!({"threadId":other,"items":[{"type":"message","role":"user","content":[{"type":"input_text","text":"duplicate owner"}]}]}),
                );
                let a = &after[0];
                rpc(
                    &mut probe,
                    7,
                    "thread/attachment/add",
                    json!({"threadId":other,"attachmentType":a["attachmentType"],"identityKey":a["identityKey"],"payload":a["payload"]}),
                );
                let owners = rpc(
                    &mut probe,
                    8,
                    "thread/attachmentOwner/list",
                    json!({"attachmentType":a["attachmentType"],"identityKey":a["identityKey"]}),
                );
                assert_eq!(owners["data"].as_array().unwrap().len(), 2);
                let yes = answer(&m.run(&input, 1), 0, "restore");
                let retry = m.run(&[&input[..], &["--confirm", &yes]].concat(), 1);
                assert_eq!(retry["data"]["frozen"], true);
                assert_eq!(retry["data"]["prepared"], false);
                let reason = text(&retry["error"]);
                assert!(reason.contains("同一关联键对应多个目标") && reason.contains("已冻结"));
                assert_eq!(before(), final_state);
                assert_eq!(links(&mut probe, 9), after);
                let again = rpc(
                    &mut probe,
                    10,
                    "thread/attachmentOwner/list",
                    json!({"attachmentType":a["attachmentType"],"identityKey":a["identityKey"]}),
                );
                assert_eq!(again["data"], owners["data"]);
                let unchanged = rpc(
                    &mut probe,
                    11,
                    "thread/read",
                    json!({"threadId":dest,"includeTurns":true}),
                );
                assert_eq!(unchanged["thread"]["turns"], json!([]));
            }
            assert!(archive == files(&replica));
            continue;
        }
        let unavailable = tmp.0.join("absent-host");
        if method == "thread/start" {
            fs::rename(&m.host, &unavailable).unwrap()
        }
        let stopped = m.run(&input, 1);
        assert_eq!(stopped["data"]["frozen"], true);
        let q = &stopped["confirmations"][0];
        assert_eq!(q["subject"], "offlineRead");
        let revoke = text(&q["id"]);
        let reply = if method == "thread/start" {
            let command = format!("{revoke}=revoke");
            let reply = m.run(&[&input[..], &["--confirm", &command]].concat(), 0);
            fs::rename(unavailable, &m.host).unwrap();
            reply
        } else {
            restore
                .execute::<macaron_adapters::provider::Client<Lost>>(
                    macaron_adapters::PLATFORM,
                    &[(revoke, "revoke")],
                    false,
                    || panic!("revoke must not connect"),
                )
                .unwrap()
        };
        assert_eq!(reply["success"], true);
        assert_eq!(reply["data"]["frozen"], true);
        m.run(&read, 1);
        assert_eq!(before(), intent);
        let replay = restore
            .execute::<macaron_adapters::provider::Client<Lost>>(
                macaron_adapters::PLATFORM,
                &[(token, "restore"), (read_id, "grant")],
                false,
                || panic!("no replay"),
            )
            .unwrap();
        assert_eq!(replay["data"]["frozen"], true);
        m.run(&read, 1);
        let retry = restore
            .execute::<macaron_adapters::provider::Client<Lost>>(
                macaron_adapters::PLATFORM,
                &[(token, "restore")],
                false,
                || panic!("must not reconnect"),
            )
            .unwrap();
        assert_eq!(retry["data"]["frozen"], true);
    }
}

pub(crate) struct Lost {
    pub(crate) host: StdioServer,
    pub(crate) method: &'static str,
    pub(crate) before: bool,
    pub(crate) drop_id: Option<Value>,
    pub(crate) observed: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Transport for Lost {
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if frame["method"] == self.method {
            if self.before {
                self.observed.set(true);
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            self.drop_id = Some(frame["id"].clone())
        }
        self.host.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        let frame = self.host.receive()?;
        if Some(&frame["id"]) == self.drop_id.as_ref() && frame.get("result").is_some() {
            self.observed.set(true);
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(frame)
    }
    fn close(&mut self) {
        self.host.close()
    }
}

pub(crate) fn files_for_intent(home: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("restore-"))
        .map(|e| (e.path(), fs::read(e.path()).unwrap()))
        .collect()
}

pub(crate) fn assert_one_handoff(
    files: &std::collections::BTreeMap<PathBuf, Vec<u8>>,
    source: &Value,
) {
    let path = files.keys().find(|p| p.extension().is_none()).unwrap();
    let read =
        |ext: &str| serde_json::from_slice::<Value>(&files[&path.with_extension(ext)]).unwrap();
    let intent = read("");
    let id = read("created");
    let ready = read("ready");
    assert_eq!(ready, json!([intent, id]));
    assert_eq!(
        read("handed"),
        ObjectRef::seal(ready.to_string().as_bytes())
            .sha256
            .map(|x| format!("{x:02x}"))
            .concat()
    );
    assert_eq!(intent["association"][4], *source);
    assert_eq!(
        read("scope"),
        json!([intent["association"][0]["version"], source])
    );
    assert_eq!(files.len(), 5);
}

// All platforms: a live source may advance without replacing the selected version.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn retry_pinned_version_after_publication() {
    use macaron_runtime::restore::{Replica, Restore};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut source, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, server, _, _) = Machine::new(&tmp.0.join("target"));
    drop(server);
    let endpoint = responder();
    let start = json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
    let thread = rpc(&mut source, 2, "thread/start", start.clone())["thread"]["id"].clone();
    turn(&mut source, 3, &thread, "V1");
    let publish =
        || a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone();
    let v1 = publish();
    let args = [
        "restore",
        "--snapshot",
        text(&v1),
        "--thread",
        text(&thread),
        "--replica",
        a.store.to_str().unwrap(),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let op = Restore {
        home: &b.home,
        host: &b.host,
        from_default: false,
        replica: Replica {
            connection: None,
            root: &a.store,
            thread: text(&thread),
            snapshot: text(&v1),
        },
        map: &[(&sync, Some(args[9]), args[10])],
    };
    let lost = std::rc::Rc::new(std::cell::Cell::new(false));
    let ask = || b.run(&args, 1);
    let q = ask();
    let pending = op
        .execute(
            macaron_adapters::PLATFORM,
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(Lost {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    method: "thread/attachment/add",
                    before: true,
                    drop_id: None,
                    observed: lost.clone(),
                })
                .ok()
            },
        )
        .unwrap();
    assert!(lost.get() && pending["data"]["frozen"] == true);
    let state = || files_for_intent(&b.home);
    let initial = state();
    let created = initial
        .keys()
        .find(|p| p.extension().is_some_and(|e| e == "created"))
        .unwrap();
    let id: Value = serde_json::from_slice(&initial[created]).unwrap();
    let stale = answer(&ask(), 0, "restore");
    turn(&mut source, 4, &thread, "V2");
    let v2 = publish();
    assert_ne!(v1, v2);
    let archive = files(&a.store);
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert_eq!(state(), initial);
    let links = || {
        rpc(
            &mut b.start(),
            1,
            "thread/attachment/list",
            json!({"threadId":id}),
        )["data"]
            .clone()
    };
    assert_eq!(links(), json!([]));
    let fresh = ask();
    assert_eq!(fresh["confirmations"][0]["subject"], "restore");
    assert_ne!(answer(&fresh, 0, "restore"), stale);
    let retry = |q: &Value, readonly: bool| {
        op.execute(
            macaron_adapters::PLATFORM,
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(RetryGuard {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    readonly,
                })
                .ok()
            },
        )
        .unwrap()
    };
    // A new marker after injection must not admit an unfinished writer.
    let marker = b.root.join(".git");
    private_dir(&marker);
    let cfg = || fs::read(b.host.join("config.toml")).unwrap();
    let trust = || {
        rpc(
            &mut b.start(),
            2,
            "config/read",
            json!({"cwd":b.root,"includeLayers":false}),
        )["config"]["projects"]
            .clone()
    };
    let before = cfg();
    let projects = trust();
    let blocked = retry(&fresh, true);
    assert_eq!(blocked["data"]["frozen"], true);
    assert!(text(&blocked["error"]).contains("原生项目信任"));
    assert_eq!(links(), json!([]));
    assert!(state() == initial && files(&a.store) == archive);
    assert!(cfg() == before && trust() == projects);
    let prior = rpc(
        &mut b.start(),
        2,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(prior["thread"]["id"], id);
    assert_eq!(prior["thread"]["turns"], json!([]));
    fs::remove_dir(marker).unwrap();
    let done = retry(&fresh, false);
    assert_eq!(done["data"]["targetThreadId"], id);
    assert_eq!(done["data"]["reused"], true);
    assert!(files(&a.store) == archive);
    let linked = links();
    assert_eq!(linked.as_array().unwrap().len(), 1);
    let owners = rpc(
        &mut b.start(),
        1,
        "thread/attachmentOwner/list",
        json!({"identityKey":linked[0]["identityKey"],"attachmentType":linked[0]["attachmentType"]}),
    );
    assert_eq!(owners["data"], json!([{"threadId":id,"archived":false}]));
    let handed = state();
    assert_eq!(handed.len(), initial.len() + 1);
    turn(&mut source, 5, &thread, "V3");
    let v3 = publish();
    assert_ne!(v3, v2);
    let reused = retry(&ask(), true);
    assert_eq!(reused["data"]["targetThreadId"], id);
    assert_eq!(b.confirm(&args, "restore")["data"]["targetThreadId"], id);
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);

    let other = rpc(&mut source, 6, "thread/start", start)["thread"]["id"].clone();
    turn(&mut source, 7, &other, "remaining");
    let v4 = publish();
    assert_ne!(v4, v3);
    let previous = ask();
    rpc(
        &mut source,
        8,
        "thread/metadata/update",
        json!({"threadId":thread,"projectId":""}),
    );
    // The CLI correctly refuses to publish inferred deletion. Exercise an
    // incoming catalog that actually omits this member via the Local adapter.
    let refused = a.run(&["backup", "--project", &sync], 1);
    assert!(text(&refused["error"]).contains("本机枚举缺少已保存会话"));
    assert_eq!(ask()["confirmations"], previous["confirmations"]);
    append_without_member(
        &a.store,
        &previous["data"],
        text(&project),
        text(&thread),
        text(&other),
    );
    let stale = answer(&previous, 0, "restore");
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert!(ask()["confirmations"].is_null());
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);
    assert_eq!(
        rpc(
            &mut b.start(),
            1,
            "thread/read",
            json!({"threadId":id,"includeTurns":true})
        )["thread"]["turns"],
        json!([])
    );
}

pub(crate) struct RetryGuard {
    pub(crate) host: StdioServer,
    pub(crate) readonly: bool,
}
impl Transport for RetryGuard {
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        match frame["method"].as_str() {
            Some("thread/start" | "thread/inject_items") => panic!("must not replay"),
            Some("thread/resume" | "thread/attachment/add") if self.readonly => {
                panic!("already handed off")
            }
            _ => self.host.send(frame),
        }
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.host.receive()
    }
    fn close(&mut self) {
        self.host.close()
    }
}

pub(crate) fn append_without_member(
    root: &Path,
    preview: &Value,
    project: &str,
    removed: &str,
    other: &str,
) {
    use macaron_runtime::{repository::Scope, storage::ObjectStore};
    let mut store = macaron_adapters::PLATFORM.open(root).unwrap();
    let scope = Scope {
        dataset: text(&preview["dataset"]),
        device: Uuid::parse_str(text(&preview["sourceDevice"])).unwrap(),
        sync_id: text(&preview["projectId"]),
        native_project: project,
        threads: &[other],
    };
    let name = format!(
        "device:{}:{}",
        scope.device,
        ObjectRef::seal(scope.dataset.as_bytes())
            .sha256
            .map(|x| format!("{x:02x}"))
            .concat()
    );
    let head = store.read_ref(&name).unwrap();
    let mut catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let mut version = macaron_runtime::repository::versions(&store, &scope)
        .unwrap()
        .pop()
        .unwrap();
    let mut manifest: Value =
        serde_json::from_slice(&store.get(&version.manifest.key()).unwrap()).unwrap();
    let members = manifest["members"].as_array_mut().unwrap();
    assert_eq!(members.len(), 2);
    members.retain(|m| m["thread"] != removed);
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["thread"], other);
    version.snapshot = Uuid::new_v4().to_string();
    manifest["snapshot"] = json!(version.snapshot);
    let mut put = |v: Value| {
        let raw = serde_json::to_vec(&v).unwrap();
        let object = ObjectRef::seal(&raw);
        store.put(&object.key(), &raw).unwrap();
        object
    };
    version.manifest = put(manifest);
    catalog["versions"]
        .as_array_mut()
        .unwrap()
        .push(json!(version));
    let next = put(catalog);
    store
        .compare_exchange(&name, Some(head.version), &next.key())
        .unwrap();
    assert_eq!(
        macaron_runtime::repository::skipped(&store, &scope, &version).unwrap(),
        0
    );
}

use macaron_adapters::provider::Client;
