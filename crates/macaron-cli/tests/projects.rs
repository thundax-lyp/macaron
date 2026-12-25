#![cfg(unix)]
use macaron_core::provider::{StdioServer, Transport};
use serde_json::{json, Value};
use std::{env, fs, os::unix::fs::DirBuilderExt, path::PathBuf, process::Command};
use uuid::Uuid;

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
    use std::os::unix::fs::{symlink, PermissionsExt};
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    assert!(program.is_absolute());
    let base = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    let home = base.join("home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&home)
        .unwrap();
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
    fs::set_permissions(base.join("codex"), fs::Permissions::from_mode(mode)).unwrap();
    let search = env::join_paths([base.as_path(), program.parent().unwrap()]).unwrap();
    let cli = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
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
