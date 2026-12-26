use super::*;
use macaron_core::provider::{StdioServer, Transport};
use serde_json::json;
use std::env;
fn private_dir(path: &std::path::Path) {
    fs::create_dir(path).unwrap();
    mode(path, 0o700);
}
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

fn fixture() -> String {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap();

    std::thread::spawn(move || {
        for stream in server.incoming().flatten() {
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
                            break;
                        }
                    }
                }
                let mut data = String::new();
                for event in [
                    json!({"type":"response.created","response":{"id":"resp_1"}}),
                    json!({"type":"response.output_item.done","item":{"type":"message","id":"msg_1","role":"assistant","content":[{"type":"output_text","text":"LA05_CANARY"}]}}),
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
    let endpoint = fixture();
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
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == *id {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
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
