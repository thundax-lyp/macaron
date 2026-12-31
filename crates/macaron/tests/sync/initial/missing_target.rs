use super::*;

pub(super) fn check() {
    changed_source();
    missing(false, true);
    for restore_only in [true, false] {
        missing(restore_only, false)
    }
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
