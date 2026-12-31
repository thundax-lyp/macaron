use super::*;
use macaron_adapters::provider::{StdioServer, Transport};
use serde_json::json;
use std::env;
fn private_dir(path: &std::path::Path) {
    fs::create_dir(path).unwrap();
    mode(path, 0o700);
}
#[path = "../support/official.rs"]
mod official;
use official::{responder, rpc, wait_turn};
#[test]
#[ignore = "requires LA03_CODEX official app-server"]
fn independent_publications_after_switch() {
    let site = Site::new();
    let base = &site.0;
    let home = base.join("home");
    let dir = home.join(".macaron");
    let source = base.join("source");
    let a = base.join("project");
    let first = base.join("target");
    let second = base.join("second");
    private_dir(&a);
    private_dir(&second);
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let run = |args: &[&str], code| {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .current_dir(base)
            .env("HOME", &home)
            .env("CODEX_HOME", &source)
            .env("PATH", program.parent().unwrap())
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{}", args[0]);
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    #[cfg(windows)]
    fs::write(
        source.join("config.toml"),
        "[windows]\nsandbox = \"unelevated\"\n",
    )
    .unwrap();
    let mut s = StdioServer::spawn(&program, &source).unwrap();
    rpc(
        &mut s,
        0,
        "initialize",
        json!({"clientInfo":{"name":"offline","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    s.send(json!({"method":"initialized"})).unwrap();

    let project = rpc(
        &mut s,
        1,
        "project/create",
        json!({"name":"sample","roots":[{"path":a}],"idempotencyKey":Uuid::new_v4().to_string()}),
    )["project"]["id"]
        .clone();
    let path = &a;
    let endpoint = responder();
    let t = rpc(
        &mut s,
        10,
        "thread/start",
        json!({"cwd":path,"projectId":project,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );

    let id = &t["thread"]["id"];
    rpc(
        &mut s,
        20,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"synthetic"}]}),
    );
    wait_turn(&mut s, id);
    let answer = |v: &Value, i: usize, action: &str| {
        format!("{}={action}", v["confirmations"][i]["id"].as_str().unwrap())
    };
    let list = || run(&["snapshot", "list"], 0)["data"]["items"][0]["id"].clone();
    let publish = |target: &Path| {
        let data = commit(&site, target);
        assert_eq!(data["bound"], false);
        assert_eq!(run(&["snapshot", "list"], 1)["success"], false);
        let mut args = vec![
            "project",
            "bind",
            project.as_str().unwrap(),
            a.to_str().unwrap(),
        ];
        let reply = answer(&run(&args, 1), 0, "bind");
        args.extend(["--confirm", &reply]);
        let selected = run(&args, 0);
        let mut cmd = vec![
            "backup",
            "--project",
            selected["data"]["syncId"].as_str().unwrap(),
        ];
        let q = run(&cmd, 1);
        let mask = answer(&q, 0, "mask");
        let grant = answer(&q, 1, "grant");
        cmd.extend(["--confirm", &mask, "--confirm", &grant]);
        let result = run(&cmd, 0);
        assert_eq!(result["data"]["offlineRead"], "granted");
        let snapshot = list();
        assert!(snapshot.is_string());
        assert_eq!(snapshot, result["data"]["snapshotId"]);
        (snapshot, data["repository"].clone())
    };
    let (old, _) = publish(&first);
    let before = Snapshot::capture(&first);
    let journal = dir.join("publication.journal");
    let bytes = fs::read(&journal).unwrap();
    let (new, dataset) = publish(&second);
    assert_ne!(old, new);
    assert!(
        fs::read(&journal).unwrap() == bytes,
        "original journal changed"
    );
    assert!(dir
        .join(format!("publication.journal-{}", dataset.as_str().unwrap()))
        .is_file());
    commit(&site, &first);
    assert_eq!(old, list());
    assert_eq!(before, Snapshot::capture(&first));
    commit(&site, &second);
    assert_eq!(new, list());
}
