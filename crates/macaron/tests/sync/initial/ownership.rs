use super::*;

fn destination(m: &Machine, name: &str) -> (Value, String) {
    let root = m.root.join("nested");
    let id = rpc(
        &mut m.start(),
        22,
        "project/create",
        json!({"name":name,"roots":[{"path":root}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    let bound = m.confirm(
        &["project", "bind", text(&id), root.to_str().unwrap()],
        "bind",
    );
    (id, text(&bound["data"]["syncId"]).into())
}
fn relocate(m: &Machine, id: &Value, to: &Value) {
    rpc(
        &mut m.start(),
        24,
        "thread/metadata/update",
        json!({"threadId":id,"projectId":to}),
    );
}
fn read(m: &Machine, id: &Value) -> Value {
    rpc(
        &mut m.start(),
        25,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    )["thread"]
        .clone()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn ownership_choice_local() {
    exchange(false, false)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn ownership_choice_peer() {
    exchange(true, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn ownership_choice_stale_local() {
    exchange(false, true)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn ownership_choice_stale_peer() {
    exchange(true, true)
}

fn exchange(peer: bool, stale_case: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut s, ap, x) = Machine::new(&tmp.0.join("a"));
    let t = scope::add(&mut s, 10, &a.root.join("nested"), &ap);
    let sibling = (!peer).then(|| scope::add(&mut s, 20, &a.root, &ap));
    drop(s);
    let before = read(&a, &t);
    a.confirm(&["sync", "--project", &x], "original");
    let (b, _, y, device) = initialized_receiver(&tmp, &a);
    let cmd = ["sync", "--project", &y];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let restored = b.run(&[cmd.as_slice(), &["--confirm", &permit]].concat(), 1);
    let target = by_thread(&restored["results"], &t)["targetThreadId"].clone();
    assert_ne!(t, target);
    b.confirm(&cmd, "original");
    let prepared = read(&b, &target);
    let (c, cz) = destination(&b, "C");
    b.confirm(&["init", "--project", &cz], "initialize");
    let (p, pz) = destination(&a, "B");
    relocate(&a, &t, &p);
    let moved = a.confirm(&["sync", "--project", &x, "--project", &pz], "original");
    relocate(&b, &target, &c);
    let pair = [
        "sync",
        "--project",
        &y,
        "--project",
        &cz,
        "--from",
        text(&device),
    ];
    if stale_case {
        let (project, z, choice) = if peer {
            let q = b.run(&pair, 1);
            let pending = b.run(
                &[pair.as_slice(), &["--confirm", &answer(&q, 0, "peer")]].concat(),
                1,
            );
            assert_eq!(pending["data"]["reason"], "nativeMoveRequired");
            let (mapped, z) = destination(&b, "B");
            b.confirm(&["init", "--project", &z], &format!("initialize:{pz}"));
            relocate(&b, &target, &mapped);
            (mapped, z, "peer")
        } else {
            (c, cz, "local")
        };
        let selected = [
            "sync",
            "--project",
            &y,
            "--project",
            &z,
            "--from",
            text(&device),
        ];
        let permit = || {
            let q = b.run(&selected, 1);
            let question = &q["confirmations"][0];
            assert_eq!(question["subject"], "projectOwnership");
            assert!(question["options"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["value"] == choice));
            answer(&q, 0, choice)
        };
        let receiver = list(&b)["device"].clone();
        let state = || {
            [(&device, &pz), (&receiver, &y)].map(|(dev, expected)| {
                let (head, _, rows) = reopen(&a, text(dev));
                assert_eq!(scope::owners(&rows, &t), [expected.as_str()]);
                assert!(scope::owners(&rows, &target).is_empty());
                let original = events(&a, &t, &rows);
                assert!(!original.is_empty());
                (head, rows, original)
            })
        };
        let reject = |token: &str| {
            let after = state();
            let saved = files(&a.store);
            let native = read(&b, &target);
            let r = b.run(&[selected.as_slice(), &["--confirm", token]].concat(), 1);
            assert_ne!(r["data"]["published"], true);
            assert!(state() == after && files(&a.store) == saved);
            let now = read(&b, &target);
            assert!(now["turns"] == native["turns"] && now["projectId"] == project);
        };
        // Keep T identical and advance its candidate by publishing a sibling.
        let first = permit();
        let previous = state();
        scope::add(&mut a.start(), 40, &a.root.join("nested"), &p);
        a.confirm(
            &["backup", "--project", &pz, "--redaction", "original"],
            "original",
        );
        let changed = state();
        assert_ne!(previous[0].0, changed[0].0);
        assert!(
            previous[0].1 != changed[0].1
                && previous[0].2 == changed[0].2
                && previous[1] == changed[1]
        );
        reject(&first);
        let second = permit();
        assert_ne!(first, second);
        let mut host = b.start();
        rpc(
            &mut host,
            25,
            "thread/resume",
            json!({"threadId":target,"cwd":b.root.join("nested"),"modelProvider":"fixture"}),
        );
        turn(&mut host, 26, &target, "LOCAL_AFTER_CONFIRM");
        drop(host);
        assert!(
            read(&b, &target)["turns"].as_array().unwrap().len()
                > prepared["turns"].as_array().unwrap().len()
        );
        assert!(changed == state());
        reject(&second);
        return;
    }
    // A rejected command leaves a failure summary while preserving the last
    // successful sync time. Only a committed decision should replace it.
    let status = || b.run(&["status", "--offline"], 0)["data"].clone();
    b.run(&["sync", "--project", &x], 1);
    let failed = status();
    assert_eq!(failed["lastResult"]["success"], false);
    assert!(failed["lastSyncAt"].is_string());
    let saved = files(&a.store);
    let dry = preview(&b, &pair[1..], 0);
    assert_eq!(dry["actions"].as_array().unwrap().len(), 1);
    assert_eq!(dry["actions"][0]["reason"], "projectOwnership");
    let q = b.run(&pair, 1);
    assert_eq!(
        q["confirmations"][0]["subject"], "projectOwnership",
        "{:?} {:?}",
        q["error"], q["data"]["reason"]
    );
    assert_eq!(q["confirmations"].as_array().unwrap().len(), 1);
    let apply = |choice: &str, code| {
        b.run(
            &[pair.as_slice(), &["--confirm", &answer(&q, 0, choice)]].concat(),
            code,
        )
    };
    assert_eq!(q["data"]["peerProject"], pz);
    assert_eq!(q["data"]["moves"][0]["threadId"], t);
    apply("defer", 1);
    apply("original", 1);
    let stale = format!("{}=local", "0".repeat(64));
    b.run(&[pair.as_slice(), &["--confirm", &stale]].concat(), 1);
    assert!(saved == files(&a.store));
    assert_eq!(status()["lastResult"], failed["lastResult"]);
    assert_eq!(status()["lastSyncAt"], failed["lastSyncAt"]);
    let (published, expected, other, foreign) = if peer {
        assert_eq!(apply("peer", 1)["data"]["reason"], "nativeMoveRequired");
        let (third, _) = destination(&b, "D");
        relocate(&b, &target, &third);
        apply("local", 1);
        assert_eq!(read(&b, &target)["projectId"], third);
        assert!(saved == files(&a.store));
        let (mapped, z) = destination(&b, "B");
        b.confirm(&["init", "--project", &z], &format!("initialize:{pz}"));
        relocate(&b, &target, &mapped);
        apply("local", 1);
        assert!(saved == files(&a.store));
        let selected = [
            "sync",
            "--project",
            &y,
            "--project",
            &z,
            "--from",
            text(&device),
        ];
        (b.confirm(&selected, "peer"), mapped, moved, p)
    } else {
        b.confirm(&["setup", "--revoke-device", text(&device)], "save");
        apply("local", 1);
        b.confirm(&["setup", "--authorize-device", text(&device)], "save");
        apply("local", 1);
        assert!(saved == files(&a.store));
        for sid in [&y, &cz] {
            b.confirm(&["init", "--project", sid], &format!("initialize:{x}"));
        }
        apply("local", 1);
        assert!(saved == files(&a.store));
        let published = b.confirm(&pair, "local");
        let (mapped, z) = destination(&a, "C");
        relocate(&a, &t, &mapped);
        let other = a.confirm(&["sync", "--project", &pz, "--project", &z], "original");
        (published, c, other, mapped)
    };
    assert_eq!(published["data"]["published"], true);
    let done = status();
    assert_eq!(done["lastResult"]["operation"], "sync");
    assert_eq!(done["lastResult"]["success"], true);
    assert!(text(&done["lastSyncAt"]) > text(&failed["lastSyncAt"]));
    for (m, id, project, prior) in [(&a, &t, foreign, before), (&b, &target, expected, prepared)] {
        let now = read(m, id);
        assert_eq!(now["projectId"], project);
        assert!(now["turns"] == prior["turns"]);
        assert_eq!(now["cwd"], prior["cwd"]);
    }
    for report in [other, published] {
        let (_, projects, all) = reopen(&a, text(&report["data"]["versions"][0]["device"]));
        assert_eq!(
            scope::owners(&all, &t),
            [text(&report["data"]["moves"][0]["to"])]
        );
        assert!(scope::owners(&all, &target).is_empty());
        if let Some(u) = &sibling {
            assert_eq!(scope::owners(&all, u).len(), 1);
        }
        let first = projects
            .iter()
            .flat_map(|p| p["versions"].as_array().unwrap())
            .find(|v| {
                !report["data"]["versions"].as_array().unwrap().contains(v) && {
                    let rows = scope::manifests(&a, &json!({"data":{"versions":[v]}}));
                    !scope::owners(&rows, &t).is_empty()
                }
            })
            .unwrap();
        let initial = scope::manifests(&a, &json!({"data":{"versions":[first]}}));
        let original = events(&a, &t, &initial);
        assert!(!original.is_empty() && original == events(&a, &t, &all));
        let turns = |rows: &[Value]| {
            rows.iter()
                .flat_map(|p| p["members"].as_array().unwrap())
                .find(|m| m["thread"] == t)
                .unwrap()["info"]["turns"]
                .clone()
        };
        assert!(turns(&initial).as_array().is_some_and(|v| !v.is_empty()));
        assert!(turns(&initial) == turns(&all));
        let rows = scope::manifests(&a, &report);
        assert_eq!(scope::owners(&rows, &t).len(), 1);
        assert!(rows.iter().all(|r| r.get("deletions").is_none()));
    }
}

fn reopen(
    a: &Machine,
    device: &str,
) -> (macaron_runtime::storage::Reference, Vec<Value>, Vec<Value>) {
    use macaron_runtime::storage::ObjectStore;

    let name = files(&a.store)
        .values()
        .filter_map(|bytes| serde_json::from_slice::<Value>(bytes).ok())
        .find_map(|r| {
            r["name"]
                .as_str()
                .filter(|name| name.starts_with("device:") && name.contains(device))
                .map(str::to_owned)
        })
        .unwrap();
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let head = store.read_ref(&name).unwrap();
    let directory: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let projects = directory["projects"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| vec![directory]);
    let tips = projects
        .iter()
        .map(|p| p["versions"].as_array().unwrap().last().unwrap())
        .collect::<Vec<_>>();
    let all = scope::manifests(a, &json!({"data":{"versions":tips}}));
    (head, projects, all)
}
fn events(a: &Machine, t: &Value, rows: &[Value]) -> Vec<Value> {
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    use macaron_runtime::{redaction, segments::Source};
    let manifest = rows
        .iter()
        .find(|p| {
            p["members"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["thread"] == *t)
        })
        .unwrap();
    let member = manifest["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == *t)
        .unwrap();
    let receipt = serde_json::from_value(member["receipt"].clone()).unwrap();
    let snapshot = text(&manifest["snapshot"]);
    let source = Source {
        thread: text(t).into(),
        revision: snapshot.into(),
        snapshot: snapshot.into(),
    };
    let copy = redaction::reopen(&store, &receipt, &source).unwrap();
    copy.native_candidate()
        .unwrap()
        .iter()
        .map(|r| r.event.clone())
        .collect::<Vec<_>>()
}
