use super::*;

// macOS, Linux and Windows: identical byte, grant and post-restart assertions.
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn media_roundtrip() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let tmp = Temp::canonical();
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"), format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    let one = a.root.join("one.png");
    let gone = a.root.join("gone.png");
    let body = a.root.join("body.png");
    let raw = STANDARD.decode(PNG).unwrap();
    let inline = format!("data:image/png;base64,{PNG}");
    for p in [&one, &gone] {
        fs::write(p, &raw).unwrap();
        mode(p, 0o600)
    }
    fs::write(&body, b"invalid").unwrap();
    rpc(
        &mut s,
        3,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":body},{"type":"localImage","path":one},{"type":"image","url":inline},{"type":"localImage","path":gone}]}),
    );
    wait_turn(&mut s, &id);
    turn(&mut s, 4, &id, "DISCARD_MED");
    let before = rpc(
        &mut s,
        41,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    )["thread"]["turns"][1]["id"]
        .clone();
    let fork = rpc(
        &mut s,
        5,
        "thread/fork",
        json!({"threadId":id,"cwd":a.root}),
    )["thread"]["id"]
        .clone();
    rpc(
        &mut s,
        6,
        "thread/revert",
        json!({"threadId":id,"beforeTurnId":before}),
    );
    drop(s);
    fs::remove_file(&gone).unwrap();
    let backup = [
        "backup",
        "--project",
        &sync,
        "--redaction",
        "original",
        "--allow-image",
        one.to_str().unwrap(),
        "--allow-image",
        gone.to_str().unwrap(),
    ];
    let denied = a.run(&backup[..5], 1);
    assert_eq!(
        denied["data"]["mediaIssues"][0]["reason"], "Denied",
        "{:?}",
        denied["error"]
    );
    assert_eq!(denied["data"]["missing"], 0);
    #[cfg(unix)]
    {
        fs::hard_link(&one, &gone).unwrap();
        let links = a.run(&backup, 1);
        assert_eq!(links["data"]["missing"], 0);
        assert_eq!(links["data"]["mediaIssues"].as_array().unwrap().len(), 4);
        fs::remove_file(&gone).unwrap();
        std::os::unix::fs::symlink(&one, &gone).unwrap();
        let linked = a.run(&backup, 1);
        assert_eq!(linked["data"]["mediaIssues"][0]["reason"], "Denied");
        assert_eq!(linked["data"]["missing"], 0);
        fs::remove_file(&gone).unwrap();
        mode(&one, 0o000);
        let refused = a.run(&backup, 1);
        assert_eq!(refused["data"]["missing"], 2);
        assert_eq!(refused["data"]["mediaIssues"][0]["reason"], "Denied");
        assert_eq!(refused["data"]["mediaIssues"].as_array().unwrap().len(), 2);
        mode(&one, 0o600);
    }
    let q = a.run(&backup, 1);
    assert_eq!(
        q["data"]["missing"], 2,
        "{:?} {:?}",
        q["error"], q["data"]["mediaIssues"]
    );
    assert_eq!(q["data"]["resources"], 1);
    let yes = answer(&q, 0, "original");
    fs::write(&one, b"invalid").unwrap();
    a.run(&[&backup[..], &["--confirm", &yes]].concat(), 1);
    fs::write(&one, &raw).unwrap();
    let saved = a.confirm(&backup, "original");
    for report in [&q, &saved] {
        let slots = report["data"]["missingMedia"].as_array().unwrap();
        assert_eq!(slots.len(), 2);
        for thread in [&id, &fork] {
            assert!(
                slots.contains(&json!({"thread":thread,"record":0,"pointer":"/content/3/path"}))
            );
        }
    }
    let snap = text(&saved["data"]["snapshotId"]);
    fs::remove_file(&one).unwrap();
    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    let copy = a.store.to_str().unwrap();
    let blobs: Vec<_> = files(&a.store)
        .into_iter()
        .filter(|(_, b)| *b == raw)
        .collect();
    assert_eq!(blobs.len(), 1);
    let blob = &blobs[0].0;
    for (source, count) in [(&id, 1), (&fork, 2)] {
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(source),
            "--replica",
            copy,
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let read = [
            "thread",
            "read",
            text(source),
            "--snapshot",
            snap,
            "--replica",
            copy,
        ];
        b.run(&read, 1);
        let q = b.run(&args, 1);
        assert_eq!(q["data"]["resources"], 3, "{:?}", q["error"]);
        assert_eq!(q["data"]["missing"], 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let before = files_for_intent(&b.home);
        fs::write(blob, b"corrupt").unwrap();
        b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            1,
        );
        assert!(before == files_for_intent(&b.home));
        b.run(&read, 1);
        assert!(rx.try_recv().is_err());
        fs::write(blob, &raw).unwrap();
        let applied = b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            0,
        );
        let target = &applied["data"]["targetThreadId"];
        let history = b.run(&read, 0);
        let v = &history["data"]["versions"][0];
        assert_eq!(v["turns"].as_array().unwrap().len(), count);
        let media = &v["resources"];
        for i in 0..2 {
            assert!(media[i]["url"] == inline);
            assert_eq!(media[i]["missing"], false)
        }
        assert_eq!(media[2]["missing"], true);
        assert!(media[2]["url"] != inline);
        let mut restarted = b.start();
        rpc(
            &mut restarted,
            10,
            "thread/resume",
            json!({"threadId":target,"projectId":dest,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut restarted, 11, target, "NEW_MED");
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert_eq!(request.to_string().contains("DISCARD_MED"), count == 2);
        let msg = request["input"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["content"][0]["text"] == json!(body))
            .unwrap();
        for i in 0..3 {
            assert!(msg["content"][i + 1]["image_url"] == media[i]["url"])
        }
    }
}

#[test]
#[ignore = "isolated Codex 0.180.0"]
fn media_after_source_disconnect() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = Temp::canonical();
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("target"));
    drop(other);
    let repo = a.store.clone();
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let image = a.root.join("media-private.png");
    let raw = STANDARD.decode(png).unwrap();
    fs::write(&image, &raw).unwrap();
    mode(&image, 0o600);
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    rpc(
        &mut s,
        3,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"MEDIA_PRIVATE"},{"type":"localImage","path":image}]}),
    );
    wait_turn(&mut s, &id);
    drop(s);
    let backup = [
        "backup",
        "--project",
        &sync,
        "--redaction",
        "original",
        "--allow-image",
        image.to_str().unwrap(),
    ];
    let device = authorization::list(&a)["device"].clone();
    let yes = answer(&a.run(&backup, 1), 0, "original");
    let saved = a.run(&[&backup[..], &["--confirm", &yes]].concat(), 0);
    let snap = text(&saved["data"]["snapshotId"]);
    fs::remove_file(&image).unwrap();
    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    b.configure(&repo);
    b.confirm(
        &["project", "bind", text(&dest), b.root.to_str().unwrap()],
        "bind",
    );
    let sealed = files(&repo);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--thread",
        text(&id),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["resources"], 1, "{:?}", q["error"]);
    let yes = answer(&q, 0, "restore");
    let grant = answer(&q, 1, "grant");
    let apply = [&args[..], &["--confirm", &yes, "--confirm", &grant]].concat();
    assert!(files_for_intent(&b.home).is_empty());
    let done = b.run(&apply, 0);
    assert_eq!(done["data"]["prepared"], true);
    let read = [
        "thread",
        "read",
        text(&id),
        "--snapshot",
        snap,
        "--replica",
        repo.to_str().unwrap(),
    ];
    b.run(&read, 1);
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let opened = b.run(&read, 0);
    assert!(
        opened["data"]["versions"][0]["resources"][0]["url"]
            == format!("data:image/png;base64,{png}")
    );

    let locator = b.home.join(format!(
        ".macaron/restore-{}.created",
        text(&done["data"]["operationId"])
    ));
    let target = &done["data"]["targetThreadId"];
    let old = fs::read(&locator).unwrap();
    let check = |command| [command, "--project", text(&dest), "--thread", text(&id)];
    assert_eq!(
        b.run(&check("inspect"), 0)["data"]["results"][0]["targetThreadId"],
        *target
    );
    fs::remove_file(&locator).unwrap();
    b.run(&check("inspect"), 1);
    let repair = check("repair");
    b.run(
        &["repair", "--project", text(&project), "--thread", text(&id)],
        1,
    );
    assert!(!locator.exists());
    let q = b.run(&[&repair[..], &["--dry-run"]].concat(), 0);
    let accepted = answer(&q, 0, "rebind");
    let cancel = answer(&q, 0, "cancel");
    b.run(&[&repair[..], &["--confirm", &cancel]].concat(), 0);
    assert!(!locator.exists());
    let blob = sealed.iter().find(|(_, bytes)| **bytes == raw).unwrap().0;
    let moved = tmp.0.join("suspended");
    fs::rename(blob, &moved).unwrap();
    let retry = [&repair[..], &["--confirm", &accepted]].concat();
    b.run(&retry, 1);
    assert!(!locator.exists());
    fs::rename(&moved, blob).unwrap();
    let observe = || {
        let mut host = b.start();
        let thread = rpc(
            &mut host,
            1,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        let links = rpc(
            &mut host,
            2,
            "thread/attachment/list",
            json!({"threadId":target,"limit":100}),
        );
        (files_for_intent(&b.home), thread["thread"].clone(), links)
    };
    let prior = observe();
    for (field, value) in [
        ("status", json!({"type":"active"})),
        ("projectId", project.clone()),
        ("cwd", json!(a.root)),
    ] {
        let hit = std::cell::Cell::new(false);
        let client = macaron_adapters::provider::Client::connect_capture(ListChange {
            server: StdioServer::spawn(&b.program, &b.host).unwrap(),
            field,
            value,
            hit: &hit,
            reads: 0,
            row: Value::Null,
            pending: None,
        })
        .unwrap();
        let report = macaron_runtime::restore::repair::Repair {
            home: &b.home,
            host: &b.host,
            project: text(&dest),
            thread: Some(text(&id)),
            register: false,
            inspect: false,
            dry: false,
            answers: &[&accepted],
        }
        .run(macaron_adapters::PLATFORM, &client)
        .unwrap();
        drop(client);
        assert!(hit.get() && !locator.exists());
        assert_eq!(report["success"], false);
        assert_eq!(report["data"]["results"][0]["status"], "unverified");
        assert!(observe() == prior);
    }
    let recovered = b.confirm(&repair, "rebind");
    assert_eq!(recovered["data"]["results"][0]["targetThreadId"], *target);
    assert_eq!(fs::read(&locator).unwrap(), old);
    let reused = b.confirm(&args, "restore");
    assert_eq!(reused["data"]["targetThreadId"], *target);
    assert_eq!(reused["data"]["reused"], true);
    fs::remove_file(&locator).unwrap();
    let yes = answer(&b.run(&repair, 1), 0, "rebind");
    let mut probe = b.start();
    let links = |s: &mut StdioServer, n| {
        rpc(
            s,
            n,
            "thread/attachment/list",
            json!({"threadId":target,"limit":100}),
        )["data"]
            .clone()
    };
    let original = links(&mut probe, 1);
    let link = &original[0];
    // Create an unrelated synthetic owner outside the authorized project.
    let other = rpc(
        &mut probe,
        2,
        "thread/start",
        json!({"cwd":b.root,"ephemeral":false}),
    )["thread"]["id"]
        .clone();
    rpc(
        &mut probe,
        3,
        "thread/inject_items",
        json!({"threadId":other,"items":[{"type":"message","role":"user","content":[{"type":"input_text","text":"duplicate owner"}]}]}),
    );
    rpc(
        &mut probe,
        4,
        "thread/attachment/add",
        json!({"threadId":other,"attachmentType":link["attachmentType"],"identityKey":link["identityKey"],"payload":link["payload"]}),
    );
    let owners = |s: &mut StdioServer, n| {
        rpc(
            s,
            n,
            "thread/attachmentOwner/list",
            json!({"attachmentType":link["attachmentType"],"identityKey":link["identityKey"]}),
        )["data"]
            .clone()
    };
    let prior = owners(&mut probe, 5);
    assert_eq!(prior.as_array().unwrap().len(), 2);
    let before = files_for_intent(&b.home);
    b.run(&[&repair[..], &["--confirm", &yes]].concat(), 1);
    assert!(before == files_for_intent(&b.home) && !locator.exists());
    assert_eq!(b.run(&repair, 1)["data"]["actions"], json!([]));
    assert_eq!(links(&mut probe, 6), original);
    assert_eq!(owners(&mut probe, 7), prior);
    assert_eq!(
        rpc(
            &mut probe,
            8,
            "thread/read",
            json!({"threadId":target,"includeTurns":true})
        )["thread"]["turns"],
        json!([])
    );
    assert!(files(&repo) == sealed);
}

// macOS/Linux/Windows: record numbers refer to all effective entries, including replies.
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn media_positions() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = Temp::canonical();
    let (a, mut s, project, sync) = Machine::new(&tmp.0);
    let endpoint = responder();
    let mut start = |n| {
        rpc(&mut s,n,"thread/start",json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone()
    };
    let mixed = start(2);
    let good = start(3);
    let paths = ["hidden.png", "corrupt.png", "absent.png"].map(|name| a.root.join(name));
    let png=STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap();
    for (n, path) in paths.iter().enumerate() {
        fs::write(path, &png).unwrap();
        mode(path, 0o600);
        rpc(
            &mut s,
            4 + n as u64,
            "turn/start",
            json!({"threadId":mixed,"input":[{"type":"text","text":"FIXTURE"},{"type":"localImage","path":path}]}),
        );
        wait_turn(&mut s, &mixed);
    }
    turn(&mut s, 7, &good, "KEEP");
    drop(s);
    fs::write(&paths[1], &png[..8]).unwrap();
    fs::remove_file(&paths[2]).unwrap();
    let args = [
        "backup",
        "--project",
        &sync,
        "--redaction",
        "original",
        "--allow-image",
        paths[1].to_str().unwrap(),
        "--allow-image",
        paths[2].to_str().unwrap(),
    ];
    let q = a.run(&args, 1);
    let yes = answer(&q, 0, "original");
    let result = a.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
    assert_eq!(q["data"]["resources"], 0);
    assert_eq!(q["data"]["gaps"], 2);
    assert_eq!(result["data"]["published"], true);
    assert_eq!(result["data"]["skipped"], 1);
    for report in [q, result] {
        let d = &report["data"];
        assert_eq!(d["missing"], 1);
        let issues = d["mediaIssues"].as_array().unwrap();
        assert_eq!(issues.len(), 2);
        for (i, why) in ["Denied", "Corrupt"].iter().enumerate() {
            assert_eq!(issues[i]["record"], 2 * i);
            assert_eq!(issues[i]["reason"], *why);
            assert_eq!(issues[i]["thread"], mixed);
            assert_eq!(issues[i]["pointer"], "/content/1/path");
        }
        assert_eq!(
            d["missingMedia"],
            json!([{"thread":mixed,"record":4,"pointer":"/content/1/path"}])
        );
        assert!(!report.to_string().contains(".png") && !report.to_string().contains("sourceKey"));
    }
}

// All three hosts: a media record with an unconvertible tool turn is
// readable only. Its first question cannot act as a project write permit.
#[test]
#[ignore = "isolated Codex 0.180.0, project with mixed media eligibility"]
fn media_project() {
    media_versions(false);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0, Git media replay"]
fn git_media_project() {
    media_versions(true);
}

fn media_versions(include_git: bool) {
    media_pair(None, include_git);
    if let Ok(old) = env::var("MED01_PREVIOUS_CLI") {
        media_pair(Some(old), include_git);
    }
}

fn media_pair(previous: Option<String>, include_git: bool) {
    let tmp = Temp::canonical();
    let (a, mut s, project, sync) = Machine::with_config(&tmp.0.join("a"), SHELL_BACKEND);
    let (b, t, target, _) = Machine::new(&tmp.0.join("b"));
    drop(t);
    fs::write(a.root.join("probe.txt"), "MEDIA_TOOL_OK").unwrap();
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let mut add = |n, tool| {
        let endpoint = command_fixture(
            tool,
            None,
            if cfg!(windows) {
                "Get-Content absent.txt"
            } else {
                "/bin/cat absent.txt"
            },
        );
        let id=rpc(&mut s,n,"thread/start",json!({"cwd":a.root,"projectId":project,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        rpc(
            &mut s,
            n + 1,
            "turn/start",
            json!({"threadId":id,"input":[{"type":"text","text":"MEDIA_PROJECT"},{"type":"image","url":format!("data:image/png;base64,{png}")}]}),
        );
        wait_turn(&mut s, &id);
        id
    };
    if let Some(old) = previous {
        let id = add(2, false);
        let other = add(4, false);
        drop(s);
        let publish = |args: &[&str], choice: &str| {
            let q = a.run_with(&old, args, 1);
            let permit = answer(&q, 0, choice);
            a.run_with(&old, &[args, &["--confirm", &permit]].concat(), 0)
        };
        let safe = publish(&["backup", "--project", &sync], "mask");
        publish(
            &["backup", "--project", &sync, "--offline-read", "grant"],
            "grant",
        );
        let raw = publish(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        );
        let before = files(&a.store);
        let ordinary = [
            "thread",
            "read",
            text(&id),
            "--snapshot",
            text(&safe["data"]["snapshotId"]),
        ];
        let history = a.run_with(&old, &ordinary, 0);
        assert!(history.to_string().contains("MEDIA_PROJECT"));
        assert!(history["data"] == a.run(&ordinary, 0)["data"]);
        let snap = text(&raw["data"]["snapshotId"]);
        let single = ["restore", "--snapshot", snap, "--thread", text(&id)];
        let read = [
            "thread",
            "read",
            text(&id),
            "--snapshot",
            snap,
            "--replica",
            a.store.to_str().unwrap(),
        ];
        a.run_with(&old, &read, 1);
        a.run(&read, 1);
        let q = a.run(&single, 1);
        assert_eq!(q["data"]["archiveOnly"], true);
        assert_eq!(q["data"]["newThread"], false);
        assert_eq!(q["confirmations"].as_array().unwrap().len(), 1);
        let permit = answer(&q, 0, "grant");
        a.run(&[&single[..], &["--confirm", &permit]].concat(), 1);
        let now = a.run(&read, 0);
        assert!(now["data"] == a.run_with(&old, &read, 0)["data"]);
        assert!(!now.to_string().contains(png));
        assert!(now["data"]["versions"][0]["resources"].is_null());
        let mut denied = read;
        denied[2] = text(&other);
        a.run(&denied, 1);
        a.run(&read[..5], 1);
        assert!(files(&a.store) == before && files_for_intent(&a.home).is_empty());
        return;
    }
    let restricted = add(2, true);
    let eligible = add(4, false);
    drop(s);
    let saved = a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let snap = text(&saved["data"]["snapshotId"]);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let before = files(&a.store);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let single = [&args[..], &["--thread", text(&restricted)]].concat();
    let only = b.run(&single, 1);
    assert_eq!(only["data"]["archiveOnly"], true);
    assert_eq!(only["confirmations"][0]["subject"], "offlineRead");
    let member = |v: &Value, id: &Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == *id)
            .unwrap()
            .clone()
    };
    let check = |v: &Value| {
        let r = member(v, &restricted);
        assert_eq!(r["decision"], "archiveOnly");
        assert_eq!(r["prepared"], false);
        assert!(r["targetThreadId"].is_null());
        assert_eq!(v["success"], false);
    };
    check(&b.run(&[&args[..], &["--dry-run"]].concat(), 1));
    let q = b.run(&args, 1);
    check(&q);
    assert_eq!(member(&q, &eligible)["decision"], "prepare");
    assert!(files_for_intent(&b.home).is_empty());
    let permit = answer(&q, 0, "restore");
    let result = b.run(&[&args[..], &["--confirm", &permit]].concat(), 1);
    check(&result);
    let done = member(&result, &eligible);
    assert_eq!(done["prepared"], true);
    assert_eq!(done["association"], "verified");
    let receipts = files_for_intent(&b.home);
    assert_one_handoff(&receipts, &eligible);
    let mut reopened = b.start();
    let actual = rpc(
        &mut reopened,
        1,
        "thread/read",
        json!({"threadId":done["targetThreadId"],"includeTurns":true}),
    );
    assert_eq!(actual["thread"]["projectId"], target);
    for archived in [false, true] {
        let page = rpc(
            &mut reopened,
            2 + u64::from(archived),
            "thread/list",
            json!({"projectId":target,"archived":archived,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"limit":50}),
        );
        assert!(page["nextCursor"].is_null());
        assert!(page["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| !archived && row["id"] == done["targetThreadId"]));
    }
    drop(reopened);
    let read = [
        "thread",
        "read",
        text(&restricted),
        "--snapshot",
        snap,
        "--replica",
        a.store.to_str().unwrap(),
    ];
    b.run(&read, 1);
    let grant = answer(&b.run(&single, 1), 0, "grant");
    b.run(&[&single[..], &["--confirm", &grant]].concat(), 1);
    // A per-copy grant alone cannot authorize the publishing device.
    b.run(&read, 1);
    let source = authorization::list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&source)], "save");
    assert!(b.run(&read, 0).to_string().contains(png));
    let retry = b.run(&args, 1);
    check(&retry);
    assert_eq!(member(&retry, &eligible)["decision"], "verifyExisting");
    assert!(files_for_intent(&b.home) == receipts && files(&a.store) == before);

    if !include_git {
        return;
    }

    // Same media on Git: refuse Local-only paths even on a receipt replay.
    let (repo, url) = git::bare();
    let sync = git::attach(&a, &project, &url);
    let cmd = ["backup", "--project", &sync, "--redaction", "original"];
    let head = || git::git(&repo.0, &["rev-parse", "HEAD"]);
    let mut published = None;
    let permit = answer(&a.run(&cmd, 1), 0, "original");
    let confirmed = [&cmd[..], &["--confirm", &permit]].concat();
    for args in [&cmd[..], &confirmed, &confirmed] {
        let prior = head();
        let denied = a.run(
            &[
                args,
                &["--allow-image", a.root.join("probe.txt").to_str().unwrap()],
            ]
            .concat(),
            1,
        );
        assert!(
            denied["data"]["published"] == false
                && denied["data"]["storage"] == "git"
                && head() == prior
        );
        if args.len() > cmd.len() {
            let result = a.run(args, 0);
            let data = &result["data"];
            assert_eq!(data["storage"], "git");
            assert_eq!(data["changed"], published.is_none());
            assert!(data["offlineRead"].is_null());
            if let Some(ref snapshot) = published {
                assert_eq!(&data["snapshotId"], snapshot);
                assert_eq!(head(), prior);
            } else {
                assert_ne!(head(), prior);
                published = Some(data["snapshotId"].clone());
            }
        }
    }
    let tip = head();
    let snap = published.unwrap();
    let id = text(&eligible);
    let snap = text(&snap);
    let request = ["restore", "--snapshot", snap, "--thread", id];
    let check = a.run(&request, 1);
    assert_eq!(check["data"]["archiveOnly"], true);
    assert_eq!(check["data"]["newThread"], false);
    assert_eq!(check["confirmations"].as_array().unwrap().len(), 1);
    assert_eq!(check["confirmations"][0]["subject"], "offlineRead");
    let root =
        macaron_runtime::restore::configured_root(macaron_adapters::PLATFORM, &a.home).unwrap();
    let read = [
        "thread",
        "read",
        id,
        "--snapshot",
        snap,
        "--replica",
        root.to_str().unwrap(),
    ];
    a.run(&read, 1);
    let grant = answer(&check, 0, "grant");
    a.run(&[&request[..], &["--confirm", &grant]].concat(), 1);
    let history = a.run(&read, 0);
    assert!(history.to_string().contains("MEDIA_PROJECT") && !history.to_string().contains(png));
    assert!(history["data"]["versions"][0]["resources"].is_null());
    assert!(files_for_intent(&a.home).is_empty());
    assert_eq!(head(), tip);
}

// On the second active listing (the locked apply), return the previous
// successful read with only one field changed. Never change native data.
struct ListChange<'a> {
    server: StdioServer,
    field: &'static str,
    value: Value,
    hit: &'a std::cell::Cell<bool>,
    reads: usize,
    row: Value,
    pending: Option<Value>,
}
impl Transport for ListChange<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if frame["method"] == "thread/list" && frame["params"]["archived"] == false {
            self.reads += 1;
            if self.reads == 2 {
                self.pending = Some(frame["id"].clone())
            }
        }
        self.server.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        let mut reply = self.server.receive()?;
        if reply["result"]["thread"].is_object() {
            self.row = reply["result"]["thread"].clone()
        }
        if self.pending.as_ref() == Some(&reply["id"]) {
            assert!(self.row["id"].is_string());
            self.row[self.field] = self.value.clone();
            reply["result"]["data"] = json!([self.row]);
            self.hit.set(true);
            self.pending = None;
        }
        Ok(reply)
    }
    fn close(&mut self) {
        self.server.close()
    }
}

#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn verify_repaired_media_then_restore() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let tmp = Temp::canonical();
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"), format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let endpoint = responder();

    let inline = format!("data:image/png;base64,{PNG}");
    let raw = STANDARD.decode(PNG).unwrap();
    let mut ids = vec![];
    for (n, label) in [(2, "FIRST_MEDIA"), (4, "SECOND_MEDIA")] {
        let id=rpc(&mut s,n,"thread/start",json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        rpc(
            &mut s,
            n + 1,
            "turn/start",
            json!({"threadId":id,"input":[{"type":"text","text":label},{"type":"image","url":inline}]}),
        );
        wait_turn(&mut s, &id);
        ids.push(id);
    }
    drop(s);
    let mask = a.confirm(&["backup", "--project", &sync], "mask");
    a.confirm(
        &["backup", "--project", &sync, "--offline-read", "grant"],
        "grant",
    );
    let verify = ["verify", "--snapshot", text(&mask["data"]["snapshotId"])];
    let intact = a.run(&verify, 0);
    let saved = a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let snap = text(&saved["data"]["snapshotId"]);
    assert_eq!(intact["data"]["snapshotId"], verify[2]);
    assert_ne!(snap, verify[2]);
    let sealed = files(&a.store);
    let blob = sealed
        .iter()
        .find(|(_, bytes)| bytes.as_slice() == raw)
        .unwrap()
        .0;
    fs::write(blob, b"damaged").unwrap();
    let bad = files(&a.store);
    let failed = a.run(&verify, 1);
    assert!(bad == files(&a.store));
    let issues = failed["data"]["impact"]["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 2);
    for source in &ids {
        assert!(issues
            .iter()
            .any(|i| i["kind"] == "dependency" && i["threadId"] == *source));
    }
    fs::write(blob, &raw).unwrap();
    assert_eq!(a.run(&verify, 0), intact);
    assert!(sealed == files(&a.store));

    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    let copy = a.store.to_str().unwrap();
    let mut targets = std::collections::HashSet::new();
    for (source, label) in ids.iter().zip(["FIRST_MEDIA", "SECOND_MEDIA"]) {
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(source),
            "--replica",
            copy,
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let q = b.run(&args, 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");

        let applied = b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            0,
        );
        let target = &applied["data"]["targetThreadId"];
        assert!(targets.insert(text(target).to_owned()));
        let mut restarted = b.start();
        rpc(
            &mut restarted,
            10,
            "thread/resume",
            json!({"threadId":target,"projectId":dest,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut restarted, 11, target, "NEW_MED");
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();

        let rows = request["input"].as_array().unwrap();
        let pos = |v: &str| {
            rows.iter()
                .position(|r| r["content"][0]["text"] == v)
                .unwrap()
        };
        assert!(pos(label) < pos("LA05_CANARY") && pos("LA05_CANARY") < pos("NEW_MED"));
        assert!(rows[pos(label)]["content"][1]["image_url"] == inline);
        assert!(!request.to_string().contains(if label == "FIRST_MEDIA" {
            "SECOND_MEDIA"
        } else {
            "FIRST_MEDIA"
        }));
    }
}
