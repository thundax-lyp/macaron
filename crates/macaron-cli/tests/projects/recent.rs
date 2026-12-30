use super::*;

#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn latest_formal_result_survives_restart() {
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
        assert_eq!(after["lastResult"]["success"], failure["success"]);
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
