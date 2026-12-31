use super::*;

// Use the CLI's live approval. Only the post-approval host launch fails.
pub(super) fn fail_restore(
    m: &Machine,
    args: &[&str],
    root: &Path,
    hide_marker: bool,
    pending: Value,
) {
    use macaron_runtime::restore::{Replica, Restore};
    let q = m.run(args, 1);
    let token = text(&q["confirmations"][0]["id"]);
    let map = args[5..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|a| (a[1], Some(a[2]), a[3]))
        .collect::<Vec<_>>();
    let op = Restore {
        home: &m.home,
        host: &m.host,
        from_default: true,
        map: &map,
        replica: Replica {
            connection: None,
            root,
            snapshot: args[2],
            thread: args[4],
        },
    };
    let dir = m.home.join(".macaron");
    let mut expected = macaron_state(dir.clone(), false);
    let path = expected
        .keys()
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("recent-")
        })
        .unwrap()
        .clone();
    let mut prior: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    prior["latest"] = json!(["restore", false, pending]);
    expected.insert(path, ObjectRef::seal(&serde_json::to_vec(&prior).unwrap()));
    let mut attempts = 0;
    let mut marker = None;
    let report = op.execute::<macaron_adapters::provider::Client<StdioServer>>(
        macaron_adapters::PLATFORM,
        &[(token, "restore")],
        false,
        || {
            attempts += 1;
            if hide_marker {
                let (path, raw) = files(root)
                    .into_iter()
                    .find(|(_, raw)| {
                        serde_json::from_slice::<Value>(raw).is_ok_and(|v| {
                            v["version"]["snapshot"] == args[2] && v["generation"].is_number()
                        })
                    })
                    .unwrap();
                fs::remove_file(&path).unwrap();
                marker = Some((path, raw));
            }
            assert!(StdioServer::spawn(&m.home.join("absent-host"), &m.host).is_err());
            None
        },
    );
    assert_eq!(attempts, 1);
    assert!(report.is_none());
    assert!(expected == macaron_state(dir, false));
    if let Some((path, raw)) = marker {
        fs::write(&path, raw).unwrap();
        mode(&path, 0o600);
    }
}

fn paired_answers() {
    let tmp = Temp(rpc_temp());
    let (b, mut host, p, sync) = Machine::new(&tmp.0.join("pair"));
    let id = scope::add(&mut host, 10, &b.root, &p);
    let args = ["backup", "--project", &sync];
    b.confirm(&args, "mask");
    turn(&mut host, 15, &id, "PAIR_NEXT");
    drop(host);
    let status = || b.run(&["status", "--offline"], 0)["data"].clone();
    let old = status();
    let path = b.home.join(format!(
        ".macaron/recent-{}-{}.json",
        text(&old["device"]),
        text(&old["dataset"])
    ));
    let raw = fs::read(&path).unwrap();
    let head = scope::current(&b);
    assert!(old["lastBackupAt"].is_string());
    let pair = |publish, read, reverse, code| {
        let q = b.run(&args, 1);
        assert_eq!(q["confirmations"][1]["subject"], "offlineRead");
        let mut answers = [answer(&q, 0, publish), answer(&q, 1, read)];
        if reverse {
            answers.reverse();
        }
        b.run(
            &[
                &args[..],
                &["--confirm", &answers[0], "--confirm", &answers[1]],
            ]
            .concat(),
            code,
        )
    };
    for action in ["cancel", "defer"] {
        for read in ["grant", "cancel", "defer"] {
            for reverse in [false, true] {
                let r = pair(action, read, reverse, 1);
                assert_eq!(r["data"]["published"], false);
                for _ in 0..2 {
                    let d = status();
                    assert_eq!(d["lastResult"], old["lastResult"]);
                    assert_eq!(d["lastBackupAt"], old["lastBackupAt"]);
                    assert!(raw == fs::read(&path).unwrap());
                    assert!(head == scope::current(&b));
                }
            }
        }
    }
    let saved = pair("mask", "cancel", true, 0);
    assert_eq!(saved["data"]["published"], true);
    assert_eq!(scope::current(&b).0, head.0 + 1);
    let now = status();
    assert_ne!(now["lastBackupAt"], old["lastBackupAt"]);
    assert!(now["lastBackupAt"].is_string());
    for d in [now.clone(), status()] {
        assert_eq!(d["lastResult"]["operation"], "backup");
        assert_eq!(d["lastResult"]["success"], true);
        assert_eq!(d["lastBackupAt"], now["lastBackupAt"]);
    }
}
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn latest_formal_result_survives_restart() {
    paired_answers();
    let tmp = Temp(rpc_temp());
    let (a, mut host, project, sync) = Machine::new(&tmp.0.join("a"));
    let synced = a.run(&["sync", "--project", &sync], 0);
    let read = || a.run(&["status", "--offline"], 0)["data"].clone();
    let first = read();
    assert!(first["lastSyncAt"].is_string());
    for data in [first.clone(), read()] {
        assert_eq!(data["lastResult"]["operation"], "sync");
        assert_eq!(data["lastResult"]["success"], synced["success"]);
        assert_eq!(data["lastSyncAt"], first["lastSyncAt"]);
    }
    let endpoint = responder();
    let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut host, 3, &id, "MNT_PRIVATE_BODY");
    let backup = ["backup", "--project", &sync, "--redaction", "original"];
    let saved = a.confirm(&backup, "original");
    assert_eq!(saved["results"][0]["threadId"], id);
    let status = || {
        let r = a.run(&["status", "--offline"], 0);
        assert_eq!(r["schemaVersion"], 1);
        assert_eq!(r["success"], true);
        let mut data = r["data"].clone();
        assert!(data["checkedAt"].is_string());
        data.as_object_mut().unwrap().remove("checkedAt");
        data
    };
    let before = status();
    assert_eq!(before["lastResult"]["success"], saved["success"]);
    assert_eq!(before["lastResult"]["operation"], "backup");
    assert!(before["lastBackupAt"].is_string());
    assert_eq!(before, status());
    let dir = a.home.join(".macaron");
    let path = dir.join(format!(
        "recent-{}-{}.json",
        text(&before["device"]),
        text(&before["dataset"])
    ));
    let snap = text(&saved["data"]["snapshotId"]);
    let unrelated = Uuid::new_v4().to_string();
    for (thread, pending) in [(text(&id), json!([id])), (&unrelated, Value::Null)] {
        let state = macaron_state(dir.clone(), false);
        let storage = files(&a.store);
        let native = a.host_threads();
        let failure = a.run(
            &[
                "restore",
                "--snapshot",
                snap,
                "--thread",
                thread,
                "--confirm",
                "invalid=restore",
            ],
            1,
        );
        assert_eq!(failure["success"], false);
        assert!(state == macaron_state(dir.clone(), false));
        assert!(storage == files(&a.store));
        assert_eq!(native, a.host_threads());
        fail_restore(
            &a,
            &["restore", "--snapshot", snap, "--thread", text(&id)],
            &a.store,
            pending.is_null(),
            pending.clone(),
        );
        assert!(storage == files(&a.store));
        assert_eq!(native, a.host_threads());
        let disk = fs::read_to_string(&path).unwrap();
        let record: Value = serde_json::from_str(&disk).unwrap();
        assert_eq!(record["latest"][0], "restore");
        assert_eq!(record["latest"][1], false);
        assert_eq!(record["latest"][2], pending);
        let after = status();
        assert_eq!(after, status());
        assert_eq!(fs::read_to_string(&path).unwrap(), disk);
        assert_eq!(after["lastBackupAt"], before["lastBackupAt"]);
        assert_eq!(after["lastRestoreAt"], Value::Null);
        assert_eq!(after["lastResult"]["success"], false);
        assert_eq!(after["lastSyncAt"], before["lastSyncAt"]);
        assert_eq!(after["lastResult"]["operation"], "restore");
        assert_eq!(after["lastResult"]["pending"], pending);
        for forbidden in [
            unrelated.as_str(),
            snap,
            "MNT_PRIVATE_BODY",
            "invalid",
            a.home.to_str().unwrap(),
        ] {
            assert!(!disk.contains(forbidden) && !after.to_string().contains(forbidden));
        }
    }

    let failed = a.run(&["backup", "--project", &unrelated], 1);
    let original = status();
    assert_eq!(original["lastResult"]["success"], failed["success"]);
    assert_eq!(original["lastResult"]["operation"], "backup");
    assert_eq!(original["lastBackupAt"], before["lastBackupAt"]);
    assert_eq!(original, status());
    turn(&mut host, 4, &id, "MNT_NEXT_BODY");
    assert!(a.run(&backup, 1)["confirmations"].is_array());
    assert_eq!(original, status());

    let config = dir.join("setup.json");
    let bytes = fs::read(&config).unwrap();
    for field in ["device", "dataset"] {
        let mut changed: Value = serde_json::from_slice(&bytes).unwrap();
        changed[field] = json!(Uuid::new_v4());
        fs::write(&config, changed.to_string()).unwrap();
        let other = status();
        assert_eq!(other[field], changed[field]);
        assert!(other["lastResult"].is_null() && other["lastBackupAt"].is_null());
        let wrong = dir.join(format!(
            "recent-{}-{}.json",
            text(&other["device"]),
            text(&other["dataset"])
        ));
        fs::rename(&path, &wrong).unwrap();
        assert_eq!(a.run(&["status"], 1)["success"], false);
        fs::rename(&wrong, &path).unwrap();
        fs::write(&config, &bytes).unwrap();
        assert_eq!(status(), original);
    }
    let failed = a.run(&["sync", "--project", &unrelated], 1);
    let after = status();
    assert_eq!(after["lastResult"]["operation"], "sync");
    assert_eq!(after["lastResult"]["success"], failed["success"]);
    assert_eq!(after["lastSyncAt"], first["lastSyncAt"]);
    assert_eq!(after["lastBackupAt"], before["lastBackupAt"]);
    assert_eq!(after, status());
    let previous = path.with_extension("saved");
    fs::rename(&path, &previous).unwrap();
    fs::create_dir(&path).unwrap();
    let published = a.confirm(&backup, "original");
    assert_eq!(published["success"], true);
    assert_eq!(published["data"]["published"], true);
    assert_eq!(published["results"][0]["threadId"], id);
    assert!(published["summaryWarning"]
        .as_str()
        .unwrap()
        .contains("摘要"));
    assert!(published["data"]["snapshotId"].is_string());
    assert!(files(&a.store)
        .values()
        .any(|bytes| serde_json::from_slice::<Value>(bytes)
            .is_ok_and(|v| v["version"]["snapshot"] == published["data"]["snapshotId"])));
    fs::remove_dir(&path).unwrap();
    fs::rename(previous, path).unwrap();
    assert_eq!(status(), after);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn project_restore_pending() {
    let tmp = Temp(rpc_temp());
    let (a, mut source, p, x) = Machine::new(&tmp.0.join("source"));
    let failed = scope::add(&mut source, 2, &a.root, &p);
    let kept = scope::add(&mut source, 4, &a.root, &p);
    let (q, y, path) = scope::bind(&a, &mut source, 6);
    let second = scope::add(&mut source, 7, &path, &q);
    drop(source);
    a.confirm(&["backup"], "mask");
    let (b, mut host, target, _) = Machine::new(&tmp.0.join("destination"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (_, _, other) = scope::bind(&b, &mut host, 31);
    drop(host);
    let map1 = format!("{x}={}", b.root.display());
    let map2 = format!("{y}={}", other.display());
    let both = ["restore", "--map", &map1, "--map", &map2];
    let saved = b.confirm(&both, "restore");
    let read = || b.run(&["status", "--offline"], 0)["data"].clone();
    let before = read();
    assert_eq!(before["lastResult"]["success"], saved["success"]);
    assert!(before["lastRestoreAt"].is_string());
    let intents = files_for_intent(&b.home);
    let break_seal = |id: &Value| {
        let (path, _) = intents
            .iter()
            .find(|(p, v)| {
                p.extension().is_none()
                    && serde_json::from_slice::<Value>(v).unwrap()["association"][4] == *id
            })
            .unwrap();
        fs::write(path.with_extension("handed"), b"null").unwrap();
    };
    break_seal(&failed);
    let single = ["restore", "--project", &x, "--map", &map1];
    for multi in [false, true] {
        let args = if multi {
            break_seal(&second);
            &both
        } else {
            &single
        };
        let state = || {
            (
                macaron_state(b.home.join(".macaron"), false),
                files(&a.store),
                b.host_threads(),
            )
        };
        let original = state();
        b.run(
            &[args.as_slice(), &["--confirm", "invalid=restore"]].concat(),
            1,
        );
        assert!(original == state());
        let token = answer(&b.run(args, 1), 0, "restore");
        let report = b.run(&[args.as_slice(), &["--confirm", &token]].concat(), 1);
        assert_eq!(report["success"], false);
        let rows = report["results"].as_array().unwrap();
        let members: Vec<_> = if multi {
            assert_eq!(rows.len(), 2);
            rows.iter()
                .flat_map(|r| r["results"].as_array().unwrap())
                .collect()
        } else {
            rows.iter().collect()
        };
        let mut expected = vec![text(&failed)];
        if multi {
            expected.push(text(&second));
        }
        expected.sort();
        assert_eq!(members.len(), expected.len() + 1);
        assert!(members
            .iter()
            .any(|r| r["threadId"] == kept && r["prepared"] == true));
        for id in &expected {
            assert!(members.iter().any(|r| r["threadId"] == *id
                && r["decision"] == "paused"
                && r["prepared"] == false));
        }
        for _ in 0..2 {
            let data = read();
            assert_eq!(data["lastRestoreAt"], before["lastRestoreAt"]);
            let latest = &data["lastResult"];
            assert_eq!(latest["operation"], "restore");
            assert_eq!(latest["success"], report["success"]);
            let mut pending: Vec<_> = latest["pending"]
                .as_array()
                .unwrap()
                .iter()
                .map(text)
                .collect();
            pending.sort();
            assert_eq!(pending, expected);
        }
    }
}
