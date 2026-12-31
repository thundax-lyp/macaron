// macOS/Linux/Windows: same CLI, two independent homes, no source RPC after copy.
use super::*;
pub(crate) struct Machine {
    pub(crate) home: PathBuf,
    pub(crate) host: PathBuf,
    pub(crate) root: PathBuf,
    pub(crate) store: PathBuf,
    pub(crate) program: PathBuf,
}
// Select the Windows backend only for synthetic hosts running shell tools.
// The thread retains its own approval, filesystem and network restrictions.
#[cfg(windows)]
pub(crate) const SHELL_BACKEND: &str = "[windows]\nsandbox = \"unelevated\"\n";
#[cfg(unix)]
pub(crate) const SHELL_BACKEND: &str = "";

impl Machine {
    // Exercise default behavior on a real host with no local budget contract.
    pub(crate) fn without_budget(&self, run: impl FnOnce() -> Value) -> Value {
        let path = self.home.join(".macaron/context-budget.json");
        let saved = path.with_extension("offline");
        fs::rename(&path, &saved).unwrap();
        let result = run();
        fs::rename(saved, path).unwrap();
        result
    }
    pub(crate) fn budget_gate(&self, run: impl FnOnce() -> Value) {
        let before = files_for_intent(&self.home);
        let report = self.without_budget(run);
        let error = report["results"][0]["error"]
            .as_str()
            .or_else(|| report["error"].as_str())
            .unwrap();
        assert!(error.contains("context-budget.json"));
        assert!(before == files_for_intent(&self.home));
    }
    pub(crate) fn run(&self, args: &[&str], code: i32) -> Value {
        self.run_with(&binary(), args, code)
    }
    pub(crate) fn command(&self, bin: impl AsRef<std::ffi::OsStr>) -> Command {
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
    pub(crate) fn run_with(&self, bin: &str, args: &[&str], code: i32) -> Value {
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
    pub(crate) fn confirm(&self, args: &[&str], choice: &str) -> Value {
        let q = self.run(args, 1);
        let a = answer(&q, 0, choice);
        self.run(&[args, &["--confirm", &a]].concat(), 0)
    }
    pub(crate) fn configure(&self, store: &Path) -> Value {
        self.confirm(
            &[
                "setup",
                "--storage",
                "local",
                "--path",
                store.to_str().unwrap(),
            ],
            "save",
        )["data"]
            .clone()
    }
    pub(crate) fn start(&self) -> StdioServer {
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
    pub(crate) fn new(base: &Path) -> (Self, StdioServer, Value, String) {
        Self::with_config(base, "")
    }
    pub(crate) fn with_config(base: &Path, extra: &str) -> (Self, StdioServer, Value, String) {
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
        assert!(macaron_adapters::storage::local::same_root(&m.root, &bound));
        m.root = bound;
        let budget = m.home.join(".macaron/context-budget.json");
        fs::write(&budget,json!({"model":"fixture-model","provider":"fixture","window":1000000,"reserve":65536,"tokensPerByte":1,"tokensPerImage":4096}).to_string()).unwrap();
        mode(&budget, 0o600);
        (m, s, id, text(&row["data"]["syncId"]).to_owned())
    }
}
pub(crate) fn turn(s: &mut StdioServer, n: u64, id: &Value, msg: &str) {
    rpc(
        s,
        n,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":msg}]}),
    );
    wait_turn(s, id);
}
// Use the native host's drive spelling for additional project roots.
pub(crate) fn rpc_temp() -> PathBuf {
    let tmp = env::temp_dir();
    let dir = tmp.canonicalize().unwrap();
    #[cfg(windows)]
    let dir = {
        let tmp = tmp.parent().unwrap().join(tmp.file_name().unwrap());
        assert!(macaron_adapters::storage::local::same_root(&tmp, &dir));
        tmp
    };
    dir.join(Uuid::new_v4().to_string())
}
