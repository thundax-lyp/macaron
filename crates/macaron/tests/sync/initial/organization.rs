use super::*;

fn section(m: &Machine, id: &Value) -> Value {
    rpc(&mut m.start(), 42, "thread/read", json!({"threadId":id}))["thread"]["section"]["name"]
        .clone()
}
fn assign(m: &Machine, id: &Value, name: Option<&str>) {
    let mut host = m.start();
    let dest = name.map(|n| {
        let list = rpc(&mut host, 11, "threadSection/list", json!({}));
        list["data"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == n)
            .map(|r| r["id"].clone())
            .unwrap_or_else(|| {
                rpc(&mut host, 12, "threadSection/create", json!({"name":n}))["section"]["id"]
                    .clone()
            })
    });
    rpc(
        &mut host,
        13,
        "thread/section/move",
        json!({"threadId":id,"sectionId":dest}),
    );
    drop(host);
    assert_eq!(section(m, id), json!(name));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn organization_roundtrip() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let left = ["sync", "--project", &sync];
    a.confirm(&left, "original");
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
    let right = ["sync", "--project", &local];
    let permit = answer(&b.run(&right, 1), 0, "restore");
    let done = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    let target = &done["results"][0]["targetThreadId"];
    b.confirm(&right, "original");
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    a.confirm(&["init", "--project", &sync], "initialize");
    a.run(&left, 0);
    let outside = tmp.0.join("outside");
    private_dir(&outside);
    let mut host = b.start();
    let other = rpc(
        &mut host,
        3,
        "project/create",
        json!({"name":"other","roots":[{"path":outside}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    let excluded = scope::add(&mut host, 5, &outside, &other);
    drop(host);
    assign(&b, &excluded, Some("G"));
    let both = |l: Option<&str>, r: Option<&str>| {
        assert_eq!(section(&a, &id), json!(l));
        assert_eq!(section(&b, target), json!(r));
        assert_eq!(section(&b, &excluded), "G");
    };
    let config = |m: &Machine, s: &str, pins: bool, groups: bool| {
        let r = m.run(
            &[
                "setup",
                "--project",
                s,
                "--include-pins",
                &pins.to_string(),
                "--include-groups",
                &groups.to_string(),
            ],
            0,
        );
        assert_eq!(r["data"]["includePins"], pins);
        assert_eq!(r["data"]["includeGroups"], groups);
    };
    let set = |pins, groups| {
        config(&a, &sync, pins, groups);
        config(&b, &local, pins, groups);
    };
    let records = || {
        files(&a.store)
            .into_values()
            .filter(|raw| {
                serde_json::from_slice::<Value>(raw).is_ok_and(|r| {
                    r["name"]
                        .as_str()
                        .is_some_and(|n| n.starts_with("organization:"))
                })
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let run = |m: &Machine, cmd: &[&str]| m.run(cmd, 0)["data"]["organization"].clone();
    assign(&a, &id, Some("Pinned"));
    assign(&b, target, Some("G"));
    assert!(run(&a, &left).is_null());
    assert!(run(&b, &right).is_null());
    assert!(records().is_empty());
    both(Some("Pinned"), Some("G"));
    set(true, false);
    assert_eq!(run(&a, &left)["fieldWrites"], 1);
    let saved = records();
    assert_eq!(b.run(&right, 1)["data"]["reason"], "organizationConflict");
    assert_eq!(saved.len(), 1);
    assert_eq!(records(), saved);
    both(Some("Pinned"), Some("G"));
    assign(&b, target, None);
    assert_eq!(run(&b, &right)["updated"], 1);
    both(Some("Pinned"), Some("Pinned"));
    assign(&b, target, None);
    run(&b, &right);
    assert_eq!(run(&a, &left)["updated"], 1);
    both(None, None);
    let pins = records();
    assert_eq!(pins.len(), 2);
    set(false, true);
    assign(&b, target, Some("Pinned"));
    assign(&a, &id, Some("G"));
    run(&a, &left);
    let before = records();
    assert_eq!(b.run(&right, 1)["data"]["reason"], "organizationConflict");
    assert_eq!(before, records());
    both(Some("G"), Some("Pinned"));
    assign(&b, target, None);
    run(&a, &left);
    run(&b, &right);
    both(Some("G"), Some("G"));
    assign(&b, target, Some("H"));
    run(&b, &right);
    run(&a, &left);
    both(Some("H"), Some("H"));
    assert!(pins.is_subset(&records()));
    assert_eq!(records().len(), 4);
    set(false, false);
    let saved = records();
    assign(&a, &id, Some("J"));
    assert!(run(&a, &left).is_null());
    assert!(run(&b, &right).is_null());
    both(Some("J"), Some("H"));
    assert_eq!(records(), saved);
    set(false, true);
    run(&a, &left);
    run(&b, &right);
    both(Some("J"), Some("J"));
    set(true, true);
    run(&a, &left);
    run(&b, &right);
    assign(&a, &id, Some("Pinned"));
    run(&a, &left);
    run(&b, &right);
    both(Some("Pinned"), Some("Pinned"));
    assign(&b, target, Some("G"));
    run(&b, &right);
    run(&a, &left);
    both(Some("G"), Some("G"));
    run(&b, &right);
    assert_eq!(run(&a, &left)["fieldWrites"], 0);
    assign(&a, &id, Some("X"));
    assign(&b, target, Some("Y"));
    run(&a, &left);
    let saved = records();
    assert_eq!(b.run(&right, 1)["data"]["reason"], "organizationConflict");
    assert_eq!(records(), saved);
    both(Some("X"), Some("Y"));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn organization_rpc() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    assign(&a, &id, Some("Pinned"));
    let mut w = wire(&a, &a.store, &sync, Access::Sync);
    let q = w.call("Sync", json!({"includePins":true}));
    let token = q["confirmations"][0]["id"].as_str().unwrap();
    let r = w.call("Sync", json!({"confirmation":token,"choice":"original"}));
    assert_eq!(r["data"]["organization"]["includePins"], true);
    assert_eq!(r["data"]["organization"]["includeGroups"], false);
    w.finish();
    let mut w = wire(&a, &a.store, &sync, Access::Sync);
    let r = w.call("Sync", json!({"includeGroups":true}));
    assert_eq!(r["data"]["organization"]["includePins"], true);
    assert_eq!(r["data"]["organization"]["includeGroups"], true);
    w.finish();
    let mut w = wire(&a, &a.store, &sync, Access::SyncPreview);
    assert!(w.call("Sync", json!({"includePins":false})).is_null());
    w.finish();
    let r = a.run(&["sync", "--project", &sync], 0);
    assert_eq!(r["data"]["organization"]["includePins"], true);
    assert_eq!(r["data"]["organization"]["fieldWrites"], 0);
    assert_eq!(section(&a, &id), "Pinned");
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
    let right = ["sync", "--project", &local];
    let q = b.run(&right, 1);
    let permit = answer(&q, 0, "restore");
    let done = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    let target = &done["results"][0]["targetThreadId"];
    b.run(&["setup", "--project", &local, "--include-pins", "true"], 0);
    b.confirm(&right, "original");
    assert_eq!(section(&b, target), "Pinned");
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn organization_join_isolated() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    assign(&a, &id, Some("G"));
    a.run(
        &["setup", "--project", &sync, "--include-groups", "true"],
        0,
    );
    a.confirm(&["sync", "--project", &sync], "original");
    publish(&tmp.0.join("b"), Some(&a.store));
    let (path, bytes) = files(&a.store)
        .into_iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw).is_ok_and(|v| {
                v["scope"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("organization:"))
                    && v["value"] == "G"
            })
        })
        .unwrap();
    fs::remove_file(&path).unwrap();
    let before = files(&a.store);
    let (c, mut host, p, _) = Machine::new(&tmp.0.join("c"));
    scope::add(&mut host, 10, &c.root, &p);
    drop(host);
    let local = join(&c, &a.store, &p);
    c.run(
        &[
            "setup",
            "--project",
            &local,
            "--include-groups",
            "false",
            "--include-pins",
            "false",
        ],
        0,
    );
    let report = c.confirm(&["sync", "--project", &local], "original");
    assert!(report["data"]["organization"].is_null());
    assert!(report["data"]["commonVersions"][0]["verified"] == true);
    let after = files(&a.store);
    assert!(before.iter().all(|(k, v)| after.get(k) == Some(v)));
    assert!(!path.exists());
    fs::write(path, bytes).unwrap();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn organization_partial() {
    use macaron_adapters::provider::Client;
    use std::io;
    struct Reject(StdioServer, bool);
    impl Transport for Reject {
        fn local_capture(&self) -> bool {
            true
        }
        fn send(&mut self, frame: Value) -> io::Result<()> {
            if self.1 && frame["method"] == "thread/section/move" {
                return Err(io::Error::other("injected section refusal"));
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
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let ids = [
        scope::add(&mut host, 10, &a.root, &p),
        scope::add(&mut host, 20, &a.root, &p),
    ];
    drop(host);
    let left = ["sync", "--project", &sync];
    a.confirm(&left, "original");
    let (b, _, local, _) = initialized_receiver(&tmp, &a);
    let right = ["sync", "--project", &local];
    let permit = answer(&b.run(&right, 1), 0, "restore");
    b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    b.confirm(&right, "original");
    for (m, s) in [(&a, &sync), (&b, &local)] {
        m.run(
            &[
                "setup",
                "--project",
                s,
                "--include-pins",
                "true",
                "--include-groups",
                "true",
            ],
            0,
        );
    }
    for id in &ids {
        assign(&a, id, Some("Pinned"));
    }
    a.run(&left, 0);
    let baseline = common_rows(&b);
    let before = files(&a.store);
    let req = Request {
        home: &b.home,
        source: &b.host,
        project: Some(&local),
        second: None,
        run_id: None,
        recover_thread: None,
        from: None,
        channel: "cli",
        binding: None,
    };
    let mut writers = 0;
    let result = macaron_runtime::sync::Sync::execute(
        req.open(macaron_adapters::PLATFORM).unwrap(),
        macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
        None,
        &[],
        |write| {
            if write {
                writers += 1;
            }
            let server = Reject(
                StdioServer::spawn(&b.program, &b.host).ok()?,
                write && writers == 2,
            );
            if write {
                Client::connect_restore(server).ok()
            } else {
                Client::connect_capture(server).ok()
            }
        },
    )
    .unwrap();
    assert_eq!(result["success"], false);
    assert_eq!(result["data"]["reason"], "organizationUnknown");
    let items = &result["data"]["organization"]["items"];
    assert_eq!(items[0]["pins"], "verified");
    assert_eq!(items[1]["pins"], "notApplied");
    for i in 0..2 {
        assert_eq!(items[i]["groups"], "unchanged");
        assert_eq!(
            section(&b, &items[i]["targetThreadId"]),
            if i == 0 { json!("Pinned") } else { Value::Null }
        );
    }
    assert!(before == files(&a.store));
    assert!(baseline == common_rows(&b));
    assert_eq!(b.run(&right, 0)["data"]["organization"]["updated"], 1);
    for i in 0..2 {
        assert_eq!(section(&b, &items[i]["targetThreadId"]), "Pinned");
    }
}
