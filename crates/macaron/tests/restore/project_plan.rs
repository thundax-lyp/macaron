use super::*;
// macOS, Linux and Windows: independent homes, same dataset, exact source
// selection, no fallback to an older clear member and no baseline updates.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn project_plan() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, t, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(t);
    let endpoint = responder();
    let add = |s: &mut StdioServer, n, root: &Path, p: &Value| {
        let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(s, n + 1, &id, "PROJECT_RST");
        id
    };
    let masked = add(&mut s, 10, &a.root, &project);
    let backup = ["backup", "--project", &sync];
    let old = a.confirm(&backup, "mask");
    let old_files = files(&a.store);
    let old_copy = tmp.0.join("initial");
    private_dir(&old_copy);
    for path in old_files.keys() {
        fs::copy(path, old_copy.join(path.file_name().unwrap())).unwrap();
    }
    turn(&mut s, 12, &masked, "password=RISK_TEST_VALUE");
    turn(&mut s, 13, &masked, "CLEAN_SUFFIX");
    let independent = add(&mut s, 14, &a.root, &project);
    let damaged = add(&mut s, 16, &a.root, &project);
    let latest = a.confirm(&backup, "mask");
    drop(s);
    let root = a.store.to_str().unwrap();
    let map = [
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let args = [&["restore"][..], &map].concat();
    let preview = [&args[..], &["--dry-run"]].concat();
    let explicit = [&preview[..], &["--replica", root]].concat();
    b.run(&explicit, 1);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let before = files(&a.store);
    let missing = b.run(&["restore", "--project", &sync, "--dry-run"], 1);
    assert_eq!(missing["data"]["recommendedRoot"], json!(a.root));
    assert_eq!(missing["data"]["mappingRequired"], true);
    assert_eq!(missing["data"]["threads"], 3);
    assert_eq!(missing["data"]["snapshotId"], latest["data"]["snapshotId"]);
    let setup = b.home.join(".macaron/setup.json");
    let config_before = fs::read(&setup).unwrap();
    let device = text(&missing["data"]["sourceDevice"]);
    assert_eq!(
        b.run(&["restore", "--from", device, "--dry-run"], 1),
        missing
    );
    assert_eq!(b.run(&["restore", "--dry-run"], 1), missing);
    b.run(
        &[&preview[..], &["--replica", b.store.to_str().unwrap()]].concat(),
        1,
    );
    let copy = tmp.0.join("replica");
    private_dir(&copy);
    for path in before.keys() {
        fs::copy(path, copy.join(path.file_name().unwrap())).unwrap();
    }
    let pinned_copy = [
        &preview[..],
        &[
            "--project",
            &sync,
            "--replica",
            copy.to_str().unwrap(),
            "--snapshot",
            text(&old["data"]["snapshotId"]),
        ],
    ]
    .concat();
    let intents = files_for_intent(&b.home);
    // First the default alone has v2. Then advance only the explicit
    // replica relative to the default by replaying v1's published refs.
    let v2 = text(&latest["data"]["snapshotId"]);
    let old_replica = [&preview[..], &["--replica", old_copy.to_str().unwrap()]].concat();
    let v1_plan = b.run(&old_replica, 0);
    assert_eq!(v1_plan["data"]["snapshotId"], old["data"]["snapshotId"]);
    let unavailable = b.run(&[&old_replica[..], &["--snapshot", v2]].concat(), 1);
    assert!(unavailable["data"]["snapshotId"].is_null());
    assert!(unavailable["results"].is_null());
    let default_v2 = b.run(&[&preview[..], &["--snapshot", v2]].concat(), 1);
    assert_eq!(default_v2["data"]["threads"], 3);
    assert_eq!(default_v2["data"]["snapshotId"], v2);
    let changed: Vec<_> = old_files
        .iter()
        .filter(|(path, bytes)| before.get(*path) != Some(*bytes))
        .collect();
    assert!(!changed.is_empty());
    for (path, bytes) in &changed {
        fs::write(path, bytes).unwrap();
    }
    assert_eq!(b.run(&preview, 0), v1_plan);
    let absent = b.run(&[&preview[..], &["--snapshot", v2]].concat(), 1);
    assert!(absent["data"]["snapshotId"].is_null());
    let explicit_v2 = [
        &preview[..],
        &["--replica", copy.to_str().unwrap(), "--snapshot", v2],
    ]
    .concat();
    assert_eq!(b.run(&explicit_v2, 1), default_v2);
    assert_eq!(b.run(&preview, 0), v1_plan);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(files_for_intent(&b.home), intents);
    for (path, _) in changed {
        fs::write(path, &before[path]).unwrap();
    }
    assert_eq!(b.run(&preview, 1), default_v2);
    let from_copy = b.run(&pinned_copy, 0);
    assert_eq!(from_copy["data"]["snapshotId"], old["data"]["snapshotId"]);
    assert_eq!(from_copy["data"]["threads"], 1);
    assert_eq!(from_copy["data"]["mappingRequired"], false);
    assert_eq!(from_copy["data"]["preview"], true);
    assert_eq!(from_copy["data"]["actions"], 1);
    assert_eq!(
        from_copy["data"]["mappings"][a.root.to_str().unwrap()],
        json!(b.root)
    );
    assert!(from_copy.get("confirmations").is_none());
    fs::rename(&copy, tmp.0.join("unavailable")).unwrap();
    b.run(&pinned_copy, 1);
    b.run(&[&preview[..], &["--snapshot", "missing"]].concat(), 1);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(files_for_intent(&b.home), intents);
    assert_eq!(files(&a.store), before);
    let manifest = before
        .values()
        .filter_map(|raw| serde_json::from_slice::<Value>(raw).ok())
        .find(|m| m["snapshot"] == latest["data"]["snapshotId"] && m["members"].is_array())
        .unwrap();
    let seal = &manifest["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == damaged)
        .unwrap()["receipt"];
    let (object, raw) = before
        .iter()
        .find(|(_, bytes)| json!(macaron_runtime::objects::ObjectRef::seal(bytes)) == *seal)
        .unwrap();
    // Change the store while connecting, after the confirmed plan was built.
    // Linking an unrelated receipt outside the store leaves its directory
    // entries unchanged. A scan carried across the RPC would miss this.
    {
        use macaron_runtime::restore::{Replica, Restore};
        let restore = Restore {
            from_default: true,
            home: &b.home,
            host: &b.host,
            replica: Replica {
                connection: None,
                root: &a.store,
                snapshot: v2,
                thread: text(&damaged),
            },
            map: &[(&sync, Some(map[2]), map[3])],
        };
        let other = &manifest["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["thread"] == independent)
            .unwrap()["receipt"];
        let unrelated = before
            .iter()
            .find(|(_, bytes)| json!(macaron_runtime::objects::ObjectRef::seal(bytes)) == *other)
            .unwrap()
            .0;
        let alias = tmp.0.join("external-link");
        // Losing only the message projection degrades history without
        // changing the selected receipt, raw segments or snapshot.
        let index = before
            .values()
            .filter_map(|bytes| {
                serde_json::from_slice::<macaron_runtime::segments::Index>(bytes).ok()
            })
            .find(|index| index.source.thread == damaged)
            .unwrap();
        let projection = before
            .iter()
            .find(|(_, bytes)| {
                json!(macaron_runtime::objects::ObjectRef::seal(bytes))
                    == index.parts[0].messages["object"]
            })
            .unwrap()
            .0;
        for path in [unrelated, projection, object] {
            let question = restore
                .execute::<macaron_adapters::provider::Client<StdioServer>>(
                    macaron_adapters::PLATFORM,
                    &[],
                    false,
                    || panic!("unexpected preview RPC"),
                )
                .unwrap();
            let token = text(&question["confirmations"][0]["id"]);
            let mut connected = false;
            let result = restore.execute(
                macaron_adapters::PLATFORM,
                &[(token, "restore")],
                false,
                || {
                    let host = StdioServer::spawn(&b.program, &b.host).unwrap();
                    let client = Client::connect_restore(host).unwrap();
                    if path == unrelated {
                        fs::hard_link(unrelated, &alias).unwrap();
                    } else if !connected {
                        fs::remove_file(path).unwrap();
                    }
                    connected = true;
                    Some(client)
                },
            );
            assert!(connected && result.is_none());
            assert_eq!(files_for_intent(&b.home), intents);
            if path == unrelated {
                fs::remove_file(&alias).unwrap();
            } else if path == projection {
                fs::write(path, &before[path]).unwrap();
                mode(path, 0o600);
            }
        }
    }
    b.run(&[&preview[..], &["--project", "unrelated"]].concat(), 1);
    b.run(
        &[&preview[..], &["--from", &Uuid::new_v4().to_string()]].concat(),
        1,
    );
    let latest_plan = b.run(&preview, 1);
    assert_eq!(
        latest_plan["data"]["snapshotId"],
        latest["data"]["snapshotId"]
    );
    assert_eq!(latest_plan, b.run(&explicit, 1));
    assert_eq!(
        latest_plan,
        b.run(
            &[
                &preview[..],
                &["--from", text(&latest_plan["data"]["sourceDevice"])]
            ]
            .concat(),
            1
        )
    );
    let pinned = [
        &preview[..],
        &["--snapshot", text(&old["data"]["snapshotId"])],
    ]
    .concat();
    let earlier = b.run(&pinned, 0);
    assert_eq!(earlier, from_copy);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(earlier["results"].as_array().unwrap().len(), 1);
    assert_eq!(earlier["data"]["snapshotId"], old["data"]["snapshotId"]);
    let row = |v: &Value, id: &Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == *id)
            .unwrap()
            .clone()
    };
    assert_eq!(row(&latest_plan, &masked)["decision"], "queryOnly");
    assert_eq!(row(&latest_plan, &independent)["decision"], "prepare");
    assert_eq!(
        row(&latest_plan, &damaged)["decision"],
        "missingOrUnverifiedSource"
    );
    let pending = b.run(&args, 1);
    let cancelled = answer(&pending, 0, "restore");
    let cancel = answer(&pending, 0, "cancel");
    b.run(&[&args[..], &["--confirm", &cancel]].concat(), 1);
    b.run(&[&args[..], &["--confirm", &cancelled]].concat(), 1);
    let stale = answer(&b.run(&args, 1), 0, "restore");
    let mut local = b.start();
    let extra = add(&mut local, 20, &b.root, &target);
    drop(local);
    let apply = |token: &str| b.run(&[&args[..], &["--confirm", token]].concat(), 1);
    apply(&stale);
    let current = b.run(&args, 1);
    assert_eq!(current["data"]["localCount"], 1);
    let permit = answer(&current, 0, "restore");
    let result = apply(&permit);
    let prepared = row(&result, &independent);
    assert_eq!(prepared["prepared"], true);
    assert_eq!(prepared["reused"], false);
    assert_eq!(row(&result, &masked)["prepared"], false);
    apply(&permit);
    let retry = apply(&answer(&b.run(&args, 1), 0, "restore"));
    let reused = row(&retry, &independent);
    assert_eq!(reused["reused"], true);
    assert_eq!(reused["targetThreadId"], prepared["targetThreadId"]);
    assert_eq!(prepared["association"], "verified");
    assert_eq!(reused["association"], "verified");
    // The project confirmation binds selection mode. A fresh confirmation
    // for the same configured directory must reuse the verified handoff.
    let same = [&args[..], &["--replica", root]].concat();
    let prompt = b.run(&same, 1);
    assert_eq!(row(&prompt, &independent)["decision"], "verifyExisting");
    let explicit_answer = answer(&prompt, 0, "restore");
    assert_ne!(answer(&b.run(&args, 1), 0, "restore"), explicit_answer);
    let switched = b.run(&[&same[..], &["--confirm", &explicit_answer]].concat(), 1);
    assert_eq!(row(&switched, &independent), reused);
    // Corrupt only the local synthetic handoff marker, not the host.
    let receipts = files_for_intent(&b.home);
    let (handed, seal) = receipts
        .iter()
        .find(|(p, _)| p.extension().is_some_and(|v| v == "handed"))
        .unwrap();
    fs::write(handed, b"null").unwrap();
    let invalid = files_for_intent(&b.home);
    let frozen = apply(&answer(&b.run(&args, 1), 0, "restore"));
    let stopped = row(&frozen, &independent);
    assert_eq!(stopped["frozen"], true);
    assert_eq!(stopped["prepared"], false);
    assert_eq!(stopped["decision"], "paused");
    assert!(files_for_intent(&b.home) == invalid);
    fs::write(handed, seal).unwrap();
    let mut host = b.start();
    for id in [&extra, &prepared["targetThreadId"]] {
        let result = rpc(
            &mut host,
            30,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(result["thread"]["projectId"], target);
    }
    fs::write(object, raw).unwrap();
    mode(object, 0o600);
    // Same intact source, independent target. The restricted member is a
    // verified original, so only the trusted scope can explain this refusal.
    use macaron_runtime::{backup::Scope, restore::ProjectRestore};
    let (c, server, third, _) = Machine::new(&tmp.0.join("restricted"));
    drop(server);
    c.configure(&a.store);
    c.confirm(
        &["project", "bind", text(&third), c.root.to_str().unwrap()],
        "bind",
    );
    let scope = Scope {
        dataset: text(&latest_plan["data"]["dataset"]),
        device: Uuid::parse_str(text(&latest_plan["data"]["sourceDevice"])).unwrap(),
        native_project: text(&project),
        sync_id: &sync,
        threads: &[text(&independent), text(&masked)],
    };
    let mut request = ProjectRestore {
        platform: macaron_adapters::PLATFORM,
        connection: None,
        source_scope: None,
        home: &c.home,
        host: &c.host,
        root: &a.store,
        from_default: true,
        device: None,
        project: Some(&sync),
        snapshot: None,
        map: &[(&sync, Some(map[2]), c.root.to_str().unwrap())],
    };
    let connect = || Client::connect_restore(StdioServer::spawn(&c.program, &c.host).ok()?).ok();
    let unrestricted = request.execute(&[], false, connect).unwrap();
    assert_eq!(row(&unrestricted, &damaged)["decision"], "prepare");
    request.source_scope = Some(&scope);
    let prior = text(&unrestricted["confirmations"][0]["id"]);
    assert!(request
        .execute(&[(prior, "restore")], false, connect)
        .is_none());
    // After selection and preview, change the manifest during the last
    // inventory RPC. Neither cached members nor a prior scan may permit a write.
    let (manifest_path, original) = before
        .iter()
        .find(|(_, bytes)| serde_json::from_slice::<Value>(bytes).ok().as_ref() == Some(&manifest))
        .unwrap();
    let mut altered = original.clone();
    altered[0] = b'!';
    let question = request.execute(&[], false, connect).unwrap();
    let permit = text(&question["confirmations"][0]["id"]);
    let mut calls = 0;
    let paused = request.execute(&[(permit, "restore")], false, || {
        let client = connect()?;
        calls += 1;
        if calls == 3 {
            fs::write(manifest_path, &altered).unwrap();
        }
        Some(client)
    });
    fs::write(manifest_path, original).unwrap();
    assert_eq!(calls, 3);
    assert_eq!(row(&paused.unwrap(), &independent)["prepared"], false);
    assert!(files_for_intent(&c.home).is_empty());
    let prompt = request.execute(&[], false, connect).unwrap();
    let restricted = row(&prompt, &damaged);
    assert_eq!(restricted["decision"], "sourceDenied");
    assert!(restricted.get("preview").is_none());
    assert!(files_for_intent(&c.home).is_empty());
    let token = text(&prompt["confirmations"][0]["id"]);
    let done = request
        .execute(&[(token, "restore")], false, connect)
        .unwrap();
    assert_eq!(macaron_cli::archive::restore_status(&done), 1);
    assert_eq!(row(&done, &damaged), restricted);
    assert_eq!(restricted["prepared"], false);
    assert_eq!(row(&done, &masked)["decision"], "queryOnly");
    let allowed = row(&done, &independent);
    assert_eq!(allowed["prepared"], true);
    let intents = files_for_intent(&c.home);
    assert_one_handoff(&intents, &independent);
    assert_eq!(allowed["association"], "verified");
    let (_, reservation) = intents
        .iter()
        .find(|(p, _)| p.extension().is_none())
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(reservation).unwrap()["association"][4],
        independent
    );
    let restored = rpc(
        &mut c.start(),
        50,
        "thread/read",
        json!({"threadId":allowed["targetThreadId"],"includeTurns":false}),
    );
    assert_eq!(restored["thread"]["projectId"], third);
    assert!(files(&a.store) == before);
}

// Only restoration receipts and confirmation epochs are omitted. Compare
// all other Macaron state, including the complete local identity store.
pub(crate) fn target_state(
    machine: &Machine,
    dataset: &str,
) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    use macaron_runtime::{
        identity::Device,
        storage::{Error, ObjectStore},
    };
    let dir = machine.home.join(".macaron");
    let identity = dir.join("identity");
    let device = Device::open(macaron_adapters::PLATFORM.open(&identity).unwrap()).unwrap();
    let ns = device.namespace(dataset).unwrap();
    let store = macaron_adapters::PLATFORM.open(&identity).unwrap();
    assert_eq!(store.read_ref(&ns.baseline()), Err(Error::Missing));
    macaron_state(dir, true)
}

pub(crate) fn macaron_state(
    dir: PathBuf,
    skip_receipts: bool,
) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    let mut state = std::collections::BTreeMap::new();
    let mut todo = vec![dir.clone()];
    while let Some(parent) = todo.pop() {
        for entry in fs::read_dir(&parent).unwrap() {
            let e = entry.unwrap();
            let path = e.path();
            let name = e.file_name();
            let name = name.to_str().unwrap();
            if e.file_type().unwrap().is_dir() {
                todo.push(path);
                continue;
            }
            assert!(e.file_type().unwrap().is_file());
            if skip_receipts
                && parent == dir
                && (name.starts_with("restore-") || name.starts_with("confirmation-"))
            {
                continue;
            }
            state.insert(path, ObjectRef::seal(&fs::read(e.path()).unwrap()));
        }
    }
    assert!(state.contains_key(&dir.join("setup.json")));
    state
}

// Fresh destination, first formal restore. Pin the whole receipt, including
// the absence of unrelated success times, before comparing the entire tree.
pub(crate) fn expect_restore(
    m: &Machine,
    expected: &mut std::collections::BTreeMap<PathBuf, ObjectRef>,
    success_since: Option<i64>,
    pending: Value,
) {
    let dir = m.home.join(".macaron");
    let setup: Value = serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
    let path = dir.join(format!(
        "recent-{}-{}.json",
        text(&setup["device"]),
        text(&setup["dataset"])
    ));
    let raw = fs::read(&path).unwrap();
    let record: Value = serde_json::from_slice(&raw).unwrap();
    let at = success_since.map(|start| {
        let t = record["lastRestoreAt"].as_i64().unwrap();
        assert!((start..=chrono::Utc::now().timestamp_millis()).contains(&t));
        t
    });
    let wanted = json!({"device":setup["device"],"dataset":setup["dataset"],
        "lastBackupAt":null,"lastSyncAt":null,"lastRestoreAt":at,
        "latest":["restore",at.is_some(),pending]});
    assert_eq!(raw, serde_json::to_vec(&wanted).unwrap());
    expected.insert(path, ObjectRef::seal(&raw));
}

// All three hosts: 100 published, 99 prepared, one divergent continuation,
// 21 independent local additions. Verify the target through fresh RPC sessions.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn project_hundred() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, t, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(t);
    let endpoint = responder();
    let add = |s: &mut StdioServer, n, root: &Path, p: &Value| {
        let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(s, n + 1, &id, &format!("PROJECT_RST_{n}"));
        id
    };
    for i in 0..99 {
        add(&mut s, 10 + i * 2, &a.root, &project);
    }
    let missing = add(&mut s, 220, &a.root.join("nested"), &project);
    let backup = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(backup["results"].as_array().unwrap().len(), 100);
    let later = add(&mut s, 222, &a.root, &project);
    drop(s);
    let newer = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(newer["results"].as_array().unwrap().len(), 101);
    let joined = b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let state = || target_state(&b, text(&joined["repository"]));
    let mut original = state();
    let before = files(&a.store);
    let args = [
        "restore",
        "--snapshot",
        text(&backup["data"]["snapshotId"]),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    fs::remove_dir(b.root.join("nested")).unwrap();
    let apply = |code| {
        let q = b.run(&args, 1);
        let permit = answer(&q, 0, "restore");
        b.run(&[&args[..], &["--confirm", &permit]].concat(), code)
    };
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {endpoint:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let initial = apply(1);
    expect_restore(&b, &mut original, None, Value::Null);
    assert!(state() == original);
    let rows = initial["results"].as_array().unwrap();
    assert_eq!(rows.len(), 100);
    assert!(rows.iter().all(|r| r["threadId"] != later));
    assert_eq!(rows.iter().filter(|r| r["prepared"] == true).count(), 99);
    let diverged = &rows.iter().find(|r| r["prepared"] == true).unwrap()["targetThreadId"];
    private_dir(&b.root.join("nested"));

    let mut t = b.start();
    rpc(
        &mut t,
        250,
        "thread/resume",
        json!({"threadId":diverged,"projectId":target,"cwd":b.root,"modelProvider":"fixture"}),
    );
    turn(&mut t, 251, diverged, "LOCAL_DIVERGENCE");
    let extras: Vec<_> = (0..21)
        .map(|i| add(&mut t, 260 + i * 2, &b.root, &target))
        .collect();
    drop(t);
    let enumerate = || {
        let mut host = b.start();
        let mut members = std::collections::BTreeMap::new();
        let mut cursor = Value::Null;
        loop {
            let page = rpc(
                &mut host,
                350,
                "thread/list",
                json!({"projectId":target,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":40,"cursor":cursor}),
            );
            for row in page["data"].as_array().unwrap() {
                let id = text(&row["id"]);
                let history = rpc(
                    &mut host,
                    351,
                    "thread/read",
                    json!({"threadId":id,"includeTurns":true}),
                );
                assert!(members
                    .insert(id.to_owned(), history["thread"]["turns"].clone())
                    .is_none());
            }
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        members
    };
    let existing = enumerate();
    for id in extras.iter().chain([diverged]) {
        assert_eq!(existing[text(id)].as_array().unwrap().len(), 1);
    }
    let check_handoff = |report: &Value| {
        let items = report["results"].as_array().unwrap();
        let paused: Vec<_> = items.iter().filter(|r| r["prepared"] == false).collect();
        assert_eq!(paused.len(), 1);
        assert_eq!(
            paused[0]["threadId"],
            rows.iter()
                .find(|r| r["targetThreadId"] == *diverged)
                .unwrap()["threadId"]
        );
        assert_eq!(paused[0]["frozen"], true);
        assert!(items
            .iter()
            .filter(|r| r["prepared"] == true)
            .all(|r| r["association"] == "verified"));
    };
    let result = apply(1);
    check_handoff(&result);
    let paused = rows
        .iter()
        .find(|r| r["targetThreadId"] == *diverged)
        .unwrap();
    expect_restore(&b, &mut original, None, json!([paused["threadId"]]));
    assert!(state() == original);
    assert_eq!(result["data"]["snapshotId"], backup["data"]["snapshotId"]);
    let added: Vec<_> = result["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["reused"] == false)
        .collect();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0]["threadId"], missing);
    let after = enumerate();
    let mut readback = b.start();
    let added_id = &added[0]["targetThreadId"];
    let check = rpc(
        &mut readback,
        400,
        "thread/read",
        json!({"threadId":added_id,"includeTurns":false}),
    );
    assert_eq!(check["thread"]["projectId"], target);
    drop(readback);
    assert_eq!(
        after.len(),
        existing.len() + usize::from(after.contains_key(text(added_id)))
    );
    for (id, history) in existing {
        assert!(after[&id] == history)
    }
    let retry = apply(1);
    check_handoff(&retry);
    assert!(state() == original);
    assert!(retry["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["prepared"] == true)
        .all(|r| r["reused"] == true));
    assert!(after == enumerate());
    assert!(before == files(&a.store));
}

use macaron_adapters::provider::Client;
