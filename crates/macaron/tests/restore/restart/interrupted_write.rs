use super::*;

pub(super) fn check_interrupted_restore(
    root: &Path,
    args: [&str; 11],
    read: &[&str],
    replica: macaron_runtime::restore::Replica<'_>,
    archive: &std::collections::BTreeMap<PathBuf, Vec<u8>>,
    method: &'static str,
    before_send: bool,
) {
    let (m, host, _, _) =
        Machine::new(&root.join(format!("{}-{before_send}", method.replace('/', "-"))));
    drop(host);
    let mut input = args;
    input[10] = m.root.to_str().unwrap();
    let prompt = m.run(&input, 1);
    let token = text(&prompt["confirmations"][0]["id"]);
    use macaron_runtime::restore::Restore;
    let restore = Restore {
        from_default: false,
        home: &m.home,
        host: &m.host,
        replica,
        map: &[(input[8], Some(input[9]), input[10])],
    };
    let lost = std::rc::Rc::new(std::cell::Cell::new(false));
    let read_id = text(&prompt["confirmations"][1]["id"]);
    let outcome = restore
        .execute(
            macaron_adapters::PLATFORM,
            &[(token, "restore"), (read_id, "grant")],
            false,
            || {
                let concurrent = restore
                    .execute::<macaron_adapters::provider::Client<Lost>>(
                        macaron_adapters::PLATFORM,
                        &[(token, "restore")],
                        false,
                        || panic!("locked operation must not connect"),
                    )
                    .unwrap();
                assert_eq!(concurrent["data"]["frozen"], true);
                let host = StdioServer::spawn(&m.program, &m.host).ok()?;
                Client::connect_restore(Lost {
                    host,
                    method,
                    before: before_send,
                    drop_id: None,
                    observed: lost.clone(),
                })
                .ok()
            },
        )
        .unwrap();
    assert!(lost.get());
    assert_eq!(outcome["data"]["frozen"], true);
    m.run(read, 0);
    let before = || files_for_intent(&m.home);
    let intent = before();
    assert!(!intent.is_empty());
    if method == "thread/attachment/add" {
        check_attachment_retry(&m, &restore, &input, before_send, &prompt, intent);
        assert!(*archive == files(restore.replica.root));
        return;
    }
    let unavailable = root.join("absent-host");
    if method == "thread/start" {
        fs::rename(&m.host, &unavailable).unwrap()
    }
    let stopped = m.run(&input, 1);
    assert_eq!(stopped["data"]["frozen"], true);
    let q = &stopped["confirmations"][0];
    assert_eq!(q["subject"], "offlineRead");
    let revoke = text(&q["id"]);
    let reply = if method == "thread/start" {
        let command = format!("{revoke}=revoke");
        let reply = m.run(&[&input[..], &["--confirm", &command]].concat(), 0);
        fs::rename(unavailable, &m.host).unwrap();
        reply
    } else {
        restore
            .execute::<macaron_adapters::provider::Client<Lost>>(
                macaron_adapters::PLATFORM,
                &[(revoke, "revoke")],
                false,
                || panic!("revoke must not connect"),
            )
            .unwrap()
    };
    assert_eq!(reply["success"], true);
    assert_eq!(reply["data"]["frozen"], true);
    m.run(read, 1);
    assert_eq!(before(), intent);
    let replay = restore
        .execute::<macaron_adapters::provider::Client<Lost>>(
            macaron_adapters::PLATFORM,
            &[(token, "restore"), (read_id, "grant")],
            false,
            || panic!("no replay"),
        )
        .unwrap();
    assert_eq!(replay["data"]["frozen"], true);
    m.run(read, 1);
    let retry = restore
        .execute::<macaron_adapters::provider::Client<Lost>>(
            macaron_adapters::PLATFORM,
            &[(token, "restore")],
            false,
            || panic!("must not reconnect"),
        )
        .unwrap();
    assert_eq!(retry["data"]["frozen"], true);
}

fn check_attachment_retry(
    m: &Machine,
    restore: &macaron_runtime::restore::Restore<'_>,
    input: &[&str],
    before_send: bool,
    prompt: &Value,
    intent: std::collections::BTreeMap<PathBuf, Vec<u8>>,
) {
    let before = || files_for_intent(&m.home);
    let created = intent
        .keys()
        .find(|p| p.extension().is_some_and(|e| e == "created"))
        .unwrap();
    let dest: Value = serde_json::from_slice(&intent[created]).unwrap();
    let mut other = m.start();
    let links = |s: &mut StdioServer, n| {
        rpc(s, n, "thread/attachment/list", json!({"threadId":dest}))["data"]
            .as_array()
            .unwrap()
            .clone()
    };
    let original = links(&mut other, 1);
    assert_eq!(original.len(), usize::from(!before_send));
    let params = json!({"threadId":dest,"includeTurns":true});
    assert_eq!(
        rpc(&mut other, 2, "thread/read", params.clone())["thread"]["turns"],
        json!([])
    );
    if before_send {
        rpc(&mut other, 3, "thread/resume", json!({"threadId":dest}));
        let mut observer = m.start();
        assert_eq!(
            rpc(&mut observer, 1, "thread/read", params.clone())["thread"]["status"]["type"],
            "notLoaded"
        );
        let answer = answer(&m.run(input, 1), 0, "restore");
        let stopped = m.run(&[input, &["--confirm", &answer]].concat(), 1);
        assert_eq!(stopped["data"]["frozen"], true);
        assert_eq!(before(), intent);
        assert!(links(&mut other, 4).is_empty());
    }
    drop(other);
    if before_send {
        let q = m.run(input, 1);
        let mut connections = 0;
        let interrupted = restore
            .execute(
                macaron_adapters::PLATFORM,
                &[(text(&q["confirmations"][0]["id"]), "restore")],
                false,
                || {
                    connections += 1;
                    if connections == 2 {
                        return None;
                    }
                    Client::connect_restore(StdioServer::spawn(&m.program, &m.host).ok()?).ok()
                },
            )
            .unwrap();
        assert_eq!(connections, 2);
        assert_eq!(interrupted["data"]["frozen"], true);
        assert!(before().contains_key(&created.with_extension("handed")));
    }
    let done = m.confirm(input, "restore");
    assert_eq!(done["data"]["targetThreadId"], dest);
    assert_eq!(done["data"]["operationId"], prompt["data"]["operationId"]);
    assert_eq!(done["data"]["listed"], false);
    assert_eq!(done["data"]["association"], "verified");
    assert_eq!(done["data"]["reused"], true);
    let mut probe = m.start();
    let after = links(&mut probe, 1);
    assert_eq!(after.len(), 1);
    if !before_send {
        assert_eq!(after, original)
    }
    let owners = rpc(
        &mut probe,
        2,
        "thread/attachmentOwner/list",
        json!({"attachmentType":after[0]["attachmentType"],"identityKey":after[0]["identityKey"]}),
    );
    assert_eq!(owners["data"], json!([{"threadId":dest,"archived":false}]));
    assert_eq!(
        rpc(&mut probe, 3, "thread/read", params)["thread"]["turns"],
        json!([])
    );
    let final_state = before();
    assert_eq!(final_state.len(), intent.len() + 1);
    assert_eq!(m.confirm(input, "restore")["data"]["targetThreadId"], dest);
    assert_eq!(before(), final_state);
    assert_eq!(links(&mut probe, 4), after);
    if !before_send {
        let other = rpc(
            &mut probe,
            5,
            "thread/start",
            json!({"cwd":m.root,"ephemeral":false}),
        )["thread"]["id"]
            .clone();
        rpc(
            &mut probe,
            6,
            "thread/inject_items",
            json!({"threadId":other,"items":[{"type":"message","role":"user","content":[{"type":"input_text","text":"duplicate owner"}]}]}),
        );
        let a = &after[0];
        rpc(
            &mut probe,
            7,
            "thread/attachment/add",
            json!({"threadId":other,"attachmentType":a["attachmentType"],"identityKey":a["identityKey"],"payload":a["payload"]}),
        );
        let owners = rpc(
            &mut probe,
            8,
            "thread/attachmentOwner/list",
            json!({"attachmentType":a["attachmentType"],"identityKey":a["identityKey"]}),
        );
        assert_eq!(owners["data"].as_array().unwrap().len(), 2);
        let yes = answer(&m.run(input, 1), 0, "restore");
        let retry = m.run(&[input, &["--confirm", &yes]].concat(), 1);
        assert_eq!(retry["data"]["frozen"], true);
        assert_eq!(retry["data"]["prepared"], false);
        let reason = text(&retry["error"]);
        assert!(reason.contains("同一关联键对应多个目标") && reason.contains("已冻结"));
        assert_eq!(before(), final_state);
        assert_eq!(links(&mut probe, 9), after);
        let again = rpc(
            &mut probe,
            10,
            "thread/attachmentOwner/list",
            json!({"attachmentType":a["attachmentType"],"identityKey":a["identityKey"]}),
        );
        assert_eq!(again["data"], owners["data"]);
        let unchanged = rpc(
            &mut probe,
            11,
            "thread/read",
            json!({"threadId":dest,"includeTurns":true}),
        );
        assert_eq!(unchanged["thread"]["turns"], json!([]));
    }
}
