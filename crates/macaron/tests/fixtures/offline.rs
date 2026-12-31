use super::*;
use macaron_runtime::objects::ObjectRef;
use std::path::Path;
#[cfg(unix)]
pub(crate) fn mode(p: &Path, bits: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(p, fs::Permissions::from_mode(bits)).unwrap()
}
#[cfg(windows)]
pub(crate) use windows::mode;

pub(crate) fn files(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let bytes = fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect()
}
#[track_caller]
pub(crate) fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}
pub(crate) fn answer(v: &Value, i: usize, action: &str) -> String {
    format!("{}={action}", text(&v["confirmations"][i]["id"]))
}
pub(crate) struct Temp(pub(crate) PathBuf);
impl Temp {
    pub(crate) fn canonical() -> Self {
        Self(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        )
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
pub(crate) struct Sample {
    pub(crate) root: String,
    pub(crate) check: Value,
    pub(crate) server: StdioServer,
    pub(crate) projects: Vec<Value>,
    pub(crate) ids: Vec<Value>,
    pub(crate) selected: Value,
    pub(crate) marker: PathBuf,
    pub(crate) digest: Value,
    pub(crate) decoded: Vec<u8>,
    pub(crate) native: Value,
}
pub(crate) struct Sandbox {
    pub(crate) temp: Temp,
    pub(crate) home: PathBuf,
    pub(crate) source: PathBuf,
    pub(crate) target: PathBuf,
    pub(crate) a: PathBuf,
    pub(crate) b: PathBuf,
    pub(crate) dir: PathBuf,
    pub(crate) program: PathBuf,
}
impl Sandbox {
    pub(crate) fn new() -> Self {
        let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
        let temp = Temp::canonical();
        let base = &temp.0;
        let home = base.join("home");
        let source = base.join("source");
        let target = base.join("target");
        let a = base.join("a");
        let b = base.join("b");
        let dir = home.join(".macaron");
        for path in [base, &home, &source, &target, &a, &b] {
            private_dir(path)
        }
        Self {
            temp,
            home,
            source,
            target,
            a,
            b,
            dir,
            program,
        }
    }
    pub(crate) fn cli(&self, args: &[&str], code: i32, json: bool) -> Value {
        let Self {
            temp,
            home,
            source,
            target,
            program,
            ..
        } = self;
        let base = &temp.0;
        let bin = &crate::binary();
        let mut command = if source.exists() {
            let mut c = Command::new(bin);
            c.env_clear().env("PATH", program.parent().unwrap());
            c
        } else {
            offline_command(target, Some(source), bin)
        };
        command
            .env("HOME", home)
            .env("CODEX_HOME", source)
            .current_dir(base)
            .args(args);
        if json {
            command.arg("--json");
        }
        let out = command.output().unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        for bad in ["QRY_SECRET", "B_PRIVATE", "data:image", "iVBORw0"] {
            assert!(!stdout.contains(bad) && !stderr.contains(bad))
        }
        assert_eq!(out.status.code(), Some(code), "{}", args[0]);
        if args[0] == "backup" && !json && stderr.contains("追加 --confirm") {
            assert!(stdout.is_empty() && stderr.contains("待确认"));
        }
        if json {
            let result: Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(result["schemaVersion"], 1);
            assert_eq!(result["success"], code == 0);
            result
        } else {
            json!(format!("{stdout}{stderr}"))
        }
    }
}
pub(crate) fn prepare(env: &Sandbox, marker_name: &str) -> Sample {
    let Sandbox {
        temp,
        program,
        source,
        target,
        a,
        b,
        ..
    } = env;
    let base = &temp.0;
    let cli = |args: &[&str], code, json| env.cli(args, code, json);
    let run = |args: &[&str], code| cli(args, code, true);
    #[cfg(windows)]
    fs::write(
        source.join("config.toml"),
        "[windows]\nsandbox = \"unelevated\"\n",
    )
    .unwrap();
    let mut s = StdioServer::spawn(program, source).unwrap();
    rpc(
        &mut s,
        0,
        "initialize",
        json!({"clientInfo":{"name":"offline","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    s.send(json!({"method":"initialized"})).unwrap();
    let mut projects = vec![];
    for (n, path) in [&a, &b].iter().enumerate() {
        projects.push(rpc(&mut s,n as u64+1,"project/create",json!({"name":"same","roots":[{"path":path}],"idempotencyKey":Uuid::new_v4().to_string()}))["project"]["id"].clone());
    }
    let mut setup = vec![
        "setup",
        "--storage",
        "local",
        "--path",
        target.to_str().unwrap(),
    ];
    assert_eq!(run(&["setup"], 0)["data"]["configured"], false);
    let terminal_answer = |args: &[&str], action: &str| {
        let prompt = cli(args, 1, false);
        let value = text(&prompt)
            .split_once("追加 --confirm ")
            .unwrap()
            .1
            .split_whitespace()
            .next()
            .unwrap()
            .split('，')
            .next()
            .unwrap();
        assert!(value.ends_with(action));
        value.to_owned()
    };
    let save = terminal_answer(&setup, "=save");
    setup.extend(["--confirm", &save]);
    run(&setup, 0);
    let mut bind = vec!["project", "bind", text(&projects[0]), a.to_str().unwrap()];
    let projects_text = cli(&["project", "list"], 0, false);
    let listed = run(&["project", "list"], 0);
    let row = listed["data"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == projects[0])
        .unwrap();
    let root = text(&row["roots"][0]);
    assert_eq!(
        PathBuf::from(root).canonicalize().unwrap(),
        a.canonicalize().unwrap()
    );
    assert!(text(&projects_text)
        .lines()
        .any(|line| line.contains(text(&projects[0])) && line.contains(&format!("{root:?}"))));
    let ok = terminal_answer(&bind, "=bind");
    bind.extend(["--confirm", &ok]);
    let selected = run(&bind, 0);

    let mut ids = vec![];
    fs::write(a.join("probe.txt"), "QRY_TOOL_OK").unwrap();
    let tool = fixture(true);
    let simple = responder();
    for (i, path) in [&a, &b].iter().enumerate() {
        let endpoint = if i == 0 { &tool } else { &simple };
        let t = rpc(
            &mut s,
            10 + i as u64,
            "thread/start",
            json!({"cwd":path,"projectId":projects[i],"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        ids.push(t["thread"]["id"].clone());
    }
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    use base64::Engine;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(png)
        .unwrap();
    let digest = json!(ObjectRef::seal(&decoded));
    send_turn(
        &ids,
        &mut s,
        20,
        1,
        json!([{"type":"text","text":"B_PRIVATE"}]),
    );
    let marker = base.join(marker_name);
    let probe = command_probe(&marker);
    let question = format!(
        "{probe}\n# QRY_ONE {} password=QRY_SECRET",
        "z".repeat(4500)
    );
    send_turn(
        &ids,
        &mut s,
        21,
        0,
        json!([{"type":"text","text":question},{"type":"image","url":format!("data:image/png;base64,{png}")}]),
    );
    let check = rpc(
        &mut s,
        22,
        "thread/read",
        json!({"threadId":ids[0],"includeTurns":true}),
    );
    let native = &check["thread"]["turns"][0]["items"];
    assert_eq!(native[1]["type"], "commandExecution");
    assert_eq!(
        native[1]["status"], "completed",
        "fixture command exit={}",
        native[1]["exitCode"]
    );
    assert!(text(&native[1]["aggregatedOutput"]).contains("QRY_TOOL_OK"));
    assert_eq!(native[2]["text"], "LA05_CANARY");
    Sample {
        root: root.to_owned(),
        check: check.clone(),
        server: s,
        projects,
        ids,
        selected,
        marker,
        digest,
        decoded,
        native: native.clone(),
    }
}
pub(crate) fn send_turn(ids: &[Value], s: &mut StdioServer, n: u64, i: usize, input: Value) {
    rpc(s, n, "turn/start", json!({"threadId":ids[i],"input":input}));
    wait_turn(s, &ids[i]);
}
