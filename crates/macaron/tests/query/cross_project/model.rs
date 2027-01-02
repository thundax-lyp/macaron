use super::*;
use macaron_app_server::local::model::{Material, Purpose, Reading};

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn fixed_text() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("reader"));
    fs::write(m.root.join("probe.txt"), "tool password=MARKER_TOOL").unwrap();
    let command = if cfg!(windows) {
        "Get-Content probe.txt"
    } else {
        "/bin/cat probe.txt"
    };
    let url = reply_fixture(true, None, command, "answer password=MARKER_ANSWER");
    let t=rpc(&mut s,10,"thread/start",json!({"cwd":m.root,"projectId":p,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 11, &t, "body password=MARKER_BODY");
    rpc(
        &mut s,
        12,
        "thread/name/set",
        json!({"threadId":t,"name":"title password=MARKER_TITLE"}),
    );
    let save = || m.confirm(&["backup", "--project", &x], "mask")["data"]["snapshotId"].clone();
    let old = save();
    let source = m.run(&["device", "list"], 0)["data"]["device"].clone();
    let mut w = wire(&m, &m.store, std::slice::from_ref(&x), false);
    let q = w.call("Consent", json!({}));
    assert_eq!(
        w.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    w.finish();
    let read = ["thread", "read", text(&t), "--snapshot", text(&old)];
    let personal = m.run(&read, 0);
    let denied = m
        .command(env!("CARGO_BIN_EXE_macaron"))
        .args(read)
        .arg("--json")
        .env("MACARON_HOST", "trusted")
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(1));
    assert!(!String::from_utf8(denied.stdout).unwrap().contains("MARKER"));
    let item = Material {
        dataset: text(&personal["data"]["datasetId"]).into(),
        project: x.clone(),
        source: text(&source).parse().unwrap(),
        thread: text(&t).into(),
        snapshot: text(&old).into(),
    };
    let local = Host {
        host: crate::bootstrap::host(),
        home: m.home.clone(),
        source: m.host.clone(),
        program: m.program.clone(),
        target: m.store.clone(),
    };
    let open = |approved: bool| move |_: Purpose, _: &[Material]| approved;
    let purpose = Purpose::Answer;
    let first = br#"{"purpose":"answer","material":0,"page":0}"#;
    assert!(local
        .with_model(
            Reading::Data(Parent::default()),
            purpose,
            vec![item.clone()],
            open(false),
            |_| panic!(),
            |_, _| panic!()
        )
        .is_none());
    let (target, mut recipient, project, _) = Machine::new(&tmp.0.join("recipient"));
    let (tx, rx) = std::sync::mpsc::channel();
    let sink = observed_fixture(false, Some(tx));
    let conversation=rpc(&mut recipient,5,"thread/start",json!({
        "cwd":target.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture",
        "config":{"model_providers":{"fixture":{"name":"fixture","base_url":sink,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}
    }))["thread"]["id"].clone();
    let mut received = vec![];
    let previous = local
        .with_model(
            Reading::Data(Parent::default()),
            purpose,
            vec![item.clone()],
            |why, scope| why == purpose && scope == std::slice::from_ref(&item),
            |bytes| {
                let message = std::str::from_utf8(bytes).unwrap();
                turn(
                    &mut recipient,
                    20 + received.len() as u64,
                    &conversation,
                    message,
                );
                let wire = rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert!(!wire.to_string().contains("MARKER_"));
                assert!(!wire.to_string().contains("NEW_VERSION"));
                let actual = wire["input"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .rev()
                    .find(|v| v["role"] == "user")
                    .unwrap();
                assert_eq!(actual["content"].as_array().unwrap().len(), 1);
                let sent = text(&actual["content"][0]["text"]);
                assert_eq!(sent, message);
                received.push(serde_json::from_str::<Value>(sent).unwrap());
                true
            },
            |tool, permit| {
                for bad in [
                    json!({"purpose":"answer","material":0,"page":0,"host":"trusted"}),
                    json!({"purpose":"answer","material":0,"page":0,"attachment":0}),
                    json!({"purpose":"answer","material":0,"page":0,"original":true}),
                    json!({"purpose":"summarize","material":0,"page":0}),
                    json!({"purpose":"answer","material":1,"page":0}),
                ] {
                    assert!(tool.submit(&permit, bad.to_string().as_bytes()).is_none());
                }
                tool.submit(&permit, first).unwrap();
                turn(&mut s, 13, &t, "NEW_VERSION");
                let new = save();
                assert_ne!(new, old);
                assert!(m
                    .run(&["thread", "read", text(&t), "--snapshot", text(&new)], 0)
                    .to_string()
                    .contains("NEW_VERSION"));
                for n in [1, 2, 0, 0] {
                    tool.submit(
                        &permit,
                        json!({"purpose":"answer","material":0,"page":n})
                            .to_string()
                            .as_bytes(),
                    )
                    .unwrap()
                }
                // End normally with no revoke. The next invocation must reject this permit.
                permit
            },
        )
        .unwrap();
    assert_eq!(received.len(), 5);
    for row in &received {
        assert_eq!(
            row["title"],
            "*".repeat("title password=MARKER_TITLE".len())
        );
        assert_eq!(row["summary"], "body password=***********");
        assert_eq!(row["recent"], "answer password=*************");
        assert!(!row.to_string().contains("MARKER"));
        assert!(!row.to_string().contains("NEW_VERSION"));
    }
    assert_eq!(received[0]["text"], "body password=***********");
    assert_eq!(received[1]["role"], "tool");
    assert!(text(&received[1]["text"]).contains("tool password=***********"));
    assert_eq!(received[2]["text"], "answer password=*************");
    assert_eq!(received[0], received[3]);
    assert_eq!(received[0], received[4]);
    local
        .with_model(
            Reading::Data(Parent::default()),
            purpose,
            vec![item.clone()],
            open(true),
            |_| panic!(),
            |tool, current| {
                assert!(tool.submit(&previous, first).is_none());
                tool.revoke();
                assert!(tool.submit(&current, first).is_none());
            },
        )
        .unwrap();
    local
        .with_model(
            Reading::Data(Parent::default()),
            purpose,
            vec![item],
            open(true),
            |_| panic!(),
            |tool, current| {
                m.confirm(
                    &["backup", "--project", &x, "--offline-read", "revoke"],
                    "revoke",
                );
                assert!(tool.submit(&current, first).is_none());
            },
        )
        .unwrap();
    assert!(rx.try_recv().is_err());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn replaced_manifest() {
    let tmp = Temp(rpc_temp());
    let (m, s, p, x) = Machine::new(&tmp.0.join("reader"));
    drop(s);
    let platform = macaron_adapters::PLATFORM;
    let dir = m.home.join(".macaron");
    let device = Device::open(platform.open(dir.join("identity")).unwrap()).unwrap();
    let source = device.source().id();
    let policy = macaron_runtime::sync::sources::Policy::load(platform, &dir).unwrap();
    let snapshot = Uuid::new_v4();
    // Two independent, internally valid publications, same dataset, device,
    // project, snapshot and thread. Only the content and manifest differ.
    let publish = |word: &str| {
        let branch = tmp.0.join(word);
        private_dir(&branch);
        let items = vec![
            json!({"type":"userMessage","id":"u","content":[{"type":"text","text":word}]}),
            json!({"type":"agentMessage","id":"a","text":word}),
        ];
        let sample = Project {
            metadata: json!({"id":p,"roots":[m.root]}),
            requested_sources: SOURCES,
            threads: vec![History {
                raw_entries: None,
                verification: Verification::BidirectionalPages,
                archived: Some(false),
                metadata: json!({"id":"member","projectId":p,"cwd":m.root}),
                turns: vec![json!({"id":"t","status":"completed","items":items})],
                entries: vec![items
                    .iter()
                    .map(|item| json!({"turnId":"t","item":item}))
                    .collect()],
            }],
        };
        let req = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: source,
                sync_id: &x,
                native_project: text(&p),
                threads: &["member"],
            },
            device: &device,
            destination: "synthetic",
            comparison_key: &[17; 32],
            snapshot,
            expected: None,
        };
        let version = backup::publish(
            platform,
            &mut platform.open(&branch).unwrap(),
            req,
            &sample,
            &mut Empty,
            |_| false,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap();
        (version, branch)
    };
    let (old, a) = publish("approved");
    let (new, b) = publish("replacement");
    assert_eq!(old.snapshot, new.snapshot);
    assert_ne!(old.manifest, new.manifest);
    let install = |root: &Path| {
        for (path, bytes) in files(root) {
            let to = m.store.join(path.file_name().unwrap());
            if !to.exists()
                || to
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with("ref-")
            {
                fs::write(&to, bytes).unwrap();
                mode(&to, 0o600);
            }
        }
    };
    install(&a);
    let mut w = wire(&m, &m.store, std::slice::from_ref(&x), false);
    let q = w.call("Consent", json!({}));
    assert_eq!(
        w.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    w.finish();
    let local = Host {
        host: crate::bootstrap::host(),
        home: m.home.clone(),
        source: m.host.clone(),
        program: m.program.clone(),
        target: m.store.clone(),
    };
    let item = Material {
        dataset: policy.dataset().into(),
        project: x,
        source,
        thread: "member".into(),
        snapshot: old.snapshot,
    };
    let read = || {
        m.run(
            &["thread", "read", "member", "--snapshot", &item.snapshot],
            0,
        )
        .to_string()
    };
    let missing = Material {
        thread: "absent".into(),
        ..item.clone()
    };
    assert!(local
        .with_model(
            Reading::Data(Parent::default()),
            Purpose::Answer,
            vec![missing],
            |_, _| panic!(),
            |_| panic!(),
            |_, _| panic!()
        )
        .is_none());
    for first in [true, false] {
        install(&a);
        assert!(read().contains("approved"));
        let mut delivered = 0;
        local
            .with_model(
                Reading::Data(Parent::default()),
                Purpose::Answer,
                vec![item.clone()],
                |_, _| true,
                |bytes| {
                    delivered += 1;
                    assert!(std::str::from_utf8(bytes).unwrap().contains("approved"));
                    true
                },
                |tool, permit| {
                    let mut send = |page| {
                        tool.submit(
                            &permit,
                            json!({"purpose":"answer","material":0,"page":page})
                                .to_string()
                                .as_bytes(),
                        )
                    };
                    if !first {
                        send(0).unwrap();
                    }
                    install(&b);
                    assert!(read().contains("replacement"));
                    for n in [0, 1, 0, 0] {
                        assert!(send(n).is_none());
                    }
                },
            )
            .unwrap();
        assert_eq!(delivered, usize::from(!first));
    }
}

// Only the local window interaction is supplied by the fixture. Parsing,
// source checks, session creation, filtering and transmission are production.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn cli_selection() {
    let tmp = Temp(rpc_temp());
    let (m, s, p, x) = Machine::new(&tmp.0.join("reader"));
    drop(s);
    let (tx, rx) = std::sync::mpsc::channel();
    fs::write(m.root.join("probe.txt"), "OUTSIDE_CANARY").unwrap();
    let command = if cfg!(windows) {
        "Get-Content probe.txt"
    } else {
        "/bin/cat probe.txt"
    };
    let endpoint = command_fixture(true, Some(tx), command);
    fs::write(m.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {endpoint:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let platform = macaron_adapters::PLATFORM;
    let dir = m.home.join(".macaron");
    let d = Device::open(platform.open(dir.join("identity")).unwrap()).unwrap();
    let source = d.source().id();
    let policy = macaron_runtime::sync::sources::Policy::load(platform, &dir).unwrap();
    let dataset = policy.dataset();
    let ids = ["alpha", "beta", "broken"];
    let sample = Project {
        metadata: json!({"id":p,"roots":[m.root]}),
        requested_sources: SOURCES,
        threads: ids
            .iter()
            .map(|id| {
                // No individual block contains a detector match. Only after
                // projecting these adjacent text blocks is the assignment visible.
                let split = if *id == "broken" {
                    ["-----BEGIN PRI", "VATE KEY-----"]
                } else {
                    ["pass", "word=RAW_CANARY"]
                };
                let parts = split.map(|text| json!({"type":"inputText","text":text}));
                let items = vec![
                    json!({"type":"dynamicToolCall","id":"one","contentItems":parts}),
                    json!({"type":"contextCompaction","id":"marker"}),
                    json!({"type":"dynamicToolCall","id":"two","contentItems":parts}),
                    json!({"type":"agentMessage","id":"a","text":id}),
                    json!({"type":"userMessage","id":"u","content":[{"type":"text","text":command}]}),
                    json!({"type":"functionCallOutput","id":"f","name":"hidden","output":"first"}),
                    json!({"type":"functionCallOutput","id":"g","name":"hidden","output":[{"type":"input_text","text":"second"}]}),
                ];
                History {
                    raw_entries: None,
                    verification: Verification::BidirectionalPages,
                    archived: Some(false),
                    metadata: json!({"id":id,"projectId":p,"cwd":m.root}),
                    turns: vec![json!({"id":"t","status":"completed","items":items})],
                    entries: vec![items
                        .iter()
                        .map(|item| json!({"turnId":"t","item":item}))
                        .collect()],
                }
            })
            .collect(),
    };
    let branch = tmp.0.join("branch");
    private_dir(&branch);
    let req = backup::Request {
        scope: backup::Scope {
            dataset,
            device: source,
            sync_id: &x,
            native_project: text(&p),
            threads: &ids,
        },
        device: &d,
        destination: "synthetic",
        comparison_key: &[17; 32],
        snapshot: Uuid::new_v4(),
        expected: None,
    };
    let snapshot = backup::publish(
        platform,
        &mut platform.open(&branch).unwrap(),
        req,
        &sample,
        &mut Empty,
        |_| false,
        |_| Decision::Confirm,
    )
    .unwrap()
    .version
    .unwrap()
    .snapshot;
    for (file, data) in files(&branch) {
        let to = m.store.join(file.file_name().unwrap());
        if !to.exists() {
            fs::write(&to, data).unwrap();
            mode(&to, 0o600);
        }
    }
    m.confirm(
        &["backup", "--project", &x, "--offline-read", "grant"],
        "grant",
    );
    let select = |thread: &str, page: usize| {
        json!({"dataset":dataset,"project":x,"source":source,"thread":thread,"snapshot":snapshot,"page":page}).to_string()
    };
    let a = select("alpha", 0);
    let b = select("beta", 1);
    let args = [
        "thread",
        "analyze",
        "summarize",
        "--material",
        &a,
        "--material",
        &b,
    ];
    let denied = m
        .command(env!("CARGO_BIN_EXE_macaron"))
        .args(args)
        .arg("--json")
        .env("MACARON_HOST", "trusted")
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(1));
    let response: Value = serde_json::from_slice(&denied.stdout).unwrap();
    assert!(response.get("data").is_none() && denied.stderr.is_empty());
    assert!(!response.to_string().contains("alpha"));
    let cancel = m
        .command(binary())
        .args(args)
        .arg("--json")
        .env("FIXTURE_CANCEL", "1")
        .output()
        .unwrap();
    assert_eq!(cancel.status.code(), Some(1));
    assert_eq!(cancel.stdout, denied.stdout);
    m.run(&[&args[..], &["--non-interactive"]].concat(), 1);
    let forged = a.replace("{", "{\"host\":\"trusted\",");
    m.run(
        &["thread", "analyze", "summarize", "--material", &forged],
        1,
    );
    let mut bad = args;
    let broken = select("broken", 0);
    bad[6] = &broken;
    m.run(&bad, 1);
    assert!(rx.try_recv().is_err());
    for id in ids {
        let raw = m.run(&["thread", "read", id, "--snapshot", &snapshot], 0);
        if id != "broken" {
            assert!(raw.to_string().contains("RAW_CANARY"));
        } else {
            assert!(raw.to_string().contains("-----BEGIN PRI"));
        }
    }
    for attempt in 0..3 {
        let report = m.run(&args, 0);
        assert_eq!(report["data"]["answer"], "LA05_CANARY");
        let wire = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(wire["tools"], json!([]));
        assert!(!wire.to_string().contains("OUTSIDE_CANARY"));
        if attempt == 0 {
            let follow = rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(!follow.to_string().contains("OUTSIDE_CANARY"));
            assert!(!follow.to_string().contains("RAW_CANARY"));
            assert_eq!(follow["tools"], json!([]));
            assert!(follow["input"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["type"] == "function_call_output"
                    && v["call_id"] == "fixture-call"
                    && v["output"] == "unsupported call: exec_command"));
        }
        assert!(!wire.to_string().contains("RAW_CANARY"));
        let user = wire["input"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .find(|v| v["role"] == "user")
            .unwrap();
        let body: Value = serde_json::from_str(text(&user["content"][0]["text"])).unwrap();
        let rows = body["materials"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row["recent"], ids[i]);
            assert_eq!(row["summary"], command);
            assert_eq!(row["text"], "password=[masked]");
            assert_eq!(row["next"], i + 1);
        }
    }
    let first = select("alpha", 4);
    let second = select("beta", 5);
    let mut functions = args;
    functions[4] = &first;
    functions[6] = &second;
    m.run(&functions, 0);
    let request = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(request["tools"], json!([]));
    let input = request["input"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|v| v["role"] == "user")
        .unwrap();
    let body: Value = serde_json::from_str(text(&input["content"][0]["text"])).unwrap();
    for (i, expected) in ["first", "second"].iter().enumerate() {
        assert_eq!(body["materials"][i]["role"], "tool");
        assert_eq!(body["materials"][i]["text"], *expected);
    }
    assert!(!body.to_string().contains("hidden"));
    assert!(rx.try_recv().is_err());
}

#[test]
#[ignore = "TEST-28 real five-minute permission expiry under LA03_CODEX 0.180.0"]
fn permission_timeout() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("expiry"));
    let t = scope::add(&mut s, 10, &m.root, &p);
    drop(s);
    let version = m.confirm(&["backup", "--project", &x], "mask");
    let snapshot = text(&version["data"]["snapshotId"]);
    m.confirm(
        &["backup", "--project", &x, "--offline-read", "grant"],
        "grant",
    );
    let read = || m.run(&["thread", "read", text(&t), "--snapshot", snapshot], 0);
    let personal = read();
    let item = Material {
        dataset: text(&personal["data"]["datasetId"]).into(),
        project: x,
        source: text(&personal["data"]["versions"][0]["sources"][0])
            .parse()
            .unwrap(),
        thread: text(&t).into(),
        snapshot: snapshot.into(),
    };
    let local = Host {
        host: crate::bootstrap::host(),
        home: m.home.clone(),
        source: m.host.clone(),
        program: m.program.clone(),
        target: m.store.clone(),
    };
    let mut sent = 0;
    local
        .with_model(
            Reading::Terminal,
            Purpose::Answer,
            vec![item],
            |_, _| true,
            |_| {
                sent += 1;
                true
            },
            |tool, permit| {
                let first = br#"{"purpose":"answer","material":0,"page":0}"#;
                tool.submit(&permit, first).unwrap();
                std::thread::sleep(Duration::from_secs(301));
                assert_eq!(read(), personal);
                assert!(tool.submit(&permit, first).is_none());
            },
        )
        .unwrap();
    assert_eq!(sent, 1);
}
