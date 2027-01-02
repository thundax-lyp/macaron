use super::*;

fn rename_title(m: &Machine, id: &Value, name: &str) {
    rpc(
        &mut m.start(),
        31,
        "thread/name/set",
        json!({"threadId":id,"name":name}),
    );
}

fn read_title_thread(m: &Machine, id: &Value) -> Value {
    let t = rpc(
        &mut m.start(),
        32,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(t["thread"]["id"], *id);
    assert!(!m.host_threads().contains(&(true, text(id).into())));
    t["thread"].clone()
}

fn check_title_race(dst: &Machine, did: &Value, sync: &str, rows: &[CommonRow], before: &Value) {
    use macaron_adapters::provider::{Client, StdioServer, Transport};
    use std::io;
    struct Reject(StdioServer);
    impl Transport for Reject {
        fn local_capture(&self) -> bool {
            true
        }
        fn send(&mut self, frame: Value) -> io::Result<()> {
            if frame["method"] == "thread/name/set" {
                return Err(io::Error::other("synthetic write failure"));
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
    for race in [false, true] {
        let request = macaron_runtime::sync::relationship::Request {
            home: &dst.home,
            source: &dst.host,
            project: Some(sync),
            second: None,
            run_id: None,
            recover_thread: None,
            from: None,
            channel: "cli",
            binding: None,
        };
        let result = macaron_runtime::sync::Sync::execute(
            request.open(macaron_adapters::PLATFORM).unwrap(),
            macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            None,
            &[],
            |write| {
                if write && race {
                    rename_title(dst, did, "RACE");
                }
                let server = Reject(StdioServer::spawn(&dst.program, &dst.host).ok()?);
                if write {
                    Client::connect_restore(server).ok()
                } else {
                    Client::connect_capture(server).ok()
                }
            },
        )
        .unwrap();
        assert_eq!(
            result["data"]["reason"],
            if race {
                "titleChanged"
            } else {
                "titleReceiptUnknown"
            }
        );
        assert!(rows == common_rows(dst));
        let actual = read_title_thread(dst, did);
        assert_eq!(
            actual["name"],
            if race { json!("RACE") } else { Value::Null }
        );
        assert!(actual["turns"] == before["turns"]);
    }
}

pub(super) fn incremental(case: &str) {
    #[track_caller]
    fn publish_sync(m: &Machine, cmd: &[&str]) {
        let q = m.run(cmd, 1);
        assert!(
            q["confirmations"][0]["id"].is_string(),
            "publish {:?} {:?} {:?}",
            q["error"],
            q["data"]["reason"],
            q["data"]["paused"].as_array().map(Vec::len)
        );
        let token = answer(&q, 0, "original");
        m.run(&[cmd, &["--confirm", &token]].concat(), 0);
    }
    let tmp = Temp(rpc_temp());
    let (a, mut host, ap, left) = Machine::new(&tmp.0.join("a"));
    let mut first = scope::add(&mut host, 10, &a.root, &ap);
    let pair = case.starts_with("title_pair");
    let mut sibling = (pair || matches!(case, "pending" | "mixed" | "remote_name" | "local_name"))
        .then(|| scope::add(&mut host, 20, &a.root, &ap));
    if pair {
        let y = sibling.as_mut().unwrap();
        if (text(&first) < text(y)) != case.ends_with("first") {
            std::mem::swap(&mut first, y);
        }
    }
    drop(host);
    let ac = ["sync", "--project", &left];
    publish_sync(&a, &ac);
    let (b, host, bp, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let right = join(&b, &a.store, &bp);
    let bc = ["sync", "--project", &right];
    let allow = |m: &Machine, peer: &Machine| {
        m.confirm(
            &["setup", "--authorize-device", text(&list(peer)["device"])],
            "save",
        );
    };
    fn received<'a>(r: &'a Value, id: &Value) -> &'a Value {
        let rows = r["results"].as_array().unwrap();
        rows.iter().find(|x| x["threadId"] == *id).unwrap()
    }
    let receive_id = |m: &Machine, cmd: &[&str], id: &Value| {
        let token = answer(&m.run(cmd, 1), 0, "restore");
        let r = m.run(&[cmd, &["--confirm", &token]].concat(), 1);
        let row = received(&r, id);
        assert_eq!(
            row["prepared"], true,
            "{:?} {:?}",
            r["error"], row["reason"]
        );
        verify_created(m, row);
        row["targetThreadId"].clone()
    };
    let receive = |m: &Machine, cmd: &[&str]| receive_id(m, cmd, &first);
    let append = |m: &Machine, p: &Value, id: &Value, msg: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        let endpoint = observed_fixture(false, Some(tx));
        let mut s = m.start();
        let resumed = rpc(
            &mut s,
            2,
            "thread/resume",
            json!({"threadId":id,"cwd":m.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        assert_eq!(resumed["thread"]["id"], *id);
        turn(&mut s, 3, id, msg);
        if matches!(msg, "HISTORY_PROBE" | "RETURN_PROBE") {
            let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let users = request["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["role"] == "user")
                .filter_map(|m| m["content"][0]["text"].as_str())
                .filter(|s| {
                    matches!(
                        *s,
                        "SCOPE_TEST" | "TITLE_MORE" | "HISTORY_PROBE" | "RETURN_PROBE"
                    )
                })
                .collect::<Vec<_>>();
            let expected = ["SCOPE_TEST", "TITLE_MORE", "HISTORY_PROBE", "RETURN_PROBE"];
            assert_eq!(users, expected[..if msg == "RETURN_PROBE" { 4 } else { 3 }]);
        }
        if case == "roundtrip" && matches!(msg, "A_TWO" | "B_PROBE") {
            let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let messages = request["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| matches!(v["role"].as_str(), Some("user" | "assistant")))
                .collect::<Vec<_>>();
            let start = messages
                .iter()
                .position(|v| v["content"][0]["text"] == "SCOPE_TEST")
                .unwrap();
            let history = &messages[start..];
            let expected = ["SCOPE_TEST", "B_ONE", "A_TWO", "B_PROBE"];
            let n = if msg == "A_TWO" { 3 } else { 4 };
            assert_eq!(history.len(), 2 * n - 1);
            for (index, item) in history.iter().enumerate() {
                if index % 2 == 0 {
                    assert_eq!(item["role"], "user");
                    assert_eq!(item["content"][0]["text"], expected[index / 2]);
                } else {
                    assert_eq!(item["role"], "assistant");
                }
            }
        }
    };
    allow(&b, &a);
    b.confirm(&["init", "--project", &right], "initialize");
    let added = std::cell::OnceCell::new();
    let unchanged = std::cell::RefCell::new(None::<Vec<Value>>);
    let inspect = |m: &Machine, project: &Value, sync: &str, expected: &[&str]| {
        use macaron_runtime::{
            backup::Scope, redaction, repository, segments::Source, storage::ObjectStore,
        };
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let policy = Policy::load(macaron_adapters::PLATFORM, &config(m)).unwrap();
        let scope = Scope {
            dataset: policy.dataset(),
            device: policy.device(),
            sync_id: sync,
            native_project: text(project),
            threads: &[text(&first)],
        };
        let versions = repository::versions(&store, &scope).unwrap();
        let v = versions.last().unwrap();
        let bytes = store.get(&v.manifest.key()).unwrap();
        assert!(ObjectRef::seal(&bytes) == v.manifest);
        let manifest: Value = serde_json::from_slice(&bytes).unwrap();
        let members = manifest["members"].as_array().unwrap();
        let companion = sibling.as_ref().or_else(|| added.get());
        assert_eq!(members.len(), if companion.is_some() { 2 } else { 1 });
        let member = members.iter().find(|x| x["thread"] == first).unwrap();
        let events = |id: &Value| {
            let row = members.iter().find(|x| x["thread"] == *id).unwrap();
            let receipt = serde_json::from_value(row["receipt"].clone()).unwrap();
            let source = Source {
                thread: text(id).into(),
                revision: v.snapshot.clone(),
                snapshot: v.snapshot.clone(),
            };
            let copy = redaction::reopen(&store, &receipt, &source).unwrap();
            copy.native_candidate()
                .unwrap()
                .iter()
                .map(|r| r.event.clone())
                .collect::<Vec<_>>()
        };
        if let Some(other) = companion {
            let events = events(other);
            if case == "batch" {
                let users = events
                    .iter()
                    .filter(|e| e["item"]["type"] == "userMessage")
                    .map(|e| text(&e["item"]["content"][0]["text"]))
                    .collect::<Vec<_>>();
                assert!(users == ["SCOPE_TEST"] || users == ["SCOPE_TEST", "Y_MORE"]);
            }
            let mut saved = unchanged.borrow_mut();
            let extra = events
                .iter()
                .filter(|e| e["item"]["content"][0]["text"] == "Y_MORE")
                .count();
            if matches!(case, "mixed" | "batch") && extra > 0 {
                assert_eq!(extra, 1);
                let prior = saved.as_ref().unwrap();
                if (project == &bp) == (case == "mixed") {
                    assert!(prior == &events)
                }
                assert!(events.starts_with(prior));
                *saved = Some(events);
            } else {
                assert!(
                    !events.is_empty() && *saved.get_or_insert_with(|| events.clone()) == events
                );
            }
        }
        if case == "continuous" && project == &ap && expected.len() >= 3 {
            let turns = member["info"]["turns"].as_array().unwrap();
            let origin = &turns[1]["inherited"];
            assert_eq!(origin["device"], list(&b)["device"]);
            assert_eq!(origin["snapshot"], turns[2]["inherited"]["snapshot"]);
            let b_policy = Policy::load(macaron_adapters::PLATFORM, &config(&b)).unwrap();
            let bs = Scope {
                dataset: b_policy.dataset(),
                device: b_policy.device(),
                sync_id: &right,
                native_project: text(&bp),
                threads: &[text(&first)],
            };
            assert_eq!(
                origin["snapshot"],
                repository::versions(&store, &bs)
                    .unwrap()
                    .last()
                    .unwrap()
                    .snapshot
            );
        }
        let records = events(&first);
        let users = records
            .iter()
            .filter(|e| e["item"]["type"] == "userMessage")
            .map(|e| text(&e["item"]["content"][0]["text"]))
            .collect::<Vec<_>>();
        assert!(users == expected);
        records
    };
    let targets_and_receipts = |m: &Machine| {
        // thread/list may omit empty targets. Include every creation receipt.
        let receipts = fs::read_dir(config(m))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "created"))
            .map(|path| {
                let id: String = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                (path, Uuid::parse_str(&id).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        (m.host_threads(), receipts)
    };
    let refused = |r: &Value| {
        assert!(r["data"]["targetThreadId"].is_null());
        assert!(r["results"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|x| x["prepared"] != true && x["targetThreadId"].is_null()));
    };
    let retry = |m: &Machine, cmd: &[&str]| {
        let before = files(&a.store);
        let refs = files(&config(m).join("identity"));
        let targets = targets_and_receipts(m);
        let r = m.run(cmd, 0);
        let status = m.run(&["status", "--offline"], 0);
        let last = &status["data"]["lastResult"];
        assert_eq!(last["operation"], "sync");
        assert_eq!(last["success"], true);
        assert!(status["data"]["lastSyncAt"].is_string());
        assert!(targets == targets_and_receipts(m));
        assert_eq!(r["data"]["baselineAdvanced"], false);
        assert!(before == files(&a.store) && refs == files(&config(m).join("identity")));
    };
    let prefix = inspect(&a, &ap, &left, &["SCOPE_TEST"]);
    let b1 = receive(&b, &bc);
    publish_sync(&b, &bc);

    allow(&a, &b);
    a.confirm(&["init", "--project", &left], "initialize");

    let targets = || (targets_and_receipts(&a), targets_and_receipts(&b));
    let state = || (files(&a.store), targets());
    let partial = |m: &Machine, cmd: &[&str], id: &Value| {
        let time = m.run(&["status", "--offline"], 0)["data"]["lastSyncAt"].clone();
        assert!(time.is_string());
        let r = m.run(cmd, 1);
        assert_eq!(r["data"]["baselineAdvanced"], true);
        assert_eq!(r["data"]["paused"], json!([id]));
        check_pending(m, &r, &time, json!([id]));
        r
    };
    if matches!(case, "remote_name" | "local_name") {
        let y = sibling.as_ref().unwrap();
        let y_target = common_rows(&b)
            .into_iter()
            .find(|r| r.2["thread"] == *y)
            .unwrap()
            .2["handoff"][1]
            .clone();
        let (path, old, ..) = common_rows(&a)
            .into_iter()
            .find(|r| r.2["thread"] == first)
            .unwrap();
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let saved = common_rows(&a);
        let remote = case == "remote_name";
        let (source, native) = if remote {
            receive(&b, &bc);
            (&b, &y_target)
        } else {
            (&a, y)
        };
        rpc(
            &mut source.start(),
            60,
            "thread/name/set",
            json!({"threadId":native,"name":"Y_NAME"}),
        );
        if remote {
            publish_sync(&b, &bc);
        }
        fs::write(path, old).unwrap();
        let read = |m: &Machine, id: &Value| {
            rpc(
                &mut m.start(),
                61,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            )["thread"]
                .clone()
        };
        let before = [read(&a, y), read(&b, &y_target)];
        let original = state();
        let report = partial(&a, &ac, y);
        assert_eq!(
            report["data"]["commonVersions"].as_array().unwrap().len(),
            1
        );
        assert_eq!(report["data"]["commonVersions"][0]["threadId"], first);
        assert!(common_rows(&a) == saved && state() == original);
        assert!([read(&a, y), read(&b, &y_target)] == before);
        if remote {
            assert_eq!(a.run(&ac, 1)["data"]["reason"], "titleVerified");
        }
        publish_sync(&a, &ac);
        assert_eq!(read(&a, y)["name"], "Y_NAME");
        assert!(read(&a, y)["turns"] == before[0]["turns"]);
        retry(&a, &ac);
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]).starts_with(&prefix));
        return;
    }
    if pair {
        let y = sibling.as_ref().unwrap();
        let by = baseline_for(&b, y).1["handoff"][1].clone();
        let run = |q: &Value, choice: &str| {
            a.run(
                &[&ac[..], &["--confirm", &answer(q, 0, choice)]].concat(),
                1,
            )
        };
        rename_title(&b, &b1, "X_REMOTE");
        publish_sync(&b, &bc);
        rename_title(&a, &first, "X_LOCAL");
        append(&a, &ap, &first, "X_MORE");
        let stale = a.run(&ac, 1);
        assert_eq!(stale["data"]["reason"], "titleConflict");
        rename_title(&b, &by, "Y_REMOTE");
        publish_sync(&b, &bc);
        let peer = common_rows(&b);
        let x0 = baseline_for(&a, &first);
        let y0 = baseline_for(&a, y);
        let read = || {
            [
                read_title_thread(&a, &first),
                read_title_thread(&a, y),
                read_title_thread(&b, &b1),
                read_title_thread(&b, &by),
            ]
        };
        let before = read();
        let original = state();
        for choice in ["titleRemote", "titleHistory"] {
            run(&stale, choice);
            assert!(
                state() == original && x0 == baseline_for(&a, &first) && y0 == baseline_for(&a, y)
            );
            assert_eq!(read()[1]["name"], before[1]["name"]);
        }
        let updated = a.run(&ac, 1);
        assert_eq!(updated["data"]["reason"], "titleVerified");
        assert!(x0 == baseline_for(&a, &first));
        let y1 = baseline_for(&a, y);
        assert_only_field_changed(&y0.1, &y1.1, "title");
        let verify = || {
            for ((thread, old), name) in read()
                .iter()
                .zip(&before)
                .zip(["X_LOCAL", "Y_REMOTE", "X_REMOTE", "Y_REMOTE"])
            {
                assert_eq!(thread["name"], name);
                for key in ["cwd", "projectId", "turns"] {
                    assert!(thread[key] == old[key]);
                }
            }
            assert!(peer == common_rows(&b));
        };
        verify();
        let q = a.run(&ac, 1);
        assert_eq!(q["confirmations"][0]["subject"], first);
        let approval = run(&q, "titleHistory");
        assert!(approval["confirmations"][0]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["value"] == "original"));
        assert!(state() == original && x0 == baseline_for(&a, &first) && y1 == baseline_for(&a, y));
        assert_eq!(run(&approval, "original")["data"]["reason"], "titlePending");
        let saved = (state(), common_rows(&a));
        run(&approval, "original");
        run(&q, "titleRemote");
        assert!(saved == (state(), common_rows(&a)));
        assert_eq!(x0.1["title"], baseline_for(&a, &first).1["title"]);
        assert_eq!(y1.1["title"], baseline_for(&a, y).1["title"]);
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "X_MORE"]).starts_with(&prefix));
        verify();
        return;
    }
    if case.starts_with("title_") {
        let reverse = case.contains("right");
        let (src, sc, sid, dst, dc, did, project, sync) = if reverse {
            (&b, &bc, &b1, &a, &ac, &first, &ap, &left)
        } else {
            (&a, &ac, &first, &b, &bc, &b1, &bp, &right)
        };
        let more = case.ends_with("append");
        let window = case.contains("window");
        if more && !window {
            append(dst, project, did, "TITLE_MORE");
        }
        let before = read_title_thread(dst, did);
        rename_title(src, sid, "NEW_TITLE");
        publish_sync(src, sc);
        let rows = common_rows(dst);
        let original = targets();
        if case == "title_evidence" {
            // A missing adoption checkpoint in the synthetic Macaron baseline,
            // while both current originals and native identities remain verifiable.
            let (_, raw, mut row, generation) = rows[0].clone();
            let head: Value = serde_json::from_slice(&raw).unwrap();
            let mut pending = common_rows(src)[0].2["publication"].clone();
            pending["snapshot"] = json!(Uuid::new_v4());
            row["title"]["pending"] = pending;
            let inject = |row, generation| {
                let mut identity = macaron_adapters::PLATFORM
                    .open(config(dst).join("identity"))
                    .unwrap();
                let base: macaron_core::sync::baseline::Baseline =
                    serde_json::from_value(row).unwrap();
                let encoded = identity.baseline_bytes(&base).unwrap();
                identity
                    .commit_record(text(&head["name"]), Some(generation), &encoded)
                    .unwrap()
            };
            rename_title(dst, did, "LOCAL_UNKNOWN");
            let mut foreign = row.clone();
            foreign["title"]["pending"]["device"] = json!(Uuid::new_v4());
            let generation = inject(foreign, generation);
            let blocked = common_rows(dst);
            let denied = dst.run(dc, 1);
            assert_eq!(denied["data"]["reason"], "titleUnknown");
            assert!(denied["confirmations"].as_array().is_none_or(Vec::is_empty));
            assert!(blocked == common_rows(dst));
            assert_eq!(read_title_thread(dst, did)["name"], "LOCAL_UNKNOWN");
            inject(row, generation);
            let prior = common_rows(dst);
            let q = dst.run(dc, 1);
            assert_eq!(q["data"]["reason"], "titleEvidenceRequired");
            assert_eq!(q["data"]["paused"], json!([first]));
            assert_eq!(q["confirmations"][0]["subject"], first);
            let decide = |q: &Value, v: &str| {
                dst.run(&[&dc[..], &["--confirm", &answer(q, 0, v)]].concat(), 1)
            };
            assert_eq!(decide(&q, "defer")["data"]["reason"], "titleDeferred");
            assert_eq!(decide(&q, "titleRemote")["data"]["reason"], "titleChanged");
            assert!(common_rows(dst) == prior);
            assert_eq!(read_title_thread(dst, did)["name"], "LOCAL_UNKNOWN");
            let r = decide(&dst.run(dc, 1), "titleRemote");
            assert_eq!(r["data"]["reason"], "titleVerified");
            assert_only_field_changed(&prior[0].2, &common_rows(dst)[0].2, "title");
            let after = read_title_thread(dst, did);
            assert_eq!(after["name"], "NEW_TITLE");
            assert!(after["turns"] == before["turns"]);
            assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
            return;
        }
        if case.starts_with("title_conflict") {
            rename_title(dst, did, "OTHER");
            for _ in 0..2 {
                assert_eq!(dst.run(dc, 1)["data"]["reason"], "titleConflict");
                assert!(rows == common_rows(dst));
                assert_eq!(read_title_thread(dst, did)["name"], "OTHER");
                assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
            }
            let q = dst.run(dc, 1);
            let decide = |q: &Value, v: &str| {
                dst.run(&[&dc[..], &["--confirm", &answer(q, 0, v)]].concat(), 1)
            };
            let options = q["confirmations"][0]["options"].as_array().unwrap();
            assert_eq!(options.len(), if more { 4 } else { 3 });
            for (o, label) in options.iter().zip(["原活动会话", "来源会话"]) {
                assert!(text(&o["label"]).contains(label));
            }
            assert_eq!(decide(&q, "defer")["data"]["reason"], "titleDeferred");
            assert_eq!(decide(&q, "titleRemote")["data"]["reason"], "titleChanged");
            if case.contains("history") {
                let prior = common_rows(src);
                let stored = files(&a.store);
                let next = dst.run(dc, 1);
                let approval = decide(&next, "titleHistory");
                assert_eq!(approval["data"]["published"], false);
                assert!(approval["confirmations"][0]["options"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|o| o["value"] == "original"));
                assert!(stored == files(&a.store) && rows == common_rows(dst));
                let r = decide(&approval, "original");
                assert_eq!(r["data"]["reason"], "titlePending", "{:?}", r["error"]);
                assert_eq!(r["data"]["paused"], json!([first]));
                let advanced = common_rows(dst);
                assert_eq!(advanced[0].2["title"], rows[0].2["title"]);
                assert_ne!(advanced[0].2["publication"], rows[0].2["publication"]);
                let published = files(&a.store);
                decide(&approval, "original");
                assert!(advanced == common_rows(dst) && published == files(&a.store));
                assert!(
                    inspect(dst, project, sync, &["SCOPE_TEST", "TITLE_MORE"]).starts_with(&prefix)
                );
                let successor = receive(src, sc);
                let after = targets();
                for _ in 0..2 {
                    let paused = src.run(sc, 1);
                    assert!(paused["confirmations"][0]["options"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|o| o["value"] == "titleRemote"));
                    assert!(
                        after == targets()
                            && prior == common_rows(src)
                            && advanced == common_rows(dst)
                    );
                    assert_eq!(read_title_thread(dst, did)["name"], "OTHER");
                    assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
                }
                append(
                    src,
                    if reverse { &bp } else { &ap },
                    &successor,
                    "HISTORY_PROBE",
                );
                rename_title(src, &successor, "THIRD");
                let reply = |q: &Value, v: &str| {
                    src.run(&[&sc[..], &["--confirm", &answer(q, 0, v)]].concat(), 1)
                };
                let approval = reply(&src.run(sc, 1), "titleHistory");
                let result = reply(&approval, "original");
                assert_eq!(
                    result["data"]["reason"], "titlePending",
                    "{:?}",
                    result["error"]
                );
                let sent = common_rows(src);
                assert_eq!(sent[0].2["title"], prior[0].2["title"]);
                assert_eq!(sent[0].2["handoff"][1], successor);
                assert_eq!(sent[0].2["deferred_titles"], json!([sid]));
                let saved = files(&a.store);
                reply(&approval, "original");
                assert!(sent == common_rows(src) && saved == files(&a.store));
                let q = src.run(sc, 1);
                let options = q["confirmations"][0]["options"].as_array().unwrap();
                assert!(text(&options[0]["label"]).contains(text(sid)));
                assert!(text(&options[2]["label"]).contains(text(&successor)));
                assert_eq!(reply(&q, "defer")["data"]["reason"], "titleDeferred");
                let returned = receive(dst, dc);
                let fresh = targets();
                for _ in 0..2 {
                    dst.run(dc, 1);
                    assert!(
                        fresh == targets()
                            && sent == common_rows(src)
                            && advanced == common_rows(dst)
                    );
                    assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
                    assert_eq!(read_title_thread(src, &successor)["name"], "THIRD");
                    assert_eq!(read_title_thread(dst, did)["name"], "OTHER");
                }
                append(dst, project, &returned, "RETURN_PROBE");
                assert_eq!(
                    reply(&src.run(sc, 1), "titleLocal")["data"]["reason"],
                    "titleVerified"
                );
                assert_eq!(read_title_thread(src, &successor)["name"], "NEW_TITLE");
                assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
                assert_eq!(read_title_thread(dst, did)["name"], "OTHER");
                assert_eq!(common_rows(src)[0].2["deferred_titles"], json!([]));
                return;
            }
            let stale = dst.run(dc, 1);
            rename_title(dst, did, "LOCAL_NEXT");
            assert_eq!(
                decide(&stale, "titleRemote")["data"]["reason"],
                "titleChanged"
            );
            assert!(rows == common_rows(dst));
            assert_eq!(read_title_thread(dst, did)["name"], "LOCAL_NEXT");
            let latest = dst.run(dc, 1);
            let (choice, expected) = if reverse {
                ("titleLocal", "LOCAL_NEXT")
            } else {
                ("titleRemote", "NEW_TITLE")
            };
            let r = decide(&latest, choice);
            assert_eq!(r["data"]["reason"], "titleVerified");
            let after = common_rows(dst);
            assert_only_field_changed(&rows[0].2, &after[0].2, "title");
            decide(&latest, choice);
            assert!(after == common_rows(dst));
            let actual = read_title_thread(dst, did);
            assert_eq!(actual["name"], expected);
            assert!(actual["turns"] == before["turns"]);
            assert_eq!(actual["cwd"], before["cwd"]);
            assert_eq!(read_title_thread(src, sid)["name"], "NEW_TITLE");
            assert!(original == targets());
            publish_sync(dst, dc);
            if more {
                assert!(
                    inspect(dst, project, sync, &["SCOPE_TEST", "TITLE_MORE"]).starts_with(&prefix)
                );
            }
            return;
        }
        if case == "title_race" {
            check_title_race(dst, did, sync, &rows, &before);
            return;
        }
        let outcome = dst.run(dc, 1);
        assert_eq!(outcome["data"]["reason"], "titleVerified");
        assert_eq!(outcome["data"]["titleBaselineAdvanced"], true);
        let saved = common_rows(dst);
        assert_only_field_changed(&rows[0].2, &saved[0].2, "title");
        assert_ne!(saved[0].2["title"], rows[0].2["title"]);
        let after = read_title_thread(dst, did);
        assert_eq!(after["name"], "NEW_TITLE");
        assert!(after["turns"] == before["turns"]);
        publish_sync(dst, dc);
        retry(dst, dc);
        assert!(original == targets());
        assert_eq!(read_title_thread(dst, did)["name"], "NEW_TITLE");
        if matches!(case, "title_left" | "title_right") {
            coordinated(dst);
        }
        if window {
            src.run(sc, 0);
            assert_eq!(
                common_rows(src)[0].2["title"],
                common_rows(dst)[0].2["title"]
            );
            append(dst, project, did, "TITLE_MORE");
            publish_sync(dst, dc);
        }
        let expected = if more {
            vec!["SCOPE_TEST", "TITLE_MORE"]
        } else {
            vec!["SCOPE_TEST"]
        };
        assert!(inspect(dst, project, sync, &expected).starts_with(&prefix));
        assert_ne!(common_rows(dst)[0].2["title"], rows[0].2["title"]);
        if more {
            let successor = receive(src, sc);
            let start = common_rows(src);
            assert_eq!(src.run(sc, 1)["data"]["reason"], "titleVerified");
            let next = read_title_thread(src, &successor);
            assert_eq!(next["name"], "NEW_TITLE");
            if window {
                let active = read_title_thread(src, sid);
                let peer = read_title_thread(dst, did);
                let pending = common_rows(src);
                let proof = &pending[0].2["receipt"];
                assert_eq!(proof["source"], common_rows(dst)[0].2["publication"]);
                assert_eq!(proof["target"], successor);
                assert_eq!(proof["key"], start[0].2["title"]["key"]);
                assert_only_field_changed(&start[0].2, &pending[0].2, "receipt");
                let snapshot = targets();
                rename_title(src, sid, "SECOND_TITLE");
                if reverse {
                    rename_title(src, &successor, "INDEPENDENT");
                }
                for _ in 0..if reverse { 2 } else { 1 } {
                    let r = src.run(sc, 1);
                    assert_eq!(
                        r["data"]["reason"],
                        if reverse {
                            "titleChanged"
                        } else {
                            "titleVerified"
                        }
                    );
                    let old = read_title_thread(src, sid);
                    let current = read_title_thread(src, &successor);
                    let remote = read_title_thread(dst, did);
                    assert_eq!(old["name"], "SECOND_TITLE");
                    assert_eq!(
                        current["name"],
                        if reverse {
                            "INDEPENDENT"
                        } else {
                            "SECOND_TITLE"
                        }
                    );
                    assert_eq!(remote["name"], "NEW_TITLE");
                    assert!(
                        active["turns"] == old["turns"]
                            && next["turns"] == current["turns"]
                            && peer["turns"] == remote["turns"]
                    );
                    assert!(snapshot == targets());
                    assert_eq!(common_rows(src)[0].2["title"], start[0].2["title"]);
                }
                if reverse {
                    assert!(pending == common_rows(src));
                    let decide = |q: &Value, v: &str| {
                        src.run(&[&sc[..], &["--confirm", &answer(q, 0, v)]].concat(), 1)
                    };
                    let q = src.run(sc, 1);
                    let options = q["confirmations"][0]["options"].as_array().unwrap();
                    assert_eq!(options.len(), 4);
                    assert!(text(&options[0]["label"]).contains(text(sid)));
                    assert!(text(&options[2]["label"]).contains(text(&successor)));
                    for name in ["SECOND_TITLE", "NEW_TITLE", "INDEPENDENT"] {
                        assert!(!q.to_string().contains(name));
                    }
                    for (o, label) in options.iter().zip(["原活动会话", "来源会话", "后继会话"])
                    {
                        assert!(text(&o["label"]).contains(label));
                    }
                    assert_eq!(decide(&q, "defer")["data"]["reason"], "titleDeferred");
                    let stale = src.run(sc, 1);
                    rename_title(src, &successor, "NEXT");
                    assert_eq!(
                        decide(&stale, "titleRemote")["data"]["reason"],
                        "titleChanged"
                    );
                    assert_eq!(read_title_thread(src, &successor)["name"], "NEXT");
                    assert!(pending == common_rows(src));
                    let (choice, expected) = if case.contains("local") {
                        ("titleLocal", "SECOND_TITLE")
                    } else if case.contains("remote") {
                        ("titleRemote", "NEW_TITLE")
                    } else {
                        ("titleTarget", "NEXT")
                    };
                    let latest = src.run(sc, 1);
                    let r = decide(&latest, choice);
                    assert_eq!(r["data"]["reason"], "titleVerified");
                    assert_ne!(r["data"]["titleBaselineAdvanced"], true);
                    let saved = common_rows(src);
                    assert_only_field_changed(&pending[0].2, &saved[0].2, "receipt");
                    decide(&latest, choice);
                    assert!(saved == common_rows(src));
                    let current = read_title_thread(src, &successor);
                    let old = read_title_thread(src, sid);
                    let remote = read_title_thread(dst, did);
                    assert_eq!(current["name"], expected);
                    assert_eq!(old["name"], "SECOND_TITLE");
                    assert_eq!(remote["name"], "NEW_TITLE");
                    assert!(
                        current["turns"] == next["turns"]
                            && old["turns"] == active["turns"]
                            && remote["turns"] == peer["turns"]
                    );
                    assert_eq!(current["cwd"], next["cwd"]);
                    assert!(snapshot == targets());
                    publish_sync(src, sc);
                    let published = common_rows(src);
                    assert_eq!(published[0].2["handoff"][1], successor);
                    assert!(published[0].2["receipt"].is_null());
                    assert_eq!(
                        published[0].2["title"]["pending"].is_null(),
                        choice == "titleRemote"
                    );
                    assert_eq!(read_title_thread(src, &successor)["name"], expected);
                    return;
                }
                let changed = common_rows(src);
                assert_eq!(changed[0].2["receipt"]["source"], proof["source"]);
                assert_eq!(changed[0].2["receipt"]["target"], proof["target"]);
                assert_ne!(changed[0].2["receipt"]["key"], proof["key"]);
            }
            publish_sync(src, sc);
            retry(src, sc);
            if window {
                let saved = common_rows(src);
                assert_eq!(saved[0].2.get("receipt"), Some(&Value::Null));
                assert_eq!(saved[0].2["handoff"][1], successor);
                assert_eq!(saved[0].2["title"]["key"], start[0].2["title"]["key"]);
                assert_eq!(read_title_thread(src, &successor)["name"], "SECOND_TITLE");
                assert_eq!(dst.run(dc, 1)["data"]["reason"], "titleVerified");
                assert_eq!(read_title_thread(dst, did)["name"], "SECOND_TITLE");
                publish_sync(dst, dc);
                src.run(sc, 0);
                assert_eq!(
                    common_rows(src)[0].2["title"],
                    common_rows(dst)[0].2["title"]
                );
                assert_ne!(
                    common_rows(src)[0].2["title"]["key"],
                    start[0].2["title"]["key"]
                );
                retry(src, sc);
                assert!(inspect(dst, project, sync, &expected).starts_with(&prefix));
            }
            assert!(
                inspect(src, if reverse { &bp } else { &ap }, sc[2], &expected)
                    .starts_with(&prefix)
            );
        } else {
            // The first sender has not yet seen acknowledgement of NEW_TITLE.
            rename_title(dst, did, "RETURN_TITLE");
            publish_sync(dst, dc);
            assert_eq!(src.run(sc, 1)["data"]["reason"], "titleVerified");
            assert_eq!(read_title_thread(src, sid)["name"], "RETURN_TITLE");
            publish_sync(src, sc);
            retry(src, sc);
        }
        return;
    }
    if matches!(case, "pending" | "mixed") {
        let refs = |m: &Machine| {
            let rows = common_rows(m);
            assert_eq!(rows.len(), 2);
            rows
        };
        let record = |m: &Machine| {
            refs(m)
                .into_iter()
                .find(|x| x.2["thread"] == first)
                .unwrap()
                .2
        };
        let recover = |m: &Machine, cmd: &[&str]| {
            let old = refs(m);
            publish_sync(m, cmd);
            let new = refs(m);
            let repair = || {
                if cmd == bc {
                    partial(m, cmd, &first)
                } else {
                    m.run(cmd, 0)
                }
            };
            let before = state();
            for (path, bytes, row, _) in &old {
                fs::write(path, bytes).unwrap();
                let r = repair();
                assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 1);
                assert!(refs(m) == new);
                if cmd == ac && row["thread"] == first {
                    let y = sibling.as_ref().unwrap();
                    let args = json!({"threadId":y});
                    rpc(&mut a.start(), 60, "thread/archive", args.clone());
                    fs::write(path, bytes).unwrap();
                    let archived = state();
                    partial(m, cmd, y);
                    assert!(refs(m) == new && archived == state());
                    rpc(&mut a.start(), 61, "thread/unarchive", args);
                }
            }
            for (path, bytes, ..) in old {
                assert!(fs::read(&path).unwrap() != bytes);
                fs::write(path, bytes).unwrap();
            }
            let r = repair();
            assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
            assert!(refs(m) == new && before == state());
        };
        append(&a, &ap, &first, "A_MORE");
        recover(&a, &ac);
        let a2 = record(&a)["publication"].clone();
        let two = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        assert!(two.starts_with(&prefix));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        if case == "mixed" {
            append(&b, &bp, &b2, "B_ONE");
            let other = sibling.as_ref().unwrap();
            append(&a, &ap, other, "Y_MORE");
            publish_sync(&a, &ac);
            assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]) == two);
            receive_id(&b, &bc, other);
            let ids = b.host_threads();
            publish_sync(&b, &bc);
            assert_eq!(record(&b)["handoff"], json!([a2, b2]));
            assert_eq!(record(&b)["offset"], 2);
            let expected = ["SCOPE_TEST", "A_MORE", "B_ONE"];
            let full = inspect(&b, &bp, &right, &expected);
            assert!(full.starts_with(&two) && ids == b.host_threads());
            receive(&a, &ac);
            publish_sync(&a, &ac);
            let ids = targets();
            retry(&a, &ac);
            retry(&b, &bc);
            assert!(ids == targets() && inspect(&a, &ap, &left, &expected) == full);
            return;
        }
        append(&a, &ap, &first, "A_THREE");
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "A_MORE", "A_THREE"];
        let full = inspect(&a, &ap, &left, &expected);
        assert!(full.starts_with(&two));
        let ids = b.host_threads();
        recover(&b, &bc);
        assert_eq!(record(&b)["handoff"], json!([a2, b2]));
        assert!(
            ids == b.host_threads() && inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE"]) == two
        );
        let b3 = receive(&b, &bc);
        assert_ne!(b3, b2);
        publish_sync(&b, &bc);
        assert_eq!(
            record(&b)["handoff"],
            json!([record(&a)["publication"], b3])
        );
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(ids == targets() && inspect(&b, &bp, &right, &expected) == full);
        return;
    }
    let interrupt = |m: &Machine, cmd: &[&str]| {
        let (file, old, ..) = common_rows(m).pop().unwrap();
        publish_sync(m, cmd);
        let current = fs::read(&file).unwrap();
        assert!(current != old);
        fs::write(&file, &old).unwrap();
        let before = state();
        assert_eq!(m.run(cmd, 0)["data"]["baselineAdvanced"], true);
        assert!(before == state() && fs::read(&file).unwrap() == current);
        (file, old, current)
    };
    if matches!(
        case,
        "batch" | "batch_missing_prior" | "partial" | "missing_echo" | "source_changed"
    ) {
        let (file, old, ..) = common_rows(&a).pop().unwrap();
        append(&a, &ap, &first, "A_MORE");
        let other = scope::add(&mut a.start(), 10, &a.root, &ap);
        added.set(other.clone()).unwrap();
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "A_MORE"];
        let two = inspect(&a, &ap, &left, &expected);
        assert!(two.starts_with(&prefix));
        let rows = common_rows(&a);
        assert_eq!(rows.len(), 2);
        let y = rows.iter().find(|x| x.2["thread"] == other).unwrap();
        let x = rows.iter().find(|x| x.2["thread"] == first).unwrap();
        assert!(x.2["publication"] == y.2["publication"] && y.2["handoff"].is_null());
        if matches!(case, "partial" | "missing_echo" | "source_changed") {
            fs::remove_file(&y.0).unwrap();
            let args = json!({"threadId":other});
            let delete = || rpc(&mut a.start(), 42, "thread/delete", args.clone());
            if case == "partial" {
                fs::write(&file, &old).unwrap();
                delete();
                let before = state();
                let r = partial(&a, &ac, &other);
                assert_eq!(r["data"]["commonVersions"][0]["threadId"], first);
                assert!(common_rows(&a) == [x.clone()] && before == state());
            }
            receive_id(&b, &bc, &other);
            publish_sync(&b, &bc);
            assert!(inspect(&b, &bp, &right, &expected) == two);
            if case != "partial" {
                delete();
            }
            let before = targets();
            let refs = common_rows(&a);
            let store = files(&a.store);
            let preview = a.run(&ac, 1);
            assert_eq!(preview["data"]["recoverThreadId"], other);
            assert_eq!(preview["data"]["paused"], json!([other]));
            assert!(before == targets() && refs == common_rows(&a) && store == files(&a.store));
            let token = answer(&preview, 0, "restore");
            let confirm = [&ac[..], &["--confirm", &token]].concat();
            if case == "source_changed" {
                let rows = common_rows(&b);
                let x = rows.iter().find(|x| x.2["thread"] == first).unwrap();
                append(&b, &bp, &x.2["handoff"][1], "B_ONE");
                publish_sync(&b, &bc);
                let store = files(&a.store);
                refused(&a.run(&confirm, 1));
                assert!(
                    before.0 == targets().0 && refs == common_rows(&a) && store == files(&a.store)
                );
                return;
            }
            let result = a.run(&confirm, 1);
            let row = received(&result, &other);
            assert_eq!(row["prepared"], true);
            verify_created(&a, row);
            assert_eq!(created_count(&a), 1);
            refused(&a.run(&confirm, 1));
            publish_sync(&a, &ac);
            let repaired = common_rows(&a);
            assert_eq!(repaired.len(), 2);
            for id in [&first, &other] {
                assert_eq!(repaired.iter().filter(|x| x.2["thread"] == *id).count(), 1);
            }
            assert!(repaired
                .iter()
                .any(|x| x.2["thread"] == other && x.2["handoff"][1] == row["targetThreadId"]));
            retry(&a, &ac);
            retry(&b, &bc);
            assert_eq!(created_count(&a), 1);
            assert!(
                inspect(&a, &ap, &left, &expected) == two
                    && inspect(&b, &bp, &right, &expected) == two
            );
            return;
        }
        if case == "batch_missing_prior" {
            append(&a, &ap, &first, "A_THREE");
            publish_sync(&a, &ac);
            fs::write(&file, &x.1).unwrap();
            fs::remove_file(&y.0).unwrap();
            let refs = common_rows(&a);
            let before = state();
            for _ in 0..2 {
                let r = a.run(&ac, 1);
                assert_eq!(r["data"]["reason"], "noCommonVersion");
                assert_eq!(r["data"]["baselineAdvanced"], false);
                assert!(common_rows(&a) == refs && before == state());
            }
            return;
        }
        fs::write(&file, &old).unwrap();
        fs::remove_file(&y.0).unwrap();
        let before = state();
        let r = a.run(&ac, 0);
        assert!(common_rows(&a) == rows);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
        assert!(before == state());
        fs::remove_file(&y.0).unwrap();
        let r = a.run(&ac, 0);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 1);
        assert_eq!(r["data"]["commonVersions"][0]["threadId"], other);
        assert!(common_rows(&a) == rows && before == state());
        let target = receive_id(&b, &bc, &other);
        publish_sync(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        append(&b, &bp, &target, "Y_MORE");
        publish_sync(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        // Replay the interruption with the peer already ahead on Y.
        fs::write(&file, old).unwrap();
        fs::remove_file(&y.0).unwrap();
        let before = state();
        let r = partial(&a, &ac, &other);
        assert_eq!(r["data"]["commonVersions"].as_array().unwrap().len(), 2);
        assert!(common_rows(&a) == rows && before == state());
        let next = receive_id(&a, &ac, &other);
        publish_sync(&a, &ac);
        let refs = common_rows(&a);
        assert_eq!(refs.len(), 2);
        assert!(refs
            .iter()
            .any(|x| x.2["thread"] == other && x.2["handoff"][1] == next));
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(targets() == ids && inspect(&a, &ap, &left, &expected) == two);
        assert!(inspect(&b, &bp, &right, &expected) == two);
        return;
    }
    if matches!(case, "new_local" | "new_local_changed" | "new_peer") {
        append(&a, &ap, &first, "A_MORE");
        let (file, old, current) = interrupt(&a, &ac);
        fs::write(&file, old).unwrap();
        let mut expected = vec!["SCOPE_TEST", "A_MORE"];
        let mut full = inspect(&a, &ap, &left, &expected);
        assert!(full.starts_with(&prefix));
        let peer = case == "new_peer";
        let other = if peer {
            receive(&b, &bc);
            scope::add(&mut b.start(), 10, &b.root, &bp)
        } else {
            scope::add(&mut a.start(), 10, &a.root, &ap)
        };
        added.set(other.clone()).unwrap();
        if peer {
            publish_sync(&b, &bc);
            assert!(inspect(&b, &bp, &right, &expected) == full);
        }
        if case == "new_local_changed" {
            rpc(
                &mut a.start(),
                31,
                "thread/name/set",
                json!({"threadId":first,"name":"LOCAL_NAME"}),
            );
            let refs = common_rows(&a);
            let before = state();
            for _ in 0..2 {
                let r = a.run(&ac, 1);
                assert_eq!(r["data"]["baselineAdvanced"], false);
                assert!(common_rows(&a) == refs && before == state());
            }
            return;
        }
        let before = state();
        let r = partial(&a, &ac, &other);
        assert_eq!(r["data"]["commonVersions"][0]["threadId"], first);
        assert!(before == state() && fs::read(file).unwrap() == current);
        assert_eq!(common_rows(&a).len(), 1);
        let (m, cmd) = if peer {
            (&a, &ac)
        } else {
            append(&a, &ap, &first, "A_THREE");
            publish_sync(&a, &ac);
            expected.push("A_THREE");
            let latest = inspect(&a, &ap, &left, &expected);
            assert!(latest.starts_with(&full));
            full = latest;
            (&b, &bc)
        };
        let count = created_count(m);
        let target = receive_id(m, cmd, &other);
        publish_sync(m, cmd);
        let rows = common_rows(m);
        assert_eq!(rows.len(), 2);
        assert!(rows
            .iter()
            .any(|x| x.2["thread"] == other && x.2["handoff"][1] == target));
        let ids = targets();
        retry(&a, &ac);
        retry(&b, &bc);
        if peer {
            assert_eq!(created_count(m), count + 1);
        }
        assert!(
            ids == targets()
                && inspect(&a, &ap, &left, &expected) == full
                && inspect(&b, &bp, &right, &expected) == full
        );
        return;
    }
    if case == "busy_auto" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let before = state();
        let mut writer = b.start();
        rpc(
            &mut writer,
            1,
            "thread/resume",
            json!({"threadId":b1,"projectId":bp,"cwd":b.root}),
        );
        let auto = b.run(&[&bc[..], &["--non-interactive"]].concat(), 1);
        refused(&auto);
        assert!(auto["data"]["pending"].is_array());
        assert_eq!(received(&auto, &first)["pendingApply"], true);
        let permit = answer(&b.run(&bc, 1), 0, "restore");
        let blocked = b.run(&[&bc[..], &["--confirm", &permit]].concat(), 1);
        refused(&blocked);
        assert_eq!(
            received(&blocked, &first)["pendingApply"],
            true,
            "{} {}",
            blocked["error"],
            received(&blocked, &first)["error"]
        );
        assert!(before == state());
        drop(writer);
        assert!(before == state());
        let next = receive(&b, &bc);
        assert_ne!(next, b1);
        publish_sync(&b, &bc);
        inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE"]);
        retry(&b, &bc);
        retry(&b, &bc);
        append(&b, &bp, &next, "B_ONE");
        publish_sync(&b, &bc);
        let records = inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE", "B_ONE"]);
        let last = &records.last().unwrap()["turnId"];
        assert!(last.is_string());
        let stable = files(&a.store);
        let check = |code| {
            let result = b.run(&[&bc[..], &["--non-interactive"]].concat(), code);
            let cutoff = result["data"]["cutoffs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["threadId"] == next)
                .unwrap();
            assert_eq!(cutoff["saved"]["turnCount"], 1);
            assert_eq!(cutoff["saved"]["turnId"], *last);
            assert!(cutoff["candidate"].is_null());
            assert_eq!(cutoff["unstableTail"], code == 1);
            assert!(stable == files(&a.store));
        };
        check(0);
        let (mut writer, release) = active_turn(&b, &bp, &next);
        check(1);
        release.send(()).unwrap();
        wait_turn(&mut writer, &next);
        return;
    }
    if case == "target" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let two = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        append(&b, &bp, &b2, "B_ONE");
        publish_sync(&b, &bc);
        retry(&b, &bc);
        let three = inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE", "B_ONE"]);
        assert!(two.starts_with(&prefix) && three.starts_with(&two));
        let a3 = receive(&a, &ac);
        append(&a, &ap, &a3, "A_TWO");
        publish_sync(&a, &ac);
        retry(&a, &ac);
        for (m, id, count) in [(&a, &a3, 3), (&b, &b2, 2)] {
            let row = common_rows(m).pop().unwrap().2;
            assert_eq!(row["handoff"][1], *id);
            assert_eq!(row["offset"], count);
        }
        let expected = ["SCOPE_TEST", "A_MORE", "B_ONE", "A_TWO"];
        let four = inspect(&a, &ap, &left, &expected);
        assert!(four.starts_with(&three));
        let b4 = receive(&b, &bc);
        assert_ne!(b2, b4);
        publish_sync(&b, &bc);
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(inspect(&b, &bp, &right, &expected) == four);
        coordinated(&a);
        coordinated(&b);
        return;
    }
    if case == "fork" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        let b2 = receive(&b, &bc);
        append(&b, &bp, &b2, "B_ONE");
        append(&a, &ap, &first, "A_THREE");
        publish_sync(&a, &ac);
        let refs = files(&a.store);
        let common = files(&config(&b).join("identity"));
        let ids = targets_and_receipts(&b);
        for _ in 0..2 {
            let denied = b.run(&bc, 1);
            assert!(denied["confirmations"].is_null());
            refused(&denied);
            let rows = recount(&b);
            assert_eq!(rows.len(), 1);
            assert!(rows.contains_key(text(&first)));
            assert!(
                refs == files(&a.store)
                    && common == files(&config(&b).join("identity"))
                    && ids == targets_and_receipts(&b)
            );
        }
        assert!(inspect(&b, &bp, &right, &["SCOPE_TEST"]) == prefix);
        return;
    }
    if case == "behind" {
        append(&a, &ap, &first, "A_MORE");
        publish_sync(&a, &ac);
        retry(&a, &ac);
        let updated = inspect(&a, &ap, &left, &["SCOPE_TEST", "A_MORE"]);
        assert!(updated.starts_with(&prefix));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        publish_sync(&b, &bc);
        retry(&b, &bc);
        retry(&a, &ac);
        assert!(inspect(&b, &bp, &right, &["SCOPE_TEST", "A_MORE"]) == updated);
        return;
    }
    append(&b, &bp, &b1, "B_ONE");

    publish_sync(&b, &bc);
    let second = inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE"]);
    assert!(second.starts_with(&prefix));
    if case == "stale" {
        let old = answer(&a.run(&ac, 1), 0, "restore");
        append(&b, &bp, &b1, "SOURCE_CHANGED");
        publish_sync(&b, &bc);
        let reject = |token: &str| {
            let before = files(&a.store);
            let state = macaron_state(config(&a), false);
            let ids = targets_and_receipts(&a);
            let r = a.run(&[&ac[..], &["--confirm", token]].concat(), 1);
            refused(&r);
            assert!(
                before == files(&a.store)
                    && state == macaron_state(config(&a), false)
                    && ids == targets_and_receipts(&a)
            );
        };
        reject(&old);
        let latest = answer(&a.run(&ac, 1), 0, "restore");
        assert_ne!(latest, old);
        let reference = common_rows(&a).pop().unwrap().0;
        let aside = tmp.0.join("missing");
        fs::rename(&reference, &aside).unwrap();
        reject(&latest);
        fs::rename(aside, &reference).unwrap();
        append(&a, &ap, &first, "LOCAL_CHANGED");
        reject(&latest);
        let conflict = a.run(&ac, 1);
        assert!(conflict["confirmations"].is_null());
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST"]) == prefix);
        return;
    }
    if case == "continuous" {
        append(&b, &bp, &b1, "B_TWO");
        publish_sync(&b, &bc);
        retry(&b, &bc);
        let full = inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE", "B_TWO"]);
        assert!(full.starts_with(&second));
        let a2 = receive(&a, &ac);
        let created = verify_created(&a, &json!({"targetThreadId":a2}));
        let handed = created.with_extension("handed");
        let ready = created.with_extension("ready");

        let targets = targets_and_receipts(&a);
        fs::remove_file(&handed).unwrap();
        let lost = tmp.0.join("lost-ready");
        fs::rename(&ready, &lost).unwrap();
        let denied = a.run(&ac, 1);
        assert!(denied["confirmations"].is_null());
        refused(&denied);
        assert!(targets == targets_and_receipts(&a) && !handed.exists());
        fs::rename(lost, &ready).unwrap();
        let reused = receive(&a, &ac);
        assert_eq!(reused, a2);
        assert!(targets == targets_and_receipts(&a) && handed.exists());
        publish_sync(&a, &ac);
        retry(&a, &ac);
        retry(&b, &bc);
        assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE", "B_TWO"]) == full);
        append(&a, &ap, &a2, "A_TWO");
        publish_sync(&a, &ac);
        let expected = ["SCOPE_TEST", "B_ONE", "B_TWO", "A_TWO"];
        let latest = inspect(&a, &ap, &left, &expected);
        assert!(latest.starts_with(&full));
        let b2 = receive(&b, &bc);
        assert_ne!(b1, b2);
        publish_sync(&b, &bc);
        retry(&b, &bc);
        retry(&a, &ac);
        assert!(inspect(&b, &bp, &right, &expected) == latest);
        return;
    }
    let a2 = receive(&a, &ac);
    assert_ne!(first, a2);
    publish_sync(&a, &ac);
    retry(&a, &ac);
    retry(&b, &bc);
    assert!(inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE"]) == second);
    append(&a, &ap, &a2, "A_TWO");
    publish_sync(&a, &ac);
    let third = inspect(&a, &ap, &left, &["SCOPE_TEST", "B_ONE", "A_TWO"]);
    assert!(third.starts_with(&second));
    let b2 = receive(&b, &bc);
    assert_ne!(b1, b2);
    publish_sync(&b, &bc);
    retry(&b, &bc);
    retry(&a, &ac);
    assert!(inspect(&b, &bp, &right, &["SCOPE_TEST", "B_ONE", "A_TWO"]) == third);
    // Read the persisted consumption boundary after both peers have retried.
    for (m, active, retired, count) in [(&a, &a2, &first, 2), (&b, &b2, &b1, 3)] {
        let rows = common_rows(m);
        assert_eq!(rows.len(), 1);
        let row = &rows[0].2;
        assert_eq!(row["thread"], first);
        assert_eq!(row["handoff"][1], *active);
        assert!(row["retired"][text(retired)].is_string());
        assert_eq!(row["offset"], count);
        let read = rpc(
            &mut m.start(),
            6,
            "thread/read",
            json!({"threadId":active,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["id"], *active);
        if active == &b2 {
            assert_eq!(read["thread"]["turns"], json!([]));
        }
    }
    for (m, id, p, msg) in [
        (&a, &first, &ap, "SCOPE_TEST"),
        (&b, &b1, &bp, "B_ONE"),
        (&a, &a2, &ap, "A_TWO"),
    ] {
        let read = rpc(
            &mut m.start(),
            7,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["projectId"], *p);
        let turns = read["thread"]["turns"].as_array().unwrap();
        assert_eq!(turns.len(), 1);
        assert!(turns[0].to_string().matches(msg).count() == 1);
    }
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    append(&b, &bp, &b2, "B_PROBE");
}

fn coordinated(m: &Machine) {
    let counts = m.run(&["status", "--offline"], 0)["data"]["threads"].clone();
    assert_eq!(counts["synced"], 1, "{counts}");
    assert_eq!(counts["unverified"], 0);
}
