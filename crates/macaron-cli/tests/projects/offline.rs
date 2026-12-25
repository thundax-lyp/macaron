use super::*;
use macaron_core::{objects::ObjectRef, segments::Index};
use std::{os::unix::fs::PermissionsExt, path::Path};

fn files(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let bytes = fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect()
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn answer(v: &Value, i: usize, action: &str) -> String {
    format!("{}={action}", text(&v["confirmations"][i]["id"]))
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
#[test]
#[ignore = "requires official macOS app-server and sandbox-exec"]
fn two_versions() {
    exercise(false)
}
#[test]
#[ignore = "requires official macOS app-server"]
fn other_project_cancel() {
    exercise(true)
}
fn exercise(other_project: bool) {
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let base = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let base = &base.0;
    let home = base.join("home");
    let source = base.join("source");
    let target = base.join("target");
    let a = base.join("a");
    let b = base.join("b");
    let dir = home.join(".macaron");
    for path in [base, &home, &source, &target, &a, &b] {
        fs::DirBuilder::new().mode(0o700).create(path).unwrap()
    }
    let cli = |args: &[&str], code: i32, json: bool| {
        let bin = &crate::binary();
        let mut command = if source.exists() {
            let mut c = Command::new(bin);
            c.env_clear().env("PATH", program.parent().unwrap());
            c
        } else {
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.env_clear().args(["-p",&format!("(version 1)(allow default)(deny network*)(deny file-write* (subpath {:?}))(deny file-read* (subpath {:?}))",target,source),bin]).env("PATH","");
            c
        };
        command
            .env("HOME", &home)
            .env("CODEX_HOME", &source)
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
    };
    let run = |args: &[&str], code| cli(args, code, true);
    for args in [
        &["--help"][..],
        &["backup", "--help"],
        &["thread", "--help"],
        &["setup", "--help"],
    ] {
        let help = cli(args, 0, false);
        let help = text(&help);
        if args.len() == 1 || args[0] == "backup" {
            for term in ["仅备份", "=mask", "=grant", "--offline-read", "不发布"] {
                assert!(help.contains(term));
            }
        }
        if args.len() == 1 || args[0] == "thread" {
            assert!(help.contains("旧版") && help.contains("thread read"));
        }
    }
    assert!(!dir.exists() && files(&target).is_empty());
    let mut s = StdioServer::spawn(&program, &source).unwrap();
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
        "--encrypted",
        "false",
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
    assert!(
        text(&projects_text).contains(text(&projects[0]))
            && text(&projects_text).contains(a.to_str().unwrap())
    );
    let ok = terminal_answer(&bind, "=bind");
    bind.extend(["--confirm", &ok]);
    let selected = run(&bind, 0);
    let sync = text(&selected["data"]["syncId"]);
    let backup = ["backup", "--project", sync];
    let mut ids = vec![];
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
    let turn = |s: &mut StdioServer, n: u64, i: usize, input: Value| {
        rpc(s, n, "turn/start", json!({"threadId":ids[i],"input":input}));
        loop {
            let e = s.receive().unwrap();
            if e["method"] == "turn/completed" && e["params"]["threadId"] == ids[i] {
                assert_eq!(e["params"]["turn"]["status"], "completed");
                break;
            }
        }
    };
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let image = base.join("png.b64");
    fs::write(&image, png).unwrap();
    let decoded = Command::new("/usr/bin/base64")
        .args(["-D", "-i"])
        .arg(&image)
        .output()
        .unwrap();
    assert!(decoded.status.success());
    let digest = json!(ObjectRef::seal(&decoded.stdout));
    turn(&mut s, 20, 1, json!([{"type":"text","text":"B_PRIVATE"}]));
    let marker = base.join("QRY_NEVER");
    let probe = format!("/usr/bin/touch '{}'", marker.display());
    assert!(Command::new("/bin/sh")
        .env_clear()
        .args(["-c", &probe])
        .status()
        .unwrap()
        .success());
    assert!(marker.is_file());
    fs::remove_file(&marker).unwrap();
    let question = format!(
        "{probe}\n# QRY_ONE {} password=QRY_SECRET",
        "z".repeat(4500)
    );
    turn(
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
    assert!(text(&native[1]["aggregatedOutput"]).contains("QRY_TOOL_OK"));
    assert_eq!(native[2]["text"], "LA05_CANARY");
    let list = ["snapshot", "list"];
    let denied = |args: &[&str]| {
        let r = run(args, 1);
        assert!(r.get("data").is_none() && r.get("results").is_none())
    };
    if other_project {
        let mut bind_b = vec!["project", "bind", text(&projects[1]), b.to_str().unwrap()];
        let choice = answer(&run(&bind_b, 1), 0, "bind");
        bind_b.extend(["--confirm", &choice]);
        let selected_b = run(&bind_b, 0);
        let other = text(&selected_b["data"]["syncId"]);
        let a_prompt = run(&backup, 1);
        assert_eq!(a_prompt["confirmations"][1]["subject"], "offlineRead");
        let state = dir.join("offline.json");
        let saved = fs::read(&state).unwrap();
        let empty = files(&target);
        for action in ["cancel", "defer"] {
            let prompt = run(&["backup", "--project", other], 1);
            assert_eq!(prompt["confirmations"].as_array().unwrap().len(), 1);
            let r = run(
                &[
                    "backup",
                    "--project",
                    other,
                    "--confirm",
                    &answer(&prompt, 0, action),
                ],
                1,
            );
            assert_eq!(r["data"]["published"], false);
            assert_eq!(r["data"]["offlineRead"], "unchanged");
            assert!(text(&r["error"]).contains(if action == "cancel" {
                "取消"
            } else {
                "暂缓"
            }));
            assert_eq!(files(&target), empty);
            assert_eq!(fs::read(&state).unwrap(), saved);
            denied(&list);
        }
        return;
    }
    for action in ["cancel", "defer"] {
        let q = run(&backup, 1);
        run(
            &[
                "backup",
                "--project",
                sync,
                "--confirm",
                &answer(&q, 0, action),
            ],
            1,
        );
        denied(&list);
    }
    let initial = files(&target);
    for publish in ["cancel", "defer"] {
        for read in ["cancel", "defer", "grant"] {
            for reverse in [false, true] {
                let q = run(&backup, 1);
                let mut pair = [answer(&q, 0, publish), answer(&q, 1, read)];
                if reverse {
                    pair.reverse();
                }
                let cmd = [
                    "backup",
                    "--project",
                    sync,
                    "--confirm",
                    &pair[0],
                    "--confirm",
                    &pair[1],
                ];
                let result = run(&cmd, 1);
                assert_eq!(result["success"], false);
                assert_eq!(result["data"]["published"], false);
                assert_eq!(result["data"]["offlineRead"], "unchanged");
                assert!(text(&result["error"]).contains(if publish == "cancel" {
                    "取消"
                } else {
                    "暂缓"
                }));
                assert!(result.get("confirmations").is_none());
                let state: Value =
                    serde_json::from_slice(&fs::read(dir.join("offline.json")).unwrap()).unwrap();
                assert_eq!(state["state"].get("pending"), Some(&Value::Null));
                assert_eq!(state["state"]["granted"], false);
                denied(&cmd); // The consumed pair cannot answer another request.
                let stale = answer(&q, 1, "grant");
                let retry = run(
                    &[
                        "backup",
                        "--project",
                        sync,
                        "--offline-read",
                        "grant",
                        "--confirm",
                        &stale,
                    ],
                    1,
                );
                assert_eq!(retry["data"]["offlineRead"], "failed");
                denied(&list);
                assert_eq!(initial, files(&target));
            }
        }
    }
    let bad = ["backup", "--project", sync, "--thread", "other"];
    run(&bad, 2);
    let invalid = cli(&bad, 2, false);
    assert!(text(&invalid).contains("Invalid command"));
    let mut automatic = backup.to_vec();
    automatic.push("--non-interactive");
    let auto = run(&automatic, 1);
    assert_eq!(auto["data"]["published"], false);
    assert_eq!(initial, files(&target));
    denied(&list);
    let prompt = cli(&backup, 1, false);
    assert!(text(&prompt).contains("待确认") && !text(&prompt).contains("均已跳过"));
    let replies: Vec<_> = text(&prompt)
        .split("追加 --confirm ")
        .skip(1)
        .map(|s| s.split_whitespace().next().unwrap().trim_end_matches('。'))
        .collect();
    assert_eq!(replies.len(), 2);
    assert!(
        replies.iter().any(|v| v.ends_with("=grant"))
            && replies.iter().any(|v| v.ends_with("=mask"))
    );
    let publish = [
        "backup",
        "--project",
        sync,
        "--confirm",
        replies[0],
        "--confirm",
        replies[1],
    ];
    let one = run(&publish, 0);
    assert_eq!(one["data"]["offlineRead"], "granted");
    let snapshots = run(&list, 0);
    let old = text(&snapshots["data"]["items"][0]["id"]);
    let selected = run(&["thread", "list", "--snapshot", old], 0);
    let thread = text(&selected["data"]["items"][0]["threadId"]);
    assert_eq!(thread, ids[0]);
    let turns = run(&["thread", "turns", thread, "--snapshot", old], 0);
    let tid = text(&turns["data"]["items"][0]["turnId"]);
    let items = [
        "thread",
        "items",
        thread,
        tid,
        "--snapshot",
        old,
        "--limit",
        "1",
    ];
    let mut page = run(&items, 0);
    assert_eq!(page["data"]["items"][0]["truncated"], true);
    let cursor = text(&page["data"]["nextCursor"]).to_owned();
    turn(&mut s, 23, 0, json!([{"type":"text","text":"QRY_TWO"}]));
    let q = run(&backup, 1);
    let two = run(
        &[
            "backup",
            "--project",
            sync,
            "--confirm",
            &answer(&q, 0, "mask"),
        ],
        0,
    );
    assert_ne!(two["data"]["snapshotId"], old);
    drop(s);
    fs::rename(&source, base.join("removed")).unwrap();
    fs::rename(&a, base.join("away")).unwrap();
    let before = files(&target);
    let mut joined = String::new();
    loop {
        assert_eq!(page["data"]["snapshotId"], old);
        joined.push_str(text(&page["data"]["items"][0]["content"]));
        let Some(next) = page["data"]["nextCursor"].as_str() else {
            break;
        };
        let mut args = items.to_vec();
        args.extend(["--cursor", next]);
        page = run(&args, 0);
    }
    assert!(
        joined.contains("QRY_ONE") && joined.contains("LA05_CANARY") && !joined.contains("QRY_TWO")
    );
    denied(&["thread", "list"]);
    let all = run(&list, 0);
    let rows = all["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let new = text(&rows.iter().find(|r| r["id"] != old).unwrap()["id"]);
    assert_eq!(new, two["data"]["snapshotId"]);
    for id in [old, new, old] {
        let result = run(&["thread", "list", "--snapshot", id], 0);
        let rows = result["data"]["items"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        let t = text(&rows[0]["threadId"]);
        assert_eq!(t, thread);
        let read = ["thread", "read", t, "--snapshot", id];
        let result = run(&read, 0);
        let v = &result["data"]["versions"][0];
        assert_eq!(v["redacted"], true);
        assert_eq!(v["tools"], json!([{"pair":[1,1]}]));
        assert_eq!(
            v["turns"].as_array().unwrap().len(),
            if id == old { 1 } else { 2 }
        );
        let records = v["records"].as_array().unwrap();
        let projected: Vec<_> = records.iter().map(|r| &r["event"]["item"]).collect();
        assert!(projected
            .iter()
            .any(|i| i["aggregatedOutput"] == native[1]["aggregatedOutput"]
                && i["command"] == native[1]["command"]));
        assert_eq!(
            projected
                .iter()
                .filter(|i| i["text"] == "LA05_CANARY")
                .count(),
            if id == old { 1 } else { 2 }
        );
        if id == old {
            assert_eq!(
                joined,
                projected.iter().map(|i| i.to_string()).collect::<String>()
            );
        }
        assert!(records.iter().any(|r| r["assets"][0]["blob"] == digest));
        for output in [
            v.to_string(),
            cli(&read, 0, false).as_str().unwrap().to_string(),
        ] {
            for marker in ["QRY_ONE", "LA05_CANARY", "QRY_TOOL_OK", "assetRef"] {
                assert!(output.contains(marker), "{marker}")
            }
            assert_eq!(output.contains("QRY_TWO"), id == new);
        }
    }
    denied(&["thread", "read", text(&ids[1]), "--snapshot", old]);
    denied(&["snapshot", "list", "--project", text(&projects[1])]);
    denied(&[
        "thread",
        "items",
        thread,
        tid,
        "--snapshot",
        old,
        "--asset",
        "0",
    ]);
    run(
        &[
            "thread",
            "items",
            thread,
            tid,
            "--snapshot",
            old,
            "--limit",
            "0",
        ],
        2,
    );
    run(
        &["backup", "--project", sync, "--offline-read", "invalid"],
        2,
    );
    let read = ["thread", "read", thread, "--snapshot", old];
    let mut resume = items.to_vec();
    resume.extend(["--cursor", &cursor]);
    let brief = ["snapshot", "list", "--limit", "1"];
    let first = run(&brief, 0);
    let mut more = brief.to_vec();
    more.extend(["--cursor", text(&first["data"]["nextCursor"])]);
    run(&more, 0);
    let manage = |action: &str, reply: &str, code| {
        let args = ["backup", "--project", sync, "--offline-read", action];
        let q = run(&args, 1);
        let mut cmd = args.to_vec();
        let choice = answer(&q, 0, reply);
        cmd.extend(["--confirm", &choice]);
        let result = run(&cmd, code);
        assert_eq!(result["data"]["published"], false);
        choice
    };
    let old_reply = manage("grant", "grant", 0);
    manage("revoke", "revoke", 0);
    for args in [&list[..], &read, &resume, &more] {
        denied(args)
    }
    let replay = [
        "backup",
        "--project",
        sync,
        "--offline-read",
        "grant",
        "--confirm",
        &old_reply,
    ];
    assert_eq!(run(&replay, 1)["data"]["offlineRead"], "failed");
    for choice in ["cancel", "defer"] {
        manage("grant", choice, 1);
        denied(&list);
    }
    // Expire an unanswered request, without provisioning a read grant.
    let request = ["backup", "--project", sync, "--offline-read", "grant"];
    let expired = answer(&run(&request, 1), 0, "grant");
    let file = dir.join("offline.json");
    let mut saved: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(saved["state"]["granted"], false);
    saved["state"]["pending"]["issued"] = json!(1);
    saved["checksum"] = json!(ObjectRef::seal(saved["state"].to_string().as_bytes())
        .sha256
        .map(|v| format!("{v:02x}"))
        .concat());
    fs::write(&file, saved.to_string()).unwrap();
    let mut stale = request.to_vec();
    stale.extend(["--confirm", &expired]);
    assert_eq!(run(&stale, 1)["data"]["offlineRead"], "failed");
    denied(&list);
    manage("grant", "grant", 0);
    denied(&resume);
    denied(&more);
    run(&read, 0);
    let state = dir.join("offline.json");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o644)).unwrap();
    denied(&list);
    fs::set_permissions(&state, fs::Permissions::from_mode(0o600)).unwrap();
    let config = dir.join("setup.json");
    let original = fs::read(&config).unwrap();
    let mut other: Value = serde_json::from_slice(&original).unwrap();
    other["device"] = json!(Uuid::new_v4());
    fs::write(&config, other.to_string()).unwrap();
    denied(&list);
    denied(&read);
    fs::write(&config, original).unwrap();
    let conflict = dir.join("local.json");
    fs::copy(&config, &conflict).unwrap();
    denied(&list);
    denied(&read);
    fs::remove_file(conflict).unwrap();
    let swapped = base.join("original");
    fs::rename(&target, &swapped).unwrap();
    fs::DirBuilder::new().mode(0o700).create(&target).unwrap();
    for file in before.keys() {
        let name = file.file_name().unwrap();
        fs::copy(swapped.join(name), file).unwrap();
    }
    denied(&list);
    denied(&read);
    fs::remove_dir_all(&target).unwrap();
    fs::rename(&swapped, &target).unwrap();
    run(&read, 0);
    let index = before
        .values()
        .filter_map(|b| serde_json::from_slice::<Index>(b).ok())
        .find(|i| i.source.snapshot == old)
        .unwrap();
    let (segment, bytes) = before
        .iter()
        .find(|(_, b)| ObjectRef::seal(b) == index.parts[0].segment)
        .unwrap();
    let saved = base.join("saved");
    fs::rename(segment, &saved).unwrap();
    fs::write(segment, &bytes[1..]).unwrap();
    fs::set_permissions(segment, fs::Permissions::from_mode(0o600)).unwrap();
    denied(&list);
    denied(&read);
    fs::rename(saved, segment).unwrap();
    run(&read, 0);
    // Second pass with an observable transport. The real source stays absent.
    let watch = base.join("watch");
    fs::DirBuilder::new().mode(0o700).create(&watch).unwrap();
    let host = watch.join("codex");
    fs::write(&host,"#!/bin/sh\nprintf x >> \"$CODEX_HOME/starts\"\nread -r frame && printf x >> \"$CODEX_HOME/requests\"\nexit 1\n").unwrap();
    fs::set_permissions(&host, fs::Permissions::from_mode(0o700)).unwrap();
    let watched = |args: &[&str], code| {
        let out = Command::new("/usr/bin/sandbox-exec")
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &watch)
            .env("PATH", &watch)
            .current_dir(base)
            .args([
                "-p",
                &format!(
                    "(version 1)(allow default)(deny network*)(deny file-write* (subpath {:?}))",
                    target
                ),
                &crate::binary(),
            ])
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
    };
    watched(&["project", "list"], 1);
    let observed = files(&watch);
    for f in ["starts", "requests"] {
        assert_eq!(observed[&watch.join(f)], b"x");
    }
    watched(&list, 0);
    watched(&["thread", "list", "--snapshot", old], 0);
    for id in [old, new, old] {
        watched(&["thread", "read", thread, "--snapshot", id], 0);
    }
    watched(&["thread", "turns", thread, "--snapshot", old], 0);
    watched(&items, 0);
    assert_eq!(observed, files(&watch));
    assert!(!marker.exists() && !source.exists());
    assert_eq!(before, files(&target));
    eprintln!("offline old/new/old, 2 snapshots, A only, masked, asset digest, tool, pinned continuation, no target changes");
}
