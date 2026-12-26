#[cfg(windows)]
#[path = "support/host.rs"]
mod host;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[path = "projects/publication.rs"]
mod publication;
#[cfg(windows)]
#[path = "support/windows.rs"]
mod windows;
use macaron_core::provider::{StdioServer, Transport};
use serde_json::{json, Value};
use std::{env, fs, process::Command};
use uuid::Uuid;

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
fn private_dir(path: &std::path::Path) {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(path).unwrap();
    #[cfg(windows)]
    windows::mode(path, 0o700);
}
fn command_probe(marker: &std::path::Path) -> String {
    #[cfg(unix)]
    let (shell, flag, probe) = (
        "/bin/sh",
        "-c",
        format!("/usr/bin/touch '{}'", marker.display()),
    );
    #[cfg(unix)]
    assert!(Command::new(shell)
        .args([flag, &probe])
        .status()
        .unwrap()
        .success());
    #[cfg(windows)]
    let probe = {
        use std::os::windows::process::CommandExt;
        let probe = format!(
            "type nul > \"{}\"",
            marker.display().to_string().trim_start_matches(r"\\?\")
        );
        assert!(Command::new("cmd.exe")
            .args(["/d", "/v:off", "/c"])
            .raw_arg(&probe)
            .status()
            .unwrap()
            .success());
        probe
    };
    assert!(marker.is_file());
    fs::remove_file(marker).unwrap();
    probe
}
use std::path::PathBuf;
fn rpc(s: &mut StdioServer, id: u64, method: &str, params: Value) -> Value {
    s.send(json!({"method":method,"id":id,"params":params}))
        .unwrap();
    loop {
        let frame = s.receive().unwrap();
        if frame["id"] == id {
            assert!(
                frame.get("error").is_none(),
                "{method} {:?}",
                frame["error"]["code"]
            );
            return frame["result"].clone();
        }
    }
}

#[test]
#[ignore = "set LA03_CODEX to an absolute official binary >= 0.179"]
fn official_projects() {
    for mode in [0o644, 0o645] {
        verify_path(mode);
    }
}
fn verify_path(mode: u32) {
    #[cfg(unix)]
    use std::os::unix::fs::{symlink, PermissionsExt};
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    assert!(program.is_absolute());
    let base = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    let home = base.join("home");
    private_dir(&home);
    let mut s = StdioServer::spawn(&program, &home).unwrap();
    rpc(
        &mut s,
        0,
        "initialize",
        json!({"clientInfo":{"name":"probe","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    s.send(json!({"method":"initialized"})).unwrap();
    // A non-executable file must not shadow the usable Codex later in PATH.
    fs::write(base.join("codex"), b"not executable").unwrap();
    #[cfg(windows)]
    windows::mode(&base.join("codex"), mode);
    #[cfg(unix)]
    fs::set_permissions(base.join("codex"), fs::Permissions::from_mode(mode)).unwrap();
    let search = env::join_paths([base.as_path(), program.parent().unwrap()]).unwrap();
    let cli = |args: &[&str]| {
        let out = Command::new(crate::binary())
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &home)
            .env("PATH", &search)
            .args(["project", "list", "--json", "--limit", "1"])
            .args(args)
            .output()
            .unwrap();
        assert!(!String::from_utf8_lossy(&out.stdout).contains("CANARY"));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let mut first = Value::Null;
    for n in 1..=3 {
        let root = base.join(n.to_string()).join("same");
        fs::create_dir_all(&root).unwrap();
        for args in [
            vec!["init", "-q"],
            vec![
                "remote",
                "add",
                "origin",
                "https://example.invalid/same.git",
            ],
        ] {
            assert!(Command::new("git")
                .env_clear()
                .env("HOME", &home)
                .current_dir(&root)
                .args(args)
                .status()
                .unwrap()
                .success());
        }
        let p = rpc(
            &mut s,
            n * 10,
            "project/create",
            json!({"name":"same","roots":[{"path":root}],"metadata":{"marker":"CANARY"},"idempotencyKey":Uuid::new_v4().to_string()}),
        );
        let pid = &p["project"]["id"];
        let t = rpc(
            &mut s,
            n * 10 + 1,
            "thread/start",
            json!({"cwd":root,"projectId":pid,"ephemeral":false}),
        );
        let tid = &t["thread"]["id"];
        rpc(
            &mut s,
            n * 10 + 2,
            "thread/inject_items",
            json!({"threadId":tid,"items":[{"type":"message","role":"user","content":[{"type":"input_text","text":"CANARY"}]}]}),
        );
        let check = rpc(
            &mut s,
            n * 10 + 3,
            "thread/read",
            json!({"threadId":tid,"includeTurns":false}),
        );
        assert!(check["thread"]["id"] == *tid && check["thread"]["projectId"] == *pid);
        if n == 2 {
            first = cli(&[]);
            assert_eq!(first["success"], true, "{first}");
        }
    }
    assert_eq!(
        cli(&["--cursor", first["data"]["nextCursor"].as_str().unwrap()])["success"],
        false
    );
    assert_eq!(cli(&["--source", "other"])["success"], false);
    let expected = rpc(&mut s, 40, "project/list", json!({}));
    assert_eq!(expected["data"].as_array().unwrap().len(), 3);
    let mut observed = macaron_core::provider::Client::connect_capture(Observed(
        StdioServer::spawn(&program, &home).unwrap(),
    ))
    .unwrap();
    let listed = observed.projects("isolated", 20, None).unwrap();
    assert_eq!(listed.items.len(), 3);
    observed.close();
    let mut page = cli(&[]);
    assert_eq!(page, cli(&["--non-interactive"]));
    for p in expected["data"].as_array().unwrap() {
        let row = &page["data"]["items"][0];
        assert_eq!(row["id"], p["id"]);
        assert_eq!(row["roots"][0], p["roots"][0]["path"]);
        assert_eq!(row["name"], "same");
        if let Some(c) = page["data"]["nextCursor"].as_str() {
            page = cli(&["--cursor", c]);
        }
    }
    assert!(page["data"]["nextCursor"].is_null());
    fs::remove_file(base.join("codex")).unwrap();
    #[cfg(windows)]
    fs::copy(
        env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap()
            .join("System32/hostname.exe"),
        base.join("codex.exe"),
    )
    .unwrap();
    #[cfg(unix)]
    symlink("/usr/bin/true", base.join("codex")).unwrap();
    assert_eq!(
        cli(&[])["success"],
        false,
        "failed handshake must not fall back"
    );
    s.close();
    fs::remove_dir_all(base).unwrap();
}

struct Observed(StdioServer);
impl Transport for Observed {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        assert!(matches!(
            frame["method"].as_str(),
            Some("initialize" | "initialized" | "project/list")
        ));
        self.0.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.0.receive()
    }
    fn close(&mut self) {
        self.0.close()
    }
}

#[test]
#[ignore = "set LA03_CODEX to official binary >= 0.179"]
fn bind_local() {
    use macaron_core::setup::{select, Outcome, Selection};
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let base = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    let home = base.join("private");
    let source = base.join("source");
    let target = base.join("store");
    let roots = [base.join("a"), base.join("b")];
    for path in [&home, &source, &target, &roots[0], &roots[1]] {
        private_dir(path);
    }
    let mut s = StdioServer::spawn(&program, &source).unwrap();
    rpc(
        &mut s,
        0,
        "initialize",
        json!({"clientInfo":{"name":"probe","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    s.send(json!({"method":"initialized"})).unwrap();
    for (n, path) in roots.iter().enumerate() {
        fs::write(path.join("marker"), [n as u8]).unwrap();
        rpc(
            &mut s,
            n as u64 + 1,
            "project/create",
            json!({"name":"same","roots":[{"path":path}],"idempotencyKey":Uuid::new_v4().to_string()}),
        );
    }
    let cli = |args: &[&str], code: i32| {
        let out = Command::new(crate::binary())
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &source)
            .env("PATH", program.parent().unwrap())
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(code), "{v}");
        v
    };
    let token = |v: Value| v["confirmations"][0]["id"].as_str().unwrap().to_string();
    let mut setup = vec![
        "setup",
        "--storage",
        "local",
        "--path",
        target.to_str().unwrap(),
        "--encrypted",
        "false",
    ];
    let save = format!("{}=save", token(cli(&setup, 1)));
    setup.extend(["--confirm", &save]);
    assert_eq!(cli(&setup, 0)["data"]["bound"], false);
    let rows = cli(&["project", "list"], 0);
    let item = &rows["data"]["items"][0];
    let id = item["id"].as_str().unwrap();
    let path = item["roots"][0].as_str().unwrap();
    let other = rows["data"]["items"][1]["roots"][0].as_str().unwrap();
    let snapshot = |p: &std::path::Path| {
        fs::read_dir(p)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (e.file_name(), fs::read(e.path()).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let repo = snapshot(&target);
    let identity = home.join(".macaron/identity");
    let before = snapshot(&identity);
    let bind = ["project", "bind", id, path];
    let old = token(cli(&bind, 1));
    let reply = |answer: &str, code| cli(&["project", "bind", id, path, "--confirm", answer], code);
    let cancel = Command::new(crate::binary())
        .env_clear()
        .env("HOME", &home)
        .env("CODEX_HOME", base.join("offline"))
        .env("PATH", "")
        .args(bind)
        .args(["--confirm", &format!("{old}=cancel"), "--json"])
        .output()
        .unwrap();
    assert_eq!(cancel.status.code(), Some(1));
    assert!(String::from_utf8(cancel.stdout)
        .unwrap()
        .contains("已暂缓绑定"));
    assert!(!base.join("offline").exists());
    reply(&format!("{old}=bind"), 1);
    assert_eq!(cli(&["setup"], 0)["data"]["bound"], false);
    let old = token(cli(&bind, 1));
    let b = rows["data"]["items"][1]["id"].as_str().unwrap();
    token(cli(&["project", "bind", b, other], 1));
    reply(&format!("{old}=bind"), 1);
    assert_eq!(cli(&["setup"], 0)["data"]["bindings"], json!([]));
    let old = token(cli(&bind, 1));
    cli(&["project", "bind", b, path], 1);
    reply(&format!("{old}=bind"), 1);
    assert_eq!(cli(&["setup"], 0)["data"]["bindings"], json!([]));
    cli(&["project", "bind", id, other], 1);
    cli(&["project", "bind", id, path, other], 1);
    for (wrong_id, wrong_path) in [(id, other), ("unknown", path)] {
        let answer = format!("{}=bind", token(cli(&bind, 1)));
        cli(
            &[
                "project",
                "bind",
                wrong_id,
                wrong_path,
                "--confirm",
                &answer,
            ],
            1,
        );
        reply(&answer, 1);
        assert_eq!(cli(&["setup"], 0)["data"]["bindings"], json!([]));
    }
    let old = token(cli(&bind, 1));
    let moved = base.join("moved");
    fs::rename(path, &moved).unwrap();
    reply(&format!("{old}=bind"), 1);
    assert!(!std::path::Path::new(path).exists());
    fs::rename(&moved, path).unwrap();
    let old = token(cli(&bind, 1));
    fs::rename(path, &moved).unwrap();
    fs::create_dir(path).unwrap();
    reply(&format!("{old}=bind"), 1);
    assert_eq!(snapshot(&identity), before);
    fs::remove_dir(path).unwrap();
    fs::rename(&moved, path).unwrap();
    let answer = format!("{}=bind", token(cli(&bind, 1)));
    #[cfg(windows)]
    let lock = macaron_core::local::ntfs::lock(&home.join(".macaron")).unwrap();
    #[cfg(unix)]
    let lock = fs::File::open(home.join(".macaron")).unwrap();
    #[cfg(unix)]
    lock.try_lock().unwrap();
    reply(&answer, 1);
    drop(lock);
    let data = reply(&answer, 0)["data"].clone();
    let sync = data["syncId"].as_str().unwrap();
    assert_eq!(data["collectionAuthorized"], false);
    reply(&answer, 1);
    assert_eq!(cli(&bind, 0)["data"], data);
    let saved = cli(&["setup"], 0);
    assert_eq!(
        saved["data"]["bindings"],
        json!([{"syncId":sync,"nativeProject":id,"roots":[path]}])
    );
    let empty_target = snapshot(&target);
    let dry = cli(&["backup", "--project", sync, "--dry-run"], 0);
    for field in ["active", "archived"] {
        assert_eq!(dry["data"]["observed"][field], 0);
    }
    let empty = cli(&["backup", "--project", sync], 1);
    assert_eq!(empty["data"]["threads"], 0);
    assert_eq!(empty["data"]["published"], false);
    assert!(empty["data"].get("snapshotId").is_none());
    assert_eq!(snapshot(&target), empty_target);
    let endpoint = responder();
    let mut selected_id = Value::Null;
    for (n, item) in rows["data"]["items"].as_array().unwrap().iter().enumerate() {
        let t = rpc(
            &mut s,
            100 + n as u64 * 10,
            "thread/start",
            json!({"cwd":item["roots"][0],"projectId":item["id"],"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        let tid = &t["thread"]["id"];
        rpc(
            &mut s,
            101 + n as u64 * 10,
            "thread/inject_items",
            json!({"threadId":tid,"items":[
                {"type":"message","role":"user","content":[{"type":"input_text","text":"LA05_CANARY"}]},
                {"type":"message","role":"assistant","content":[{"type":"output_text","text":"LA05_CANARY"}]}
            ]}),
        );
        assert_eq!(t["modelProvider"], "fixture");
        rpc(
            &mut s,
            103 + n as u64 * 10,
            "turn/start",
            json!({"threadId":tid,"input":[{"type":"text","text":"LA05_CANARY password=SYNTHETIC"}]}),
        );
        loop {
            let event = s.receive().unwrap();
            if event["method"] == "turn/completed" && event["params"]["threadId"] == *tid {
                assert_eq!(event["params"]["turn"]["status"], "completed");
                break;
            }
        }
        let check = rpc(
            &mut s,
            102 + n as u64 * 10,
            "thread/read",
            json!({"threadId":tid,"includeTurns":true}),
        );
        assert_eq!(check["thread"]["turns"].as_array().unwrap().len(), 1);
        assert_eq!(check["thread"]["id"], *tid);
        assert_eq!(check["thread"]["projectId"], item["id"]);
        eprintln!(
            "sample {n} turns {}",
            check["thread"]["turns"].as_array().unwrap().len()
        );
        if n == 0 {
            selected_id = tid.clone();
        }
    }
    s.send(json!({"method":"thread/list","id":129,"params":{"projectId":id,"archived":false,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"includeAttachedThreads":true}})).unwrap();
    loop {
        let frame = s.receive().unwrap();
        if frame["id"] == 129 {
            assert_eq!(frame["error"]["code"], -32600);
            break;
        }
    }
    let mut found = 0;
    for archived in [false, true] {
        let page = rpc(
            &mut s,
            130 + u64::from(archived),
            "thread/list",
            json!({"projectId":id,"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
        );
        assert_eq!(page["nextCursor"], Value::Null);
        for row in page["data"].as_array().unwrap() {
            assert_eq!(row["id"], selected_id);
            found += 1;
        }
    }
    assert_eq!(found, 1);
    let report = cli(&["backup", "--project", sync, "--dry-run"], 0);
    eprintln!("coverage {:?}", report["data"]["observed"]);
    assert!(!report.to_string().contains("LA05_CANARY"));
    assert_eq!(report["data"]["complete"], false);
    assert_eq!(report["data"]["observed"]["active"], found);
    assert_eq!(report["data"]["observed"]["archived"], 0);
    for field in ["turns", "users", "answers"] {
        assert_eq!(report["data"]["observed"][field], 1);
    }
    assert_eq!(report["data"]["published"], false);
    cli(&["backup", "--project", "bad", "--dry-run"], 1);
    rpc(
        &mut s,
        140,
        "thread/archive",
        json!({"threadId":selected_id}),
    );
    let archived = rpc(
        &mut s,
        141,
        "thread/list",
        json!({"projectId":id,"archived":true,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES}),
    );
    assert_eq!(archived["data"][0]["id"], selected_id);
    let report = cli(&["backup", "--project", sync, "--dry-run"], 0);
    assert_eq!(report["data"]["observed"]["archived"], 1);
    assert_eq!(report["data"]["observed"]["active"], 0);
    assert_eq!(report["data"]["observed"]["turns"], 1);
    let project = macaron_core::capture::Candidate {
        id: id.into(),
        name: "same".into(),
        roots: vec![path.into()],
    };
    let check = |sync: &str| {
        select(
            &home,
            &source,
            macaron_cli::archive::key,
            Selection {
                project: &project,
                sync: Some(sync),
                answer: None,
            },
        )
    };
    assert!(matches!(check(sync),Ok(Outcome::Saved(v)) if v==data));
    assert!(check("unknown").is_err());
    cli(&["backup", "--project", sync], 1);
    cli(&["backup", "--project", sync, "--thread", "other"], 2);
    cli(&["backup", "--project", sync, "--project", "other"], 1);
    assert_eq!(snapshot(&target), repo);
    for (n, path) in roots.iter().enumerate() {
        assert_eq!(
            snapshot(path).into_values().collect::<Vec<_>>(),
            vec![vec![n as u8]]
        );
    }
    assert!(!home.join(".macaron/local.json").exists());
    publication::exercise(
        &home,
        &source,
        id,
        selected_id.as_str().unwrap(),
        sync,
        cli,
        |step| {
            let mut s = StdioServer::spawn(&program, &source).unwrap();
            rpc(
                &mut s,
                0,
                "initialize",
                json!({"clientInfo":{"name":"sample","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
            );
            s.send(json!({"method":"initialized"})).unwrap();
            if step == 1 {
                rpc(
                    &mut s,
                    1,
                    "thread/unarchive",
                    json!({"threadId":selected_id}),
                );
                return;
            }
            let model = json!({"cwd":path,"projectId":id,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
            let tid = if step == 2 {
                rpc(&mut s, 2, "thread/start", model)["thread"]["id"].clone()
            } else {
                let mut params = model;
                params["threadId"] = selected_id.clone();
                rpc(&mut s, 3, "thread/resume", params);
                selected_id.clone()
            };
            let picture = base.join("test.png");
            fs::write(
                &picture,
                [
                    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0,
                    0, 1, 8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99,
                    100, 248, 15, 0, 1, 5, 1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174,
                    66, 96, 130,
                ],
            )
            .unwrap();
            rpc(
                &mut s,
                4,
                "turn/start",
                json!({"threadId":tid,"input":[{"type":"text","text":"media"},{"type":"localImage","path":picture}]}),
            );
            loop {
                let event = s.receive().unwrap();
                if event["method"] == "turn/completed" && event["params"]["threadId"] == tid {
                    assert_eq!(event["params"]["turn"]["status"], "completed");
                    break;
                }
            }
        },
    );
    drop(s);
    fs::remove_dir_all(base).unwrap();
}

fn responder() -> String {
    fixture(false)
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[allow(dead_code)]
#[path = "../src/main.rs"]
mod cli;
#[path = "projects/offline.rs"]
mod offline;
fn fixture(tool: bool) -> String {
    observed_fixture(tool, None)
}
fn observed_fixture(tool: bool, observe: Option<std::sync::mpsc::Sender<Value>>) -> String {
    command_fixture(
        tool,
        observe,
        if cfg!(windows) {
            "Get-Content probe.txt"
        } else {
            "/bin/cat probe.txt"
        },
    )
}
fn command_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
    command: &'static str,
) -> String {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap();
    let mut call = tool;
    std::thread::spawn(move || {
        for stream in server.incoming().flatten() {
            let first = call;
            let observe = observe.clone();
            call = false;
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut bytes = vec![0; 262144];
                let mut len = 0;
                loop {
                    let Ok(n) = stream.read(&mut bytes[len..]) else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    len += n;
                    let req = String::from_utf8_lossy(&bytes[..len]);
                    if let Some((headers, body)) = req.split_once("\r\n\r\n") {
                        let size = headers
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length: ")?
                                    .parse::<usize>()
                                    .ok()
                            })
                            .unwrap_or(0);
                        if body.len() >= size {
                            if let Some(channel) = observe {
                                let _ = channel.send(serde_json::from_str(&body[..size]).unwrap());
                            }
                            break;
                        }
                    }
                }
                let mut data = String::new();
                for event in [
                    json!({"type":"response.created","response":{"id":"resp_1"}}),
                    if first {
                        json!({"type":"response.output_item.done","item":{"type":"function_call","name":"exec_command","call_id":"fixture-call","arguments":json!({"cmd":command,"login":false}).to_string()}})
                    } else {
                        json!({"type":"response.output_item.done","item":{"type":"message","id":"msg_1","role":"assistant","content":[{"type":"output_text","text":"LA05_CANARY"}]}})
                    },
                    json!({"type":"response.completed","response":{"id":"resp_1","status":"completed","output":[]}}),
                ] {
                    data.push_str(&format!(
                        "event: {}\ndata: {event}\n\n",
                        event["type"].as_str().unwrap()
                    ));
                }
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{data}",data.len());
            });
        }
    });
    format!("http://{address}/v1")
}

fn binary() -> String {
    env::var("ENT_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_macaron").to_owned())
}

#[path = "projects/data_rpc.rs"]
mod data_rpc;

fn offline_command(
    target: &std::path::Path,
    source: Option<&std::path::Path>,
    bin: &str,
) -> Command {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("/usr/bin/sandbox-exec");
        let deny = source
            .map(|p| format!("(deny file-read* (subpath {p:?}))"))
            .unwrap_or_default();
        c.args(["-p",&format!("(version 1)(allow default)(deny network*)(deny file-write* (subpath {target:?})){deny}")]);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let exe = env::split_paths(&env::var_os("PATH").unwrap())
            .map(|p| p.join("bwrap"))
            .find(|p| p.is_file())
            .expect("bwrap required");
        let mut c = Command::new(exe);
        c.args([
            "--unshare-user",
            "--unshare-net",
            "--bind",
            "/",
            "/",
            "--dev",
            "/dev",
            "--ro-bind",
        ])
        .arg(target)
        .arg(target);
        if let Some(path) = source {
            assert!(!path.exists());
            c.arg("--tmpfs").arg(path.with_file_name("removed"));
        }
        c.arg("--");
        c
    };
    #[cfg(unix)]
    cmd.env_clear().env("PATH", "").arg(bin);
    #[cfg(windows)]
    let cmd = {
        assert!(target.is_dir());
        if let Some(p) = source {
            assert!(!p.exists());
        }
        // Cold CLI with no host. This does not claim OS network isolation.
        let mut c = Command::new(bin);
        c.env_clear().env("PATH", "");
        c
    };
    cmd
}
