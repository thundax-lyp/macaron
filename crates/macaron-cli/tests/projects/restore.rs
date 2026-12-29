mod encrypted {
    include!("encrypted.rs");
    // Identical expectations on macOS, Linux and Windows.
    #[test]
    #[ignore = "requires official Codex 0.180.0"]
    fn sealed_default_batch() {
        let tmp = Temp(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        let (a, mut host, project, _) = Machine::new(&tmp.0.join("publisher"));
        let repo = tmp.0.join("vault");
        private_dir(&repo);
        a.encrypted(&repo, "create");
        let sync = a.rebind(&project, "recovery");
        let free = scope::add(&mut host, 10, &a.root, &Value::Null);
        scope::add(&mut host, 12, &a.root, &project);
        drop(host);
        let backup = ["backup", "--unlock"];
        let token = answer(&a.vault(&backup, "recovery", 1), 0, "mask");
        let apply = [&backup[..], &["--confirm", &token]].concat();
        let saved = a.vault(&apply, "recovery", 0);
        assert_eq!(saved["data"]["encrypted"], true);
        assert_eq!(saved["results"].as_array().unwrap().len(), 2);
        let before = files(&repo);
        scope::lost_receipt(&a, &repo, &saved, || a.vault(&apply, "recovery", 0));
        let retry = a.vault(&apply, "recovery", 0);
        assert_eq!(retry["data"]["changed"], false);
        assert_eq!(
            text(&retry["data"]["batchId"]),
            text(&saved["data"]["batchId"])
        );
        let (b, server, target, _) = Machine::new(&tmp.0.join("destination"));
        drop(server);
        b.encrypted(&repo, "recovery");
        b.rebind(&target, "recovery");
        let map = format!("default={}", b.root.display());
        let args = ["restore", "--project", "default", "--map", &map, "--unlock"];
        let q = b.vault(&args, "recovery", 1);
        let permit = answer(&q, 0, "restore");
        let apply = [&args[..], &["--confirm", &permit]].concat();
        b.vault(&apply, "wrong-recovery", 1);
        assert!(b.host_threads().is_empty());
        let restored = b.vault(&apply, "recovery", 0);
        assert_eq!(restored["results"][0]["threadId"], free);
        assert_eq!(restored["results"][0]["association"], "verified");
        let id = &restored["results"][0]["targetThreadId"];
        let read = rpc(
            &mut b.start(),
            6,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(read["thread"]["projectId"], target);
        let prior = files_for_intent(&b.home);
        let again = answer(&b.vault(&args, "recovery", 1), 0, "restore");
        let retry = b.vault(&[&args[..], &["--confirm", &again]].concat(), "recovery", 0);
        assert_eq!(retry["results"][0]["targetThreadId"], *id);
        assert_eq!(retry["results"][0]["reused"], true);
        assert!(prior == files_for_intent(&b.home));
        assert!(files(&repo) == before);
        assert!(saved["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["projectId"] == sync));
    }

    // All three platforms use the same isolated CLI driver and memory vault.
    #[test]
    #[ignore = "set LA03_CODEX to Codex 0.180.0"]
    fn encrypted_project_plan() {
        let tmp = Temp(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        let (a, mut host, project, _) = Machine::new(&tmp.0.join("publisher"));
        let repo = tmp.0.join("vault");
        private_dir(&repo);
        a.encrypted(&repo, "create");
        let sync = a.rebind(&project, "recovery");
        let endpoint = responder();
        let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(&mut host, 3, &id, "ENCRYPTED_PROJECT_RST");
        drop(host);
        let backup = ["backup", "--project", &sync, "--unlock"];
        let yes = answer(&a.vault(&backup, "recovery", 1), 0, "mask");
        let saved = a.vault(&[&backup[..], &["--confirm", &yes]].concat(), "recovery", 0);
        let (b, server, target, _) = Machine::new(&tmp.0.join("destination"));
        drop(server);
        b.encrypted(&repo, "recovery");
        b.rebind(&target, "recovery");
        let before = files(&repo);
        let args = [
            "restore",
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let unlocked = [&args[..], &["--unlock"]].concat();
        let locked_preview = b.vault(&[&args[..], &["--dry-run"]].concat(), "locked", 1);
        assert!(locked_preview.get("results").is_none());
        let q = b.vault(&unlocked, "recovery", 1);
        assert_eq!(q["data"]["snapshotId"], saved["data"]["snapshotId"]);
        assert_eq!(q["results"][0]["decision"], "prepare");
        let permit = answer(&q, 0, "restore");
        let confirm = ["--confirm", &permit];
        let apply = [&unlocked[..], &confirm].concat();
        let locked = b.vault(&[&args[..], &confirm].concat(), "locked", 1);
        assert!(locked.get("results").is_none());
        b.vault(&apply, "wrong-recovery", 1);
        assert!(files_for_intent(&b.home).is_empty());
        assert!(b.host_threads().is_empty());
        assert!(before == files(&repo));
        let done = b.vault(&apply, "recovery", 0);
        let item = &done["results"][0];
        assert_eq!(item["threadId"], id);
        assert_eq!(item["association"], "verified");
        assert_eq!(item["prepared"], true);
        let verify = || {
            b.verify_handoff(&json!({"data":{"operationId":item["preview"]["operationId"],"targetThreadId":item["targetThreadId"]}}))
        };
        verify();
        let after = files_for_intent(&b.home);
        let again = answer(&b.vault(&unlocked, "recovery", 1), 0, "restore");
        b.vault(&[&args[..], &["--confirm", &again]].concat(), "locked", 1);
        assert!(files_for_intent(&b.home) == after);
        let retry = b.vault(
            &[&unlocked[..], &["--confirm", &again]].concat(),
            "recovery",
            0,
        );
        assert_eq!(retry["results"][0]["reused"], true);
        assert_eq!(
            retry["results"][0]["targetThreadId"],
            item["targetThreadId"]
        );
        verify();
        let check = rpc(
            &mut b.start(),
            6,
            "thread/read",
            json!({"threadId":item["targetThreadId"],"includeTurns":false}),
        );
        assert_eq!(check["thread"]["projectId"], target);
        assert!(before == files(&repo));
    }
}
// macOS/Linux/Windows: same CLI, two independent homes, no source RPC after copy.
use super::*;
struct Machine {
    home: PathBuf,
    host: PathBuf,
    root: PathBuf,
    store: PathBuf,
    program: PathBuf,
}
// Select the Windows backend only for synthetic hosts running shell tools.
// The thread retains its own approval, filesystem and network restrictions.
#[cfg(windows)]
const SHELL_BACKEND: &str = "[windows]\nsandbox = \"unelevated\"\n";
#[cfg(unix)]
const SHELL_BACKEND: &str = "";

impl Machine {
    // Exercise default behavior on a real host with no local budget contract.
    fn without_budget(&self, run: impl FnOnce() -> Value) -> Value {
        let path = self.home.join(".macaron/context-budget.json");
        let saved = path.with_extension("offline");
        fs::rename(&path, &saved).unwrap();
        let result = run();
        fs::rename(saved, path).unwrap();
        result
    }
    fn budget_gate(&self, run: impl FnOnce() -> Value) {
        let before = files_for_intent(&self.home);
        let report = self.without_budget(run);
        let error = report["results"][0]["error"]
            .as_str()
            .or_else(|| report["error"].as_str())
            .unwrap();
        assert!(error.contains("context-budget.json"));
        assert!(before == files_for_intent(&self.home));
    }
    fn run(&self, args: &[&str], code: i32) -> Value {
        self.run_with(&binary(), args, code)
    }
    fn command(&self, bin: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut command = Command::new(bin);
        let program = self.program.parent().unwrap();
        command
            .env_clear()
            .env("PATH", program)
            .env("HOME", &self.home)
            .env("CODEX_HOME", &self.host);
        #[cfg(unix)]
        command.current_dir(&self.home);
        #[cfg(windows)]
        {
            // Windows pins cwd. Keep HOME available for the setup lock, and
            // expose only the designated host and Git directories to the CLI.
            command.current_dir(self.home.parent().unwrap());
            let mut paths = vec![program.to_owned()];
            if let Some(git) = env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .find(|p| p.is_absolute() && p.join("git.exe").is_file())
            {
                paths.push(git);
            }
            command.env("PATH", env::join_paths(paths).unwrap());
            for name in ["SystemRoot", "TEMP", "TMP"] {
                if let Some(value) = env::var_os(name) {
                    command.env(name, value);
                }
            }
        }
        command
    }
    fn run_with(&self, bin: &str, args: &[&str], code: i32) -> Value {
        let out = self.command(bin).args(args).arg("--json").output().unwrap();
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
        Self::with_config(base, "")
    }
    fn with_config(base: &Path, extra: &str) -> (Self, StdioServer, Value, String) {
        let mut m = Self {
            home: base.join("home"),
            host: base.join("host"),
            root: base.join("project"),
            store: base.join("archive"),
            program: env::var_os("LA03_CODEX").unwrap().into(),
        };
        for path in [&m.home, &m.host, &m.root, &m.store, &m.root.join("nested")] {
            private_dir(path)
        }
        fs::write(m.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n{extra}",responder())).unwrap();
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
        // Use the exact root returned by the host when constructing --map.
        // The original source may no longer exist by the time we restore.
        let bound = PathBuf::from(text(&row["data"]["roots"][0]));
        assert!(macaron_core::local::same_root(&m.root, &bound));
        m.root = bound;
        let budget = m.home.join(".macaron/context-budget.json");
        fs::write(&budget,json!({"model":"fixture-model","provider":"fixture","window":1000000,"reserve":65536,"tokensPerByte":1,"tokensPerImage":4096}).to_string()).unwrap();
        mode(&budget, 0o600);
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
    fs::write(b.host.join("config.toml"), format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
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
    // A rewritten intent with its current registration still present is not
    // a legacy handoff. Remove later additions to reproduce #62.
    assert_eq!(c.run(&local, 1)["data"]["frozen"], true);
    let records: Vec<_> = fs::read_dir(c.home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("confirmation-series-")
        })
        .collect();
    assert_eq!(records.len(), 1);
    fs::remove_file(records[0].path()).unwrap();
    fs::remove_file(base.with_extension("scope")).unwrap();
    assert_eq!(c.run(&local, 1)["data"]["frozen"], true);
    let slots: Vec<_> = fs::read_dir(c.home.join(".macaron"))
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("confirmation-local-")
        })
        .collect();
    assert_eq!(slots.len(), 1);
    fs::remove_file(slots[0].path()).unwrap();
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
            map: &[(&sync, Some(input[9]), input[10])],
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

fn assert_one_handoff(files: &std::collections::BTreeMap<PathBuf, Vec<u8>>, source: &Value) {
    let path = files.keys().find(|p| p.extension().is_none()).unwrap();
    let read =
        |ext: &str| serde_json::from_slice::<Value>(&files[&path.with_extension(ext)]).unwrap();
    let intent = read("");
    let id = read("created");
    let ready = read("ready");
    assert_eq!(ready, json!([intent, id]));
    assert_eq!(
        read("handed"),
        ObjectRef::seal(ready.to_string().as_bytes())
            .sha256
            .map(|x| format!("{x:02x}"))
            .concat()
    );
    assert_eq!(intent["association"][4], *source);
    assert_eq!(
        read("scope"),
        json!([intent["association"][0]["version"], source])
    );
    assert_eq!(files.len(), 5);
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
        map: &[(&sync, Some(args[9]), args[10])],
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
    // A new marker after injection must not admit an unfinished writer.
    let marker = b.root.join(".git");
    private_dir(&marker);
    let cfg = || fs::read(b.host.join("config.toml")).unwrap();
    let trust = || {
        rpc(
            &mut b.start(),
            2,
            "config/read",
            json!({"cwd":b.root,"includeLayers":false}),
        )["config"]["projects"]
            .clone()
    };
    let before = cfg();
    let projects = trust();
    let blocked = retry(&fresh, true);
    assert_eq!(blocked["data"]["frozen"], true);
    assert!(text(&blocked["error"]).contains("原生项目信任"));
    assert_eq!(links(), json!([]));
    assert!(state() == initial && files(&a.store) == archive);
    assert!(cfg() == before && trust() == projects);
    let prior = rpc(
        &mut b.start(),
        2,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(prior["thread"]["id"], id);
    assert_eq!(prior["thread"]["turns"], json!([]));
    fs::remove_dir(marker).unwrap();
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

#[path = "git.rs"]
mod git;
// macOS, Linux and Windows: independent homes, same dataset, exact source
// selection, no fallback to an older clear member and no baseline updates.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn project_plan() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, t, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(t);
    let endpoint = responder();
    let add = |s: &mut StdioServer, n, root: &Path, p: &Value| {
        let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(s, n + 1, &id, "PROJECT_RST");
        id
    };
    let masked = add(&mut s, 10, &a.root, &project);
    let backup = ["backup", "--project", &sync];
    let old = a.confirm(&backup, "mask");
    let old_files = files(&a.store);
    let old_copy = tmp.0.join("initial");
    private_dir(&old_copy);
    for path in old_files.keys() {
        fs::copy(path, old_copy.join(path.file_name().unwrap())).unwrap();
    }
    turn(&mut s, 12, &masked, "password=RISK_TEST_VALUE");
    turn(&mut s, 13, &masked, "CLEAN_SUFFIX");
    let independent = add(&mut s, 14, &a.root, &project);
    let damaged = add(&mut s, 16, &a.root, &project);
    let latest = a.confirm(&backup, "mask");
    drop(s);
    let root = a.store.to_str().unwrap();
    let map = [
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let args = [&["restore"][..], &map].concat();
    let preview = [&args[..], &["--dry-run"]].concat();
    let explicit = [&preview[..], &["--replica", root]].concat();
    b.run(&explicit, 1);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let before = files(&a.store);
    let missing = b.run(&["restore", "--project", &sync, "--dry-run"], 1);
    assert_eq!(missing["data"]["recommendedRoot"], json!(a.root));
    assert_eq!(missing["data"]["mappingRequired"], true);
    assert_eq!(missing["data"]["threads"], 3);
    assert_eq!(missing["data"]["snapshotId"], latest["data"]["snapshotId"]);
    let setup = b.home.join(".macaron/setup.json");
    let config_before = fs::read(&setup).unwrap();
    let device = text(&missing["data"]["sourceDevice"]);
    assert_eq!(
        b.run(&["restore", "--from", device, "--dry-run"], 1),
        missing
    );
    assert_eq!(b.run(&["restore", "--dry-run"], 1), missing);
    b.run(
        &[&preview[..], &["--replica", b.store.to_str().unwrap()]].concat(),
        1,
    );
    let copy = tmp.0.join("replica");
    private_dir(&copy);
    for path in before.keys() {
        fs::copy(path, copy.join(path.file_name().unwrap())).unwrap();
    }
    let pinned_copy = [
        &preview[..],
        &[
            "--project",
            &sync,
            "--replica",
            copy.to_str().unwrap(),
            "--snapshot",
            text(&old["data"]["snapshotId"]),
        ],
    ]
    .concat();
    let intents = files_for_intent(&b.home);
    // First the default alone has v2. Then advance only the explicit
    // replica relative to the default by replaying v1's published refs.
    let v2 = text(&latest["data"]["snapshotId"]);
    let old_replica = [&preview[..], &["--replica", old_copy.to_str().unwrap()]].concat();
    let v1_plan = b.run(&old_replica, 0);
    assert_eq!(v1_plan["data"]["snapshotId"], old["data"]["snapshotId"]);
    let unavailable = b.run(&[&old_replica[..], &["--snapshot", v2]].concat(), 1);
    assert!(unavailable["data"]["snapshotId"].is_null());
    assert!(unavailable["results"].is_null());
    let default_v2 = b.run(&[&preview[..], &["--snapshot", v2]].concat(), 1);
    assert_eq!(default_v2["data"]["threads"], 3);
    assert_eq!(default_v2["data"]["snapshotId"], v2);
    let changed: Vec<_> = old_files
        .iter()
        .filter(|(path, bytes)| before.get(*path) != Some(*bytes))
        .collect();
    assert!(!changed.is_empty());
    for (path, bytes) in &changed {
        fs::write(path, bytes).unwrap();
    }
    assert_eq!(b.run(&preview, 0), v1_plan);
    let absent = b.run(&[&preview[..], &["--snapshot", v2]].concat(), 1);
    assert!(absent["data"]["snapshotId"].is_null());
    let explicit_v2 = [
        &preview[..],
        &["--replica", copy.to_str().unwrap(), "--snapshot", v2],
    ]
    .concat();
    assert_eq!(b.run(&explicit_v2, 1), default_v2);
    assert_eq!(b.run(&preview, 0), v1_plan);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(files_for_intent(&b.home), intents);
    for (path, _) in changed {
        fs::write(path, &before[path]).unwrap();
    }
    assert_eq!(b.run(&preview, 1), default_v2);
    let from_copy = b.run(&pinned_copy, 0);
    assert_eq!(from_copy["data"]["snapshotId"], old["data"]["snapshotId"]);
    assert_eq!(from_copy["data"]["threads"], 1);
    assert_eq!(from_copy["data"]["mappingRequired"], false);
    assert_eq!(from_copy["data"]["preview"], true);
    assert_eq!(from_copy["data"]["actions"], 1);
    assert_eq!(
        from_copy["data"]["mappings"][a.root.to_str().unwrap()],
        json!(b.root)
    );
    assert!(from_copy.get("confirmations").is_none());
    fs::rename(&copy, tmp.0.join("unavailable")).unwrap();
    b.run(&pinned_copy, 1);
    b.run(&[&preview[..], &["--snapshot", "missing"]].concat(), 1);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(files_for_intent(&b.home), intents);
    assert_eq!(files(&a.store), before);
    let manifest = before
        .values()
        .filter_map(|raw| serde_json::from_slice::<Value>(raw).ok())
        .find(|m| m["snapshot"] == latest["data"]["snapshotId"] && m["members"].is_array())
        .unwrap();
    let seal = &manifest["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == damaged)
        .unwrap()["receipt"];
    let (object, raw) = before
        .iter()
        .find(|(_, bytes)| json!(macaron_core::objects::ObjectRef::seal(bytes)) == *seal)
        .unwrap();
    fs::remove_file(object).unwrap();
    b.run(&[&preview[..], &["--project", "unrelated"]].concat(), 1);
    b.run(
        &[&preview[..], &["--from", &Uuid::new_v4().to_string()]].concat(),
        1,
    );
    let latest_plan = b.run(&preview, 1);
    assert_eq!(
        latest_plan["data"]["snapshotId"],
        latest["data"]["snapshotId"]
    );
    assert_eq!(latest_plan, b.run(&explicit, 1));
    assert_eq!(
        latest_plan,
        b.run(
            &[
                &preview[..],
                &["--from", text(&latest_plan["data"]["sourceDevice"])]
            ]
            .concat(),
            1
        )
    );
    let pinned = [
        &preview[..],
        &["--snapshot", text(&old["data"]["snapshotId"])],
    ]
    .concat();
    let earlier = b.run(&pinned, 0);
    assert_eq!(earlier, from_copy);
    assert_eq!(fs::read(&setup).unwrap(), config_before);
    assert_eq!(earlier["results"].as_array().unwrap().len(), 1);
    assert_eq!(earlier["data"]["snapshotId"], old["data"]["snapshotId"]);
    let row = |v: &Value, id: &Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == *id)
            .unwrap()
            .clone()
    };
    assert_eq!(row(&latest_plan, &masked)["decision"], "queryOnly");
    assert_eq!(row(&latest_plan, &independent)["decision"], "prepare");
    assert_eq!(
        row(&latest_plan, &damaged)["decision"],
        "missingOrUnverifiedSource"
    );
    let pending = b.run(&args, 1);
    let cancelled = answer(&pending, 0, "restore");
    let cancel = answer(&pending, 0, "cancel");
    b.run(&[&args[..], &["--confirm", &cancel]].concat(), 1);
    b.run(&[&args[..], &["--confirm", &cancelled]].concat(), 1);
    let stale = answer(&b.run(&args, 1), 0, "restore");
    let mut local = b.start();
    let extra = add(&mut local, 20, &b.root, &target);
    drop(local);
    let apply = |token: &str| b.run(&[&args[..], &["--confirm", token]].concat(), 1);
    apply(&stale);
    let current = b.run(&args, 1);
    assert_eq!(current["data"]["localCount"], 1);
    let permit = answer(&current, 0, "restore");
    let result = apply(&permit);
    let prepared = row(&result, &independent);
    assert_eq!(prepared["prepared"], true);
    assert_eq!(prepared["reused"], false);
    assert_eq!(row(&result, &masked)["prepared"], false);
    apply(&permit);
    let retry = apply(&answer(&b.run(&args, 1), 0, "restore"));
    let reused = row(&retry, &independent);
    assert_eq!(reused["reused"], true);
    assert_eq!(reused["targetThreadId"], prepared["targetThreadId"]);
    assert_eq!(prepared["association"], "verified");
    assert_eq!(reused["association"], "verified");
    // The project confirmation binds selection mode. A fresh confirmation
    // for the same configured directory must reuse the verified handoff.
    let same = [&args[..], &["--replica", root]].concat();
    let prompt = b.run(&same, 1);
    assert_eq!(row(&prompt, &independent)["decision"], "verifyExisting");
    let explicit_answer = answer(&prompt, 0, "restore");
    assert_ne!(answer(&b.run(&args, 1), 0, "restore"), explicit_answer);
    let switched = b.run(&[&same[..], &["--confirm", &explicit_answer]].concat(), 1);
    assert_eq!(row(&switched, &independent), reused);
    // Corrupt only the local synthetic handoff marker, not the host.
    let receipts = files_for_intent(&b.home);
    let (handed, seal) = receipts
        .iter()
        .find(|(p, _)| p.extension().is_some_and(|v| v == "handed"))
        .unwrap();
    fs::write(handed, b"null").unwrap();
    let invalid = files_for_intent(&b.home);
    let frozen = apply(&answer(&b.run(&args, 1), 0, "restore"));
    let stopped = row(&frozen, &independent);
    assert_eq!(stopped["frozen"], true);
    assert_eq!(stopped["prepared"], false);
    assert_eq!(stopped["decision"], "paused");
    assert!(files_for_intent(&b.home) == invalid);
    fs::write(handed, seal).unwrap();
    let mut host = b.start();
    for id in [&extra, &prepared["targetThreadId"]] {
        let result = rpc(
            &mut host,
            30,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(result["thread"]["projectId"], target);
    }
    fs::write(object, raw).unwrap();
    mode(object, 0o600);
    // Same intact source, independent target. The restricted member is a
    // verified original, so only the trusted scope can explain this refusal.
    use macaron_core::{
        backup::{restore::ProjectRestore, Scope},
        provider::Client,
    };
    let (c, server, third, _) = Machine::new(&tmp.0.join("restricted"));
    drop(server);
    c.configure(&a.store);
    c.confirm(
        &["project", "bind", text(&third), c.root.to_str().unwrap()],
        "bind",
    );
    let scope = Scope {
        dataset: text(&latest_plan["data"]["dataset"]),
        device: Uuid::parse_str(text(&latest_plan["data"]["sourceDevice"])).unwrap(),
        native_project: text(&project),
        sync_id: &sync,
        threads: &[text(&independent), text(&masked)],
    };
    let mut request = ProjectRestore {
        source_scope: None,
        home: &c.home,
        host: &c.host,
        root: &a.store,
        from_default: true,
        device: None,
        project: Some(&sync),
        snapshot: None,
        map: &[(&sync, Some(map[2]), c.root.to_str().unwrap())],
    };
    let connect = || Client::connect_restore(StdioServer::spawn(&c.program, &c.host).ok()?).ok();
    let unrestricted = request.execute(&[], false, connect).unwrap();
    assert_eq!(row(&unrestricted, &damaged)["decision"], "prepare");
    request.source_scope = Some(&scope);
    let prior = text(&unrestricted["confirmations"][0]["id"]);
    assert!(request
        .execute(&[(prior, "restore")], false, connect)
        .is_none());
    let prompt = request.execute(&[], false, connect).unwrap();
    let restricted = row(&prompt, &damaged);
    assert_eq!(restricted["decision"], "sourceDenied");
    assert!(restricted.get("preview").is_none());
    assert!(files_for_intent(&c.home).is_empty());
    let token = text(&prompt["confirmations"][0]["id"]);
    let done = request
        .execute(&[(token, "restore")], false, connect)
        .unwrap();
    assert_eq!(macaron_cli::archive::restore_status(&done), 1);
    assert_eq!(row(&done, &damaged), restricted);
    assert_eq!(restricted["prepared"], false);
    assert_eq!(row(&done, &masked)["decision"], "queryOnly");
    let allowed = row(&done, &independent);
    assert_eq!(allowed["prepared"], true);
    let intents = files_for_intent(&c.home);
    assert_one_handoff(&intents, &independent);
    assert_eq!(allowed["association"], "verified");
    let (_, reservation) = intents
        .iter()
        .find(|(p, _)| p.extension().is_none())
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(reservation).unwrap()["association"][4],
        independent
    );
    let restored = rpc(
        &mut c.start(),
        50,
        "thread/read",
        json!({"threadId":allowed["targetThreadId"],"includeTurns":false}),
    );
    assert_eq!(restored["thread"]["projectId"], third);
    assert!(files(&a.store) == before);
}

// Only restoration receipts and confirmation epochs may change. Compare
// all other Macaron state, including the complete local identity store.
fn target_state(
    machine: &Machine,
    dataset: &str,
) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    use macaron_core::{
        identity::Device,
        local::Local,
        storage::{Error, ObjectStore},
    };
    let dir = machine.home.join(".macaron");
    let identity = dir.join("identity");
    let device = Device::open(Local::open(&identity).unwrap()).unwrap();
    let ns = device.namespace(dataset).unwrap();
    let store = Local::open(&identity).unwrap();
    assert_eq!(store.read_ref(&ns.baseline()), Err(Error::Missing));
    macaron_state(dir, true)
}

fn macaron_state(
    dir: PathBuf,
    skip_receipts: bool,
) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    let mut state = std::collections::BTreeMap::new();
    let mut todo = vec![dir.clone()];
    while let Some(parent) = todo.pop() {
        for entry in fs::read_dir(&parent).unwrap() {
            let e = entry.unwrap();
            let path = e.path();
            let name = e.file_name();
            let name = name.to_str().unwrap();
            if e.file_type().unwrap().is_dir() {
                todo.push(path);
                continue;
            }
            assert!(e.file_type().unwrap().is_file());
            if skip_receipts
                && parent == dir
                && (name.starts_with("restore-") || name.starts_with("confirmation-"))
            {
                continue;
            }
            state.insert(path, ObjectRef::seal(&fs::read(e.path()).unwrap()));
        }
    }
    assert!(state.contains_key(&dir.join("setup.json")));
    state
}

// All three hosts: 100 published, 99 prepared, one divergent continuation,
// 21 independent local additions. Verify the target through fresh RPC sessions.
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn project_hundred() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, t, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(t);
    let endpoint = responder();
    let add = |s: &mut StdioServer, n, root: &Path, p: &Value| {
        let id=rpc(s,n,"thread/start",json!({"cwd":root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(s, n + 1, &id, &format!("PROJECT_RST_{n}"));
        id
    };
    for i in 0..99 {
        add(&mut s, 10 + i * 2, &a.root, &project);
    }
    let missing = add(&mut s, 220, &a.root.join("nested"), &project);
    let backup = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(backup["results"].as_array().unwrap().len(), 100);
    let later = add(&mut s, 222, &a.root, &project);
    drop(s);
    let newer = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(newer["results"].as_array().unwrap().len(), 101);
    let joined = b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let state = || target_state(&b, text(&joined["repository"]));
    let original = state();
    let before = files(&a.store);
    let args = [
        "restore",
        "--snapshot",
        text(&backup["data"]["snapshotId"]),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    fs::remove_dir(b.root.join("nested")).unwrap();
    let apply = |code| {
        let q = b.run(&args, 1);
        let permit = answer(&q, 0, "restore");
        b.run(&[&args[..], &["--confirm", &permit]].concat(), code)
    };
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {endpoint:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let initial = apply(1);
    assert!(state() == original);
    let rows = initial["results"].as_array().unwrap();
    assert_eq!(rows.len(), 100);
    assert!(rows.iter().all(|r| r["threadId"] != later));
    assert_eq!(rows.iter().filter(|r| r["prepared"] == true).count(), 99);
    let diverged = &rows.iter().find(|r| r["prepared"] == true).unwrap()["targetThreadId"];
    private_dir(&b.root.join("nested"));

    let mut t = b.start();
    rpc(
        &mut t,
        250,
        "thread/resume",
        json!({"threadId":diverged,"projectId":target,"cwd":b.root,"modelProvider":"fixture"}),
    );
    turn(&mut t, 251, diverged, "LOCAL_DIVERGENCE");
    let extras: Vec<_> = (0..21)
        .map(|i| add(&mut t, 260 + i * 2, &b.root, &target))
        .collect();
    drop(t);
    let enumerate = || {
        let mut host = b.start();
        let mut members = std::collections::BTreeMap::new();
        let mut cursor = Value::Null;
        loop {
            let page = rpc(
                &mut host,
                350,
                "thread/list",
                json!({"projectId":target,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":40,"cursor":cursor}),
            );
            for row in page["data"].as_array().unwrap() {
                let id = text(&row["id"]);
                let history = rpc(
                    &mut host,
                    351,
                    "thread/read",
                    json!({"threadId":id,"includeTurns":true}),
                );
                assert!(members
                    .insert(id.to_owned(), history["thread"]["turns"].clone())
                    .is_none());
            }
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                break;
            }
        }
        members
    };
    let existing = enumerate();
    for id in extras.iter().chain([diverged]) {
        assert_eq!(existing[text(id)].as_array().unwrap().len(), 1);
    }
    let check_handoff = |report: &Value| {
        let items = report["results"].as_array().unwrap();
        let paused: Vec<_> = items.iter().filter(|r| r["prepared"] == false).collect();
        assert_eq!(paused.len(), 1);
        assert_eq!(
            paused[0]["threadId"],
            rows.iter()
                .find(|r| r["targetThreadId"] == *diverged)
                .unwrap()["threadId"]
        );
        assert_eq!(paused[0]["frozen"], true);
        assert!(items
            .iter()
            .filter(|r| r["prepared"] == true)
            .all(|r| r["association"] == "verified"));
    };
    let result = apply(1);
    check_handoff(&result);
    assert!(state() == original);
    assert_eq!(result["data"]["snapshotId"], backup["data"]["snapshotId"]);
    let added: Vec<_> = result["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["reused"] == false)
        .collect();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0]["threadId"], missing);
    let after = enumerate();
    let mut readback = b.start();
    let added_id = &added[0]["targetThreadId"];
    let check = rpc(
        &mut readback,
        400,
        "thread/read",
        json!({"threadId":added_id,"includeTurns":false}),
    );
    assert_eq!(check["thread"]["projectId"], target);
    drop(readback);
    assert_eq!(
        after.len(),
        existing.len() + usize::from(after.contains_key(text(added_id)))
    );
    for (id, history) in existing {
        assert!(after[&id] == history)
    }
    let retry = apply(1);
    check_handoff(&retry);
    assert!(state() == original);
    assert!(retry["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["prepared"] == true)
        .all(|r| r["reused"] == true));
    assert!(after == enumerate());
    assert!(before == files(&a.store));
}

// macOS, Linux and Windows: identical byte, grant and post-restart assertions.
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses fixture"]
fn media_roundtrip() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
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
        let output = m
            .command(env::current_exe().unwrap())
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
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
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
        loop {
            let e = s.receive().unwrap();
            if e["method"] == "turn/completed" && e["params"]["threadId"] == id {
                assert_eq!(e["params"]["turn"]["status"], "completed");
                break;
            }
        }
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
            json!({"projectId":target,"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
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
    let root = macaron_core::backup::restore::configured_root(&a.home).unwrap();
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
#[path = "s3.rs"]
mod s3;

#[path = "scope.rs"]
mod scope;

#[path = "single.rs"]
mod single;

// BND-01..03. Same expectations on macOS, Linux and Windows with a working shell sandbox.
#[test]
#[ignore = "LA03_CODEX 0.180.0 and sandbox required"]
fn root_mapping() {
    let tmp = Temp(rpc_temp());
    let (a, mut src, _, _) = Machine::new(&tmp.0.join("a"));
    let (b, mut dst, _, _) = Machine::new(&tmp.0.join("b"));
    let outer = a.home.parent().unwrap().join("outer");
    let inner = outer.join("inner");
    let original = inner.join("leaf");
    let left = b.home.parent().unwrap().join("left");
    let right = b.home.parent().unwrap().join("right");
    let expected = right.join("leaf");
    for p in [&original, &left.join("inner").join("leaf"), &right] {
        private_dir(p)
    }
    let create = |server: &mut StdioServer, roots: Vec<&Path>| {
        rpc(server,20,"project/create",json!({"name":"fixture","roots":roots.iter().map(|p|json!({"path":p})).collect::<Vec<_>>(),"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone()
    };
    let ap = create(&mut src, vec![&inner, &outer]);
    let bp = create(&mut dst, vec![&right, &left]);
    let x = outer.to_str().unwrap();
    let y = inner.to_str().unwrap();
    let l = left.to_str().unwrap();
    let r = right.to_str().unwrap();
    let sync = a.confirm(&["project", "bind", text(&ap), x, y], "bind")["data"]["syncId"].clone();
    let bind = ["project", "bind", text(&bp), "--map", y, r, "--map", x, l];
    let before = b.run(&["setup"], 0)["data"]["bindings"].clone();
    let pending = answer(&b.run(&bind, 1), 0, "bind");
    let lost = tmp.0.join("lost");
    fs::rename(&right, &lost).unwrap();
    b.run(&[&bind[..], &["--confirm", &pending]].concat(), 1);
    assert!(!right.exists());
    assert_eq!(b.run(&["setup"], 0)["data"]["bindings"], before);
    fs::rename(&lost, &right).unwrap();
    let bsync = b.confirm(&bind, "bind")["data"]["syncId"].clone();
    let again = b.run(
        &["project", "bind", text(&bp), "--map", x, l, "--map", y, r],
        0,
    );
    assert_eq!(again["data"]["mappings"][x], l);
    assert_eq!(again["data"]["mappings"][y], r);
    let endpoint = responder();
    let id=rpc(&mut src,21,"thread/start",json!({"cwd":original,"projectId":ap,"runtimeWorkspaceRoots":[outer,inner],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut src, 22, &id, "BND_SOURCE");
    let ordinary = outer.join("ordinary");
    private_dir(&ordinary);
    let mut others = vec![];
    for (index, path) in [&outer, &ordinary].into_iter().enumerate() {
        let n = 40 + index as u64 * 2;
        let source=rpc(&mut src,n,"thread/start",json!({"cwd":path,"projectId":ap,"runtimeWorkspaceRoots":[outer,inner],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
        turn(&mut src, n + 1, &source, "BND_OTHER");
        others.push(source)
    }
    let snap =
        a.confirm(&["backup", "--project", text(&sync)], "mask")["data"]["snapshotId"].clone();
    let original_snap = a.confirm(
        &[
            "backup",
            "--project",
            text(&sync),
            "--redaction",
            "original",
        ],
        "original",
    )["data"]["snapshotId"]
        .clone();
    let out = tmp.0.join("exports");
    private_dir(&out);
    let file = out.join("one.bin");
    let name = file.to_str().unwrap();
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&id),
            "--snapshot",
            text(&original_snap),
            "--output",
            name,
            "--redaction",
            "original",
        ],
        "original",
    );
    a.confirm(
        &[
            "backup",
            "--project",
            text(&sync),
            "--offline-read",
            "grant",
        ],
        "grant",
    );
    let archive = files(&a.store);
    drop(src);
    drop(dst);
    let base = [
        "restore",
        "--replica",
        a.store.to_str().unwrap(),
        "--thread",
        text(&id),
        "--snapshot",
        text(&snap),
    ];
    let map = ["--map", text(&sync), y, r, "--map", text(&sync), x, l];
    let args = [&base[..], &map].concat();
    let setup = b.run(&["setup"], 0);
    let state = || target_state(&b, text(&setup["data"]["repository"]));
    let baseline = state();
    b.run(&base, 1);
    assert!(b.run(&[&base[..], &map[4..]].concat(), 1)["confirmations"].is_null());
    assert!(b.run(&args, 1)["confirmations"].is_null());
    assert!(!expected.exists());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&left, &expected).unwrap();
        assert!(b.run(&args, 1)["confirmations"].is_null());
        fs::remove_file(&expected).unwrap();
    }
    assert!(baseline == state() && files_for_intent(&b.home).is_empty());
    private_dir(&expected);
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["cwd"], json!(expected));
    assert_eq!(q["data"]["mappings"][x], l);
    assert_eq!(q["data"]["mappings"][y], r);
    let permit = answer(&q, 0, "restore");
    fs::rename(&left, &lost).unwrap();
    b.run(&[&args[..], &["--confirm", &permit]].concat(), 1);
    assert!(!left.exists());
    fs::rename(&lost, &left).unwrap();
    assert!(baseline == state() && files_for_intent(&b.home).is_empty());
    let read = a.run(&["thread", "read", text(&id), "--snapshot", text(&snap)], 0);
    assert!(read.to_string().contains("BND_SOURCE"));
    let (tx, rx) = std::sync::mpsc::channel();
    let url = command_fixture(
        true,
        Some(tx),
        if cfg!(windows) {
            "Copy-Item probe.txt actual.txt; Get-Content actual.txt"
        } else {
            "/bin/cp probe.txt actual.txt && /bin/cat actual.txt"
        },
    );
    fs::write(b.host.join("config.toml"), format!("approval_policy = \"never\"\nsandbox_mode = \"workspace-write\"\nmodel = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n{SHELL_BACKEND}")).unwrap();
    let granted = answer(&q, 1, "grant");
    let restored = b.run(
        &[&args[..], &["--confirm", &permit, "--confirm", &granted]].concat(),
        0,
    );
    let target = &restored["data"]["targetThreadId"];
    let retry = b.confirm(&base, "restore");
    assert_eq!(retry["data"]["targetThreadId"], *target);
    fs::write(expected.join("probe.txt"), "BND_ACTUAL_LEAF").unwrap();
    let mut restarted = b.start();
    let resumed = rpc(
        &mut restarted,
        23,
        "thread/resume",
        json!({"threadId":target}),
    );
    assert_eq!(resumed["thread"]["cwd"], json!(expected));
    assert_eq!(resumed["runtimeWorkspaceRoots"], json!([left, right]));
    // Supply an explicit sandbox override for this synthetic turn only.
    rpc(
        &mut restarted,
        24,
        "turn/start",
        json!({"threadId":target,"input":[{"type":"text","text":"BND_RETURN"}],"sandboxPolicy":{"type":"workspaceWrite","writableRoots":[right],"networkAccess":false,"excludeTmpdirEnvVar":true,"excludeSlashTmp":true}}),
    );
    loop {
        let frame = restarted.receive().unwrap();
        if frame["method"] == "turn/completed" && frame["params"]["threadId"] == *target {
            assert_eq!(frame["params"]["turn"]["status"], "completed");
            break;
        }
    }
    let seen = rx.try_iter().map(|v| v.to_string()).collect::<String>();
    assert_eq!(
        fs::read_to_string(expected.join("actual.txt")).unwrap(),
        "BND_ACTUAL_LEAF"
    );
    for wrong in [&left, &right, &left.join("inner").join("leaf")] {
        assert!(!wrong.join("actual.txt").exists())
    }
    assert!(seen.contains("BND_ACTUAL_LEAF") && seen.contains("BND_SOURCE"));
    drop(restarted);
    let backup = [
        "backup",
        "--project",
        text(&bsync),
        "--redaction",
        "original",
    ];
    let uploaded = b.confirm(&backup, "original");
    assert!(uploaded["data"]["snapshotId"].is_string());
    let read = rpc(
        &mut b.start(),
        25,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["cwd"], json!(expected));
    assert!(read["thread"]["turns"].to_string().contains("BND_RETURN"));
    assert!(archive == files(&a.store));
    let again = b.run(&backup, 0);
    assert_eq!(again["data"]["snapshotId"], uploaded["data"]["snapshotId"]);
    let archived = |store: &Path, snapshot: &Value, thread: &Value| {
        files(store)
            .values()
            .filter_map(|v| serde_json::from_slice::<Value>(v).ok())
            .find(|m| m["snapshot"] == *snapshot && m["members"].is_array())
            .unwrap()["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["thread"] == *thread)
            .unwrap()["original"]["cwd"]
            .clone()
    };
    assert_eq!(archived(&a.store, &snap, &id), json!(original));
    assert_eq!(
        archived(&b.store, &uploaded["data"]["snapshotId"], target),
        json!(expected)
    );
    let (c, mut host, _, _) = Machine::new(&tmp.0.join("third"));
    let first = tmp.0.join("first");
    let second = tmp.0.join("second");
    private_dir(&first.join("ordinary"));
    private_dir(&second.join("leaf"));
    let cp = create(&mut host, vec![&first, &second]);
    drop(host);
    c.configure(&a.store);
    let one = first.to_str().unwrap();
    let two = second.to_str().unwrap();
    c.confirm(&["project", "bind", text(&cp), two, one], "bind");
    let request = [
        "restore",
        "--project",
        text(&sync),
        "--map",
        text(&sync),
        x,
        one,
        "--map",
        text(&sync),
        y,
        two,
    ];
    let project = c.confirm(&request, "restore");
    let restarted = c.confirm(&request[..3], "restore");
    let find = |report: &Value, source: &Value| {
        report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["threadId"] == *source)
            .unwrap()
            .clone()
    };
    for (source, path) in [
        (&id, second.join("leaf")),
        (&others[0], first.clone()),
        (&others[1], first.join("ordinary")),
    ] {
        let row = find(&project, source);
        assert_eq!(row["prepared"], true);
        let retry = find(&restarted, source);
        assert_eq!(retry["targetThreadId"], row["targetThreadId"]);
        assert_eq!(retry["preview"]["cwd"], json!(path));
        let resumed = rpc(
            &mut c.start(),
            62,
            "thread/resume",
            json!({"threadId":row["targetThreadId"]}),
        );
        assert_eq!(resumed["thread"]["cwd"], json!(path));
        assert_eq!(resumed["runtimeWorkspaceRoots"], json!([first, second]));
    }
    let (d, mut host, _, _) = Machine::new(&tmp.0.join("fourth"));
    let dp = create(&mut host, vec![&first, &second]);
    drop(host);
    d.confirm(&["project", "bind", text(&dp), one, two], "bind");
    let pack = [
        "restore",
        "--source",
        name,
        "--map",
        text(&sync),
        x,
        one,
        "--map",
        text(&sync),
        y,
        two,
    ];
    assert!(d.run(&pack[..3], 1)["confirmations"].is_null());
    assert!(d.run(&pack[..7], 1)["confirmations"].is_null());
    let initial = d.confirm(&pack, "restore");
    let retry = d.confirm(&pack[..3], "restore");
    assert_eq!(
        retry["data"]["targetThreadId"],
        initial["data"]["targetThreadId"]
    );
    assert_eq!(retry["data"]["reused"], true);
    assert_eq!(retry["data"]["cwd"], json!(second.join("leaf")));
    assert_eq!(
        retry["data"]["previousMappings"],
        initial["data"]["mappings"]
    );
    assert!(archive == files(&a.store));
    let old = rpc(
        &mut a.start(),
        26,
        "thread/read",
        json!({"threadId":id,"includeTurns":false}),
    );
    assert_eq!(old["thread"]["cwd"], json!(original));
}

// BND-01-01..03 and BND-02-01..04. All three platforms require local Git.
#[test]
#[ignore = "LA03_CODEX 0.180.0, git"]
fn root_mapping_clones() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, _, _) = Machine::new(&tmp.0);
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .args(args)
            .current_dir(&tmp.0)
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap())
            .env("HOME", &m.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap()
            .status
            .success())
    };
    git(&["init", "--bare", "origin"]);
    let mut projects = vec![];
    for i in 0..3 {
        let name = format!("p{i}/same");
        git(&["clone", "origin", &name]);
        let root = tmp.0.join(format!("p{i}")).join("same");
        let extra = tmp.0.join(format!("extra{i}"));
        let spare = tmp.0.join(format!("spare{i}"));
        private_dir(&spare);
        private_dir(&extra);
        let id=rpc(&mut s,31+i,"project/create",json!({"name":"same","roots":[{"path":extra},{"path":root},{"path":spare}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone();
        projects.push((id, root, extra, spare));
    }
    let mut ids = std::collections::HashSet::new();
    let mut saved = vec![];
    for (id, root, extra, spare) in &projects {
        let x = root.to_str().unwrap();
        let y = extra.to_str().unwrap();
        let bind = [
            "project",
            "bind",
            text(id),
            "--map",
            "/src",
            x,
            "--map",
            "/web",
            y,
        ];
        let before = m.run(&["setup"], 0)["data"]["bindings"].clone();
        m.run(&[&bind[..], &["--non-interactive"]].concat(), 1);
        assert_eq!(before, m.run(&["setup"], 0)["data"]["bindings"]);
        m.confirm(
            &["project", "bind", text(id), x, y, spare.to_str().unwrap()],
            "bind",
        );
        let row = m.confirm(&bind, "bind")["data"].clone();
        assert!(ids.insert(row["syncId"].clone()));
        saved.push(row);
    }
    let reload = |i: usize| {
        let (id, x, y, z) = &projects[i];
        m.run(
            &[
                "project",
                "bind",
                text(id),
                y.to_str().unwrap(),
                x.to_str().unwrap(),
                z.to_str().unwrap(),
            ],
            0,
        )["data"]
            .clone()
    };
    let (id, x, y, z) = &projects[0];
    let rebind = [
        "project",
        "bind",
        text(id),
        "--map",
        "/src",
        z.to_str().unwrap(),
    ];
    let q = m.run(&rebind, 1);
    let question = text(&q["confirmations"][0]["question"]);
    assert!(question.contains("same") && question.contains("spare0"));
    assert_eq!(reload(0), saved[0]);
    let q = m.run(&rebind, 1);
    let cancel = answer(&q, 0, "cancel");
    m.run(&[&rebind[..], &["--confirm", &cancel]].concat(), 1);
    assert_eq!(reload(0), saved[0]);
    m.confirm(&rebind, "bind");
    let mut updated = saved[0].clone();
    updated["mappings"]["/src"] = json!(z);
    assert_eq!(reload(0), updated);
    let gone = tmp.0.join("gone");
    fs::rename(x, &gone).unwrap();
    let snapshot = files(&m.store);
    m.run(
        &[
            "backup",
            "--project",
            text(&updated["syncId"]),
            "--non-interactive",
        ],
        1,
    );
    assert!(!x.exists() && files(&m.store) == snapshot);
    assert_eq!(reload(1), saved[1]);
    assert_eq!(reload(2), saved[2]);
    fs::rename(gone, x).unwrap();
    assert_eq!(reload(0), updated);
    let offline = Command::new(binary())
        .env_clear()
        .env("HOME", &m.home)
        .env("CODEX_HOME", &m.host)
        .env("PATH", "")
        .current_dir(&m.home)
        .args([
            "project",
            "bind",
            text(id),
            x.to_str().unwrap(),
            y.to_str().unwrap(),
            z.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(offline.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&offline.stdout).contains("无法核验项目"));
    assert_eq!(reload(0), updated);
    let absent = Uuid::new_v4().to_string();
    let err = m.run(&["project", "bind", &absent, y.to_str().unwrap()], 1);
    assert!(err.to_string().contains("绑定失效"));
}

// BND-02-01 / BND-03-01: all platforms must report the mapped root, even when
// the destination project has another authorized root sorting before it.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn root_mapping_nonfirst() {
    let tmp = Temp(rpc_temp());
    let (a, mut src, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, mut dst, _, _) = Machine::new(&tmp.0.join("b"));
    let left = tmp.0.join("left");
    let right = tmp.0.join("right");
    let expected = right.join("nested");
    private_dir(&left.join("nested"));
    private_dir(&expected);
    let dest = rpc(
        &mut dst,
        2,
        "project/create",
        json!({
            "name":"fixture","roots":[{"path":right},{"path":left}],"idempotencyKey":Uuid::new_v4()
        }),
    )["project"]["id"]
        .clone();
    drop(dst);
    let id=rpc(&mut src,2,"thread/start",json!({
        "projectId":project,"cwd":a.root.join("nested"),"modelProvider":"fixture",
        "config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}
    }))["thread"]["id"].clone();
    turn(&mut src, 3, &id, "NONFIRST");
    a.confirm(&["backup", "--project", &sync], "mask");
    drop(src);
    b.configure(&a.store);
    let source = a.root.to_str().unwrap();
    let to = right.to_str().unwrap();
    b.confirm(
        &["project", "bind", text(&dest), to, left.to_str().unwrap()],
        "bind",
    );
    b.confirm(
        &["project", "bind", text(&dest), "--map", source, to],
        "bind",
    );
    let before = files(&a.store);
    let request = ["restore", "--project", &sync, "--map", &sync, source, to];
    let execute = |args: &[&str]| {
        let preview = b.run(&[args, &["--dry-run"]].concat(), 0);
        let q = b.run(args, 1);
        for report in [&preview, &q] {
            let data = &report["data"];
            assert_eq!(data["targetProject"], dest);
            assert_eq!(data["targetRoots"], json!([left, right]));
            assert_eq!(data["mappings"][source], json!(right));
            assert_eq!(
                data["targetRoot"], data["mappings"][source],
                "single source must select the mapped root"
            );
            assert_eq!(report["results"][0]["preview"]["cwd"], json!(expected));
        }
        let result = b.run(
            &[args, &["--confirm", &answer(&q, 0, "restore")]].concat(),
            0,
        );
        let row = &result["results"][0];
        assert_eq!(row["prepared"], true);
        assert_eq!(row["reused"], args.len() == 3);
        row["targetThreadId"].clone()
    };
    let target = execute(&request);
    let read = rpc(
        &mut b.start(),
        5,
        "thread/read",
        json!({"threadId":target,"includeTurns":false}),
    );
    assert_eq!(read["thread"]["cwd"], json!(expected));
    assert_eq!(execute(&request[..3]), target);
    let resumed = rpc(
        &mut b.start(),
        6,
        "thread/resume",
        json!({"threadId":target}),
    );
    assert_eq!(resumed["thread"]["projectId"], dest);
    assert_eq!(resumed["thread"]["cwd"], json!(expected));
    assert_eq!(resumed["runtimeWorkspaceRoots"], json!([left, right]));
    assert!(before == files(&a.store));
}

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

fn run_restore_chain(git: bool) {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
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
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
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
        let q = to.run(&args, 1);
        assert_eq!(q["data"]["archiveOnly"], false, "{:?}", q["error"]);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let apply = [&args[..], &["--confirm", &yes, "--confirm", &grant]].concat();
        let budget = to.home.join(".macaron/context-budget.json");
        let raw = fs::read(&budget).unwrap();
        let old = files_for_intent(&to.home);
        to.budget_gate(|| to.run(&[&args[..], &["--confirm", &yes]].concat(), 1));
        let cfg = to.host.join("config.toml");
        let initial = fs::read_to_string(&cfg).unwrap();
        for missing in [
            initial.replace("model_context_window = 1000000\n", ""),
            initial.replace("fixture-model", "other-model"),
        ] {
            fs::write(&cfg, missing).unwrap();
            let denied = to.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
            assert!(text(&denied["error"]).contains("容量"));
            assert!(old == files_for_intent(&to.home));
        }
        fs::write(&cfg, initial).unwrap();
        for value in [
            json!({}),
            json!({"model":model,"provider":"fixture","window":1000000,"reserve":1000000,"tokensPerByte":1,"tokensPerImage":4096}),
        ] {
            fs::write(&budget, value.to_string()).unwrap();
            let denied = to.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
            assert!(text(&denied["error"]).contains("容量"));
            assert!(old == files_for_intent(&to.home));
        }
        fs::write(&budget, raw).unwrap();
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
        let read = to.run(
            &[
                "thread",
                "read",
                text(thread),
                "--snapshot",
                text(snap),
                "--replica",
                from.store.to_str().unwrap(),
            ],
            0,
        );
        let v = &read["data"]["versions"][0];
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
    use macaron_core::{
        identity::Device,
        local::Local,
        storage::{Error, ObjectStore},
    };
    let dataset = text(&middle_config["dataset"]);
    let namespace = |m: &Machine, cfg: &Value| {
        let device = Device::open(Local::open(m.home.join(".macaron/identity")).unwrap()).unwrap();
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
    let store = Local::open(&b.store).unwrap();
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
    let store = Local::open(&b.store).unwrap();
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
        let mut buffer = [0; 8192];
        assert!(socket.read(&mut buffer).unwrap() > 0);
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
    rpc(
        &mut host,
        3,
        "turn/start",
        json!({"threadId":end,"input":[{"type":"text","text":"REJECT"}]}),
    );
    loop {
        let e = host.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "failed");
            break;
        }
    }
    denied.join().unwrap();
    drop(host);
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

// Use the native host's drive spelling for additional project roots.
fn rpc_temp() -> PathBuf {
    let tmp = env::temp_dir();
    let dir = tmp.canonicalize().unwrap();
    #[cfg(windows)]
    let dir = {
        let tmp = tmp.parent().unwrap().join(tmp.file_name().unwrap());
        assert!(macaron_core::local::same_root(&tmp, &dir));
        tmp
    };
    dir.join(Uuid::new_v4().to_string())
}

// DEV-01-04 / RST-04-03: same physical Local dataset, independent identities.
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn joined_first_original() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, ap, asyn) = Machine::new(&tmp.0.join("a"));
    let source = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);
    let first = a.confirm(
        &["backup", "--project", &asyn, "--redaction", "original"],
        "original",
    );
    let snapshot = text(&first["data"]["snapshotId"]);
    let original = files(&a.store);
    let (b, host, bp, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    b.configure(&a.store);
    let bind = b.confirm(
        &["project", "bind", text(&bp), b.root.to_str().unwrap()],
        "bind",
    );
    let bsyn = text(&bind["data"]["syncId"]);
    let backup = ["backup", "--project", bsyn, "--redaction", "original"];
    let restore = [
        "restore",
        "--snapshot",
        snapshot,
        "--project",
        &asyn,
        "--map",
        &asyn,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let restored = b.confirm(&restore, "restore");
    assert_eq!(restored["results"][0]["threadId"], source);
    let id = &restored["results"][0]["targetThreadId"];
    let mut host = b.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":id,"cwd":b.root,"projectId":bp,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, id, "JOINED_B_NEW");
    drop(host);
    let denied = b.run(&backup, 1);
    assert!(denied["confirmations"].is_null(), "no inherited read grant");
    let grant = ["restore", "--snapshot", snapshot, "--thread", text(&source)];
    let permission = answer(&b.run(&grant, 1), 1, "grant");
    b.run(&[&grant[..], &["--confirm", &permission]].concat(), 1);
    assert!(original == files(&a.store));
    for args in [
        &["backup", "--dry-run"][..],
        &["backup", "--redaction", "original"],
        &["project", "archive", bsyn],
    ] {
        assert!(b.run(args, 1)["confirmations"].is_null());
        assert!(original == files(&a.store) && !joined_journal(&b).exists());
    }
    let preview = b.run(&backup, 1);
    assert!(
        preview["confirmations"].is_array(),
        "joined device must receive a preview: {}",
        preview["error"]
    );
    let (path, bytes) = original
        .iter()
        .find(|(_, data)| json!(ObjectRef::seal(data)) == first["data"]["manifest"])
        .unwrap();
    fs::write(path, b"damaged").unwrap();
    let damaged = files(&a.store);
    let rejected = b.run(
        &[
            &backup[..],
            &["--confirm", &answer(&preview, 0, "original")],
        ]
        .concat(),
        1,
    );
    assert!(rejected["confirmations"].is_null() && damaged == files(&a.store));
    fs::write(path, bytes).unwrap();
    let preview = b.run(&backup, 1);
    let saved = b.run(
        &[
            &backup[..],
            &["--confirm", &answer(&preview, 0, "original")],
        ]
        .concat(),
        0,
    );
    assert!(saved["data"]["snapshotId"].is_string());
    let after = files(&a.store);
    assert!(original.iter().all(|(p, data)| after.get(p) == Some(data)));
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let cfg: Value =
        serde_json::from_slice(&fs::read(b.home.join(".macaron/setup.json")).unwrap()).unwrap();
    let device = Device::open(Local::open(b.home.join(".macaron/identity")).unwrap()).unwrap();
    let name = device
        .namespace(text(&cfg["dataset"]))
        .unwrap()
        .device_ref();
    let store = Local::open(&a.store).unwrap();
    let head = store.read_ref(&name).unwrap();
    assert_eq!(head.version, 1);
    let catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let version = &catalog["versions"][0];
    assert_eq!(version["device"], cfg["device"]);
    assert_eq!(version["snapshot"], saved["data"]["snapshotId"]);
    let manifest: ObjectRef = serde_json::from_value(version["manifest"].clone()).unwrap();
    let raw = store.get(&manifest.key()).unwrap();
    assert_eq!(ObjectRef::seal(&raw), manifest);
    let archived: Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(archived["members"][0]["thread"], *id);
    drop(store);
    let (c, host, cp, _) = Machine::new(&tmp.0.join("c"));
    drop(host);
    c.configure(&a.store);
    c.confirm(
        &["project", "bind", text(&cp), c.root.to_str().unwrap()],
        "bind",
    );
    let next = [
        "restore",
        "--snapshot",
        text(&version["snapshot"]),
        "--thread",
        text(id),
        "--map",
        bsyn,
        b.root.to_str().unwrap(),
        c.root.to_str().unwrap(),
    ];
    let offer = c.run(&next, 1);
    let result = c.run(
        &[
            &next[..],
            &[
                "--confirm",
                &answer(&offer, 0, "restore"),
                "--confirm",
                &answer(&offer, 1, "grant"),
            ],
        ]
        .concat(),
        0,
    );
    let target = &result["data"]["targetThreadId"];
    let (tx, rx) = std::sync::mpsc::channel();
    assert_ne!(target, id);
    let mut host = c.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":target,"cwd":c.root,"projectId":cp,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(false,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
    );
    turn(&mut host, 3, target, "JOINED_C_NEW");
    let input = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()["input"].to_string();
    for marker in ["SCOPE_TEST", "JOINED_B_NEW", "JOINED_C_NEW"] {
        assert_eq!(input.matches(marker).count(), 1);
    }
    assert!(
        input.find("SCOPE_TEST") < input.find("JOINED_B_NEW")
            && input.find("JOINED_B_NEW") < input.find("JOINED_C_NEW")
    );
    drop(host);
    assert!(after == files(&a.store));
    let token = answer(&preview, 0, "original");
    let confirm = [&backup[..], &["--confirm", &token]].concat();
    joined_recovery(&a, &b, &name, &confirm, &version["snapshot"]);
    assert!(after == files(&a.store));
    joined_competition(&tmp.0, &a.store);
    // Losing a published ref must never reopen its bootstrap.
    let lost = after
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|r| r["name"] == name))
        .unwrap()
        .0;
    let held = b.home.join("missing-ref");
    fs::rename(lost, &held).unwrap();
    let before = files(&a.store);
    assert!(b.run(&backup, 1)["confirmations"].is_null());
    assert!(before == files(&a.store));
    fs::rename(held, lost).unwrap();
    joined_batch(&a.store, &b, bsyn, &name, &cfg);
}

// Reconstruct the persisted boundary after CAS and before the Published frame.
// The negative cases are separate frozen images, never retries of unknown writes.
fn joined_recovery(a: &Machine, b: &Machine, name: &str, confirm: &[&str], snapshot: &Value) {
    use macaron_core::{
        local::Local,
        storage::{Key, ObjectStore},
    };
    let store = Local::open(&a.store).unwrap();
    let head = store.read_ref(name).unwrap();
    let key = Key::Named(format!("{name}:backup:first:closed"));
    let seal = store.get(&key).unwrap();
    let root: ObjectRef = serde_json::from_slice(&seal).unwrap();
    assert_eq!(root.key(), head.object);
    assert_eq!(ObjectRef::seal(&store.get(&head.object).unwrap()), root);
    let committed = files(&a.store);
    let journal = joined_journal(b);
    let ack = fs::read(&journal).unwrap();
    let pending = &ack[..ack.len() - 129];
    let (marker, proof) = committed
        .iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw)
                .is_ok_and(|r| r["version"]["snapshot"] == *snapshot && r["generation"] == 1)
        })
        .unwrap();
    let reference = committed
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|v| v["name"] == name))
        .unwrap()
        .0;
    let digest = |raw: &[u8]| {
        ObjectRef::seal(raw)
            .sha256
            .map(|b| format!("{b:02x}"))
            .concat()
    };
    let trace = |stage: &str| {
        if env::var_os("MACARON_JOINED_EVIDENCE").is_none() {
            return;
        }
        let all = files(&a.store);
        let inventory = all
            .iter()
            .map(|(path, raw)| (path.file_name().unwrap().to_str().unwrap(), digest(raw)))
            .collect::<Vec<_>>();
        let reference_hash = all
            .get(reference)
            .map(|v| digest(v))
            .unwrap_or_else(|| "-".into());
        eprintln!(
            "JOIN {stage} {} {} {} {} {} {}",
            digest(&fs::read(&journal).unwrap()),
            digest(&store.get(&key).unwrap()),
            reference_hash,
            digest(&store.get(&head.object).unwrap()),
            all.len(),
            digest(&serde_json::to_vec(&inventory).unwrap())
        );
    };
    if env::var_os("MACARON_JOINED_EVIDENCE").is_some() {
        eprintln!(
            "JOIN cli {} {} {}",
            std::env::consts::OS,
            env!("CARGO_PKG_VERSION"),
            digest(&fs::read(binary()).unwrap())
        );
    }
    trace("committed");
    let reject = |stage: &str, record: &[u8], status: Option<&str>| {
        fs::write(&journal, record).unwrap();
        let before = files(&a.store);
        trace(&format!("{stage}-before"));
        let blocked = b.run(confirm, 1);
        trace(&format!("{stage}-after"));
        assert_eq!(
            blocked["data"].get("publicationStatus"),
            status.map(|s| json!(s)).as_ref()
        );
        assert!(blocked["error"].is_string());
        assert!(blocked["confirmations"].is_null());
        assert!(before == files(&a.store));
        assert!(fs::read(&journal).unwrap() == record);
        assert_eq!(store.read_ref(name).unwrap(), head);
        assert!(store.get(&key).unwrap() == seal);
    };
    fs::write(marker, b"damaged").unwrap();
    reject("damaged", pending, Some("unknown"));
    fs::remove_file(marker).unwrap();
    // At the pre-CAS boundary the seal alone is not proof of publication.
    let held = b.home.join("held-ref");
    fs::rename(reference, &held).unwrap();
    let sealed = files(&a.store);

    trace("pre-before");
    let unknown = b.run(&confirm[..confirm.len() - 2], 1);
    trace("pre-after");
    assert_eq!(unknown["data"]["publicationStatus"], "unknown");
    assert!(unknown["confirmations"].is_null());
    assert_eq!(
        store.read_ref(name),
        Err(macaron_core::storage::Error::Missing)
    );
    assert!(store.get(&key).unwrap() == seal && sealed == files(&a.store));
    assert!(fs::read(&journal).unwrap() == pending);
    fs::rename(held, reference).unwrap();
    let foreign = fs::read(a.home.join(".macaron/publication.journal")).unwrap();
    reject("foreign", &foreign, Some("unknown"));
    // A truncated frame fails journal decoding before a status can be recovered.
    reject("truncated", &pending[..pending.len() - 1], None);
    fs::write(&journal, pending).unwrap();
    trace("pending");
    let repaired = b.run(confirm, 0);
    assert_eq!(repaired["data"]["publicationStatus"], "verified");
    assert_eq!(repaired["data"]["snapshotId"], *snapshot);
    assert!(fs::read(marker).unwrap() == *proof);
    trace("repaired");
    let replay = b.run(confirm, 0);
    trace("replayed");
    assert_eq!(replay["data"]["snapshotId"], *snapshot);
    assert_eq!(replay["data"]["changed"], false);
    assert!(committed == files(&a.store));
    assert!(fs::read(&journal).unwrap() == ack);
    assert_eq!(store.read_ref(name).unwrap(), head);
    assert!(store.get(&key).unwrap() == seal);
}

fn joined_competition(base: &Path, root: &Path) {
    use macaron_core::{
        identity::Device,
        local::Local,
        storage::{Error, Key, ObjectStore},
    };
    let prepare = |dir: &str| {
        let (m, mut host, p, _) = Machine::new(&base.join(dir));
        let id = scope::add(&mut host, 10, &m.root, &p);
        drop(host);
        m.configure(root);
        let cfg: Value =
            serde_json::from_slice(&fs::read(m.home.join(".macaron/setup.json")).unwrap()).unwrap();
        let row = m.confirm(
            &["project", "bind", text(&p), m.root.to_str().unwrap()],
            "bind",
        );
        let sync = text(&row["data"]["syncId"]).to_owned();
        let preview = m.run(
            &["backup", "--project", &sync, "--redaction", "original"],
            1,
        );
        let token = answer(&preview, 0, "original");
        let device = Device::open(Local::open(m.home.join(".macaron/identity")).unwrap()).unwrap();
        let name = device
            .namespace(text(&cfg["dataset"]))
            .unwrap()
            .device_ref();
        (m, sync, id, token, name, json!(device.source().id()))
    };
    let writers = [prepare("d"), prepare("e")];
    assert_ne!(writers[0].4, writers[1].4);
    let prior = files(root);
    let children = writers.each_ref().map(|(m, sync, _, token, _, _)| {
        m.command(binary())
            .args([
                "backup",
                "--project",
                sync,
                "--redaction",
                "original",
                "--confirm",
                token,
                "--json",
            ])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    });
    let results = children.map(|child| child.wait_with_output().unwrap());
    eprintln!(
        "joined initial publications: {}",
        results.iter().filter(|r| r.status.success()).count()
    );
    assert!(results.iter().any(|o| o.status.success()));
    let store = Local::open(root).unwrap();
    for ((m, sync, id, _, name, owner), out) in writers.iter().zip(results) {
        let args = ["backup", "--project", sync, "--redaction", "original"];
        let result: Value = serde_json::from_slice(&out.stdout).unwrap();
        let saved = if out.status.success() {
            result
        } else {
            // A busy loser may only start fresh with no durable attempt.
            assert_eq!(out.status.code(), Some(1));
            assert_ne!(result["data"]["publicationStatus"], "unknown");
            assert_eq!(store.read_ref(name), Err(Error::Missing));
            assert_eq!(
                store.get(&Key::Named(format!("{name}:backup:first"))),
                Err(Error::Missing)
            );
            assert!(!joined_journal(m).exists());
            m.confirm(&args, "original")
        };
        let head = store.read_ref(name).unwrap();
        assert_eq!(head.version, 1);
        let raw = store.get(&head.object).unwrap();
        let seal = store
            .get(&Key::Named(format!("{name}:backup:first:closed")))
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<ObjectRef>(&seal).unwrap(),
            ObjectRef::seal(&raw)
        );
        let catalog: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(catalog["versions"].as_array().unwrap().len(), 1);
        let v = &catalog["versions"][0];
        assert_eq!(v["device"], *owner);
        assert_eq!(v["snapshot"], saved["data"]["snapshotId"]);
        let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
        let bytes = store.get(&manifest.key()).unwrap();
        assert_eq!(ObjectRef::seal(&bytes), manifest);
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["members"][0]["thread"], *id);
    }
    let after = files(root);
    assert!(prior.iter().all(|(p, bytes)| after.get(p) == Some(bytes)));
}

fn joined_journal(m: &Machine) -> PathBuf {
    let dir = m.home.join(".macaron");
    let cfg: Value = serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
    dir.join(format!("publication.journal-{}", text(&cfg["dataset"])))
}

fn joined_batch(root: &Path, b: &Machine, sync: &str, name: &str, cfg: &Value) {
    use macaron_core::{
        local::Local,
        storage::{Key, ObjectStore},
    };
    let store = Local::open(root).unwrap();
    let prior = files(root);
    let state = || macaron_state(b.home.join(".macaron"), false);
    let local = state();
    let single = b.run(&["backup", "--project", sync, "--dry-run"], 0);
    assert_eq!(single["data"]["published"], false);
    assert!(files(root) == prior && state() == local);
    let dry = ["backup", "--dry-run"];
    let plan = b.run(&dry, 0);
    assert_eq!(plan["data"]["dryRun"], true);
    assert_eq!(plan["data"]["published"], false);
    assert!(files(root) == prior && state() == local);
    let intent = store
        .get(&Key::Named(format!("{name}:backup:first")))
        .unwrap();
    let slot = prior.iter().find(|(_, bytes)| **bytes == intent).unwrap().0;
    fs::write(slot, [0u8; 32]).unwrap();
    let damaged = files(root);
    assert!(b.run(&dry, 1)["confirmations"].is_null());
    assert!(b.run(&["project", "archive", sync], 1)["confirmations"].is_null());
    assert!(files(root) == damaged && state() == local);
    fs::write(slot, intent).unwrap();
    let reference = prior
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|v| v["name"] == name))
        .unwrap()
        .0;
    for (op, generation) in [("archive", 2), ("unarchive", 3)] {
        let result = b.confirm(&["project", op, sync], op);
        let head = store.read_ref(name).unwrap();
        assert_eq!(head.version, generation);
        let raw = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let directory: Value = serde_json::from_slice(&raw).unwrap();
        let versions = directory["projects"][0]["versions"].as_array().unwrap();
        assert_eq!(versions.len(), generation as usize);
        let v = versions.last().unwrap();
        assert_eq!(v["device"], cfg["device"]);
        assert_eq!(v["snapshot"], result["data"]["versions"][0]["snapshot"]);
        let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
        let bytes = store.get(&manifest.key()).unwrap();
        assert_eq!(ObjectRef::seal(&bytes), manifest);
        let snapshot: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(snapshot["project"]["archived"] == true, op == "archive");
        if env::var_os("MACARON_JOINED_EVIDENCE").is_some() {
            eprintln!(
                "BATCH {op} {generation} {}",
                manifest.sha256.map(|v| format!("{v:02x}")).concat()
            );
        }
        let after = files(root);
        assert!(prior
            .iter()
            .all(|(p, data)| p == reference || after.get(p) == Some(data)));
    }
}

#[path = "qry03.rs"]
mod qry03;
#[path = "sel03.rs"]
mod sel03;

// BND-03-01 / RST-04-01. No trust entries are written by the fixture.
// For the positive control an independent native session predates restore.
#[test]
#[ignore = "LA03_CODEX 0.180.0 and git"]
fn native_trust() {
    let tmp = Temp(rpc_temp());
    let (a, mut src, project, sync) = Machine::new(&tmp.0.join("source"));
    let thread = rpc(
        &mut src,
        2,
        "thread/start",
        json!({
            "projectId":project,"cwd":a.root.join("nested"),"ephemeral":false
        }),
    )["thread"]["id"]
        .clone();
    turn(&mut src, 3, &thread, "BND_TRUST_HISTORY");
    drop(src);
    let snap = a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone();
    let archive = files(&a.store);
    for case in ["git", "custom", "native"] {
        let (b, host, dest, _) = Machine::with_config(&tmp.0.join(case), SHELL_BACKEND);
        drop(host);
        let cfg = b.host.join("config.toml");
        let extra = if case == "custom" {
            fs::write(b.root.join("MARK"), "").unwrap();
            "project_root_markers = [\"MARK\"]\n"
        } else {
            assert!(Command::new("git")
                .arg("init")
                .current_dir(&b.root)
                .env_clear()
                .env("PATH", env::var_os("PATH").unwrap())
                .env("HOME", &b.home)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap()
                .status
                .success());
            ""
        };
        fs::write(
            &cfg,
            format!(
                "{extra}approval_policy = \"never\"\nsandbox_mode = \"workspace-write\"\n{}",
                fs::read_to_string(&cfg).unwrap()
            ),
        )
        .unwrap();
        let nested = b.root.join("nested");
        if case == "native" {
            let mut server = b.start();
            let prior = rpc(
                &mut server,
                2,
                "thread/start",
                json!({"projectId":dest,"cwd":b.root,"ephemeral":false}),
            );
            turn(&mut server, 3, &prior["thread"]["id"], "INDEPENDENT_NATIVE");
        } else {
            private_dir(&b.root.join(".codex"));
            fs::write(
                b.root.join(".codex/config.toml"),
                "model = \"inactive-project-model\"\n",
            )
            .unwrap();
        }
        let config = fs::read(&cfg).unwrap();
        let read_config = || {
            rpc(
                &mut b.start(),
                2,
                "config/read",
                json!({"cwd":nested,"includeLayers":false}),
            )["config"]
                .clone()
        };
        let initial = read_config();
        assert_eq!(initial["model"], "fixture-model");
        assert_eq!(
            initial["projects"][text(&json!(b.root))]["trust_level"] == "trusted",
            case == "native"
        );
        let args = [
            "restore",
            "--snapshot",
            text(&snap),
            "--thread",
            text(&thread),
            "--replica",
            a.store.to_str().unwrap(),
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let q = b.run(&args, 1);
        let yes = answer(&q, 0, "restore");
        let apply = [&args[..], &["--confirm", &yes]].concat();
        if case != "native" {
            // Empty, unlisted threads are possible. Verify the actual RPC
            // boundary too, independently of the CLI and thread/list.
            use macaron_core::{
                backup::restore::{Replica, Restore},
                provider::Client,
            };
            let op = Restore {
                from_default: false,
                home: &b.home,
                host: &b.host,
                replica: Replica {
                    root: &a.store,
                    snapshot: text(&snap),
                    thread: text(&thread),
                },
                map: &[(&sync, Some(args[9]), args[10])],
            };
            let guarded = op
                .execute(
                    &[(text(&q["confirmations"][0]["id"]), "restore")],
                    false,
                    || {
                        Client::connect_restore(RetryGuard {
                            host: StdioServer::spawn(&b.program, &b.host).ok()?,
                            readonly: true,
                        })
                        .ok()
                    },
                )
                .unwrap();
            assert!(text(&guarded["error"]).contains("原生项目信任"));
            assert!(files_for_intent(&b.home).is_empty());
            for _ in 0..2 {
                let denied = b.run(&apply, 1);
                assert_eq!(denied["data"]["prepared"], false, "{}", denied["error"]);
                assert!(text(&denied["error"]).contains("原生项目信任"));
                assert!(files_for_intent(&b.home).is_empty());
                let list = rpc(
                    &mut b.start(),
                    2,
                    "thread/list",
                    json!({"projectId":dest,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"archived":false,"limit":50}),
                );
                assert_eq!(list["data"], json!([]));
                assert!(list["nextCursor"].is_null());
            }
        } else {
            let prepared = b.run(&apply, 0);
            assert_eq!(
                prepared["data"]["targetPolicy"]["sandbox"],
                "workspaceWrite"
            );
            let target = &prepared["data"]["targetThreadId"];
            assert!(config == fs::read(&cfg).unwrap());
            let (tx, rx) = std::sync::mpsc::channel();
            fs::write(b.root.join("probe.txt"), "WRONG_ROOT").unwrap();
            fs::write(nested.join("probe.txt"), "BND_TRUST_LEAF").unwrap();
            let mut server = b.start();
            let resumed = rpc(
                &mut server,
                2,
                "thread/resume",
                json!({"threadId":target,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(true,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
            );
            assert_eq!(resumed["thread"]["cwd"], json!(nested));
            assert_eq!(resumed["thread"]["projectId"], dest);
            assert_eq!(resumed["sandbox"]["type"], "workspaceWrite");
            turn(&mut server, 3, target, "BND_TRUST_CONTINUE");
            drop(server);
            let seen = rx.try_iter().map(|v| v.to_string()).collect::<String>();
            assert!(
                seen.contains("BND_TRUST_HISTORY")
                    && seen.contains("BND_TRUST_LEAF")
                    && !seen.contains("WRONG_ROOT")
            );
            let read = rpc(
                &mut b.start(),
                2,
                "thread/read",
                json!({"threadId":target,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["cwd"], json!(nested));
            assert_eq!(read["thread"]["turns"].as_array().unwrap().len(), 1);
        }
        assert!(config == fs::read(&cfg).unwrap());
        let after = read_config();
        assert_eq!(after["model"], initial["model"]);
        assert_eq!(after["projects"], initial["projects"]);
        assert!(archive == files(&a.store));
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0 and isolated Local replicas"]
fn syn04_exchange() {
    let temp = Temp(rpc_temp());
    let (a, mut host, ap, sa) = Machine::new(&temp.0.join("a"));
    let ta = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);
    let publish = |m: &Machine, sync: &str| {
        m.confirm(
            &["backup", "--project", sync, "--redaction", "original"],
            "original",
        )["data"]["snapshotId"]
            .clone()
    };
    let base = publish(&a, &sa);
    let (b, host, bp, _) = Machine::new(&temp.0.join("b"));
    drop(host);
    b.configure(&a.store);
    let sb = b.confirm(
        &["project", "bind", text(&bp), b.root.to_str().unwrap()],
        "bind",
    )["data"]["syncId"]
        .clone();
    let authorize = |m: &Machine, other: &Machine| {
        let device = other.run(&["device", "list"], 0)["data"]["device"].clone();
        m.confirm(&["setup", "--authorize-device", text(&device)], "save");
    };
    authorize(&b, &a);
    let external = temp.0.join("external");
    private_dir(&external);
    let fail_save = std::cell::Cell::new(false);
    let mapped = std::cell::Cell::new(false);
    let restore = |m: &Machine, from: &Machine, sync: &str, snap: &Value, id: &Value| {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(id),
            "--map",
            sync,
            from.root.to_str().unwrap(),
            m.root.to_str().unwrap(),
        ];
        let mut args = args.to_vec();
        if m.home == a.home && mapped.get() {
            args.truncate(5);
        }
        if snap != &base || m.home == b.home {
            for (path, bytes) in files(&a.store) {
                let file = external.join(path.file_name().unwrap());
                fs::write(&file, bytes).unwrap();
                mode(&file, 0o600);
            }
            args.extend(["--replica", external.to_str().unwrap()]);
        }
        let q = m.run(&args, 1);
        assert!(
            q["confirmations"].is_array(),
            "preview {:?} {:?}",
            q["error"],
            q["data"]["frozen"]
        );
        let questions = q["confirmations"].as_array().unwrap();
        assert_eq!(questions[0]["subject"], "restore");
        assert!(!questions[0]["question"].as_str().unwrap().contains("分叉"));
        assert!(questions[1..].iter().all(|q| q["subject"] == "offlineRead"));
        let yes = answer(&q, 0, "restore");
        let mut cmd = args.to_vec();
        cmd.extend(["--confirm", &yes]);
        let grant;
        if q["data"]["readGranted"] != true {
            grant = answer(&q, 1, "grant");
            cmd.extend(["--confirm", &grant]);
        }
        if fail_save.get() {
            let block = m.home.join(".macaron/received");
            assert!(!block.exists());
            fs::write(&block, b"blocked").unwrap();
            let result = m.run(&cmd, 1);
            fs::remove_file(&block).unwrap();
            return result;
        }
        m.run(&cmd, 0)["data"].clone()
    };
    let initial = restore(&b, &a, &sa, &base, &ta);
    let tb = initial["targetThreadId"].clone();
    let append = |m: &Machine, p: &Value, t: &Value, msg: &str| {
        let mut s = m.start();
        let r = rpc(
            &mut s,
            2,
            "thread/resume",
            json!({"threadId":t,"cwd":m.root,"projectId":p,"modelProvider":"fixture"}),
        );
        assert_eq!(r["thread"]["id"], *t);
        turn(&mut s, 3, t, msg);
    };
    append(&b, &bp, &tb, "SIDE_B1");
    let b1 = publish(&b, text(&sb));

    append(&a, &ap, &ta, "MAIN_A1");
    let a1 = publish(&a, &sa);
    {
        let (c, mut host, cp, _) = Machine::new(&temp.0.join("c"));
        let other = scope::add(&mut host, 10, &c.root, &cp);
        drop(host);
        c.configure(&a.store);
        let sc = c.confirm(
            &["project", "bind", text(&cp), c.root.to_str().unwrap()],
            "bind",
        )["data"]["syncId"]
            .clone();
        authorize(&c, &a);
        publish(&c, text(&sc));
        let prior = restore(&c, &a, &sa, &base, &ta)["targetThreadId"].clone();
        let next = restore(&c, &a, &sa, &a1, &ta)["targetThreadId"].clone();
        assert_ne!(prior, next);
        for t in [&prior, &next, &other] {
            let read = rpc(
                &mut c.start(),
                2,
                "thread/read",
                json!({"threadId":t,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["id"], *t);
        }
    }
    for (m, id, snap) in [(&a, &ta, &base), (&a, &ta, &a1), (&b, &tb, &b1)] {
        let args = ["restore", "--snapshot", text(snap), "--thread", text(id)];
        let q = m.run(&args, 1);
        let grant = answer(&q, 1, "grant");
        m.run(&[&args[..], &["--confirm", &grant]].concat(), 1);
        if snap == &a1 {
            let q = m.run(&args, 1);
            let revoke = answer(&q, 1, "revoke");
            let result = m.run(&[args.as_slice(), &["--confirm", &revoke]].concat(), 0);
            assert_eq!(result["data"]["frozen"], false);
            assert_eq!(result["data"]["readGranted"], false);
            let q = m.run(&args, 1);
            m.run(
                &[args.as_slice(), &["--confirm", &answer(&q, 1, "grant")]].concat(),
                1,
            );
        }
    }
    let denied = [
        "restore",
        "--snapshot",
        text(&b1),
        "--thread",
        text(&tb),
        "--map",
        text(&sb),
        b.root.to_str().unwrap(),
        a.root.to_str().unwrap(),
    ];
    let dir = a.home.join(".macaron");
    let before = macaron_state(dir.clone(), false);
    assert!(a.run(&denied, 1)["confirmations"].is_null());
    assert!(before == macaron_state(dir.clone(), false));
    authorize(&a, &b);
    let dataset = serde_json::from_slice::<Value>(&fs::read(dir.join("setup.json")).unwrap())
        .unwrap()["dataset"]
        .clone();
    let missing = |path: &Path| {
        let bytes = fs::read(path).unwrap();
        fs::remove_file(path).unwrap();
        let before = macaron_state(dir.clone(), false);
        let host = a.host_threads();
        assert!(a.run(&denied, 1)["confirmations"].is_null());
        assert!(before == macaron_state(dir.clone(), false) && host == a.host_threads());
        target_state(&a, text(&dataset));
        fs::write(path, bytes).unwrap();
        mode(path, 0o600);
    };
    for root in [&dir, &a.store] {
        let locator = fs::read_dir(root)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                let Some(v) = fs::read(p)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                else {
                    return false;
                };
                v["selection"][1]["version"]["snapshot"] == base || v["version"]["snapshot"] == base
            })
            .unwrap();
        missing(&locator);
    }
    let roots = || {
        fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("roots-")
            })
            .map(|p| {
                let bytes = fs::read(&p).unwrap();
                (p, bytes)
            })
            .collect::<Vec<_>>()
    };
    assert!(roots().is_empty());
    fail_save.set(true);
    restore(&a, &b, text(&sb), &b1, &tb);
    assert!(roots().is_empty());
    fail_save.set(false);
    let one = restore(&a, &b, text(&sb), &b1, &tb);
    let saved_roots = roots();
    assert_eq!(saved_roots.len(), 1);
    assert_eq!(
        serde_json::from_slice::<Value>(&saved_roots[0].1).unwrap()["pairs"],
        one["mappings"]
    );
    mapped.set(true);
    assert_eq!(one["targetThreadId"], ta);
    {
        let args = [
            "restore",
            "--snapshot",
            text(&a1),
            "--thread",
            text(&ta),
            "--map",
            &sa,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let q = b.run(&args, 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let (path, bytes) = files(&a.store)
            .into_iter()
            .find(|(_, bytes)| {
                serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["version"]["snapshot"] == b1)
            })
            .unwrap();
        fs::remove_file(&path).unwrap();
        let before = files_for_intent(&b.home);
        let ids = b.host_threads();
        assert!(b.run(&args, 1)["confirmations"].is_null());
        b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            1,
        );
        assert!(files_for_intent(&b.home) == before && b.host_threads() == ids);
        fs::write(&path, bytes).unwrap();
        mode(&path, 0o600);
        let original = temp.0.join("original");
        fs::rename(&external, &original).unwrap();
        private_dir(&external);
        for (path, bytes) in files(&original) {
            let copy = external.join(path.file_name().unwrap());
            fs::write(&copy, bytes).unwrap();
            mode(&copy, 0o600);
        }
        assert!(b.run(&args, 1)["confirmations"].is_null());
        b.run(
            &[&args[..], &["--confirm", &yes, "--confirm", &grant]].concat(),
            1,
        );
        assert!(files_for_intent(&b.home) == before && b.host_threads() == ids);
        fs::remove_dir_all(&external).unwrap();
        fs::rename(&original, &external).unwrap();
    }
    let back = restore(&b, &a, &sa, &a1, &ta);
    assert_eq!(back["targetThreadId"], tb);
    assert_eq!(one["logicalThreadId"], ta);
    assert_eq!(back["logicalThreadId"], ta);
    target_state(&a, text(&one["dataset"]));
    target_state(&b, text(&one["dataset"]));
    let ancestor = [
        "restore",
        "--snapshot",
        text(&base),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
        "--replica",
        external.to_str().unwrap(),
    ];
    let old = b.run(&ancestor, 1);
    assert_eq!(old["data"]["newThread"], false);
    let old_state = files_for_intent(&b.home);
    let old_threads = b.host_threads();
    b.run(
        &[&ancestor[..], &["--confirm", &answer(&old, 0, "restore")]].concat(),
        1,
    );
    assert!(old_state == files_for_intent(&b.home) && old_threads == b.host_threads());
    append(&b, &bp, &tb, "SIDE_B2");
    let b2 = publish(&b, text(&sb));
    for _ in 0..2 {
        let two = restore(&a, &b, text(&sb), &b2, &tb);
        assert_eq!(two["targetThreadId"], ta);
        assert_eq!(two["logicalThreadId"], ta);
        assert_eq!(two["previousMappings"], one["mappings"]);
        assert!(saved_roots == roots());
        for snap in [&b1, &b2] {
            assert!(two["sideVersions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["snapshotId"] == *snap));
        }
        assert_eq!(two["sideVersions"].as_array().unwrap().len(), 2);
    }
    let preview = |code| {
        let state = macaron_state(dir.clone(), false);
        let original = files(&a.store);
        let r = a.run(&["sync", "--dry-run", "--project", text(&sb)], code);
        assert!(original == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert_eq!(r["data"]["changed"], 0);
        r["data"]["actions"][0]["reason"].clone()
    };
    assert_eq!(preview(0), "dependencyReview");
    let record = dir.join(format!("restore-{}", text(&one["operationId"])));
    let original = fs::read(&record).unwrap();
    for kind in [Value::Null, json!("unknown"), json!({})] {
        let mut broken: Value = serde_json::from_slice(&original).unwrap();
        broken["side"] = kind;
        fs::write(&record, broken.to_string()).unwrap();
        assert_eq!(preview(1), "observationFailed");
    }
    fs::write(&record, original).unwrap();
    assert_eq!(preview(0), "dependencyReview");
    {
        use macaron_app_server::{
            local::{
                data::{Access, DataServer},
                Local,
            },
            parent::Parent,
        };
        let cfg = b.home.join(".macaron");
        let before = macaron_state(cfg.clone(), false);
        let original = files(&a.store);
        let host = Local {
            home: b.home.clone(),
            source: b.host.clone(),
            program: b.program.clone(),
            target: a.store.clone(),
        };
        let (service, addr, token) = DataServer::bind(
            host,
            Parent::default(),
            text(&sb).into(),
            Access::SyncPreview,
            std::time::Duration::from_secs(180),
        )
        .unwrap();
        let mut w = crate::data_rpc::Wire::connect(addr, token, text(&sb), move || {
            let _ = service.serve_one();
        });
        w.init();
        let report = w.call("SyncPreview", json!({}));
        w.finish();
        let cli = b.run(&["sync", "--dry-run", "--project", text(&sb)], 0);
        assert_eq!(report["data"], cli["data"]);
        assert_eq!(report["data"]["actions"][0]["reason"], "dependencyReview");
        assert!(original == files(&a.store) && before == macaron_state(cfg, false));
    }
    let bid = b.run(&["device", "list"], 0)["data"]["device"].clone();
    let change = |op| a.confirm(&["setup", op, text(&bid)], "save");
    let read_old = |code| {
        let state = macaron_state(dir.clone(), false);
        let result = a.run(
            &[
                "thread",
                "read",
                text(&tb),
                "--snapshot",
                text(&b1),
                "--replica",
                external.to_str().unwrap(),
            ],
            code,
        );
        assert_eq!(result.to_string().contains("SIDE_B1"), code == 0);
        assert!(state == macaron_state(dir.clone(), false));
    };
    let args = [
        "restore",
        "--snapshot",
        text(&b1),
        "--thread",
        text(&tb),
        "--replica",
        external.to_str().unwrap(),
    ];
    let revoke = || {
        let q = a.run(&args, 1);
        let i = q["confirmations"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c["subject"] == "offlineRead")
            .unwrap();
        a.run(
            &[args.as_slice(), &["--confirm", &answer(&q, i, "revoke")]].concat(),
            0,
        )
    };
    let revoked = revoke();
    assert_eq!(revoked["data"]["frozen"], false);
    assert_eq!(revoked["data"]["readGranted"], false);
    read_old(1);
    for (missing, offline, whole) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (false, true, false),
        (true, true, true),
    ] {
        restore(&a, &b, text(&sb), &b1, &tb);
        let original = fs::read(&record).unwrap();
        let mut broken: Value = serde_json::from_slice(&original).unwrap();
        broken["side"] = json!({});
        if missing {
            fs::remove_file(&record).unwrap();
            assert!(record.with_extension("scope").exists());
        } else if offline {
            fs::write(&record, b"{").unwrap();
        } else {
            fs::write(&record, broken.to_string()).unwrap();
        }
        let scope = record.with_extension("scope");
        let scope_bytes = fs::read(&scope).unwrap();
        if whole {
            fs::remove_file(&scope).unwrap();
        }
        let detached = temp.0.join("detached");
        if offline {
            fs::rename(&external, &detached).unwrap();
        }
        let revoked = revoke();
        if offline {
            fs::rename(&detached, &external).unwrap();
        }
        assert_eq!(revoked["data"]["frozen"], true);
        assert_eq!(revoked["data"]["readGranted"], false);
        read_old(1);
        let before = macaron_state(dir.clone(), false);
        let paused = a.run(&args, 1);
        assert_eq!(paused["data"]["frozen"], true);
        assert!(before == macaron_state(dir.clone(), false));
        fs::write(&record, original).unwrap();
        mode(&record, 0o600);
        if whole {
            fs::write(&scope, scope_bytes).unwrap();
            mode(&scope, 0o600);
        }
        read_old(1);
    }
    let state = macaron_state(dir.clone(), false);
    let wrong = a.run(&denied, 1);
    assert!(wrong["confirmations"].is_null() && state == macaron_state(dir.clone(), false));
    let limited = restore(&a, &b, text(&sb), &b2, &tb);
    assert_eq!(limited["sideVersions"].as_array().unwrap().len(), 1);
    assert_eq!(limited["sideVersions"][0]["snapshotId"], b2);
    let again = restore(&a, &b, text(&sb), &b1, &tb);
    assert_eq!(again["sideVersions"].as_array().unwrap().len(), 2);
    change("--exclude-device");
    read_old(0);
    let replay = restore(&a, &b, text(&sb), &b2, &tb);
    assert_eq!(replay["sideVersions"].as_array().unwrap().len(), 2);
    change("--revoke-device");
    read_old(1);
    let state = macaron_state(dir.clone(), false);
    let stale = a.run(
        &[&denied[..], &["--replica", external.to_str().unwrap()]].concat(),
        1,
    );
    assert!(
        stale["data"]["sideVersions"].is_null()
            && stale["confirmations"]
                .as_array()
                .is_none_or(|q| q.iter().all(|c| c["subject"] == "offlineRead"))
    );
    assert!(state == macaron_state(dir.clone(), false));
    change("--authorize-device");
    scope::add(&mut b.start(), 10, &b.root, &bp);
    let b3 = publish(&b, text(&sb));
    assert_ne!(b3, b2);
    let ids = a.host_threads();
    for _ in 0..2 {
        let same = restore(&a, &b, text(&sb), &b3, &tb);
        assert_eq!(same["targetThreadId"], ta);
        assert_eq!(same["sideVersions"].as_array().unwrap().len(), 3);
        assert_eq!(ids, a.host_threads());
    }
    let disconnected = temp.0.join("disconnected");
    fs::rename(&external, &disconnected).unwrap();
    read_old(0);
    change("--revoke-device");
    read_old(1);
    change("--authorize-device");
    read_old(0);
    for (m, id, snap, expected) in [
        (&a, &tb, &b1, "SIDE_B1"),
        (&a, &tb, &b2, "SIDE_B2"),
        (&a, &tb, &b3, "SIDE_B2"),
        (&b, &ta, &a1, "MAIN_A1"),
    ] {
        let read = m.run(
            &[
                "thread",
                "read",
                text(id),
                "--snapshot",
                text(snap),
                "--replica",
                external.to_str().unwrap(),
            ],
            0,
        );
        assert!(read.to_string().contains(expected));
        if snap == &b1 {
            assert!(!read.to_string().contains("SIDE_B2"))
        }
        assert!(!read
            .to_string()
            .contains(if id == &tb { "MAIN_A1" } else { "SIDE_B1" }));
    }
    let revoked = revoke();
    assert_eq!(revoked["data"]["frozen"], false);
    assert_eq!(revoked["data"]["readGranted"], false);
    read_old(1);
    // A missing earlier manifest must not hide the later received version.
    let (first_manifest, _) = files(&dir.join("received"))
        .into_iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw).is_ok_and(|v| v[0]["version"]["snapshot"] == b1)
        })
        .unwrap();
    let later = dir.join(format!("restore-{}", text(&replay["operationId"])));
    let handed = b
        .home
        .join(".macaron")
        .join(format!("restore-{}.handed", text(&initial["operationId"])));
    for (m, id, snap, missing) in [
        (
            &a,
            &tb,
            &b2,
            vec![first_manifest, later.clone(), later.with_extension("scope")],
        ),
        (&b, &ta, &base, vec![handed]),
    ] {
        let args = [
            "restore",
            "--snapshot",
            text(snap),
            "--thread",
            text(id),
            "--replica",
            external.to_str().unwrap(),
        ];
        let originals = missing
            .iter()
            .map(|p| fs::read(p).unwrap())
            .collect::<Vec<_>>();
        for path in &missing {
            fs::remove_file(path).unwrap();
        }
        let result = m.confirm(&args, "revoke");
        assert_eq!(result["data"]["frozen"], true);
        assert_eq!(result["data"]["readGranted"], false);
        fs::rename(&disconnected, &external).unwrap();
        let state = macaron_state(m.home.join(".macaron"), false);
        let paused = m.run(&args, 1);
        if snap == &base {
            assert_eq!(paused["data"]["newThread"], false);
            assert!(!missing[0].exists());
        } else {
            assert_eq!(paused["data"]["frozen"], true);
        }
        assert!(state == macaron_state(m.home.join(".macaron"), false));
        for (path, bytes) in missing.iter().zip(originals) {
            fs::write(path, bytes).unwrap();
            mode(path, 0o600);
        }

        m.run(
            &[
                "thread",
                "read",
                text(id),
                "--snapshot",
                text(snap),
                "--replica",
                external.to_str().unwrap(),
            ],
            1,
        );
        fs::rename(&external, &disconnected).unwrap();
    }

    fs::remove_dir_all(&disconnected).unwrap();
    append(&a, &ap, &ta, "A_RESTART");
    append(&b, &bp, &tb, "B_RESTART");
    for (m, id, expected, other) in [
        (&a, &ta, "A_RESTART", "SIDE_B1"),
        (&b, &tb, "B_RESTART", "MAIN_A1"),
    ] {
        let read = rpc(
            &mut m.start(),
            2,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        let turns = read["thread"]["turns"].to_string();
        assert!(turns.contains(expected) && !turns.contains(other));
    }
    let (a, mut host, ap, sa) = Machine::new(&temp.0.join("archived"));
    let ta = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);
    let a1 = publish(&a, &sa);
    let (d, host, dp, _) = Machine::new(&temp.0.join("d"));
    drop(host);
    d.configure(&a.store);
    d.confirm(
        &["project", "bind", text(&dp), d.root.to_str().unwrap()],
        "bind",
    );
    authorize(&d, &a);
    let (e, host, ep, _) = Machine::new(&temp.0.join("e"));
    drop(host);
    e.configure(&a.store);
    let se = e.confirm(
        &["project", "bind", text(&ep), e.root.to_str().unwrap()],
        "bind",
    )["data"]["syncId"]
        .clone();
    authorize(&e, &a);
    let first = [
        "restore",
        "--snapshot",
        text(&a1),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        e.root.to_str().unwrap(),
    ];
    let q = e.run(&first, 1);
    let te = e.run(
        &[
            first.as_slice(),
            &[
                "--confirm",
                &answer(&q, 0, "restore"),
                "--confirm",
                &answer(&q, 1, "grant"),
            ],
        ]
        .concat(),
        0,
    )["data"]["targetThreadId"]
        .clone();
    append(&e, &ep, &te, "LOCAL_BEFORE_ARCHIVE");
    let saved = publish(&e, text(&se));
    let own = ["restore", "--snapshot", text(&saved), "--thread", text(&te)];
    let q = e.run(&own, 1);
    e.run(
        &[own.as_slice(), &["--confirm", &answer(&q, 1, "grant")]].concat(),
        1,
    );
    append(&a, &ap, &ta, "ARCHIVED_SIDE");
    let later = publish(&a, &sa);
    a.confirm(&["project", "archive", &sa], "archive");
    let args = [
        "restore",
        "--snapshot",
        text(&a1),
        "--thread",
        text(&ta),
        "--map",
        &sa,
        a.root.to_str().unwrap(),
        d.root.to_str().unwrap(),
    ];
    let state = || {
        (
            macaron_state(d.home.join(".macaron"), false),
            d.host_threads(),
            files(&a.store),
        )
    };
    let before = state();
    assert!(d.run(&args, 1)["confirmations"].is_null());
    assert!(before == state());
    let included = [args.as_slice(), &["--include-archived"]].concat();
    let q = d.run(&included, 1);
    let yes = answer(&q, 0, "restore");
    let read = answer(&q, 1, "grant");
    let answers = ["--confirm", &yes, "--confirm", &read];
    d.run(&[args.as_slice(), &answers].concat(), 1);
    assert!(before == state());
    let done = d.run(&[included.as_slice(), &answers].concat(), 0);
    assert_eq!(done["data"]["association"], "verified");
    let target = &done["data"]["targetThreadId"];
    let t = rpc(
        &mut d.start(),
        2,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(t["thread"]["id"], *target);
    assert_eq!(t["thread"]["projectId"], dp);
    assert_eq!(t["thread"]["turns"], json!([]));
    private_dir(&external);
    for (path, bytes) in files(&a.store) {
        let copy = external.join(path.file_name().unwrap());
        fs::write(&copy, bytes).unwrap();
        mode(&copy, 0o600);
    }
    let mut args = first.to_vec();
    args[2] = text(&later);
    args.extend(["--replica", external.to_str().unwrap()]);
    let state = || {
        (
            macaron_state(e.home.join(".macaron"), false),
            e.host_threads(),
            files(&a.store),
            files(&external),
        )
    };
    let before = state();
    assert!(e.run(&args, 1)["confirmations"].is_null());
    let included = [args.as_slice(), &["--include-archived"]].concat();
    let q = e.run(&included, 1);
    let yes = answer(&q, 0, "restore");
    let read = answer(&q, 1, "grant");
    let answers = ["--confirm", &yes, "--confirm", &read];
    e.run(&[args.as_slice(), &answers].concat(), 1);
    assert!(before == state());
    let done = e.run(&[included.as_slice(), &answers].concat(), 0);
    assert_eq!(done["data"]["targetThreadId"], te);
    assert_eq!(done["data"]["logicalThreadId"], ta);
    fs::remove_dir_all(&external).unwrap();
    let side = e
        .run(
            &[
                "thread",
                "read",
                text(&ta),
                "--snapshot",
                text(&later),
                "--replica",
                external.to_str().unwrap(),
            ],
            0,
        )
        .to_string();
    assert!(side.contains("ARCHIVED_SIDE") && !side.contains("LOCAL_BEFORE_ARCHIVE"));
    let t = rpc(
        &mut e.start(),
        2,
        "thread/read",
        json!({"threadId":te,"includeTurns":true}),
    );
    let turns = t["thread"]["turns"].to_string();
    assert!(turns.contains("LOCAL_BEFORE_ARCHIVE") && !turns.contains("ARCHIVED_SIDE"));
}
