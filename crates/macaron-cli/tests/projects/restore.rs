#[path = "encrypted.rs"]
mod encrypted;
// macOS/Linux/Windows: same CLI, two independent homes, no source RPC after copy.
use super::*;
struct Machine {
    home: PathBuf,
    host: PathBuf,
    root: PathBuf,
    store: PathBuf,
    program: PathBuf,
}
impl Machine {
    fn run(&self, args: &[&str], code: i32) -> Value {
        let out = Command::new(binary())
            .env_clear()
            .env("PATH", self.program.parent().unwrap())
            .env("HOME", &self.home)
            .env("CODEX_HOME", &self.host)
            .current_dir(&self.home)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let result: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        if args[0] != "thread" {
            assert!(!String::from_utf8_lossy(&out.stdout).contains("RISK_TEST_VALUE"))
        }
        assert_eq!(
            out.status.code(),
            Some(code),
            "{} {} {:?} {}",
            args[0],
            args.len(),
            result["error"],
            result["data"]["frozen"]
        );
        result
    }
    fn confirm(&self, args: &[&str], choice: &str) -> Value {
        let q = self.run(args, 1);
        let a = answer(&q, 0, choice);
        self.run(&[args, &["--confirm", &a]].concat(), 0)
    }
    fn configure(&self, store: &Path) -> Value {
        self.confirm(
            &[
                "setup",
                "--storage",
                "local",
                "--path",
                store.to_str().unwrap(),
                "--encrypted",
                "false",
            ],
            "save",
        )["data"]
            .clone()
    }
    fn start(&self) -> StdioServer {
        let mut s = StdioServer::spawn(&self.program, &self.host).unwrap();
        rpc(
            &mut s,
            0,
            "initialize",
            json!({"clientInfo":{"name":"restore","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
        );
        s.send(json!({"method":"initialized"})).unwrap();
        s
    }
    fn new(base: &Path) -> (Self, StdioServer, Value, String) {
        let m = Self {
            home: base.join("home"),
            host: base.join("host"),
            root: base.join("project"),
            store: base.join("archive"),
            program: env::var_os("LA03_CODEX").unwrap().into(),
        };
        for path in [&m.home, &m.host, &m.root, &m.store, &m.root.join("nested")] {
            private_dir(path)
        }
        let mut s = m.start();
        let id = rpc(
            &mut s,
            1,
            "project/create",
            json!({"name":"fixture","roots":[{"path":m.root}],"idempotencyKey":Uuid::new_v4()}),
        )["project"]["id"]
            .clone();
        m.confirm(
            &[
                "setup",
                "--storage",
                "local",
                "--path",
                m.store.to_str().unwrap(),
                "--encrypted",
                "false",
            ],
            "save",
        );
        let row = m.confirm(
            &["project", "bind", text(&id), m.root.to_str().unwrap()],
            "bind",
        );
        (m, s, id, text(&row["data"]["syncId"]).to_owned())
    }
}
fn turn(s: &mut StdioServer, n: u64, id: &Value, msg: &str) {
    rpc(
        s,
        n,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":msg}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == *id {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
}
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn restart() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"), format!("model_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 3, &id, "FIRST_RST");
    turn(&mut s, 4, &id, "SECOND_RST");
    let backup = ["backup", "--project", &sync, "--redaction", "original"];
    // A clean default-mask capture is eligible only with the new provenance.
    let old = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(old["results"][0]["originalVerified"], true);
    let clean_original = a.confirm(&backup, "original");
    assert_ne!(
        old["data"]["snapshotId"],
        clean_original["data"]["snapshotId"]
    );
    let portable = tmp.0.join("portable");
    private_dir(&portable);
    let file = portable.join("portable.bin");
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&id),
            "--output",
            file.to_str().unwrap(),
            "--redaction",
            "original",
        ],
        "original",
    );
    let snap = text(&old["data"]["snapshotId"]);
    turn(&mut s, 5, &id, "password=RISK_TEST_VALUE");
    let masked = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(masked["results"][0]["queryOnly"], true);
    assert_eq!(masked["results"][0]["originalVerified"], false);
    a.confirm(
        &["backup", "--project", &sync, "--offline-read", "grant"],
        "grant",
    );
    let before = files(&a.store);
    let pending = a.run(&backup, 1);
    assert!(pending["data"]["risks"].as_str().is_some_and(|v| v != "{}"));
    a.run(&[&backup[..], &["--non-interactive"]].concat(), 1);
    let cancelled = answer(&pending, 0, "original");
    let cancel = answer(&pending, 0, "cancel");
    a.run(&[&backup[..], &["--confirm", &cancel]].concat(), 1);
    assert!(files(&a.store) == before);
    a.run(&[&backup[..], &["--confirm", &cancelled]].concat(), 1);
    assert!(files(&a.store) == before);
    let stale = answer(&a.run(&backup, 1), 0, "original");
    turn(&mut s, 6, &id, "CHANGED_RST");
    a.run(&[&backup[..], &["--confirm", &stale]].concat(), 1);
    assert!(files(&a.store) == before);
    let live = answer(&a.run(&backup, 1), 0, "original");
    let elsewhere = tmp.0.join("moved");
    fs::rename(&a.store, &elsewhere).unwrap();
    private_dir(&a.store);
    a.run(&[&backup[..], &["--confirm", &live]].concat(), 1);
    assert!(
        files(&a.store).is_empty()
            && files(&elsewhere).into_values().collect::<Vec<_>>()
                == before.into_values().collect::<Vec<_>>()
    );
    fs::remove_dir(&a.store).unwrap();
    fs::rename(elsewhere, &a.store).unwrap();
    let new = a.confirm(&backup, "original");
    assert_ne!(new["data"]["snapshotId"], snap);
    let original = text(&new["data"]["snapshotId"]);
    let ordinary = ["thread", "read", text(&id), "--snapshot", original];
    a.run(&ordinary, 1);
    a.run(
        &[
            "thread",
            "read",
            text(&id),
            "--snapshot",
            text(&clean_original["data"]["snapshotId"]),
        ],
        1,
    );
    let visible = a.run(&["snapshot", "list"], 0);
    assert_eq!(visible["data"]["items"].as_array().unwrap().len(), 2);
    assert!(!visible.to_string().contains(original));
    a.run(&["thread", "list", "--snapshot", original], 1);
    a.run(&["thread", "turns", text(&id), "--snapshot", original], 1);
    let safe = a.run(
        &[
            "thread",
            "read",
            text(&id),
            "--snapshot",
            text(&masked["data"]["snapshotId"]),
        ],
        0,
    );
    assert!(!safe.to_string().contains("RISK_TEST_VALUE"));
    let request = ["restore", "--snapshot", original, "--thread", text(&id)];
    let personal = [&ordinary[..], &["--replica", a.store.to_str().unwrap()]].concat();
    a.run(&personal, 1);
    let permit = answer(&a.run(&request, 1), 1, "grant");
    a.run(&[&request[..], &["--confirm", &permit]].concat(), 1);
    assert!(a.run(&personal, 0).to_string().contains("RISK_TEST_VALUE"));
    a.run(&ordinary, 1);
    let withdraw = answer(&a.run(&request, 1), 1, "revoke");
    a.run(&[&request[..], &["--confirm", &withdraw]].concat(), 0);
    a.run(&personal, 1);
    drop(s);
    let replica = tmp.0.join("copy");
    private_dir(&replica);
    for (p, bytes) in files(&a.store) {
        let copy = replica.join(p.file_name().unwrap());
        fs::copy(p, &copy).unwrap();
        mode(&copy, 0o600);
        assert!(fs::read(copy).unwrap() == bytes)
    }
    fs::rename(tmp.0.join("a"), tmp.0.join("offline")).unwrap();
    let copy = replica.to_str().unwrap();
    let read = [
        "thread",
        "read",
        text(&id),
        "--snapshot",
        snap,
        "--replica",
        copy,
    ];
    b.run(&read, 1);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--thread",
        text(&id),
        "--replica",
        copy,
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let mut second = args;
    second[2] = text(&masked["data"]["snapshotId"]);
    b.run(&second, 1);
    second[2] = text(&new["data"]["snapshotId"]);
    let latest = b.run(&second, 1);
    assert_eq!(latest["data"]["messages"], 8);
    let access = answer(&latest, 1, "grant");
    b.run(&[&second[..], &["--confirm", &access]].concat(), 1);
    let mut latest_read = read;
    latest_read[4] = second[2];
    let saved = b.run(&latest_read, 0);
    assert!(saved.to_string().contains("RISK_TEST_VALUE"));
    b.run(&read, 1);
    let latest = b.run(&second, 1);
    let refused = answer(&latest, 0, "restore");
    assert_eq!(
        b.run(&[&second[..], &["--confirm", &refused]].concat(), 1)["data"]["prepared"],
        false
    );
    let revoke = answer(&latest, 1, "revoke");
    b.run(&[&second[..], &["--confirm", &revoke]].concat(), 0);
    b.run(&latest_read, 1);
    b.run(&[&second[..], &["--confirm", &access]].concat(), 1);
    b.run(&latest_read, 1);
    let mut unknown = args;
    let missing = Uuid::new_v4().to_string();
    unknown[2] = &missing;
    b.run(&unknown, 1);
    let archive = files(&replica);
    let (marker, raw) = archive
        .iter()
        .find(|(_, bytes)| {
            serde_json::from_slice::<Value>(bytes)
                .is_ok_and(|v| v["version"]["snapshot"] == snap && v["generation"] == 1)
        })
        .unwrap();
    fs::remove_file(marker).unwrap();
    b.run(&args, 1);
    fs::write(marker, raw).unwrap();
    mode(marker, 0o600);
    // Compare a detached read-only replica with the same bytes after
    // joining that repository under an independent target device.
    let (c, c_server, c_project, _) = Machine::new(&tmp.0.join("joined"));
    drop(c_server);
    let original_config = c.run(&["setup"], 0)["data"].clone();
    let mut external = args;
    external[10] = c.root.to_str().unwrap();
    let first = c.run(&external, 1);
    let permit = answer(&first, 1, "grant");
    c.run(&[&external[..], &["--confirm", &permit]].concat(), 1);
    c.run(&read, 0);
    assert_eq!(c.run(&["setup"], 0)["data"], original_config);
    assert!(archive == files(&replica));
    let previous = c.run(&external, 1);
    let stale = answer(&previous, 0, "restore");
    let stale_revoke = answer(&previous, 1, "revoke");
    let joined = c.configure(&replica);
    assert_eq!(joined["device"], original_config["device"]);
    assert_ne!(joined["device"], first["data"]["sourceDevice"]);
    assert_eq!(joined["repository"], first["data"]["dataset"]);
    assert_ne!(joined["repository"], original_config["repository"]);
    assert_eq!(joined["bound"], false);
    c.run(&read, 1);
    c.run(&["snapshot", "list"], 1);
    let local = [&external[..5], &external[7..]].concat();
    c.run(&[&local[..], &["--dry-run"]].concat(), 1);
    c.confirm(
        &[
            "project",
            "bind",
            text(&c_project),
            c.root.to_str().unwrap(),
        ],
        "bind",
    );
    c.run(&read, 1);
    c.run(&read[..5], 1);
    c.run(&[&local[..5], &["--dry-run"]].concat(), 1);
    let preview = c.run(&[&local[..], &["--dry-run"]].concat(), 0);
    assert_eq!(preview["data"]["readGranted"], false);
    assert_eq!(preview["data"]["targetProject"], c_project);
    c.run(&[&external[..], &["--confirm", &stale]].concat(), 1);
    c.run(&[&external[..], &["--confirm", &permit]].concat(), 1);
    assert!(files_for_intent(&c.home).is_empty());
    let q = c.run(&local, 1);
    let accept = answer(&q, 0, "restore");
    let allow = answer(&q, 1, "grant");
    let restored = c.run(
        &[&local[..], &["--confirm", &accept, "--confirm", &allow]].concat(),
        0,
    );
    let joined_id = &restored["data"]["targetThreadId"];
    assert!(joined_id.is_string());
    c.run(&read, 0);
    c.run(&read[..5], 1);
    c.run(&[&local[..], &["--confirm", &stale_revoke]].concat(), 1);
    c.run(&read, 0);
    let intent = files_for_intent(&c.home);
    assert_eq!(c.configure(&c.store), original_config);
    c.run(&read, 0);
    c.run(&[&local[..], &["--dry-run"]].concat(), 1);
    let collision = c.run(&external, 1);
    assert_eq!(collision["data"]["frozen"], true);
    let withdraw = answer(&collision, 0, "revoke");
    c.run(&[&external[..], &["--confirm", &withdraw]].concat(), 0);
    c.run(&read, 1);
    assert_eq!(files_for_intent(&c.home), intent);
    c.configure(&replica);
    c.run(&read, 0);
    let repeated = c.confirm(&local, "restore");
    assert_eq!(repeated["data"]["targetThreadId"], *joined_id);
    assert_eq!(files_for_intent(&c.home), intent);
    assert!(archive == files(&replica));
    // Reproduce #62's local layout on an isolated, already prepared target.
    let base = intent.keys().find(|p| p.extension().is_none()).unwrap();
    let v2: Value = serde_json::from_slice(&intent[base]).unwrap();
    let old = &v2["association"];
    fs::write(base, old.to_string()).unwrap();
    fs::write(
        base.with_extension("ready"),
        json!([old, joined_id]).to_string(),
    )
    .unwrap();
    fs::remove_file(base.with_extension("handed")).unwrap();
    let old_files = files_for_intent(&c.home);
    let old_result = c.confirm(&local, "restore");
    assert_eq!(old_result["data"]["association"], "legacyReadOnly");
    assert_eq!(old_result["data"]["targetThreadId"], *joined_id);
    assert_eq!(files_for_intent(&c.home), old_files);
    fs::write(base.with_extension("ready"), json!([old, id]).to_string()).unwrap();
    let damaged = files_for_intent(&c.home);
    let retry = answer(&c.run(&local, 1), 0, "restore");
    assert_eq!(
        c.run(&[&local[..], &["--confirm", &retry]].concat(), 1)["data"]["frozen"],
        true
    );
    assert_eq!(files_for_intent(&c.home), damaged);
    let nested = b.root.join("nested");
    let stale = answer(&b.run(&args, 1), 0, "restore");
    fs::remove_dir(&nested).unwrap();
    b.run(&args, 1);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&portable, &nested).unwrap();
        b.run(&args, 1);
        fs::remove_file(&nested).unwrap();
    }
    private_dir(&nested);
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert!(!fs::read_dir(b.home.join(".macaron"))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("restore-")));
    let preview = b.run(&[&args[..], &["--dry-run"]].concat(), 0);
    assert_eq!(preview["data"]["cwd"], json!(nested));
    assert!(!fs::read_dir(b.home.join(".macaron"))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("restore-")));
    let q = b.run(&args, 1);
    let yes = answer(&q, 0, "restore");
    let grant = answer(&q, 1, "grant");
    let applied = b.run(
        &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
        0,
    );
    let target = &applied["data"]["targetThreadId"];
    assert_ne!(target, &id);
    let history = b.run(&read, 0);
    assert_eq!(
        history["data"]["versions"][0]["turns"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let retry = b.confirm(&args, "restore");
    assert_eq!(retry["data"]["targetThreadId"], *target);
    assert!(archive == files(&replica));
    assert!(rx.try_recv().is_err());
    let mut restarted = b.start();
    let r = rpc(
        &mut restarted,
        10,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["projectId"], dest);
    assert_eq!(r["thread"]["cwd"], json!(nested));
    assert_eq!(r["thread"]["turns"], json!([]));
    let resumed = rpc(
        &mut restarted,
        11,
        "thread/resume",
        json!({"threadId":target,"projectId":dest,"cwd":nested,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    assert_eq!(resumed["thread"]["id"], *target);
    turn(&mut restarted, 12, target, "NEW_RST");
    let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let actual: Vec<_> = request["input"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| {
            let t = i["content"][0]["text"].as_str()?;
            matches!(t, "FIRST_RST" | "SECOND_RST" | "LA05_CANARY" | "NEW_RST")
                .then(|| (text(&i["role"]), t))
        })
        .collect();
    assert_eq!(
        actual,
        [
            ("user", "FIRST_RST"),
            ("assistant", "LA05_CANARY"),
            ("user", "SECOND_RST"),
            ("assistant", "LA05_CANARY"),
            ("user", "NEW_RST")
        ]
    );
    let r = rpc(
        &mut restarted,
        13,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["turns"].as_array().unwrap().len(), 1);

    let receipts = files_for_intent(&b.home);
    let paused = b.run(
        &[
            &args[..],
            &["--confirm", &answer(&b.run(&args, 1), 0, "restore")],
        ]
        .concat(),
        1,
    );
    assert_eq!(paused["data"]["frozen"], true);
    drop(restarted);
    let paused = b.run(
        &[
            &args[..],
            &["--confirm", &answer(&b.run(&args, 1), 0, "restore")],
        ]
        .concat(),
        1,
    );
    assert_eq!(paused["data"]["frozen"], true);
    assert_eq!(files_for_intent(&b.home), receipts);
    let mut after = b.start();
    let user = rpc(
        &mut after,
        1,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(user["thread"]["turns"], r["thread"]["turns"]);
    drop(after);
    let package = b.confirm(&["restore", "--source", file.to_str().unwrap()], "restore");
    assert_ne!(package["data"]["threadId"], *target);
    // Deliver a real write but drop the reply between Transport and Provider.
    for (case, method) in [
        "thread/start",
        "thread/inject_items",
        "thread/attachment/add",
    ]
    .into_iter()
    .flat_map(|m| [(true, m), (false, m)])
    {
        let (m, host, _, _) =
            Machine::new(&tmp.0.join(format!("{}-{case}", method.replace('/', "-"))));
        drop(host);
        let mut input = args;
        input[10] = m.root.to_str().unwrap();
        let prompt = m.run(&input, 1);
        let token = text(&prompt["confirmations"][0]["id"]);
        use macaron_core::{
            backup::restore::{Replica, Restore},
            provider::Client,
        };
        let restore = Restore {
            from_default: false,
            home: &m.home,
            host: &m.host,
            replica: Replica {
                root: &replica,
                snapshot: snap,
                thread: text(&id),
            },
            map: Some((&sync, Some(input[9]), input[10])),
        };
        let lost = std::rc::Rc::new(std::cell::Cell::new(false));
        let read_id = text(&prompt["confirmations"][1]["id"]);
        let outcome = restore
            .execute(&[(token, "restore"), (read_id, "grant")], false, || {
                let concurrent = restore
                    .execute::<Lost>(&[(token, "restore")], false, || {
                        panic!("locked operation must not connect")
                    })
                    .unwrap();
                assert_eq!(concurrent["data"]["frozen"], true);
                let host = StdioServer::spawn(&m.program, &m.host).ok()?;
                Client::connect_restore(Lost {
                    host,
                    method,
                    before: case,
                    drop_id: None,
                    observed: lost.clone(),
                })
                .ok()
            })
            .unwrap();
        assert!(lost.get());
        assert_eq!(outcome["data"]["frozen"], true);
        m.run(&read, 0);
        let before = || files_for_intent(&m.home);
        let intent = before();
        assert!(!intent.is_empty());
        if method == "thread/attachment/add" {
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
            assert_eq!(original.len(), usize::from(!case));
            let params = json!({"threadId":dest,"includeTurns":true});
            assert_eq!(
                rpc(&mut other, 2, "thread/read", params.clone())["thread"]["turns"],
                json!([])
            );
            if case {
                rpc(&mut other, 3, "thread/resume", json!({"threadId":dest}));
                let mut observer = m.start();
                assert_eq!(
                    rpc(&mut observer, 1, "thread/read", params.clone())["thread"]["status"]
                        ["type"],
                    "notLoaded"
                );
                let answer = answer(&m.run(&input, 1), 0, "restore");
                let stopped = m.run(&[&input[..], &["--confirm", &answer]].concat(), 1);
                assert_eq!(stopped["data"]["frozen"], true);
                assert_eq!(before(), intent);
                assert!(links(&mut other, 4).is_empty());
            }
            drop(other);
            if case {
                let q = m.run(&input, 1);
                let mut connections = 0;
                let interrupted = restore
                    .execute(
                        &[(text(&q["confirmations"][0]["id"]), "restore")],
                        false,
                        || {
                            connections += 1;
                            if connections == 2 {
                                return None;
                            }
                            Client::connect_restore(StdioServer::spawn(&m.program, &m.host).ok()?)
                                .ok()
                        },
                    )
                    .unwrap();
                assert_eq!(connections, 2);
                assert_eq!(interrupted["data"]["frozen"], true);
                assert!(before().contains_key(&created.with_extension("handed")));
            }
            let done = m.confirm(&input, "restore");
            assert_eq!(done["data"]["targetThreadId"], dest);
            assert_eq!(done["data"]["operationId"], prompt["data"]["operationId"]);
            assert_eq!(done["data"]["listed"], false);
            assert_eq!(done["data"]["association"], "verified");
            assert_eq!(done["data"]["reused"], true);
            let mut probe = m.start();
            let after = links(&mut probe, 1);
            assert_eq!(after.len(), 1);
            if !case {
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
            assert_eq!(m.confirm(&input, "restore")["data"]["targetThreadId"], dest);
            assert_eq!(before(), final_state);
            assert_eq!(links(&mut probe, 4), after);
            if !case {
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
                let yes = answer(&m.run(&input, 1), 0, "restore");
                let retry = m.run(&[&input[..], &["--confirm", &yes]].concat(), 1);
                assert_eq!(retry["data"]["frozen"], true);
                assert_eq!(before(), final_state);
                assert_eq!(links(&mut probe, 9), after);
            }
            assert!(archive == files(&replica));
            continue;
        }
        let unavailable = tmp.0.join("absent-host");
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
                .execute::<Lost>(&[(revoke, "revoke")], false, || {
                    panic!("revoke must not connect")
                })
                .unwrap()
        };
        assert_eq!(reply["success"], true);
        assert_eq!(reply["data"]["frozen"], true);
        m.run(&read, 1);
        assert_eq!(before(), intent);
        let replay = restore
            .execute::<Lost>(&[(token, "restore"), (read_id, "grant")], false, || {
                panic!("no replay")
            })
            .unwrap();
        assert_eq!(replay["data"]["frozen"], true);
        m.run(&read, 1);
        let retry = restore
            .execute::<Lost>(&[(token, "restore")], false, || {
                panic!("must not reconnect")
            })
            .unwrap();
        assert_eq!(retry["data"]["frozen"], true);
    }
}

struct Lost {
    host: StdioServer,
    method: &'static str,
    before: bool,
    drop_id: Option<Value>,
    observed: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Transport for Lost {
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if frame["method"] == self.method {
            if self.before {
                self.observed.set(true);
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            self.drop_id = Some(frame["id"].clone())
        }
        self.host.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        let frame = self.host.receive()?;
        if Some(&frame["id"]) == self.drop_id.as_ref() && frame.get("result").is_some() {
            self.observed.set(true);
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(frame)
    }
    fn close(&mut self) {
        self.host.close()
    }
}

fn files_for_intent(home: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("restore-"))
        .map(|e| (e.path(), fs::read(e.path()).unwrap()))
        .collect()
}

// All platforms: a live source may advance without replacing the selected version.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn retry_pinned_version_after_publication() {
    use macaron_core::{
        backup::restore::{Replica, Restore},
        provider::Client,
    };
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut source, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, server, _, _) = Machine::new(&tmp.0.join("target"));
    drop(server);
    let endpoint = responder();
    let start = json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
    let thread = rpc(&mut source, 2, "thread/start", start.clone())["thread"]["id"].clone();
    turn(&mut source, 3, &thread, "V1");
    let publish =
        || a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone();
    let v1 = publish();
    let args = [
        "restore",
        "--snapshot",
        text(&v1),
        "--thread",
        text(&thread),
        "--replica",
        a.store.to_str().unwrap(),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let op = Restore {
        home: &b.home,
        host: &b.host,
        from_default: false,
        replica: Replica {
            root: &a.store,
            thread: text(&thread),
            snapshot: text(&v1),
        },
        map: Some((&sync, Some(args[9]), args[10])),
    };
    let lost = std::rc::Rc::new(std::cell::Cell::new(false));
    let ask = || b.run(&args, 1);
    let q = ask();
    let pending = op
        .execute(
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(Lost {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    method: "thread/attachment/add",
                    before: true,
                    drop_id: None,
                    observed: lost.clone(),
                })
                .ok()
            },
        )
        .unwrap();
    assert!(lost.get() && pending["data"]["frozen"] == true);
    let state = || files_for_intent(&b.home);
    let initial = state();
    let created = initial
        .keys()
        .find(|p| p.extension().is_some_and(|e| e == "created"))
        .unwrap();
    let id: Value = serde_json::from_slice(&initial[created]).unwrap();
    let stale = answer(&ask(), 0, "restore");
    turn(&mut source, 4, &thread, "V2");
    let v2 = publish();
    assert_ne!(v1, v2);
    let archive = files(&a.store);
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert_eq!(state(), initial);
    let links = || {
        rpc(
            &mut b.start(),
            1,
            "thread/attachment/list",
            json!({"threadId":id}),
        )["data"]
            .clone()
    };
    assert_eq!(links(), json!([]));
    let fresh = ask();
    assert_eq!(fresh["confirmations"][0]["subject"], "restore");
    assert_ne!(answer(&fresh, 0, "restore"), stale);
    let retry = |q: &Value, readonly: bool| {
        op.execute(
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(RetryGuard {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    readonly,
                })
                .ok()
            },
        )
        .unwrap()
    };
    let done = retry(&fresh, false);
    assert_eq!(done["data"]["targetThreadId"], id);
    assert_eq!(done["data"]["reused"], true);
    assert!(files(&a.store) == archive);
    let linked = links();
    assert_eq!(linked.as_array().unwrap().len(), 1);
    let owners = rpc(
        &mut b.start(),
        1,
        "thread/attachmentOwner/list",
        json!({"identityKey":linked[0]["identityKey"],"attachmentType":linked[0]["attachmentType"]}),
    );
    assert_eq!(owners["data"], json!([{"threadId":id,"archived":false}]));
    let handed = state();
    assert_eq!(handed.len(), initial.len() + 1);
    turn(&mut source, 5, &thread, "V3");
    let v3 = publish();
    assert_ne!(v3, v2);
    let reused = retry(&ask(), true);
    assert_eq!(reused["data"]["targetThreadId"], id);
    assert_eq!(b.confirm(&args, "restore")["data"]["targetThreadId"], id);
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);

    let other = rpc(&mut source, 6, "thread/start", start)["thread"]["id"].clone();
    turn(&mut source, 7, &other, "remaining");
    let v4 = publish();
    assert_ne!(v4, v3);
    let previous = ask();
    rpc(
        &mut source,
        8,
        "thread/metadata/update",
        json!({"threadId":thread,"projectId":""}),
    );
    // The CLI correctly refuses to publish inferred deletion. Exercise an
    // incoming catalog that actually omits this member via the Local adapter.
    let refused = a.run(&["backup", "--project", &sync], 1);
    assert!(text(&refused["error"]).contains("本机枚举缺少已保存会话"));
    assert_eq!(ask()["confirmations"], previous["confirmations"]);
    append_without_member(
        &a.store,
        &previous["data"],
        text(&project),
        text(&thread),
        text(&other),
    );
    let stale = answer(&previous, 0, "restore");
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert!(ask()["confirmations"].is_null());
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);
    assert_eq!(
        rpc(
            &mut b.start(),
            1,
            "thread/read",
            json!({"threadId":id,"includeTurns":true})
        )["thread"]["turns"],
        json!([])
    );
}

struct RetryGuard {
    host: StdioServer,
    readonly: bool,
}
impl Transport for RetryGuard {
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        match frame["method"].as_str() {
            Some("thread/start" | "thread/inject_items") => panic!("must not replay"),
            Some("thread/resume" | "thread/attachment/add") if self.readonly => {
                panic!("already handed off")
            }
            _ => self.host.send(frame),
        }
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.host.receive()
    }
    fn close(&mut self) {
        self.host.close()
    }
}

fn append_without_member(root: &Path, preview: &Value, project: &str, removed: &str, other: &str) {
    use macaron_core::{
        backup::{self, Scope},
        local::Local,
        storage::ObjectStore,
    };
    let mut store = Local::open(root).unwrap();
    let scope = Scope {
        dataset: text(&preview["dataset"]),
        device: Uuid::parse_str(text(&preview["sourceDevice"])).unwrap(),
        sync_id: text(&preview["projectId"]),
        native_project: project,
        threads: &[other],
    };
    let name = format!(
        "device:{}:{}",
        scope.device,
        ObjectRef::seal(scope.dataset.as_bytes())
            .sha256
            .map(|x| format!("{x:02x}"))
            .concat()
    );
    let head = store.read_ref(&name).unwrap();
    let mut catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let mut version = backup::versions(&store, &scope).unwrap().pop().unwrap();
    let mut manifest: Value =
        serde_json::from_slice(&store.get(&version.manifest.key()).unwrap()).unwrap();
    let members = manifest["members"].as_array_mut().unwrap();
    assert_eq!(members.len(), 2);
    members.retain(|m| m["thread"] != removed);
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["thread"], other);
    version.snapshot = Uuid::new_v4().to_string();
    manifest["snapshot"] = json!(version.snapshot);
    let mut put = |v: Value| {
        let raw = serde_json::to_vec(&v).unwrap();
        let object = ObjectRef::seal(&raw);
        store.put(&object.key(), &raw).unwrap();
        object
    };
    version.manifest = put(manifest);
    catalog["versions"]
        .as_array_mut()
        .unwrap()
        .push(json!(version));
    let next = put(catalog);
    store
        .compare_exchange(&name, Some(head.version), &next.key())
        .unwrap();
    assert_eq!(backup::skipped(&store, &scope, &version).unwrap(), 0);
}

// macOS, Linux and Windows: identical byte, grant and post-restart assertions.
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn media_roundtrip() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    const PNG:&str="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"), format!("model_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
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
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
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

// Same expectations on all three hosts. Reuse the encrypted Local driver's
// isolated prompt and in-memory system store, including for locked requests.
#[test]
#[ignore = "isolated Codex 0.180.0, encrypted Local CLI dispatch"]
fn media_locked() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, _) = Machine::new(&tmp.0.join("source"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("target"));
    drop(other);
    let repo = tmp.0.join("encrypted");
    private_dir(&repo);
    let root = repo.to_str().unwrap();
    let invoke = |m: &Machine, args: &[&str], kind: &str, code: u8| {
        let output = Command::new(env::current_exe().unwrap())
            .env_clear()
            .env("HOME", &m.home)
            .env("CODEX_HOME", &m.host)
            .env("PATH", m.program.parent().unwrap())
            .env(
                "VAULT_ARGS",
                json!([args, &["--json"]].concat()).to_string(),
            )
            .env("FIXTURE_KIND", kind)
            .env("EXPECTED_STATUS", code.to_string())
            .args([
                "--ignored",
                "--exact",
                "offline::restore::encrypted::driver",
                "--nocapture",
            ])
            .current_dir(&m.home)
            .output()
            .unwrap();
        let v: Value = std::str::from_utf8(&output.stdout)
            .unwrap()
            .lines()
            .find_map(|l| serde_json::from_str(l).ok())
            .unwrap();
        assert!(output.status.success(), "{} {:?}", args[0], v["error"]);
        v
    };
    let configure = |m: &Machine, project: &Value, kind: &str| {
        let setup = [
            "setup",
            "--storage",
            "local",
            "--path",
            root,
            "--encrypted",
            "true",
        ];
        let yes = answer(&invoke(m, &setup, kind, 1), 0, "save");
        invoke(m, &[&setup[..], &["--confirm", &yes]].concat(), kind, 0);
        let bind = [
            "project",
            "bind",
            text(project),
            m.root.to_str().unwrap(),
            "--unlock",
        ];
        let yes = answer(&invoke(m, &bind, "recovery", 1), 0, "bind");
        let result = invoke(
            m,
            &[&bind[..], &["--confirm", &yes]].concat(),
            "recovery",
            0,
        );
        text(&result["data"]["syncId"]).to_owned()
    };
    let sync = configure(&a, &project, "create");
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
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
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
    drop(s);
    let backup = [
        "backup",
        "--project",
        &sync,
        "--redaction",
        "original",
        "--allow-image",
        image.to_str().unwrap(),
        "--unlock",
    ];
    let before = files(&repo);
    invoke(&a, &backup[..7], "locked", 1);
    assert!(files(&repo) == before);
    let yes = answer(&invoke(&a, &backup, "recovery", 1), 0, "original");
    let saved = invoke(
        &a,
        &[&backup[..], &["--confirm", &yes]].concat(),
        "recovery",
        0,
    );
    let snap = text(&saved["data"]["snapshotId"]);
    fs::remove_file(&image).unwrap();
    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    configure(&b, &dest, "recovery");
    let sealed = files(&repo);
    for bytes in sealed.values() {
        for sample in [
            raw.as_slice(),
            png.as_bytes(),
            b"MEDIA_PRIVATE",
            b"media-private.png",
        ] {
            assert!(!bytes.windows(sample.len()).any(|s| s == sample))
        }
    }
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
        "--unlock",
    ];
    let q = invoke(&b, &args, "recovery", 1);
    assert_eq!(q["data"]["resources"], 1, "{:?}", q["error"]);
    let yes = answer(&q, 0, "restore");
    let grant = answer(&q, 1, "grant");
    let apply = [&args[..], &["--confirm", &yes, "--confirm", &grant]].concat();
    invoke(&b, &apply, "wrong-recovery", 1);
    invoke(&b, &[&args[..9], &apply[10..]].concat(), "locked", 1);
    assert!(files_for_intent(&b.home).is_empty());
    let done = invoke(&b, &apply, "recovery", 0);
    assert_eq!(done["data"]["prepared"], true);
    let read = [
        "thread",
        "read",
        text(&id),
        "--snapshot",
        snap,
        "--replica",
        root,
        "--unlock",
    ];
    let opened = invoke(&b, &read, "recovery", 0);
    assert!(
        opened["data"]["versions"][0]["resources"][0]["url"]
            == format!("data:image/png;base64,{png}")
    );
    let locked = invoke(&b, &read[..7], "locked", 1);
    assert!(!locked.to_string().contains(png));
    assert!(files(&repo) == sealed);
}

// macOS/Linux/Windows: record numbers refer to all effective entries, including replies.
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn media_positions() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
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
        loop {
            let e = s.receive().unwrap();
            if e["method"] == "turn/completed" && e["params"]["threadId"] == mixed {
                assert_eq!(e["params"]["turn"]["status"], "completed");
                break;
            }
        }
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
