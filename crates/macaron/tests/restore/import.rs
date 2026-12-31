use super::*;
// SEL-02-02 on all hosts: two members without image grants must stay out.
pub(super) fn partial_project(a: &Machine, sync: &str, covered: &Value, snap: &str) {
    let (b, mut host, dest, _) = Machine::new(&a.home.parent().unwrap().join("partial"));
    let keep = start(&b, &mut host, &dest);
    turn(&mut host, 41, &keep, "KEEP_PARTIAL");
    drop(host);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&dest), b.root.to_str().unwrap()],
        "bind",
    );
    let initial = members(&b, &dest);
    assert_eq!(initial.len(), 1);
    let before = state(&b);
    let storage = files(&a.store);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--map",
        sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let yes = answer(&b.run(&args, 1), 0, "restore");
    assert!(before == state(&b));
    let result = b.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
    assert_eq!(result["data"]["skipped"], 2);
    assert_eq!(result["data"]["baselineAdvanced"], false);
    let [only] = result["results"].as_array().unwrap().as_slice() else {
        panic!("scope")
    };
    assert_eq!(only["threadId"], *covered);
    assert_eq!(only["prepared"], true);
    assert_eq!(only["association"], "verified");
    let id = &only["targetThreadId"];
    let observe = || {
        let mut s = b.start();
        let t = rpc(
            &mut s,
            60,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(t["thread"]["projectId"], dest);
        let links = rpc(
            &mut s,
            61,
            "thread/attachment/list",
            json!({"threadId":id,"limit":100}),
        );
        assert_eq!(links["data"].as_array().unwrap().len(), 1);
        json!([t["thread"]["turns"], links["data"]])
    };
    let got = observe();
    let after = members(&b, &dest);
    assert_eq!(after[text(&keep)], initial[text(&keep)]);
    assert!(after.keys().all(|k| k == text(&keep) || k == text(id)));
    // The partial restore records its failure, without advancing the baseline.
    let status = b.run(&["status"], 0)["data"].clone();
    assert_eq!(status["lastResult"]["operation"], "restore");
    assert_eq!(status["lastResult"]["success"], false);
    assert!(status["lastRestoreAt"].is_null());
    let recent = b.home.join(format!(
        ".macaron/recent-{}-{}.json",
        text(&status["device"]),
        text(&status["dataset"])
    ));
    let mut expected = before;
    assert!(!expected.contains_key(&recent));
    project_plan::expect_restore(&b, &mut expected, None, Value::Null);
    assert!(expected == state(&b));
    let operations = files_for_intent(&b.home);
    assert!(!operations.is_empty());
    b.run(&["sync", "--thread", text(covered)], 2);
    assert!(after == members(&b, &dest));
    assert!(got == observe());
    assert!(expected == state(&b));
    assert!(operations == files_for_intent(&b.home));
    assert!(storage == files(&a.store));
}

// macOS/Linux/Windows: CLI confirmation + instrumented official RPC transport.
use macaron_runtime::restore::{single::inspect, Replica, Restore};
struct Counted<'a>(StdioServer, &'a std::cell::Cell<[u32; 2]>);
impl Transport for Counted<'_> {
    fn send(&mut self, v: Value) -> std::io::Result<()> {
        let mut n = self.1.get();
        n[0] += u32::from(v["method"] == "thread/start");
        n[1] += u32::from(v["method"] == "thread/inject_items");
        self.1.set(n);
        self.0.send(v)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.0.receive()
    }
    fn close(&mut self) {
        self.0.close()
    }
}
// A completed restore attempt updates its own recent-task receipt.
// Compare all state and check that receipt through the status consumer.
fn checked_state(
    b: &Machine,
    snapshot: std::collections::BTreeMap<PathBuf, ObjectRef>,
) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    let status = b.run(&["status"], 0)["data"].clone();
    let path = b.home.join(format!(
        ".macaron/recent-{}-{}.json",
        text(&status["device"]),
        text(&status["dataset"])
    ));
    if snapshot.contains_key(&path) {
        assert_eq!(status["lastResult"]["operation"], "restore");
        assert!(status["lastResult"]["success"].is_boolean());
        assert!(status["lastSyncAt"].is_null() && status["lastBackupAt"].is_null());
    }
    snapshot
}

pub(super) fn both(a: &Machine, sync: &str, id: &Value, snap: &str, file: &Path) {
    let pack = inspect(macaron_adapters::PLATFORM, &fs::read(file).unwrap()).unwrap();
    for first in [true, false] {
        let (b, mut s, p, _) = Machine::new(&file.with_extension(first.to_string()));
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let keep = start(&b, &mut s, &p);
        turn(&mut s, 70, &keep, "OTHER");
        drop(s);
        let before = members(&b, &p);
        let _ = state(&b);
        let old = a.root.to_str().unwrap();
        let new = b.root.to_str().unwrap();
        let calls = std::cell::Cell::new([0; 2]);
        let connect = || {
            Client::connect_restore(Counted(
                StdioServer::spawn(&b.program, &b.host).ok()?,
                &calls,
            ))
            .ok()
        };
        let apply = |formal| {
            let map = ["--map", sync, old, new];
            let args = if formal {
                [
                    &[
                        "restore",
                        "--thread",
                        text(id),
                        "--snapshot",
                        snap,
                        "--replica",
                        a.store.to_str().unwrap(),
                    ][..],
                    &map,
                ]
                .concat()
            } else {
                [&["restore", "--source", file.to_str().unwrap()][..], &map].concat()
            };
            let q = b.run(&args, 1);
            assert_eq!(q["data"]["newThread"], calls.get() == [0, 0]);
            let token = (text(&q["confirmations"][0]["id"]), "restore");
            let req = Restore {
                home: &b.home,
                host: &b.host,
                from_default: false,
                map: &[(sync, Some(old), new)],
                replica: Replica {
                    connection: None,
                    thread: text(id),
                    snapshot: snap,
                    root: if formal { &a.store } else { file },
                },
            };
            let report = if formal {
                req.execute(macaron_adapters::PLATFORM, &[token], false, connect)
            } else {
                req.import(
                    macaron_adapters::PLATFORM,
                    &pack,
                    Some(token),
                    false,
                    connect,
                )
            }
            .unwrap();
            assert_eq!(calls.get(), [1, 1]);
            report
        };
        let initial = apply(first);
        assert_eq!(initial["success"], true);
        let target = &initial["data"]["targetThreadId"];
        let snapshot = || {
            (
                checked_state(&b, state(&b)),
                files_for_intent(&b.home),
                members(&b, &p),
            )
        };
        let saved = snapshot();
        if !first {
            let locator = fs::read_dir(b.home.join(".macaron"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().is_some_and(|v| v == "created"))
                .unwrap();
            let bytes = fs::read(&locator).unwrap();
            fs::remove_file(&locator).unwrap();
            let repair = ["repair", "--project", text(&p), "--thread", text(id)];
            let before_repair = b.run(&["status"], 0);
            let recovered = b.confirm(&repair, "rebind");
            assert_eq!(
                before_repair["data"]["lastResult"],
                b.run(&["status"], 0)["data"]["lastResult"]
            );
            assert_eq!(recovered["data"]["results"][0]["targetThreadId"], *target);
            assert_eq!(fs::read(&locator).unwrap(), bytes);
        }
        let retry = apply(!first);
        assert_eq!(retry["success"], true);
        assert_eq!(retry["data"]["targetThreadId"], *target);
        assert_eq!(retry["data"]["reused"], true);
        assert_eq!(retry["data"]["association"], "verified");
        assert!(saved == snapshot());
        follow(&b, target, &p, false);
        let changed = snapshot();
        assert_eq!(changed.2.len(), before.len() + 1);
        assert_eq!(changed.2[text(&keep)], before[text(&keep)]);
        assert_eq!(changed.2[text(target)][1].as_array().unwrap().len(), 1);
        assert_eq!(apply(!first)["success"], false);
        assert!(changed == snapshot());
    }
}

pub(super) fn follow(b: &Machine, imported: &Value, dest: &Value, late: bool) {
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    let mut reopened = b.start();
    rpc(
        &mut reopened,
        51,
        "thread/resume",
        json!({"threadId":imported,"projectId":dest,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut reopened, 52, imported, "FOLLOW_UP");
    drop(reopened);
    let request = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap()
        .to_string();
    assert!(request.contains(PNG));
    assert_eq!(request.matches("PREFIX_SEL").count(), 1);
    assert_eq!(request.matches("LATER_ONE").count(), usize::from(late));
    assert_eq!(request.matches("LATER_TWO").count(), usize::from(late));
    assert!(!request.contains("PARENT_PRIVATE"));
}

// Same signed-off CLI actions, in both directions and with a Local-only pair.
pub(super) fn newer(
    a: &Machine,
    sync: &str,
    id: &Value,
    snaps: [&str; 4],
    packs: [&Path; 3],
    blob: &Path,
    other: &Value,
) -> Vec<(Machine, Value, Value, Value)> {
    let mut targets = vec![];
    for (n, (old_local, new_local)) in [
        (true, false),
        (false, true),
        (true, true),
        (false, true),
        (true, false),
        (true, false),
        (false, true),
        (true, true),
        (true, true),
    ]
    .into_iter()
    .enumerate()
    {
        let (b, s, p, _) = Machine::new(&packs[0].with_extension(format!("cross{n}")));
        drop(s);
        let configured = n >= 7;
        let occupied = n < 2 || n == 7;
        if configured {
            b.configure(&a.store);
            b.confirm(
                &["project", "bind", text(&p), b.root.to_str().unwrap()],
                "bind",
            );
        }
        let map = [
            "--map",
            sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let local = |index: usize| {
            [
                &[
                    "restore",
                    "--thread",
                    text(id),
                    "--snapshot",
                    snaps[index],
                    "--replica",
                    a.store.to_str().unwrap(),
                ][..if configured { 5 } else { 7 }],
                &map,
            ]
            .concat()
        };
        let package = |index: usize| {
            [
                &["restore", "--source", packs[index].to_str().unwrap()][..],
                &map,
            ]
            .concat()
        };
        let first = if old_local { local(0) } else { package(0) };
        let second = if new_local { local(2) } else { package(1) };
        let old = b.confirm(&first, "restore")["data"]["targetThreadId"].clone();
        let observe = || {
            let snapshot = checked_state(&b, state(&b));
            (snapshot, files_for_intent(&b.home), read_target(&b, &old))
        };
        let initial = observe();
        assert_eq!(initial.2[0], json!([]));
        assert_eq!(initial.2[1].as_array().unwrap().len(), 1);
        let rename = b.run(&local(1), 1);
        assert!(rename["confirmations"].is_null());
        let q = b.run(&second, 1);
        assert_eq!(q["data"]["newThread"], true);
        if new_local && !configured {
            let bytes = fs::read(blob).unwrap();
            fs::remove_file(blob).unwrap();
            b.run(
                &[&second[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
                1,
            );
            fs::write(blob, bytes).unwrap();
            mode(blob, 0o600);
        }
        assert!(initial == observe());
        let dir = if configured {
            a.store.clone()
        } else {
            b.home.join(".macaron/received")
        };
        let registrations = || {
            fs::read_dir(b.home.join(".macaron"))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|p| {
                    p.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with("confirmation-series-")
                })
                .collect::<std::collections::BTreeSet<_>>()
        };
        let v1_registers = registrations();
        let early = files(&dir);
        let cfg = || fs::read(b.host.join("config.toml")).unwrap();
        let config = cfg();
        if n == 4 {
            follow(&b, &old, &p, false);
            let changed = observe();
            assert_eq!(changed.2[0].as_array().unwrap().len(), 1);
            let paused = b.run(
                &[&second[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
                1,
            );
            assert!(text(&paused["error"]).contains("独占"));
            assert!(changed == observe() && early == files(&dir));
            continue;
        }
        let mut op = Restore {
            home: &b.home,
            host: &b.host,
            from_default: false,
            map: &[(sync, Some(map[2]), map[3])],
            replica: Replica {
                connection: None,
                root: &a.store,
                thread: text(id),
                snapshot: snaps[2],
            },
        };
        if n == 3 {
            let lost = std::rc::Rc::new(std::cell::Cell::new(false));
            let result = op
                .execute(
                    macaron_adapters::PLATFORM,
                    &[(text(&q["confirmations"][0]["id"]), "restore")],
                    false,
                    || {
                        Client::connect_restore(Lost {
                            host: StdioServer::spawn(&b.program, &b.host).ok()?,
                            method: "thread/inject_items",
                            before: false,
                            drop_id: None,
                            observed: lost.clone(),
                        })
                        .ok()
                    },
                )
                .unwrap();
            assert!(lost.get());
            assert_eq!(result["data"]["frozen"], true);
            let frozen = observe();
            for args in [second, package(1)] {
                assert!(b.run(&args, 1)["confirmations"].is_null());
                assert!(frozen == observe());
            }
            assert_eq!(frozen.2, initial.2);
            continue;
        }
        let marker = b.root.join(".git");
        private_dir(&marker);
        b.run(
            &[&second[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
            1,
        );
        assert!(initial == observe() && cfg() == config);
        fs::remove_dir(marker).unwrap();

        if !configured {
            let image = early
                .iter()
                .find(|(_, bytes)| **bytes == fs::read(blob).unwrap())
                .unwrap();
            fs::write(image.0, b"corrupt").unwrap();
            let broken = observe();
            assert!(b.run(&second, 1)["confirmations"].is_null());
            assert!(observe() == broken);
            fs::write(image.0, image.1).unwrap();
        }
        let result = if n == 2 {
            let steps = std::cell::RefCell::new(Vec::new());
            let result = op
                .execute(
                    macaron_adapters::PLATFORM,
                    &[(text(&q["confirmations"][0]["id"]), "restore")],
                    false,
                    || {
                        Client::connect_restore(Probe {
                            inner: StdioServer::spawn(&b.program, &b.host).ok()?,
                            machine: &b,
                            old: &old,
                            steps: &steps,
                        })
                        .ok()
                    },
                )
                .unwrap();
            assert_eq!(
                *steps.borrow(),
                [
                    "thread/start",
                    "thread/inject_items",
                    "thread/attachment/add"
                ]
            );
            assert_eq!(result["success"], true);
            result
        } else {
            b.confirm(&second, "restore")
        };
        let new = result["data"]["targetThreadId"].clone();
        assert_ne!(old, new);
        assert_eq!(read_target(&b, &old), initial.2);
        let linked = read_target(&b, &new);
        assert_eq!(linked[0], json!([]));
        assert_eq!(linked[1].as_array().unwrap().len(), 1);
        assert_ne!(initial.2[1][0]["identityKey"], linked[1][0]["identityKey"]);
        let after = files(&dir);
        assert!(early.iter().all(|(k, v)| after.get(k) == Some(v)));
        if configured {
            assert!(early == after);
            assert!(!fs::read_dir(b.home.join(".macaron"))
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("received")));
        } else {
            assert_eq!(
                after
                    .iter()
                    .filter(|(k, v)| !early.contains_key(*k) && v.starts_with(b"{\"ordinal\":"))
                    .count(),
                4
            );
            assert_eq!(
                after
                    .values()
                    .filter(|v| **v == fs::read(blob).unwrap())
                    .count(),
                1
            );
        }
        let done = observe();
        for args in [local(2), package(1)] {
            let retry = b.confirm(&args, "restore");
            assert_eq!(retry["data"]["targetThreadId"], new);
            assert_eq!(retry["data"]["reused"], true);
            assert!(done == observe() && files(&dir) == after && cfg() == config);
        }
        b.run(&["sync", "--thread", text(id)], 2);
        assert!(done == observe());

        if n <= 1 || n >= 5 {
            let v3 = [local(3), package(2)];
            let permits = v3
                .each_ref()
                .map(|args| answer(&b.run(args, 1), 0, "restore"));
            let prefix = if !new_local { "single-" } else { "restore-" };
            let root = b.home.join(".macaron");
            let lost = b.home.join("lost");
            private_dir(&lost);
            for entry in fs::read_dir(&root).unwrap().flatten() {
                if initial.1.contains_key(&entry.path()) {
                    continue;
                }
                if entry.file_name().to_string_lossy().starts_with(prefix) {
                    fs::rename(entry.path(), lost.join(entry.file_name())).unwrap();
                }
            }
            let writer = if occupied {
                let mut server = b.start();
                rpc(
                    &mut server,
                    74,
                    "thread/resume",
                    json!({"threadId":new,"projectId":p,"cwd":b.root}),
                );
                Some(server)
            } else {
                follow(&b, &new, &p, true);
                None
            };
            let snapshot = || {
                (
                    checked_state(&b, macaron_state(root.clone(), false)),
                    b.host_threads(),
                    read_target(&b, &old),
                    read_target(&b, &new),
                    files(&dir),
                )
            };
            let current_registers = registrations();
            let added: Vec<_> = current_registers.difference(&v1_registers).collect();
            assert_eq!(added.len(), 1);
            let replica_root = op.replica.root;
            for dual_loss in [false, true] {
                if dual_loss {
                    let marker = added[0];
                    fs::rename(marker, lost.join(marker.file_name().unwrap())).unwrap();
                    assert_eq!(registrations(), v1_registers);
                    assert!(files(&dir) == after);
                }
                let baseline = observe();
                let trace = snapshot();
                assert_eq!(trace.2, initial.2);
                assert_eq!(trace.3[1], linked[1]);
                assert_eq!(trace.3[0].as_array().unwrap().len(), usize::from(!occupied));
                for (args, permit) in v3.iter().zip(&permits) {
                    assert!(b.run(args, 1)["confirmations"].is_null());
                    b.run(&[&args[..], &["--confirm", permit]].concat(), 1);
                    assert!(trace == snapshot() && observe() == baseline);
                }
                let no_host =
                    || -> Option<Client<StdioServer>> { panic!("missing version contacted host") };
                let stale_answer =
                    |i: usize| (permits[i].strip_suffix("=restore").unwrap(), "restore");
                op.replica.snapshot = snaps[3];
                let local_denied = op
                    .execute(
                        macaron_adapters::PLATFORM,
                        &[stale_answer(0)],
                        false,
                        no_host,
                    )
                    .unwrap();
                assert_eq!(local_denied["success"], false);
                op.replica.root = packs[2];
                let checked =
                    inspect(macaron_adapters::PLATFORM, &fs::read(packs[2]).unwrap()).unwrap();
                assert_eq!(
                    op.import(
                        macaron_adapters::PLATFORM,
                        &checked,
                        Some(stale_answer(1)),
                        false,
                        no_host
                    )
                    .unwrap()["success"],
                    false
                );
                for args in [local(2), package(1)] {
                    assert!(b.run(&args, 1)["confirmations"].is_null());
                    assert!(trace == snapshot());
                }
                op.replica.root = replica_root;
            }
            if !occupied {
                let mut separate = local(3);
                separate[2] = text(other);
                let ok = b.confirm(&separate, "restore");
                assert_eq!(
                    b.confirm(&separate, "restore")["data"]["targetThreadId"],
                    ok["data"]["targetThreadId"]
                );
            }
            drop(writer);
            for entry in fs::read_dir(&lost).unwrap().flatten() {
                fs::rename(entry.path(), root.join(entry.file_name())).unwrap();
            }
            if !occupied {
                let before = snapshot();
                for args in &v3 {
                    let permit = answer(&b.run(args, 1), 0, "restore");
                    b.run(&[&args[..], &["--confirm", &permit]].concat(), 1);
                    assert!(before == snapshot());
                }
                continue;
            }
            assert!(done == observe());
        }
        if n == 1 || n == 2 {
            let torn = files_for_intent(&b.home)
                .into_iter()
                .find(|(p, raw)| {
                    p.extension().is_none()
                        && serde_json::from_slice::<Value>(raw).unwrap()["association"][0]
                            ["version"]["snapshot"]
                            == snaps[2]
                })
                .unwrap();
            let scope = torn.0.with_extension("scope");
            let saved = fs::read(&scope).unwrap();
            let mut independent = local(2);
            independent[2] = text(other);
            if n == 1 {
                let mut swapped: Value = serde_json::from_slice(&saved).unwrap();
                swapped[1] = other.clone();
                fs::write(&scope, swapped.to_string()).unwrap();
            } else {
                fs::write(&torn.0, b"broken").unwrap();
            }
            assert!(b.run(&local(2), 1)["confirmations"].is_null());
            let separate = b.confirm(&independent, "restore")["data"]["targetThreadId"].clone();
            assert_ne!(separate, new);
            assert_eq!(read_target(&b, &separate)[1].as_array().unwrap().len(), 1);
            if n == 1 {
                let second = files_for_intent(&b.home)
                    .into_iter()
                    .find(|(p, raw)| {
                        p != &scope
                            && p.extension().is_some_and(|x| x == "scope")
                            && serde_json::from_slice::<Value>(raw).unwrap()[1] == *other
                    })
                    .unwrap();
                assert_eq!(fs::read(&scope).unwrap(), second.1);
                assert!(b.run(&package(1), 1)["confirmations"].is_null());
                let retry = b.confirm(&independent, "restore");
                assert_eq!(retry["data"]["reused"], true);
                assert_eq!(retry["data"]["targetThreadId"], separate);
                fs::write(&scope, &saved).unwrap();
                assert_eq!(read_target(&b, &old), initial.2);
                assert_eq!(read_target(&b, &new), linked);
            }
            fs::remove_file(&torn.0).unwrap();
            assert!(b.run(&local(2), 1)["confirmations"].is_null());
            assert_eq!(
                b.confirm(&independent, "restore")["data"]["targetThreadId"],
                separate
            );
            fs::write(&torn.0, torn.1).unwrap();
            mode(&torn.0, 0o600);
            fs::write(&scope, b"broken").unwrap();
            assert!(b.run(&local(2), 1)["confirmations"].is_null());
            assert_eq!(
                b.confirm(&independent, "restore")["data"]["targetThreadId"],
                separate
            );
            fs::write(scope, saved).unwrap();
            assert_eq!(read_target(&b, &new), linked);
            assert_eq!(read_target(&b, &old), initial.2);
        }
        if occupied {
            let args = if new_local && !configured {
                package(2)
            } else {
                local(3)
            };
            let third = b.confirm(&args, "restore")["data"]["targetThreadId"].clone();
            assert!(third != old && third != new);
            let before = read_target(&b, &third);
            assert_eq!(before[0], json!([]));
            assert_eq!(before[1].as_array().unwrap().len(), 1);
            let archived = files(&dir);
            for args in [local(3), package(2)] {
                let retry = b.confirm(&args, "restore");
                assert_eq!(retry["data"]["reused"], true);
                assert_eq!(retry["data"]["targetThreadId"], third);
                assert_eq!(read_target(&b, &third), before);
                assert_eq!(read_target(&b, &old), initial.2);
                assert_eq!(read_target(&b, &new), linked);
                assert!(archived == files(&dir));
            }
        }
        targets.push((b, p, old, new));
    }
    targets
}
pub(super) fn read_target(b: &Machine, id: &Value) -> Value {
    let mut s = b.start();
    let t = rpc(
        &mut s,
        1,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(t["thread"]["id"], *id);
    let links = rpc(
        &mut s,
        2,
        "thread/attachment/list",
        json!({"threadId":id,"limit":100}),
    );
    assert_eq!(links["nextCursor"], Value::Null);
    json!([t["thread"]["turns"], links["data"]])
}

// Probe the actual writer lock from a separate official server during each
// native write, not merely before the worker starts.
struct Probe<'a> {
    inner: StdioServer,
    machine: &'a Machine,
    old: &'a Value,
    steps: &'a std::cell::RefCell<Vec<String>>,
}
impl Transport for Probe<'_> {
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if let Some(method @ ("thread/start" | "thread/inject_items" | "thread/attachment/add")) =
            frame["method"].as_str()
        {
            assert_ne!(frame["params"]["threadId"], *self.old);
            let mut writer = self.machine.start();
            writer
                .send(json!({"id":93,"method":"thread/resume","params":{"threadId":self.old}}))?;
            loop {
                let response = writer.receive()?;
                if response["id"] == 93 {
                    assert!(response["error"].is_object() && response["result"].is_null());
                    break;
                }
            }
            self.steps.borrow_mut().push(method.into());
        }
        self.inner.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.inner.receive()
    }
    fn close(&mut self) {
        self.inner.close()
    }
}

// Give a complete, valid older prefix a later publication ordinal. Recompute
// the envelope digest so rejection cannot come from the outer integrity check.
pub(super) fn rollback(b: &Machine, early: &Path, old: &Value) {
    let path = early.with_extension("rollback");
    let source = fs::read_to_string(early).unwrap();
    let pack: Value = serde_json::from_str(&source).unwrap();
    let generation = &pack[1]["proof"]["generation"];
    let body = source.split_once(",{").unwrap().1;
    let payload = format!("{{{}", body.strip_suffix(']').unwrap()).replacen(
        &format!("\"generation\":{generation}"),
        "\"generation\":9999",
        1,
    );
    let digest = ObjectRef::seal(payload.as_bytes())
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat();
    fs::write(&path, format!("[\"{digest}\",{payload}]")).unwrap();
    mode(&path, 0o600);
    let name = path.to_str().unwrap();
    b.run(&["verify", "--source", name], 0);
    let before = (state(b), read_target(b, old));
    let denied = b.run(&["restore", "--source", name], 1);
    assert!(denied["confirmations"].is_null());
    assert!(before == (state(b), read_target(b, old)));
}

use macaron_adapters::provider::Client;
