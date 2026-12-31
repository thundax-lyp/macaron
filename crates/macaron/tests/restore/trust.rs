use super::*;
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
            use macaron_runtime::restore::{Replica, Restore};
            let op = Restore {
                from_default: false,
                home: &b.home,
                host: &b.host,
                replica: Replica {
                    connection: None,
                    root: &a.store,
                    snapshot: text(&snap),
                    thread: text(&thread),
                },
                map: &[(&sync, Some(args[9]), args[10])],
            };
            let guarded = op
                .execute(
                    macaron_adapters::PLATFORM,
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
                    json!({"projectId":dest,"modelProviders":[],"sourceKinds":macaron_runtime::capture::SOURCES,"archived":false,"limit":50}),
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

use macaron_adapters::provider::Client;
