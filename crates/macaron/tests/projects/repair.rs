use super::*;

#[test]
#[ignore = "isolated official Codex via LA03_CODEX"]
fn local_rebind() {
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let base = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    let home = base.join("home");
    let host = base.join("host");
    let cwd = base.join("work");
    for p in [&home, &host, &cwd] {
        private_dir(p)
    }
    let open = || {
        let mut s = StdioServer::spawn(&program, &host).unwrap();
        rpc(
            &mut s,
            0,
            "initialize",
            json!({"clientInfo":{"name":"probe","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
        );
        s.send(json!({"method":"initialized"})).unwrap();
        s
    };
    let mut s = open();
    let p = rpc(
        &mut s,
        1,
        "project/create",
        json!({"name":"local","roots":[{"path":cwd}],"idempotencyKey":Uuid::new_v4()}),
    );
    let project = p["project"]["id"].as_str().unwrap();
    let model = json!({"cwd":cwd,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
    let t = rpc(&mut s, 2, "thread/start", model.clone());
    let id = t["thread"]["id"].as_str().unwrap();
    rpc(
        &mut s,
        3,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"PRIVATE_CANARY"}]}),
    );
    wait_turn(&mut s, &json!(id));
    drop(s);
    let read = || {
        let mut s = open();
        let list = rpc(
            &mut s,
            1,
            "thread/list",
            json!({"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES}),
        );
        let turns = rpc(
            &mut s,
            2,
            "thread/turns/list",
            json!({"threadId":id,"itemsView":"full","sortDirection":"asc"}),
        );
        (list["data"].as_array().unwrap().len(), turns)
    };
    let before = read();
    assert_eq!(before.0, 1);
    let cli = |command: &str, args: &[&str]| {
        let out = Command::new(binary())
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &host)
            .env("PATH", program.parent().unwrap())
            .args([command, "--project", project, "--json"])
            .args(args)
            .output()
            .unwrap();
        assert!(!String::from_utf8_lossy(&out.stdout).contains("CANARY"));
        let result = serde_json::from_slice::<Value>(&out.stdout).unwrap();
        assert_eq!(out.status.success(), result["success"] == true);
        result
    };
    let dir = home.join(".macaron-repair");
    let reg = cli("repair", &["--register", "--thread", id, "--dry-run"]);
    assert!(!dir.exists());
    assert_eq!(reg["success"], true, "{reg}");
    let token = reg["data"]["actions"][0]["id"].as_str().unwrap();
    assert_eq!(
        cli(
            "repair",
            &[
                "--register",
                "--thread",
                id,
                "--confirm",
                &format!("{token}=cancel")
            ]
        )["success"],
        true
    );
    assert!(!dir.exists());
    let mut rename = open();
    rpc(
        &mut rename,
        1,
        "thread/name/set",
        json!({"threadId":id,"name":"CHANGED_CANARY"}),
    );
    drop(rename);
    assert_eq!(
        cli(
            "repair",
            &[
                "--register",
                "--thread",
                id,
                "--confirm",
                &format!("{token}=register")
            ]
        )["success"],
        false
    );
    assert!(!dir.exists());
    assert_eq!(read(), before);
    let reg = cli("repair", &["--register", "--thread", id, "--dry-run"]);
    let token = reg["data"]["actions"][0]["id"].as_str().unwrap();
    let saved = cli(
        "repair",
        &[
            "--register",
            "--thread",
            id,
            "--confirm",
            &format!("{token}=register"),
        ],
    );
    assert_eq!(saved["success"], true, "{saved}");
    let logical = saved["data"]["results"][0]["logicalThreadId"]
        .as_str()
        .unwrap();
    let map = dir.join(format!("{logical}.map"));
    let original = fs::read(&map).unwrap();
    // A truncated stage from another registration is never an authoritative proof.
    let stage = dir.join(format!(".repair-{}", Uuid::new_v4()));
    macaron_adapters::storage::local::create_file(&stage).unwrap();
    assert_eq!(cli("inspect", &["--thread", logical])["success"], true);
    assert!(!fs::read_to_string(dir.join(format!("{logical}.proof")))
        .unwrap()
        .contains("CANARY"));
    fs::remove_file(&map).unwrap();
    let inspect = || cli("inspect", &["--thread", logical]);
    assert_eq!(inspect()["success"], false);
    let preview = cli("repair", &["--dry-run"]);
    let token = preview["data"]["actions"][0]["id"].as_str().unwrap();
    let run = |answer: &str| cli("repair", &["--confirm", &format!("{token}={answer}")]);
    assert_eq!(run("cancel")["success"], true);
    assert!(!map.exists());
    assert_eq!(read(), before);
    assert_eq!(
        cli(
            "repair",
            &["--thread", logical, "--confirm", &format!("{token}=rebind")]
        )["success"],
        false
    );
    assert!(!map.exists());
    let again = cli("repair", &["--dry-run"]);
    let token = again["data"]["actions"][0]["id"].as_str().unwrap();
    let run = |answer: &str| cli("repair", &["--confirm", &format!("{token}={answer}")]);
    assert_eq!(run("rebind")["success"], true);
    assert_eq!(fs::read(&map).unwrap(), original);
    assert_eq!(inspect()["data"]["results"][0]["targetThreadId"], id);
    assert_eq!(read(), before);

    assert_eq!(
        cli("repair", &["--register", "--thread", id])["success"],
        false
    );
    fs::remove_file(&map).unwrap();
    for change in [
        Some(("status", json!({"type":"active"}))),
        Some(("projectId", json!(Uuid::new_v4()))),
        Some(("id", json!(Uuid::new_v4()))),
        None,
    ] {
        let changed = change.is_some();
        let hit = std::cell::Cell::new(false);
        let client = macaron_adapters::provider::Client::connect_capture(Fault(
            StdioServer::spawn(&program, &host).unwrap(),
            map.clone(),
            change,
            &hit,
        ))
        .unwrap();
        let answer = format!("{token}=rebind");
        let report = macaron_runtime::restore::repair::Repair {
            home: &home,
            host: &host,
            project,
            thread: None,
            register: false,
            inspect: false,
            dry: false,
            answers: &[&answer],
        }
        .run(macaron_adapters::PLATFORM, &client);
        drop(client);

        assert!(hit.get());
        if changed {
            assert!(report.is_none());
            assert!(!map.exists());
            assert_eq!(read(), before);
            continue;
        }
        let report = report.unwrap();
        assert_eq!(report["success"], false);
        assert_eq!(report["data"]["results"][0]["status"], "savedUnverified");
        assert_eq!(fs::read(&map).unwrap(), original);
        assert_eq!(inspect()["data"]["results"][0]["targetThreadId"], id);
        assert_eq!(read(), before);
        fs::remove_file(&map).unwrap();
    }
    let wrong = json!({"target":Uuid::new_v4(),"proof":"wrong"}).to_string();
    let write = |value: &str| {
        use std::io::Write;
        macaron_adapters::storage::local::create_file(&map)
            .unwrap()
            .write_all(value.as_bytes())
            .unwrap();
    };
    write(&wrong);
    assert_eq!(run("rebind")["success"], false);
    assert_eq!(fs::read_to_string(&map).unwrap(), wrong);
    assert_eq!(read(), before);
    fs::remove_file(&map).unwrap();
    let stale = json!({"target":id,"proof":"stale"}).to_string();
    write(&stale);
    assert_eq!(run("rebind")["success"], false);
    assert_eq!(fs::read_to_string(&map).unwrap(), stale);
    let pending = cli("repair", &[]);
    let token = pending["data"]["actions"][0]["id"].as_str().unwrap();
    let mut s = open();
    let mut fork = model;
    fork["threadId"] = json!(id);
    let second = rpc(&mut s, 1, "thread/fork", fork);
    assert_ne!(second["thread"]["id"], id);
    drop(s);
    let two = read();
    assert_eq!(two.0, 2);
    assert_eq!(two.1, before.1);
    assert_eq!(
        cli("repair", &["--confirm", &format!("{token}=rebind")])["success"],
        false
    );
    assert_eq!(fs::read_to_string(&map).unwrap(), stale);
    assert_eq!(read(), two);
    assert_eq!(cli("repair", &["--dry-run"])["data"]["actions"], json!([]));
    let mut s = open();
    rpc(
        &mut s,
        1,
        "thread/archive",
        json!({"threadId":second["thread"]["id"]}),
    );
    drop(s);
    assert_eq!(read(), before);
    assert_eq!(
        cli("repair", &["--confirm", &format!("{token}=rebind")])["success"],
        false
    );
    assert_eq!(fs::read_to_string(&map).unwrap(), stale);
    assert_eq!(read(), before);
    fs::remove_dir_all(base).unwrap();
}

// Change only the RPC response during confirmation, or disconnect after publication.
struct Fault<'a>(
    StdioServer,
    PathBuf,
    Option<(&'static str, Value)>,
    &'a std::cell::Cell<bool>,
);
impl Transport for Fault<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if self.2.is_none() && self.1.exists() {
            self.3.set(true);
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        self.0.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        let mut frame = self.0.receive()?;
        if let Some((key, value)) = &self.2 {
            if frame["result"]["thread"].is_object() {
                self.3.set(true);
                frame["result"]["thread"][*key] = value.clone();
            }
        }
        Ok(frame)
    }
    fn take_frame(&mut self) -> Option<String> {
        self.0.take_frame()
    }
    fn close(&mut self) {
        self.0.close()
    }
}

#[test]
#[ignore = "isolated RPC with embedded image and archived native target"]
fn archived_image() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (m, mut s, p, _) = Machine::new(&tmp.0);
    let model = json!({"cwd":m.root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
    let id = rpc(&mut s, 2, "thread/start", model)["thread"]["id"].clone();
    let url="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    rpc(
        &mut s,
        3,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"PRIVATE_CANARY"},{"type":"image","url":url}]}),
    );
    wait_turn(&mut s, &id);
    drop(s);
    let register = [
        "repair",
        "--register",
        "--project",
        text(&p),
        "--thread",
        text(&id),
    ];
    let pending = m.run(&register, 1);
    assert_eq!(pending["data"]["actions"][0]["resources"], 1);
    let stale = answer(&pending, 0, "register");
    let mut host = m.start();
    rpc(&mut host, 4, "thread/archive", json!({"threadId":id}));
    drop(host);
    m.run(&[&register[..], &["--confirm", &stale]].concat(), 1);
    assert!(!m.home.join(".macaron-repair").exists());
    let registered = m.confirm(&register, "register");
    let logical = text(&registered["data"]["results"][0]["logicalThreadId"]);
    let path = m.home.join(format!(".macaron-repair/{logical}.map"));
    fs::remove_file(&path).unwrap();
    let repair = ["repair", "--project", text(&p), "--thread", logical];
    let preview = m.run(&repair, 1);
    assert_eq!(preview["data"]["actions"][0]["archived"], true);
    let yes = answer(&preview, 0, "rebind");
    let done = m.run(&[&repair[..], &["--confirm", &yes]].concat(), 0);
    assert_eq!(done["data"]["results"][0]["targetThreadId"], id);
    let mut probe = m.start();
    let rows = rpc(
        &mut probe,
        1,
        "thread/list",
        json!({"archived":true,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES}),
    );
    assert_eq!(rows["data"][0]["id"], id);
    let turns = rpc(
        &mut probe,
        2,
        "thread/turns/list",
        json!({"threadId":id,"itemsView":"full","sortDirection":"asc"}),
    );
    assert!(turns.to_string().contains(url));
}
