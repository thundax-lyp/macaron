use super::*;
use macaron_app_server::local::model::{Material, Purpose};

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
            Parent::default(),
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
            Parent::default(),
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
                tool.revoke();
                assert!(tool.submit(&permit, first).is_none());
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
            Parent::default(),
            purpose,
            vec![item],
            open(true),
            |_| panic!(),
            |tool, current| {
                assert!(tool.submit(&previous, first).is_none());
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
            Parent::default(),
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
                Parent::default(),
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
