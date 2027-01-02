use super::*;
use macaron_runtime::{objects::ObjectRef, segments::Index};

#[test]
#[ignore = "requires official app-server and, on Unix, sandbox-exec or bwrap"]
fn two_versions() {
    exercise(false)
}
#[test]
#[ignore = "requires official app-server"]
fn other_project_cancel() {
    exercise(true)
}
fn exercise(other_project: bool) {
    let env = Sandbox::new();
    let Sandbox {
        temp,
        home,
        source,
        target,
        a,
        dir,
        ..
    } = &env;
    let base = &temp.0;
    let cli = |args: &[&str], code, json| env.cli(args, code, json);
    let run = |args: &[&str], code| cli(args, code, true);
    if !other_project {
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
        assert!(!dir.exists() && files(target).is_empty());
    }
    let Sample {
        server: mut s,
        projects,
        ids,
        selected,
        marker,
        digest,
        native,
        ..
    } = prepare(&env, "QRY_NEVER");
    let sync = text(&selected["data"]["syncId"]);
    let backup = ["backup", "--project", sync];
    let list = ["snapshot", "list"];
    let denied = |args: &[&str]| {
        let r = run(args, 1);
        assert!(r.get("data").is_none() && r.get("results").is_none())
    };
    if other_project {
        verify_other_project_cancel(&env, sync, &projects, run, denied);
        return;
    }
    let initial = verify_rejected_pairs(&env, sync, run, denied);
    let bad = ["backup", "--project", sync, "--thread", "other"];
    run(&bad, 2);
    let invalid = cli(&bad, 2, false);
    assert!(text(&invalid).contains("Invalid command"));
    let mut automatic = backup.to_vec();
    automatic.push("--non-interactive");
    let auto = run(&automatic, 1);
    assert_eq!(auto["data"]["published"], false);
    assert_eq!(initial, files(target));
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
    send_turn(
        &ids,
        &mut s,
        23,
        0,
        json!([{"type":"text","text":"QRY_TWO"}]),
    );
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
    fs::rename(source, base.join("removed")).unwrap();
    fs::rename(a, base.join("away")).unwrap();
    let before = files(target);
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
    let compare = [
        "thread",
        "read",
        thread,
        "--snapshot",
        old,
        "--compare",
        new,
    ];
    let compared = run(&compare, 0);
    let versions = compared["data"]["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    for (version, id) in versions.iter().zip([old, new]) {
        assert_eq!(version["snapshotId"], id);
        let records = version["records"].to_string();
        assert!(records.contains("QRY_ONE"));
        assert_eq!(records.contains("QRY_TWO"), id == new);
    }
    let shown = cli(&compare, 0, false);
    let blocks = text(&shown).split("会话 ").skip(1).collect::<Vec<_>>();
    assert_eq!(blocks.len(), 2);
    for (block, id) in blocks.iter().zip([old, new]) {
        assert!(block.lines().next().unwrap().contains(id) && block.contains("QRY_ONE"));
        assert_eq!(block.contains("QRY_TWO"), id == new);
    }
    assert_eq!(
        compared["data"]["commonHistory"],
        json!({"status":"unknown"})
    );
    denied(&[
        "thread",
        "read",
        thread,
        "--snapshot",
        old,
        "--compare",
        "absent",
    ]);
    for id in [old, new, old] {
        let saved = files(target);
        let verified = run(&["verify", "--snapshot", id, "--project", sync], 0);
        assert_eq!(verified["data"]["snapshotId"], id);
        assert_eq!(verified["data"]["complete"], true);
        assert_eq!(verified["results"][0]["threadId"], thread);
        assert_eq!(files(target), saved);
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
    denied(&compare);
    denied(&["verify", "--snapshot", old]);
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
    mode(&state, 0o644);
    denied(&list);
    mode(&state, 0o600);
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
    fs::rename(target, &swapped).unwrap();
    private_dir(target);
    for file in before.keys() {
        let name = file.file_name().unwrap();
        fs::copy(swapped.join(name), file).unwrap();
    }
    denied(&list);
    denied(&read);
    fs::remove_dir_all(target).unwrap();
    fs::rename(&swapped, target).unwrap();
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
    mode(segment, 0o600);
    denied(&list);
    denied(&read);
    fs::rename(saved, segment).unwrap();
    run(&read, 0);
    // Second pass with an observable transport. The real source stays absent.
    let watch = base.join("watch");
    private_dir(&watch);
    let host = watch.join("codex");
    fs::write(&host,"#!/bin/sh\nprintf x >> \"$CODEX_HOME/starts\"\nread -r frame && printf x >> \"$CODEX_HOME/requests\"\nexit 1\n").unwrap();
    #[cfg(unix)]
    mode(&host, 0o700);
    #[cfg(windows)]
    host::install(&host);
    // First execution of a new script on macOS can outlast the RPC timeout.
    // Keep the executable check separate from both measured host counters.
    #[cfg(target_os = "macos")]
    {
        let probe = base.join("probe");
        private_dir(&probe);
        let status = Command::new(&host)
            .env_clear()
            .env("CODEX_HOME", &probe)
            .stdin(std::process::Stdio::null())
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(1));
        assert_eq!(fs::read(probe.join("starts")).unwrap(), b"x");
    }
    let watched = |args: &[&str], code| {
        let out = offline_command(target, None, &crate::binary())
            .env("HOME", home)
            .env("CODEX_HOME", &watch)
            .env("PATH", &watch)
            .current_dir(base)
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
    assert_eq!(before, files(target));
    eprintln!("offline old/new/old, 2 snapshots, A only, masked, asset digest, tool, pinned continuation, no target changes");
}

fn verify_other_project_cancel(
    env: &Sandbox,
    sync: &str,
    projects: &[Value],
    run: impl Fn(&[&str], i32) -> Value,
    denied: impl Fn(&[&str]),
) {
    let Sandbox { b, dir, target, .. } = env;
    let backup = ["backup", "--project", sync];
    let list = ["snapshot", "list"];
    let mut bind_b = vec!["project", "bind", text(&projects[1]), b.to_str().unwrap()];
    let choice = answer(&run(&bind_b, 1), 0, "bind");
    bind_b.extend(["--confirm", &choice]);
    let selected_b = run(&bind_b, 0);
    let other = text(&selected_b["data"]["syncId"]);
    let a_prompt = run(&backup, 1);
    assert_eq!(a_prompt["confirmations"][1]["subject"], "offlineRead");
    let state = dir.join("offline.json");
    let saved = fs::read(&state).unwrap();
    let empty = files(target);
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
        assert_eq!(files(target), empty);
        assert_eq!(fs::read(&state).unwrap(), saved);
        denied(&list);
    }
}
fn verify_rejected_pairs(
    env: &Sandbox,
    sync: &str,
    run: impl Fn(&[&str], i32) -> Value,
    denied: impl Fn(&[&str]),
) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let Sandbox { dir, target, .. } = env;
    let backup = ["backup", "--project", sync];
    let list = ["snapshot", "list"];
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
    let initial = files(target);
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
                assert_eq!(initial, files(target));
            }
        }
    }
    initial
}
