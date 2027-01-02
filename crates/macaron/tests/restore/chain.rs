use super::*;
// Same on macOS, Linux and Windows. Three independent homes and stores.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn restore_chain() {
    run_restore_chain(false);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0 and git"]
fn trusted_git_restore_chain() {
    run_restore_chain(true);
}

fn check_budget_rejections(
    to: &Machine,
    args: &[&str],
    yes: &str,
    model: &str,
) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let budget = to.home.join(".macaron/context-budget.json");
    let raw = fs::read(&budget).unwrap();
    let old = files_for_intent(&to.home);
    to.budget_gate(|| to.run(&[args, &["--confirm", yes]].concat(), 1));
    let cfg = to.host.join("config.toml");
    let initial = fs::read_to_string(&cfg).unwrap();
    for missing in [
        initial.replace("model_context_window = 1000000\n", ""),
        initial.replace("fixture-model", "other-model"),
    ] {
        fs::write(&cfg, missing).unwrap();
        let denied = to.run(&[args, &["--confirm", yes]].concat(), 1);
        assert!(text(&denied["error"]).contains("容量"));
        assert!(old == files_for_intent(&to.home));
    }
    fs::write(&cfg, initial).unwrap();
    for value in [
        json!({}),
        json!({"model":model,"provider":"fixture","window":1000000,"reserve":1000000,"tokensPerByte":1,"tokensPerImage":4096}),
    ] {
        fs::write(&budget, value.to_string()).unwrap();
        let denied = to.run(&[args, &["--confirm", yes]].concat(), 1);
        assert!(text(&denied["error"]).contains("容量"));
        assert!(old == files_for_intent(&to.home));
    }
    fs::write(&budget, raw).unwrap();
    old
}

fn check_chain_request(request: &Value, image: &str, marker: &Value) {
    let input = request["input"].as_array().unwrap();
    let joined = request["input"].to_string();
    for marker in [
        "CHAIN_A_FIRST",
        "CHAIN_TOOL_OK",
        "CHAIN_A_LAST",
        "CHAIN_B_NEW",
        image,
    ] {
        assert_eq!(joined.matches(marker).count(), 1, "{marker}");
    }
    assert!(!joined.contains("CHAIN_REVERT"));
    let pos = |marker: &str| {
        input
            .iter()
            .position(|i| i.to_string().contains(marker))
            .unwrap()
    };
    let first_input = &input[pos("CHAIN_A_FIRST")]["content"];
    assert_eq!(first_input[1]["image_url"], image);
    assert_eq!(first_input[2]["image_url"], marker["url"]);
    let tool = pos("CHAIN_TOOL_OK");
    assert!(
        pos("CHAIN_A_FIRST") < tool
            && tool < pos("CHAIN_A_LAST")
            && pos("CHAIN_A_LAST") < pos("CHAIN_B_NEW")
    );
    assert_eq!(input[tool - 1]["type"], "function_call");
    assert_eq!(input[tool]["type"], "function_call_output");
    assert_eq!(input[tool - 1]["call_id"], input[tool]["call_id"]);
}

fn run_restore_chain(git: bool) {
    let tmp = Temp::canonical();
    let (a, mut s, ap, asyn) = Machine::with_config(&tmp.0.join("a"), SHELL_BACKEND);
    let (b, bs, bp, bsyn) = Machine::with_config(&tmp.0.join("b"), SHELL_BACKEND);
    let (c, cs, cp, _) = Machine::with_config(&tmp.0.join("c"), SHELL_BACKEND);
    drop((bs, cs));
    for (m, name, policy) in [
        (&b, "fixture-model-b", "never"),
        (&c, "fixture-model-c", "on-request"),
    ] {
        let sandbox = if policy == "never" {
            "read-only"
        } else {
            "workspace-write"
        };
        let cfg = m.host.join("config.toml");
        let budget = m.home.join(".macaron/context-budget.json");
        let config = fs::read_to_string(&cfg)
            .unwrap()
            .replace("fixture-model", name);
        fs::write(
            &cfg,
            format!("approval_policy = {policy:?}\nsandbox_mode = {sandbox:?}\n{config}"),
        )
        .unwrap();
        let raw = fs::read_to_string(&budget).unwrap();
        fs::write(&budget, raw.replace("fixture-model", name)).unwrap();
    }
    // Reproduce the enclosing Git temporary root with a separate native
    // session outside the mapped projects for each isolated host.
    let machines = [&a, &b, &c];
    let trust = || {
        machines.map(|m| {
            rpc(
                &mut m.start(),
                2,
                "config/read",
                json!({"cwd":m.root,"includeLayers":false}),
            )["config"]["projects"]
                .clone()
        })
    };
    let trusted = git.then(|| {
        assert!(Command::new("git").arg("init").current_dir(&tmp.0)
            .env_clear().env("PATH",env::var_os("PATH").unwrap())
            .env("HOME",&a.home).env("GIT_CONFIG_NOSYSTEM","1")
            .output().unwrap().status.success());
        let root=tmp.0.to_str().unwrap();
        for projects in trust() {
            assert!(projects[root]["trust_level"].is_null());
        }
        for m in machines {
            let mut native=m.start();
            let prior=rpc(&mut native,2,"thread/start",json!({
                "cwd":tmp.0,"ephemeral":false,"sandbox":"workspace-write",
                "modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}
            }));
            turn(&mut native,3,&prior["thread"]["id"],"NATIVE_BEFORE_CHAIN");
        }
        let baseline=trust();
        for projects in &baseline {
            assert_eq!(projects[root]["trust_level"],"trusted");
        }
        baseline
    });
    let skill = a.host.join("skills/only-chain-a");
    private_dir(&skill);
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: only-chain-a\ndescription: synthetic source skill\n---\nfixture",
    )
    .unwrap();
    let has_skill = |m: &Machine| {
        let result = rpc(
            &mut m.start(),
            9,
            "skills/list",
            json!({"cwds":[m.root],"forceReload":true}),
        );
        result["data"][0]["skills"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == "only-chain-a")
    };
    assert!(has_skill(&a) && !has_skill(&b) && !has_skill(&c));
    let native_config = |m: &Machine| fs::read(m.host.join("config.toml")).unwrap();
    let settings = [native_config(&a), native_config(&b), native_config(&c)];
    let config = |m: &Machine| fs::read(m.home.join(".macaron/setup.json")).unwrap();
    let configs = [config(&a), config(&b), config(&c)];
    let devices: std::collections::HashSet<_> = configs
        .iter()
        .map(|bytes| serde_json::from_slice::<Value>(bytes).unwrap()["device"].clone())
        .collect();
    assert_eq!(devices.len(), 3);
    let [source_config, middle_config, _] = configs
        .each_ref()
        .map(|raw| serde_json::from_slice::<Value>(raw).unwrap());
    fs::write(a.root.join("probe.txt"), "CHAIN_TOOL_OK").unwrap();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root,"projectId":ap,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":fixture(true),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    let missing = a.root.join("absent.png");
    fs::write(&missing,base64::Engine::decode(&base64::engine::general_purpose::STANDARD,"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap()).unwrap();
    mode(&missing, 0o600);
    let image="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    rpc(
        &mut s,
        3,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"CHAIN_A_FIRST"},{"type":"image","url":image},{"type":"localImage","path":missing}]}),
    );
    wait_turn(&mut s, &id);
    turn(&mut s, 4, &id, "CHAIN_REVERT");
    let before = rpc(
        &mut s,
        5,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    )["thread"]["turns"][1]["id"]
        .clone();
    rpc(
        &mut s,
        6,
        "thread/revert",
        json!({"threadId":id,"beforeTurnId":before}),
    );
    turn(&mut s, 7, &id, "CHAIN_A_LAST");
    let effective = rpc(
        &mut s,
        8,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    let kept = effective["thread"]["turns"].as_array().unwrap();
    assert_eq!(kept.len(), 2);
    assert!(before.is_string());
    assert_ne!(kept[0]["id"], kept[1]["id"]);
    for (turn, marker) in kept.iter().zip(["CHAIN_A_FIRST", "CHAIN_A_LAST"]) {
        assert!(turn["id"].is_string() && turn["id"] != before);
        assert_eq!(turn["items"][0]["content"][0]["text"], marker);
    }
    drop(s);
    fs::remove_file(&missing).unwrap();
    let first = a.confirm(
        &[
            "backup",
            "--project",
            &asyn,
            "--redaction",
            "original",
            "--allow-image",
            missing.to_str().unwrap(),
        ],
        "original",
    )["data"]["snapshotId"]
        .clone();
    let placeholder = std::cell::RefCell::new(None::<Value>);
    let restore = |from: &Machine,
                   to: &Machine,
                   sync: &str,
                   snap: &Value,
                   thread: &Value,
                   project: &Value,
                   msg: &str| {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(thread),
            "--replica",
            from.store.to_str().unwrap(),
            "--map",
            sync,
            from.root.to_str().unwrap(),
            to.root.to_str().unwrap(),
        ];
        let model = if msg == "CHAIN_B_NEW" {
            "fixture-model-b"
        } else {
            "fixture-model-c"
        };
        let publisher = if msg == "CHAIN_B_NEW" {
            &source_config["device"]
        } else {
            &middle_config["device"]
        };
        let q = to.run(&args, 1);
        assert_eq!(q["data"]["savedBy"], *publisher);
        assert_eq!(q["data"]["sourceDevice"], *publisher);
        assert_eq!(q["data"]["originalSource"], "unknown");
        assert_eq!(q["data"]["archiveOnly"], false, "{:?}", q["error"]);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let apply = [&args[..], &["--confirm", &yes, "--confirm", &grant]].concat();
        let old = check_budget_rejections(to, &args, &yes, model);
        if let Some(saved) = placeholder.borrow().as_ref() {
            let encoded = text(&saved["url"]).split_once(',').unwrap().1;
            let bytes = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded)
                .unwrap();
            let blob = files(&from.store)
                .into_iter()
                .find(|(_, v)| *v == bytes)
                .unwrap()
                .0;
            fs::write(&blob, b"bad marker").unwrap();
            to.run(&apply, 1);
            assert!(old == files_for_intent(&to.home));
            fs::write(blob, bytes).unwrap();
        }
        let applied = to.run(&apply, 0);
        assert_eq!(applied["data"]["capacity"]["limit"], 1000000);
        assert!(applied["data"]["capacity"]["upperBound"].as_u64().unwrap() > 65536 + 8192);
        let retry = to.without_budget(|| to.confirm(&args, "restore"));
        assert_eq!(retry["data"]["reused"], true);
        assert_eq!(
            retry["data"]["targetThreadId"],
            applied["data"]["targetThreadId"]
        );
        let target = applied["data"]["targetThreadId"].clone();
        assert_ne!(target, *thread);
        let policy = if msg == "CHAIN_B_NEW" {
            json!({"approvalPolicy":"never","sandbox":"readOnly"})
        } else {
            json!({"approvalPolicy":"on-request","sandbox":"workspaceWrite"})
        };
        assert_eq!(applied["data"]["targetPolicy"], policy);
        let read_args = [
            "thread",
            "read",
            text(thread),
            "--snapshot",
            text(snap),
            "--replica",
            from.store.to_str().unwrap(),
        ];
        let read = to.run(&read_args, 0);
        let plain = to.command(binary()).args(read_args).output().unwrap();
        assert!(plain.status.success());
        let output = String::from_utf8(plain.stdout).unwrap();
        assert!(output.contains(&format!("保存设备 [{}] 原始来源未知", publisher)));
        let v = &read["data"]["versions"][0];
        assert_eq!(v["sources"], json!([publisher]));
        assert_eq!(v["originalSource"], "unknown");
        assert_eq!(v["resources"][0]["url"], image);
        let marker = &v["resources"][1];
        assert_eq!(marker["missing"], true);
        assert_eq!(marker["record"], 0);
        assert_eq!(marker["slot"], 1);
        assert_ne!(marker["url"], image);
        assert_eq!(
            placeholder
                .borrow_mut()
                .get_or_insert_with(|| marker.clone()),
            marker
        );
        let expected = if msg == "CHAIN_B_NEW" { 2 } else { 3 };
        assert_eq!(v["turns"].as_array().unwrap().len(), expected);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut host = to.start();
        let resumed = rpc(
            &mut host,
            2,
            "thread/resume",
            json!({"threadId":target,"projectId":project,"cwd":to.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(false,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
        );
        assert_eq!(resumed["model"], model);
        assert_eq!(resumed["approvalPolicy"], policy["approvalPolicy"]);
        assert_eq!(resumed["sandbox"]["type"], policy["sandbox"]);
        assert_eq!(resumed["thread"]["projectId"], *project);
        assert_eq!(resumed["thread"]["cwd"], json!(to.root));
        assert_eq!(resumed["thread"]["turns"], json!([]));
        turn(&mut host, 3, &target, msg);
        drop(host);
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        check_chain_request(&request, image, marker);
        let mut restart = to.start();
        let native = rpc(
            &mut restart,
            2,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        assert_eq!(native["thread"]["turns"].as_array().unwrap().len(), 1);
        let added = &native["thread"]["turns"][0];
        assert!(added["id"].is_string());
        assert_eq!(added["items"][0]["content"][0]["text"], msg);
        (target, added["id"].clone(), v.clone())
    };
    let source_before = files(&a.store);
    let (middle, added, _) = restore(&a, &b, &asyn, &first, &id, &bp, "CHAIN_B_NEW");
    // Derive both candidate names from local identities and B's dataset,
    // independently of the publication receipt and the restore reader.
    use macaron_runtime::{
        identity::Device,
        storage::{Error, ObjectStore},
    };
    let dataset = text(&middle_config["dataset"]);
    let namespace = |m: &Machine, cfg: &Value| {
        let device = Device::open(
            macaron_adapters::PLATFORM
                .open(m.home.join(".macaron/identity"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(json!(device.source().id()), cfg["device"]);
        device.namespace(dataset).unwrap().device_ref()
    };
    let own = namespace(&b, &middle_config);
    let foreign = namespace(&a, &source_config);
    assert_ne!(own, foreign);
    let refs = || {
        files(&b.store)
            .into_iter()
            .filter(|(p, _)| p.file_name().unwrap().to_str().unwrap().starts_with("ref-"))
            .map(|(_, raw)| {
                let row: Value = serde_json::from_slice(&raw).unwrap();
                (text(&row["name"]).to_owned(), raw)
            })
            .collect::<Vec<_>>()
    };
    let initial = refs();
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].0, "repository");
    let store = macaron_adapters::PLATFORM.open(&b.store).unwrap();
    for name in [&own, &foreign] {
        assert_eq!(store.read_ref(name), Err(Error::Missing));
    }
    drop(store);
    let saved = b.confirm(
        &["backup", "--project", &bsyn, "--redaction", "original"],
        "original",
    );
    assert_eq!(saved["data"]["publicationStatus"], "published");
    let second = saved["data"]["snapshotId"].clone();
    let manifest: ObjectRef = serde_json::from_value(saved["data"]["manifest"].clone()).unwrap();
    let after = refs();
    assert_eq!(after.len(), 2);
    assert!(after.contains(&initial[0]) && after.iter().any(|(name, _)| *name == own));
    let store = macaron_adapters::PLATFORM.open(&b.store).unwrap();
    assert_eq!(store.read_ref(&foreign), Err(Error::Missing));
    let head = store.read_ref(&own).unwrap();
    assert_eq!(head.version, 1);
    let catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    assert_eq!(
        catalog["versions"],
        json!([{"dataset":dataset,"device":middle_config["device"],"snapshot":second,"manifest":manifest}])
    );
    let raw = store.get(&manifest.key()).unwrap();
    assert_eq!(ObjectRef::seal(&raw), manifest);
    let snapshot: Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(snapshot["origin"]["deviceId"], middle_config["device"]);
    assert_ne!(snapshot["origin"]["deviceId"], source_config["device"]);
    assert_eq!(snapshot["dataset"], dataset);
    assert_eq!(snapshot["snapshot"], second);
    assert_eq!(snapshot["members"][0]["thread"], middle);
    drop(store);
    assert!(source_before == files(&a.store));
    let disconnected = tmp.0.join("disconnected");
    fs::rename(&a.store, &disconnected).unwrap();
    let unchanged = files(&b.store);
    let denied = b.run(
        &["backup", "--project", &bsyn, "--redaction", "original"],
        1,
    );
    assert!(denied["confirmations"].is_null() && unchanged == files(&b.store));
    let (end, _, version) = restore(&b, &c, &bsyn, &second, &middle, &cp, "CHAIN_C_NEW");
    assert_ne!(end, id);
    assert_eq!(version["sources"], json!([middle_config["device"]]));
    let turns = version["turns"].as_array().unwrap();
    for (actual, original) in turns[..2].iter().zip(kept) {
        assert_eq!(actual["id"], original["id"]);
        assert_eq!(
            actual["inherited"],
            json!({"dataset":source_config["dataset"],"device":source_config["device"],"snapshot":first,"thread":id,"turn":original["id"]})
        );
    }
    assert_eq!(turns[2]["id"], added);
    assert!(turns[2].get("inherited").is_none());
    assert!(!version.to_string().contains(text(&before)));
    assert!(unchanged == files(&b.store));
    fs::rename(disconnected, &a.store).unwrap();
    for (m, target, writable) in [(&b, &middle, false), (&c, &end, true)] {
        let mut probe = m.start();
        let cmd = if cfg!(windows) {
            "Set-Content policy.txt CHAIN_POLICY"
        } else {
            "printf CHAIN_POLICY > policy.txt"
        };
        let endpoint = command_fixture(true, None, cmd);
        rpc(
            &mut probe,
            45,
            "thread/resume",
            json!({"threadId":target,"cwd":m.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        rpc(
            &mut probe,
            46,
            "turn/start",
            json!({"threadId":target,"input":[{"type":"text","text":"POLICY_CHECK"}]}),
        );
        loop {
            let e = probe.receive().unwrap();
            assert_ne!(e["method"], "item/commandExecution/requestApproval");
            if e["method"] == "turn/completed" {
                break;
            }
        }
        let after = rpc(
            &mut probe,
            47,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        let tool = after["thread"]["turns"][1]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["type"] == "commandExecution")
            .unwrap();
        assert_eq!(tool["exitCode"] == 0, writable);
        assert_eq!(m.root.join("policy.txt").exists(), writable);
    }
    // Model refusal is a failed new turn. It cannot invalidate or replay the
    // completed handoff. This server accepts no credentials or external calls.
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", server.local_addr().unwrap());
    let denied = std::thread::spawn(move || {
        use std::io::{Read, Write};
        let (mut socket, _) = server.accept().unwrap();
        // Drain the request before closing so a reset cannot mask the HTTP error.
        use std::io::{BufRead, BufReader};
        let mut request = BufReader::new(&socket);
        let length = request
            .by_ref()
            .lines()
            .map(Result::unwrap)
            .take_while(|line| !line.is_empty())
            .filter_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length:")?
                    .trim()
                    .parse::<usize>()
                    .ok()
            })
            .last()
            .unwrap();
        assert!(length > 0 && length <= 262144);
        request.read_exact(&mut vec![0; length]).unwrap();
        let body = r#"{"error":{"message":"fixture context rejection","type":"invalid_request_error","code":"context_length_exceeded"}}"#;
        write!(socket,"HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
    });
    let receipts = files_for_intent(&c.home);
    let mut host = c.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":end,"projectId":cp,"cwd":c.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    let started = rpc(
        &mut host,
        3,
        "turn/start",
        json!({"threadId":end,"input":[{"type":"text","text":"REJECT"}]}),
    );

    let terminal = loop {
        let e = host.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == end {
            break e["params"]["turn"].clone();
        }
    };
    denied.join().unwrap();
    drop(host);
    assert_eq!(terminal["id"], started["turn"]["id"]);
    assert_eq!(terminal["status"], "failed");
    assert_eq!(terminal["error"]["codexErrorInfo"], "contextWindowExceeded");
    let observe = || {
        rpc(
            &mut c.start(),
            8,
            "thread/read",
            json!({"threadId":end,"includeTurns":true}),
        )["thread"]["turns"]
            .clone()
    };
    let live = observe();
    assert_eq!(live.as_array().unwrap().len(), 3);
    assert_eq!(live[2]["id"], terminal["id"]);
    assert_eq!(live[2]["status"], terminal["status"]);
    assert_eq!(
        live[2]["error"]["codexErrorInfo"],
        terminal["error"]["codexErrorInfo"]
    );
    assert_eq!(live[0]["status"], "completed");
    let status = |target: &Value, turn: &Value, exit| {
        c.run(
            &[
                "restore",
                "--snapshot",
                text(&second),
                "--thread",
                text(&middle),
                "--replica",
                b.store.to_str().unwrap(),
                "--map",
                &bsyn,
                b.root.to_str().unwrap(),
                c.root.to_str().unwrap(),
                "--continuation",
                &format!("{}/{}", text(target), text(turn)),
            ],
            exit,
        )
    };
    let rejected = status(&end, &terminal["id"], 1);
    assert_eq!(
        rejected["data"]["continuation"], "rejected",
        "{:?}",
        rejected["error"]
    );
    assert_eq!(
        rejected["data"]["reason"],
        terminal["error"]["codexErrorInfo"]
    );
    assert!(text(&rejected["error"]).contains("手动重试"));
    let unknown = status(&end, &added, 1);
    assert_eq!(unknown["data"]["continuation"], "unknown");
    let completed = status(&end, &live[0]["id"], 0);
    assert_eq!(completed["data"]["continuation"], "completed");
    for report in [rejected, unknown, completed] {
        assert_eq!(report["data"]["prepared"], true);
        assert_eq!(report["data"]["archiveVerified"], true);
        assert_eq!(report["data"]["contextVerified"], Value::Null);
    }
    assert!(status(&middle, &terminal["id"], 1)["data"]["continuation"].is_null());
    assert!(live == observe());
    let mut retry = c.start();
    rpc(
        &mut retry,
        2,
        "thread/resume",
        json!({"threadId":end,"projectId":cp,"cwd":c.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}),
    );
    turn(&mut retry, 3, &end, "MANUAL_RETRY");
    drop(retry);
    let retried = observe();
    assert_eq!(retried.as_array().unwrap().len(), 4);
    assert_eq!(
        status(&end, &retried[3]["id"], 0)["data"]["continuation"],
        "completed"
    );
    assert_eq!(
        status(&end, &terminal["id"], 1)["data"]["continuation"],
        "rejected"
    );
    let reopened = c.run(
        &[
            "thread",
            "read",
            text(&middle),
            "--snapshot",
            text(&second),
            "--replica",
            b.store.to_str().unwrap(),
        ],
        0,
    );
    assert!(reopened["data"]["versions"][0] == version);
    assert!(unchanged == files(&b.store));
    assert!(receipts == files_for_intent(&c.home));
    assert!(has_skill(&a) && !has_skill(&b) && !has_skill(&c));
    assert!(settings == [native_config(&a), native_config(&b), native_config(&c)]);
    assert_eq!(configs, [config(&a), config(&b), config(&c)]);
    let args = [
        "restore",
        "--snapshot",
        text(&first),
        "--thread",
        text(&id),
        "--replica",
        a.store.to_str().unwrap(),
        "--map",
        &asyn,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let q = b.run(&args, 1);
    let revoke = answer(&q, 1, "revoke");
    b.run(&[&args[..], &["--confirm", &revoke]].concat(), 0);
    let old = files(&b.store);
    let denied = b.run(
        &["backup", "--project", &bsyn, "--redaction", "original"],
        1,
    );
    assert!(denied["confirmations"].is_null());
    assert!(old == files(&b.store));
    if let Some(baseline) = trusted {
        assert_eq!(trust(), baseline);
        assert!(settings == [native_config(&a), native_config(&b), native_config(&c)]);
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn creation_receipt() {
    let tmp = Temp::canonical();
    let (m, mut host, project, _) = Machine::new(&tmp.0.join("creator"));
    let created = rpc(
        &mut host,
        2,
        "thread/start",
        json!({"cwd":m.root,"projectId":project,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture"}),
    );
    let thread = &created["thread"]["id"];
    assert!(thread.is_string() && created["thread"]["turns"] == json!([]));
    host.send(json!({"method":"turn/start","id":3,"params":{"threadId":thread,"input":[{"type":"text","text":"SYNTHETIC_RECEIPT"}]}})).unwrap();
    let mut receipt = Value::Null;
    let mut started = Value::Null;
    let completed = loop {
        let frame = host.receive().unwrap();
        if frame["id"] == 3 {
            assert!(frame.get("error").is_none());
            receipt = frame["result"]["turn"]["id"].clone();
            eprintln!(
                "reply fields {:?}",
                frame["result"].as_object().unwrap().keys()
            );
        }
        if frame["params"]["threadId"] != *thread {
            continue;
        }
        match frame["method"].as_str() {
            Some("turn/started") => started = frame["params"]["turn"]["id"].clone(),
            Some("turn/completed") => break frame["params"]["turn"].clone(),
            _ => {}
        }
    };
    assert!(
        receipt.is_string()
            && receipt == started
            && receipt == completed["id"]
            && completed["status"] == "completed"
    );
    let read = |s: &mut StdioServer| {
        rpc(
            s,
            4,
            "thread/read",
            json!({"threadId":thread,"includeTurns":true}),
        )["thread"]
            .clone()
    };
    let first = read(&mut host);
    drop(host);
    let mut reopened = m.start();
    reopened
        .send(
            json!({"method":"thread/read","id":5,"params":{"threadId":thread,"includeTurns":true}}),
        )
        .unwrap();
    let second = loop {
        let frame = reopened.receive().unwrap();
        assert!(!matches!(
            frame["method"].as_str(),
            Some("turn/started" | "turn/completed")
        ));
        if frame["id"] == 5 {
            break frame["result"]["thread"].clone();
        }
    };
    assert!(second["id"] == *thread && second["projectId"] == project);
    assert!(second.get("deviceId").is_none() && second["turns"][0].get("deviceId").is_none());
    assert!(second["turns"][0]["status"] == "completed");
    assert!(completed["items"] != second["turns"][0]["items"]);
    assert!(first["turns"] == second["turns"] && second["turns"][0]["id"] == receipt);
    assert!(second["turns"][0]["items"][0]["content"][0]["text"] == "SYNTHETIC_RECEIPT");
    eprintln!(
        "completed items {} read items {} thread fields {:?} turn fields {:?}",
        completed["items"].as_array().unwrap().len(),
        second["turns"][0]["items"].as_array().unwrap().len(),
        second.as_object().unwrap().keys(),
        second["turns"][0].as_object().unwrap().keys()
    );
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn trusted_origin() {
    use std::{io::Write, process::Stdio};
    let tmp = Temp::canonical();
    let (a, sa, ap, sync) = Machine::new(&tmp.0.join("a"));
    let (b, sb, bp, bsync) = Machine::new(&tmp.0.join("b"));
    let (c, sc, _, _) = Machine::new(&tmp.0.join("c"));
    drop((sa, sb, sc));
    let input = |m: &Machine, args: &[&str], data: &str, success: bool| {
        let mut child = m
            .command(binary())
            .args(args)
            .arg("--json")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.success(), success);
        serde_json::from_slice::<Value>(&out.stdout).unwrap_or_default()["data"].clone()
    };
    let before = a.host_threads();
    input(&a, &["thread", "create", &sync], "ORIGIN_TEST", false);
    input(
        &a,
        &["thread", "create", &sync, "--confirm", "model=send"],
        "password=SYNTHETIC",
        false,
    );
    assert_eq!(before, a.host_threads());
    let export = input(
        &a,
        &["thread", "create", &sync, "--confirm", "model=send"],
        "ORIGIN_TEST",
        true,
    );
    let r = &export["receipt"];
    let device = |m: &Machine| {
        serde_json::from_slice::<Value>(&fs::read(m.home.join(".macaron/setup.json")).unwrap())
            .unwrap()["device"]
            .clone()
    };
    assert_eq!(r["device"], device(&a));
    let save = |m: &Machine, s: &str| {
        m.confirm(
            &["backup", "--project", s, "--redaction", "original"],
            "original",
        )["data"]["snapshotId"]
            .clone()
    };
    let restore = |from: &Machine, to: &Machine, s: &str, snap: &Value, thread: &Value| {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(thread),
            "--replica",
            from.store.to_str().unwrap(),
            "--map",
            s,
            from.root.to_str().unwrap(),
            to.root.to_str().unwrap(),
        ];
        let q = to.run(&args, 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        to.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            0,
        )["data"]["targetThreadId"]
            .clone()
    };
    let first = save(&a, &sync);
    let middle = restore(&a, &b, &sync, &first, &r["thread"]);
    let mut host = b.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":middle,"projectId":bp,"cwd":b.root,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, &middle, "RELAY_TEST");
    drop(host);
    let second = save(&b, &bsync);
    restore(&b, &c, &bsync, &second, &middle);
    let args = [
        "thread",
        "read",
        text(&middle),
        "--snapshot",
        text(&second),
        "--replica",
        b.store.to_str().unwrap(),
    ];
    let read = || {
        let v = c.run(&args, 0)["data"]["versions"][0].clone();
        assert_eq!(v["sources"], json!([device(&b)]));
        assert_eq!(v["snapshotId"], second);
        v["originalSource"].clone()
    };
    assert_eq!(read(), "unknown");
    let trust = [
        "thread",
        "trust-origin",
        text(&export["sha256"]),
        "--confirm",
        "origin=trust",
    ];
    let mut fake = r.clone();
    fake["device"] = device(&b);
    input(&c, &trust, &fake.to_string(), false);
    assert_eq!(read(), "unknown");
    input(&c, &trust, &r.to_string(), true);
    assert_eq!(read(), device(&a));
    let plain = c.command(binary()).args(args).output().unwrap();
    assert!(plain.status.success());
    assert!(String::from_utf8(plain.stdout)
        .unwrap()
        .contains(&format!("原始来源 {}", text(&device(&a)))));

    let preview = c.run(
        &[
            "restore",
            "--snapshot",
            text(&second),
            "--thread",
            text(&middle),
            "--replica",
            b.store.to_str().unwrap(),
            "--map",
            &bsync,
            b.root.to_str().unwrap(),
            c.root.to_str().unwrap(),
            "--dry-run",
        ],
        0,
    );
    assert_eq!(preview["data"]["savedBy"], device(&b));
    assert_eq!(preview["data"]["originalSource"], device(&a));
    // Independently trusted but contradictory content must never give a positive match.
    let mut wrong = r.clone();
    wrong["content"] = json!("0".repeat(64));
    let wrong = wrong.to_string();
    let hash = macaron_runtime::objects::ObjectRef::seal(wrong.as_bytes())
        .sha256
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let conflict = ["thread", "trust-origin", &hash, "--confirm", "origin=trust"];
    input(&b, &conflict, &wrong, true);
    let direct = [
        "thread",
        "read",
        text(&r["thread"]),
        "--snapshot",
        text(&first),
        "--replica",
        a.store.to_str().unwrap(),
    ];
    assert_eq!(
        b.run(&direct, 0)["data"]["versions"][0]["originalSource"],
        "unknown"
    );
    input(&c, &conflict, &wrong, false);
    assert_eq!(read(), "unknown");

    // Compare two query-only histories: only one changed the attested turn.
    input(&a, &trust, &r.to_string(), true);
    let mut native = a.start();
    rpc(
        &mut native,
        2,
        "thread/resume",
        json!({"threadId":r["thread"],"projectId":ap,"cwd":a.root,"modelProvider":"fixture"}),
    );
    turn(&mut native, 3, &r["thread"], "password=RISK_TEST_VALUE");
    drop(native);
    point_model(
        &a,
        &reply_fixture(false, None, "", "password=RISK_TEST_VALUE"),
    );
    let other = input(
        &a,
        &["thread", "create", &sync, "--confirm", "model=send"],
        "FIRST_MASK",
        true,
    );
    input(
        &a,
        &[
            "thread",
            "trust-origin",
            text(&other["sha256"]),
            "--confirm",
            "origin=trust",
        ],
        &other["receipt"].to_string(),
        true,
    );
    let masked = a.confirm(&["backup", "--project", &sync], "mask");
    a.confirm(
        &["backup", "--project", &sync, "--offline-read", "grant"],
        "grant",
    );
    for (thread, expected) in [
        (&r["thread"], device(&a)),
        (&other["receipt"]["thread"], json!("unknown")),
    ] {
        let opened = a.run(
            &[
                "thread",
                "read",
                text(thread),
                "--snapshot",
                text(&masked["data"]["snapshotId"]),
            ],
            0,
        );
        let version = &opened["data"]["versions"][0];
        assert_eq!(version["redacted"], true);
        assert!(!version.to_string().contains("RISK_TEST_VALUE"));
        assert_eq!(version["originalSource"], expected);
    }
}

fn point_model(machine: &Machine, endpoint: &str) {
    let cfg = machine.host.join("config.toml");
    let settings = fs::read_to_string(&cfg)
        .unwrap()
        .lines()
        .map(|l| {
            if l.starts_with("base_url = ") {
                format!("base_url = {endpoint:?}")
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(cfg, settings).unwrap();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0, silent model"]
fn first_turn_timeout() {
    use std::{
        io::Write,
        process::Stdio,
        time::{Duration, Instant},
    };
    let tmp = Temp::canonical();
    let (m, host, _, sync) = Machine::new(&tmp.0.join("model"));
    drop(host);
    for (seconds, success) in [("60", true), ("2", false)] {
        let (tx, rx) = std::sync::mpsc::channel();
        point_model(&m, &timed_fixture(false, Some(tx), "", "DELAYED", 17));
        let start = Instant::now();
        let mut child = m
            .command(binary())
            .args([
                "thread",
                "create",
                &sync,
                "--confirm",
                "model=send",
                "--model-timeout",
                seconds,
                "--json",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"DELAY_TEST")
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.success(), success);
        assert_eq!(rx.try_iter().count(), 1);
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["data"]["receipt"]["turn"].is_string(), success);
        if success {
            assert!(start.elapsed() >= Duration::from_secs(17))
        } else {
            assert!(start.elapsed() < Duration::from_secs(15))
        }
    }
}
