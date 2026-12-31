use super::*;

pub(super) fn verify_image_transfer() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let raw = STANDARD.decode(png).unwrap();
    let image = a.root.join("allowed.png");
    fs::write(&image, &raw).unwrap();
    mode(&image, 0o600);
    rpc(
        &mut host,
        12,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"SECOND_IMAGE"},{"type":"localImage","path":image}]}),
    );
    wait_turn(&mut host, &id);
    drop(host);
    let published = a.confirm(
        &[
            "backup",
            "--project",
            &sync,
            "--redaction",
            "original",
            "--allow-image",
            image.to_str().unwrap(),
        ],
        "original",
    );
    let snap = &published["data"]["snapshotId"];
    fs::remove_file(image).unwrap();
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    let authorize = || {
        b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    };
    authorize();
    let cmd = ["sync", "--project", &local];
    let targets = || {
        let page = rpc(
            &mut b.start(),
            75,
            "thread/list",
            json!({"projectId":p,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":10}),
        );
        assert!(page["nextCursor"].is_null());
        page["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].clone())
            .collect::<Vec<_>>()
    };
    let path = config(&b).join("identity");
    let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
    let namespace = |m: &Machine| {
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
    let ns = namespace(&b);
    let baselines = || {
        files(&path)
            .values()
            .filter_map(|r| serde_json::from_slice::<Value>(r).ok())
            .filter_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|s| s.starts_with(&ns.baseline()))
                    .map(String::from)
            })
            .collect::<Vec<_>>()
    };
    let rejected = || {
        assert!(targets().is_empty());
        assert!(baselines().is_empty());
        // The intent owns the attachment key. No intent, creation or handoff
        // receipt may exist after a failed authorization or media check.
        for entry in fs::read_dir(config(&b)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            let name = name.to_str().unwrap();
            assert!(
                !name.starts_with("restore-")
                    && !name.ends_with(".created")
                    && !name.ends_with(".handed")
                    && !name.ends_with(".ready")
            );
        }
    };
    let before = files(&a.store);
    let blob = before.iter().find(|(_, v)| **v == raw).unwrap().0;
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let apply = [&cmd[..], &["--confirm", &permit]].concat();
    fs::write(blob, b"broken").unwrap();
    b.run(&apply, 1);
    rejected();
    fs::write(blob, &raw).unwrap();
    b.confirm(&["setup", "--revoke-device", text(&device)], "save");
    b.run(&apply, 1);
    rejected();
    assert!(before == files(&a.store));
    authorize();
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let received = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    let row = &received["results"][0];
    assert_eq!(row["prepared"], true);
    verify_created(&b, row);
    let target = &row["targetThreadId"];
    assert!(baselines().is_empty());
    let read = |m: &Machine, t: &Value| {
        rpc(
            &mut m.start(),
            80,
            "thread/read",
            json!({"threadId":t,"includeTurns":true}),
        )["thread"]
            .clone()
    };
    let original = read(&a, &id);
    assert_eq!(original["turns"].as_array().unwrap().len(), 2);
    let native = read(&b, target);
    assert_eq!(native["projectId"], p);
    assert_eq!(native["turns"], json!([]));
    let permit = answer(&b.run(&cmd, 1), 0, "original");
    fs::write(blob, b"corrupt after handoff").unwrap();
    b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert!(baselines().is_empty());
    fs::write(blob, &raw).unwrap();
    assert!(before == files(&a.store));
    let publish = b.confirm(&cmd, "original");
    assert_eq!(
        publish["data"]["commonVersions"][0]["targetThreadId"],
        *target
    );
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let version = |m: &Machine| {
        let head = store.read_ref(&namespace(m).device_ref()).unwrap();
        assert_eq!(head.version, 1);
        let bytes = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&bytes).key(), head.object);
        serde_json::from_slice::<Value>(&bytes).unwrap()["versions"][0].clone()
    };
    let left = version(&a);
    let right = version(&b);
    assert_eq!(left["snapshot"], *snap);
    // Project offline search excludes original publications. Authorize exact
    // single-thread exports, then query each independently after reopening.
    for (m, version) in [(&a, &left), (&b, &right)] {
        let snapshot = text(&version["snapshot"]);
        let out = tmp.0.join(snapshot);
        m.confirm(
            &[
                "backup",
                "--thread",
                text(&id),
                "--snapshot",
                snapshot,
                "--output",
                out.to_str().unwrap(),
                "--redaction",
                "original",
            ],
            "original",
        );
        let package = macaron_runtime::restore::single::inspect(
            macaron_adapters::PLATFORM,
            &fs::read(out).unwrap(),
        )
        .unwrap();
        let history = package.query(text(&id)).unwrap();
        let records = history["records"].as_array().unwrap();
        let media = &history["resources"];
        assert_eq!(media.as_array().unwrap().len(), 1);
        assert_eq!(media[0]["record"], 2);
        assert_eq!(media[0]["slot"], 0);
        assert_eq!(media[0]["missing"], false);
        assert_eq!(media[0]["url"], format!("data:image/png;base64,{png}"));
        assert_eq!(media[0]["blob"], json!(ObjectRef::seal(&raw)));
        assert_eq!(records.len(), 4);
        for (n, t) in original["turns"].as_array().unwrap().iter().enumerate() {
            let pair = &records[2 * n..2 * n + 2];
            for (i, r) in pair.iter().enumerate() {
                assert_eq!(r["event"]["turnId"], t["id"]);
                assert_eq!(r["event"]["item"]["id"], t["items"][i]["id"]);
            }
            assert_eq!(
                pair[0]["event"]["item"]["content"][0]["text"],
                t["items"][0]["content"][0]["text"]
            );
            assert_eq!(pair[1]["event"]["item"]["text"], t["items"][1]["text"]);
            assert_eq!(pair[0]["assets"].as_array().unwrap().len(), n);
        }
    }
    let names = baselines();
    assert_eq!(names.len(), 1);
    let record = identity.read_ref(&names[0]).unwrap();
    let baseline: Value = serde_json::from_slice(&identity.get(&record.object).unwrap()).unwrap();
    assert_eq!(baseline[1], id);
    assert_eq!(baseline[2], right);
    assert_eq!(baseline[4], json!([left, target]));
    assert_eq!(b.run(&cmd, 0)["data"]["baselineAdvanced"], false);
    verify_created(&b, row);
    assert_eq!(version(&b), right);
    assert!(targets().iter().all(|t| t == target));
    assert_eq!(
        fs::read_dir(config(&b))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "created"))
            .count(),
        1
    );
    assert_eq!(read(&b, target)["turns"], json!([]));
    assert_eq!(identity.read_ref(&names[0]).unwrap().object, record.object);
    assert_eq!(identity.read_ref(&names[0]).unwrap().version, 1);

    // Probe only the outgoing request, never infer model behavior from fixture replies.
    // Disconnect the shared store and restart the official host before resuming.
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    let listed = targets();
    assert!(listed.iter().all(|t| t == target));
    let offline = read(&b, target);
    assert_eq!(offline["id"], *target);
    assert_eq!(offline["projectId"], p);
    assert_eq!(offline["cwd"], json!(b.root));
    assert_eq!(offline["turns"], json!([]));
    verify_created(&b, row);
    let (tx, rx) = std::sync::mpsc::channel();
    let endpoint = observed_fixture(false, Some(tx));
    let mut host = b.start();
    let resumed = rpc(
        &mut host,
        81,
        "thread/resume",
        json!({"threadId":target,"projectId":p,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
    );
    assert_eq!(resumed["thread"]["id"], *target);
    assert_eq!(resumed["thread"]["cwd"], json!(b.root));
    assert_eq!(resumed["thread"]["turns"], json!([]));
    assert_eq!(resumed["thread"]["projectId"], offline["projectId"]);
    let after = targets();
    assert!(after.iter().all(|t| t == target));
    eprintln!(
        "offline listed before={} after={}",
        listed.len(),
        after.len()
    );
    assert_eq!(read(&b, target)["turns"], offline["turns"]);
    turn(&mut host, 82, target, "B_PROBE");
    let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let input = request["input"].as_array().unwrap();
    let messages = input
        .iter()
        .filter(|m| matches!(m["role"].as_str(), Some("user" | "assistant")))
        .collect::<Vec<_>>();
    let start = messages
        .iter()
        .position(|m| m["content"][0]["text"] == "SCOPE_TEST")
        .unwrap();
    let inherited = &messages[start..];
    assert_eq!(inherited.len(), 5);
    for (n, t) in original["turns"].as_array().unwrap().iter().enumerate() {
        let user = inherited[2 * n];
        assert_eq!(user["role"], "user");
        assert_eq!(
            user["content"][0]["text"],
            t["items"][0]["content"][0]["text"]
        );
        assert_eq!(user["content"].as_array().unwrap().len(), n + 1);
        assert_eq!(inherited[2 * n + 1]["role"], "assistant");
        assert_eq!(
            inherited[2 * n + 1]["content"][0]["text"],
            t["items"][1]["text"]
        );
    }
    assert!(inherited[2]["content"][1]["image_url"] == format!("data:image/png;base64,{png}"));
    assert_eq!(request["input"].to_string().matches(png).count(), 1);
    assert_eq!(inherited[4]["content"][0]["text"], "B_PROBE");
}
