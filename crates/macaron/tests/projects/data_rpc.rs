use super::*;

#[path = "data_rpc/wide_occurrences.rs"]
mod wide_occurrences;

use crate::wire::COUNT;
use macaron_app_server::{
    local::{
        data::{Access, DataServer},
        Local, Server,
    },
    parent::Parent,
};
use std::{sync::atomic::Ordering, time::Duration};
#[test]
#[ignore = "official host"]
fn independent() {
    let env = Sandbox::new();
    let Sandbox {
        temp,
        home,
        source,
        target,
        a,
        b,
        dir,
        program,
    } = &env;
    let base = &temp.0;
    let cli = |args: &[&str], code, json| env.cli(args, code, json);
    let run = |args: &[&str], code| cli(args, code, true);
    assert!(!dir.exists() && files(target).is_empty());
    let Sample {
        server: mut s,
        projects,
        ids,
        selected,
        marker,
        digest,
        decoded,
        root,
        check,
        native,
        ..
    } = prepare(&env, "NEVER_RUN");
    let root = root.as_str();
    let sync = text(&selected["data"]["syncId"]);
    let local = || Local {
        host: macaron_app_server::in_process::Host {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            connect: macaron_adapters::provider::connect,
            diagnose: macaron_adapters::provider::diagnose,
        },
        home: home.clone(),
        source: source.clone(),
        target: target.clone(),
        program: program.clone(),
    };
    let issue = |access, ttl| {
        let (server, addr, token) = DataServer::bind(
            local(),
            Parent::default(),
            sync.into(),
            access,
            Duration::from_secs(ttl),
        )
        .unwrap();
        Wire::connect(addr, token, sync, move || {
            let _ = server.serve_one();
        })
    };
    let start = |access| {
        let mut w = issue(access, 300);
        w.init();
        w
    };
    let mut w = verify_token_isolation_and_cancel(local(), sync, target, &projects, issue, start);
    let q = w.call("Backup", json!({}));
    assert!(text(&q["confirmations"][1]["question"]).contains("本机数据 RPC"));
    let mut publisher = start(Access::Publish);
    let held =
        macaron_runtime::setup::writer::acquire(macaron_adapters::PLATFORM, home, source).unwrap();
    let saved = files(target);
    assert_eq!(publisher.call("Backup", json!({"project":"wrong"})), false);
    let busy = publisher.call("Backup", json!({}));
    assert!(busy.get("schemaVersion").is_none());
    assert_eq!(busy["data"]["code"], "BUSY");
    assert_eq!(
        w.call(
            "Confirm",
            json!({"batch":q["data"]["batch"],"choice":"mask","reading":"grant"})
        )["data"]["code"],
        "BUSY"
    );
    assert!(saved == files(target));
    drop(held);
    let only = publisher.call("Backup", json!({}));
    assert_eq!(only["confirmations"].as_array().unwrap().len(), 1);
    assert_eq!(
        publisher.call(
            "Confirm",
            json!({"batch":only["data"]["batch"],"choice":"cancel"})
        )["data"]["published"],
        false
    );
    assert!(publisher.call("Consent", json!({})).is_null());
    publisher.finish();
    let one = w.call(
        "Confirm",
        json!({"batch":q["data"]["batch"],"choice":"mask","reading":"grant"}),
    );
    assert_eq!(one["data"]["offlineRead"], "granted");
    let old = text(&one["data"]["snapshotId"]);
    let tid = &check["thread"]["turns"][0]["id"];
    let initial = w.call(
        "Items",
        json!({"snapshot":old,"thread":ids[0],"turn":tid,"limit":1}),
    );
    assert_eq!(initial["data"]["items"][0]["truncated"], true);
    let continuation = json!({"snapshot":old,"thread":ids[0],"turn":tid,"limit":1,"cursor":initial["data"]["nextCursor"]});
    let stable = files(target);
    let retry = w.call("Backup", json!({}));
    assert_eq!(retry["data"]["changed"], false);
    assert_eq!(retry["data"]["snapshotId"], old);
    assert_eq!(files(target), stable);
    send_turn(
        &ids,
        &mut s,
        23,
        0,
        json!([{"type":"text","text":"QRY_TWO"}]),
    );
    let q = w.call("Backup", json!({}));
    let batch = &q["data"]["batch"];
    assert!(batch.is_string());
    w.send("Confirm", json!({"batch":batch,"choice":"mask"}));
    w.finish();
    let saved = files(target);
    assert_ne!(saved, stable);
    let mut w = start(Access::Both);
    verify_writer_exclusion(&mut w, dir, target, batch, &saved);
    let two = w.call("Batch", json!({"batch":batch}));
    let new = text(&two["data"]["snapshotId"]);
    assert_ne!(old, new);
    let setup = fs::read(dir.join("setup.json")).unwrap();
    let preview = "RestorePreview";
    let pin = json!({"snapshot":old});
    let mut reader = start(Access::Read);
    let current = reader.call(preview, json!({}));
    assert_eq!(current["data"]["snapshotId"], new);
    assert_eq!(current["data"]["preview"], true);
    assert_eq!(current["data"]["mappingRequired"], false);
    assert_eq!(current["data"]["targetRoots"], json!([root]));
    let device = &current["data"]["sourceDevice"];
    assert!(device.is_string());
    assert_eq!(reader.call(preview, json!({"from":device})), current);
    let earlier = reader.call(preview, pin.clone());
    let cli_old = run(
        &["restore", "--project", sync, "--snapshot", old, "--dry-run"],
        if earlier["success"] == true { 0 } else { 1 },
    );
    for key in [
        "snapshotId",
        "projectId",
        "sourceDevice",
        "threads",
        "actions",
        "mappings",
        "targetRoots",
    ] {
        assert_eq!(earlier["data"][key], cli_old["data"][key]);
    }
    assert_eq!(earlier["data"]["snapshotId"], old);
    assert_eq!(earlier["data"]["projectId"], sync);
    assert_eq!(earlier["data"]["mappings"][root], root);
    assert_eq!(
        earlier["data"]["threads"],
        earlier["results"].as_array().unwrap().len()
    );
    assert!(earlier.get("confirmations").is_none());
    assert_eq!(
        reader.call(preview, json!({"snapshot":old,"mappings":[[root,root]]})),
        earlier
    );
    for bad in [
        json!({"project":projects[1]}),
        json!({"replica":target}),
        json!({"from":Uuid::new_v4()}),
        json!({"snapshot":"missing"}),
        json!({"snapshot":old,"from":device}),
        json!({"mappings":[[root,b]]}),
        json!({"mappings":[[b,root]]}),
        json!({"mappings":[[root,root],[root,root]]}),
        json!({"confirm":"restore"}),
    ] {
        assert_eq!(reader.call(preview, bad), false);
    }
    reader.finish();
    let mut publish_only = start(Access::Publish);
    assert!(publish_only.call(preview, json!({})).is_null());
    publish_only.finish();
    assert_eq!(fs::read(dir.join("setup.json")).unwrap(), setup);
    assert_eq!(w.call("Batch", json!({"batch":"absent"})), false);
    assert_eq!(
        w.call("Confirm", json!({"batch":batch,"choice":"mask"})),
        false
    );
    assert_eq!(files(target), saved);
    // Existing RPC and CLI grants cover only the default mask representation.
    let original = ["backup", "--project", sync, "--redaction", "original"];
    let permit = answer(&run(&original, 1), 0, "original");
    let raw = run(&[&original[..], &["--confirm", &permit]].concat(), 0);
    let excluded = text(&raw["data"]["snapshotId"]);
    assert_ne!(excluded, new);
    assert_eq!(w.call(preview, json!({})), false);
    assert_eq!(w.call(preview, json!({"snapshot":excluded})), false);
    let saved = files(target);
    drop(s);
    fs::rename(source, base.join("removed")).unwrap();
    assert_eq!(w.call("Threads", json!({"snapshot":excluded})), false);
    assert_eq!(
        w.call("Turns", json!({"snapshot":excluded,"thread":ids[0]})),
        false
    );
    assert_eq!(
        w.call(
            "Items",
            json!({"snapshot":excluded,"thread":ids[0],"turn":tid})
        ),
        false
    );
    let allowed = w.call("Snapshots", json!({}));
    assert_eq!(allowed["data"]["items"].as_array().unwrap().len(), 2);
    assert!(!allowed.to_string().contains(excluded));
    run(
        &["thread", "read", text(&ids[0]), "--snapshot", excluded],
        1,
    );
    assert_eq!(w.call("Batch", json!({"batch":batch})), two);
    let mut resized = continuation.clone();
    resized["limit"] = json!(100);
    assert_eq!(w.call("Items", resized), false);
    let resumed = w.call("Items", continuation.clone());
    assert_eq!(resumed["data"]["snapshotId"], old);
    assert_eq!(
        resumed["data"]["items"][0]["byteStart"],
        initial["data"]["items"][0]["byteEnd"]
    );
    let mut wrong = continuation.clone();
    wrong["snapshot"] = json!(new);
    assert_eq!(w.call("Items", wrong), false);
    let first = w.call("Snapshots", json!({"limit":1}));
    let next = &first["data"]["nextCursor"];
    assert!(next.is_string());
    let second = w.call("Snapshots", json!({"limit":1,"cursor":next}));
    assert_eq!(first["data"]["items"][0]["id"], new);
    assert_eq!(second["data"]["items"][0]["id"], old);
    assert_eq!(
        run(&["snapshot", "list"], 0)["data"]["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    for (snap, term, expected) in [
        (old, "QRY_ONE", true),
        (old, "QRY_TWO", false),
        (new, "QRY_TWO", true),
    ] {
        let page = run(&["thread", "search", term, "--snapshot", snap], 0);
        assert_eq!(
            page["data"],
            w.call("thread/search", json!({"snapshot":snap,"searchTerm":term}))["data"]
        );
        let hits = page["data"]["items"].as_array().unwrap();
        assert_eq!(hits.len(), usize::from(expected));
        if expected {
            assert_eq!(hits[0]["threadId"], ids[0]);
            let version = &hits[0]["versions"][0];
            assert_eq!(version["snapshotId"], snap);
            assert_eq!(version["versionId"], snap);
            assert!(text(&version["snippet"]).contains(term));
        }
    }
    let mut old_cursor = Value::Null;
    for snap in [old, new, old] {
        let threads = w.call("Threads", json!({"snapshot":snap}));
        assert_eq!(
            threads["data"],
            run(&["thread", "list", "--snapshot", snap], 0)["data"]
        );
        assert_eq!(threads["data"]["items"][0]["threadId"], ids[0]);
        let thread = text(&ids[0]);
        assert_eq!(
            w.call("Turns", json!({"thread":ids[1],"snapshot":snap})),
            false
        );
        let mut turns = vec![];
        let mut cursor = Value::Null;
        loop {
            let page = w.call(
                "Turns",
                json!({"thread":thread,"snapshot":snap,"limit":1,"cursor":cursor}),
            );
            let mut args = vec![
                "thread",
                "turns",
                thread,
                "--snapshot",
                snap,
                "--limit",
                "1",
            ];
            if let Some(c) = cursor.as_str() {
                args.extend(["--cursor", c]);
            }
            assert!(page["data"]["datasetId"].is_string());
            assert_eq!(page["data"], run(&args, 0)["data"]);
            turns.push(page["data"]["items"][0].clone());
            cursor = page["data"]["nextCursor"].clone();
            if cursor.is_null() {
                break;
            }
            assert_eq!(
                w.call(
                    "Turns",
                    json!({"thread":thread,"snapshot":snap,"limit":100,"cursor":cursor})
                ),
                false
            );
        }
        assert_eq!(
            json!(turns),
            run(&["thread", "turns", thread, "--snapshot", snap], 0)["data"]["items"]
        );
        let mut joined = String::new();
        let mut asset = false;
        for t in turns {
            let tid = text(&t["turnId"]);
            loop {
                let page = w.call(
                    "Items",
                    json!({"thread":thread,"snapshot":snap,"turn":tid,"limit":1,"cursor":cursor}),
                );
                let mut args = vec![
                    "thread",
                    "items",
                    thread,
                    tid,
                    "--snapshot",
                    snap,
                    "--limit",
                    "1",
                ];
                if let Some(c) = cursor.as_str() {
                    args.extend(["--cursor", c])
                }
                assert_eq!(page["data"], run(&args, 0)["data"]);
                let row = &page["data"]["items"][0];
                joined.push_str(text(&row["content"]));
                asset |= row["assets"].to_string().contains(&digest.to_string());
                cursor = page["data"]["nextCursor"].clone();
                if cursor.is_null() {
                    break;
                }
                if snap == old && old_cursor.is_null() {
                    old_cursor = json!({"thread":thread,"snapshot":snap,"turn":tid,"limit":1,"cursor":cursor})
                }
            }
        }
        assert!(
            asset
                && joined.contains("QRY_ONE")
                && joined.contains("QRY_TOOL_OK")
                && joined.contains("LA05_CANARY")
        );
        assert_eq!(joined.contains("QRY_TWO"), snap == new);
    }
    assert_eq!(w.call("Snapshots", json!({"project":projects[1]})), false);
    let thread = text(&ids[0]);
    let search = json!({"snapshot":new,"searchTerm":"qry_"});
    let cli_search = run(&["thread", "search", "qry_", "--snapshot", new], 0);
    assert_eq!(cli_search["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        w.call("thread/search", search.clone())["data"],
        cli_search["data"]
    );
    for term in ["QRY_TOOL_OK", "QRY_SECRET", "B_PRIVATE", "absent"] {
        assert_eq!(
            w.call("Search", json!({"snapshot":new,"searchTerm":term}))["data"]["items"],
            json!([])
        );
        assert_eq!(
            run(&["thread", "search", term, "--snapshot", new], 0)["data"]["items"],
            json!([])
        );
    }
    assert_eq!(
        w.call(
            "Search",
            json!({"snapshot":excluded,"searchTerm":"QRY_ONE"})
        ),
        false
    );
    assert_eq!(
        w.call(
            "Occurrences",
            json!({"snapshot":new,"thread":ids[1],"searchTerm":"PRIVATE"})
        ),
        false
    );
    assert_eq!(
        w.call(
            "Search",
            json!({"snapshot":new,"searchTerm":"qry","since":"2026-12-25","until":"2026-12-24"})
        ),
        false
    );
    let filtered = w.call(
        "thread/search",
        json!({"snapshotId":new,"searchTerm":"QRY_","since":"2000-01-01T00:00:00Z"}),
    );
    let code = if filtered["success"] == true { 0 } else { 1 };
    let since = ["--since", "2000-01-01T00:00:00Z"];
    let filtered_args = [&["thread", "search", "QRY_", "--snapshot", new][..], &since].concat();
    assert_eq!(filtered["data"], run(&filtered_args, code)["data"]);
    let mut params = json!({"thread":thread,"snapshot":new,"searchTerm":"QRY_","limit":1});
    let first = w.call("thread/searchOccurrences", params.clone());
    let jump = text(&first["data"]["items"][0]["turnCursor"]);
    let token = text(&first["data"]["nextCursor"]);
    assert_eq!(first["data"]["items"][0]["turnId"], *tid);
    assert_eq!(first["data"]["items"][0]["itemId"], native[0]["id"]);
    params["cursor"] = json!(token);
    let second = w.call("Occurrences", params.clone());
    let pin_args = ["--snapshot", new];
    let occ = ["thread", "occurrences", thread, "QRY_"];
    let resume = [&occ[..], &pin_args, &["--limit", "1", "--cursor", token]].concat();
    assert_eq!(second["data"], run(&resume, 0)["data"]);
    assert!(second["data"]["items"][0]["snippet"]
        .as_str()
        .unwrap()
        .contains("QRY_TWO"));
    assert!(second["data"]["nextCursor"].is_null());
    let jump_params = json!({"thread":thread,"snapshot":new,"cursor":jump});
    let turns = [
        &["thread", "turns", thread][..],
        &pin_args,
        &["--cursor", jump],
    ]
    .concat();
    assert_eq!(
        w.call("Turns", jump_params.clone())["data"]["items"][0]["turnId"],
        *tid
    );
    assert_eq!(run(&turns, 0)["data"]["items"][0]["turnId"], *tid);
    let revoke = ["backup", "--project", sync, "--offline-read", "revoke"];
    let q = run(&revoke, 1);
    let revocation = answer(&q, 0, "revoke");
    let mut args = revoke.to_vec();
    args.extend(["--confirm", &revocation]);
    run(&args, 0);
    assert!(old_cursor.is_object());
    fs::rename(base.join("removed"), source).unwrap();
    assert_eq!(w.call(preview, pin.clone()), false);
    fs::rename(source, base.join("removed")).unwrap();
    let denied = || {
        for args in [
            &resume[..],
            &turns[..],
            &["thread", "search", "qry_", "--snapshot", new],
        ] {
            let failure = run(args, 1);
            assert!(failure.get("data").is_none() && !failure.to_string().contains("QRY_ONE"));
        }
    };
    denied();
    assert_eq!(w.call("Search", search), false);
    assert_eq!(w.call("Occurrences", params.clone()), false);
    assert_eq!(w.call("Turns", jump_params.clone()), false);
    assert_eq!(w.call("Items", old_cursor), false);
    assert_eq!(w.call("Snapshots", json!({"limit":1,"cursor":next})), false);
    assert_eq!(files(target), saved);
    assert!(!marker.exists());
    let grant = ["backup", "--project", sync, "--offline-read", "grant"];
    let permission = answer(&run(&grant, 1), 0, "grant");
    let mut args = grant.to_vec();
    args.extend(["--confirm", &permission]);
    run(&args, 0);
    assert_eq!(w.call("Occurrences", params), false);
    assert_eq!(w.call("Turns", jump_params), false);
    for args in [&resume[..], &turns[..]] {
        assert!(run(args, 1).get("data").is_none());
    }
    assert_eq!(
        run(&["thread", "search", "qry_", "--snapshot", new], 0)["success"],
        true
    );
    assert_eq!(w.call("Items", continuation), false);
    assert_eq!(w.call("Snapshots", json!({"limit":1,"cursor":next})), false);
    assert_eq!(run(&["snapshot", "list"], 0)["success"], true);
    assert_eq!(w.call("Snapshots", json!({})), false);
    let q = w.call("Consent", json!({}));
    assert!(text(&q["confirmations"][0]["question"]).contains("本机数据 RPC"));
    let confirm = json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"});
    assert_eq!(
        w.call("Consent", confirm.clone())["data"]["offlineRead"],
        "granted"
    );
    assert_eq!(w.call("Consent", confirm), false);
    assert_eq!(w.call("Snapshots", json!({"limit":1,"cursor":next})), false);
    assert_eq!(w.call("Snapshots", json!({}))["success"], true);
    assert_eq!(w.call("Threads", json!({"snapshot":excluded})), false);
    fs::rename(target, base.join("original")).unwrap();
    private_dir(target);
    assert_eq!(w.call("Snapshots", json!({})), false);
    let competing =
        macaron_runtime::setup::writer::acquire(macaron_adapters::PLATFORM, home, source).unwrap();
    assert_eq!(w.call("Backup", json!({})), false);
    drop(competing);
    fs::remove_dir(target).unwrap();
    fs::rename(base.join("original"), target).unwrap();
    assert_eq!(files(target), saved);
    w.finish();

    fs::rename(base.join("removed"), source).unwrap();
    let mut granted = start(Access::Read);
    assert_eq!(granted.call(preview, pin)["data"]["snapshotId"], old);
    granted.finish();
    let mut host = StdioServer::spawn(program, source).unwrap();
    rpc(
        &mut host,
        0,
        "initialize",
        json!({"clientInfo":{"name":"skip","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    host.send(json!({"method":"initialized"})).unwrap();
    let picture = base.join("local.png");
    fs::write(&picture, decoded).unwrap();
    let mut writer = start(Access::Publish);
    for (n, method) in ["thread/start", "thread/resume"].iter().enumerate() {
        let mut model = json!({"cwd":a,"projectId":projects[0],"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
        if n == 1 {
            model["threadId"] = ids[0].clone()
        }
        let tid = rpc(&mut host, 1 + n as u64 * 2, method, model)["thread"]["id"].clone();
        rpc(
            &mut host,
            2 + n as u64 * 2,
            "turn/start",
            json!({"threadId":tid,"input":[{"type":"text","text":"media"},{"type":"localImage","path":picture}]}),
        );
        loop {
            let e = host.receive().unwrap();
            if e["method"] == "turn/completed" && e["params"]["threadId"] == tid {
                assert_eq!(e["params"]["turn"]["status"], "completed");
                break;
            }
        }
        let prior = files(target);
        let q = writer.call("Backup", json!({}));
        if n == 0 {
            assert_eq!(q["confirmations"].as_array().unwrap().len(), 1);
            let result = writer.call(
                "Confirm",
                json!({"batch":q["data"]["batch"],"choice":"mask"}),
            );
            assert_eq!(result["success"], false);
            assert_eq!(result["data"]["published"], true);
            assert_eq!(result["data"]["skipped"], 1);
            assert!(result["data"]["snapshotId"].is_string());
            let receipt = writer.call("Batch", json!({"batch":q["data"]["batch"]}));
            assert_eq!(receipt["data"]["snapshotId"], result["data"]["snapshotId"]);
            assert_eq!(receipt["data"]["skipped"], 1);
            assert_ne!(prior, files(target));
        } else {
            assert_eq!(q["success"], false);
            assert_eq!(q["data"]["published"], false);
            assert!(q["data"]["snapshotId"].is_null());
            assert_eq!(q["data"]["skipped"], 2);
            assert_eq!(prior, files(target));
        }
    }
    writer.finish();
    let mut read = start(Access::Both);
    let mut next = Value::Null;
    let mut pinned = Value::Null;
    let mut page_ids = Vec::new();
    for i in 0..4 {
        if i == 1 {
            std::thread::sleep(Duration::from_millis(1100));
        }
        let model = json!({"cwd":a,"projectId":projects[0],"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
        let id = rpc(&mut host, 30 + i * 2, "thread/start", model)["thread"]["id"].clone();
        rpc(
            &mut host,
            31 + i * 2,
            "turn/start",
            json!({"threadId":id,"input":[{"type":"text","text":"page"}]}),
        );
        loop {
            let e = host.receive().unwrap();
            if e["method"] == "turn/completed" && e["params"]["threadId"] == id {
                assert_eq!(e["params"]["turn"]["status"], "completed");
                break;
            }
        }
        page_ids.push(id.clone());
        if i == 3 {
            break;
        }
        if i > 0 {
            rpc(
                &mut host,
                70 + i,
                "thread/name/set",
                json!({"threadId":id,"name":"长".repeat(17000)}),
            );
        }
        let q = read.call("Backup", json!({}));
        let published = read.call(
            "Confirm",
            json!({"batch":q["data"]["batch"],"choice":"mask"}),
        );
        let version = &published["data"]["snapshotId"];
        assert!(version.is_string());
        if i == 1 {
            let full = read.call(preview, json!({"snapshot":version}));
            let first = read.call(preview, json!({"snapshot":version,"limit":1}));
            assert_eq!(first["data"]["snapshotId"], *version);
            let cursor = &first["data"]["nextCursor"];
            assert!(cursor.is_string());
            let last = read.call(
                preview,
                json!({"snapshot":version,"limit":1,"cursor":cursor}),
            );
            assert_eq!(last["data"]["snapshotId"], *version);
            assert!(last["data"]["nextCursor"].is_null());
            assert_eq!(
                full["results"],
                json!([first["results"][0], last["results"][0]])
            );
            assert_eq!(
                read.call(preview, json!({"limit":1,"cursor":cursor})),
                false
            );
            next = read.call(preview, json!({"limit":1}))["data"]["nextCursor"].clone();
            assert!(next.is_string());
            pinned = version.clone();
        }
        if i == 2 {
            assert_ne!(pinned, *version);
            let params = json!({"snapshot":version,"searchTerm":"page","limit":2});
            let page = read.call("Search", params.clone());
            let args = [
                "thread",
                "search",
                "page",
                "--snapshot",
                text(version),
                "--limit",
                "2",
            ];
            assert_eq!(page["data"], run(&args, 1)["data"]);
            assert_eq!(page["data"]["items"].as_array().unwrap().len(), 2);
            for row in page["data"]["items"].as_array().unwrap() {
                assert_eq!(row["titleTruncated"], true);
                assert_eq!(row["title"], "长".repeat(170));
                assert!(page_ids[1..].contains(&row["threadId"]));
                let full = run(
                    &[
                        "thread",
                        "read",
                        text(&row["threadId"]),
                        "--snapshot",
                        text(version),
                    ],
                    0,
                );
                assert_eq!(text(&full["data"]["title"]).len(), 51000);
            }
            assert_ne!(
                page["data"]["items"][0]["threadId"],
                page["data"]["items"][1]["threadId"]
            );
            let cursor = text(&page["data"]["nextCursor"]);
            let mut follow = params;
            follow["cursor"] = json!(cursor);
            let last = read.call("Search", follow);
            assert_eq!(
                last["data"],
                run(&[&args[..], &["--cursor", cursor]].concat(), 1)["data"]
            );
            assert_eq!(last["data"]["items"][0]["threadId"], page_ids[0]);
            assert_eq!(last["data"]["items"][0]["titleTruncated"], false);
            assert!(last["data"]["nextCursor"].is_null());
            assert_eq!(read.call(preview, json!({"limit":1,"cursor":next})), false);
            assert_eq!(read.call(preview, json!({}))["data"]["threads"], 3);
        }
    }
    wide_occurrences::check_wide_occurrences(&mut read, &env, sync, text(&page_ids[3]));
    read.finish();
    eprintln!(
        "data frames={} snapshots={old},{new}",
        COUNT.load(Ordering::SeqCst)
    );
}

fn verify_token_isolation_and_cancel(
    local: Local,
    sync: &str,
    target: &Path,
    projects: &[Value],
    issue: impl Fn(Access, u64) -> Wire,
    start: impl Fn(Access) -> Wire,
) -> Wire {
    let before = files(target);
    let (config, addr, secret) = Server::bind(local, Parent::default()).unwrap();
    let mut cfg = Wire::connect(addr, secret.clone(), sync, move || {
        config.serve_one().unwrap()
    });
    cfg.init();
    assert!(cfg.call("Backup", json!({})).is_null());
    cfg.finish();
    let mut expired = issue(Access::Both, 0);
    assert!(expired.call("Initialize", json!({"version":1})).is_null());
    expired.finish();
    for token in [secret, "wrong".into()] {
        let mut w = start(Access::Both);
        w.token = token;
        assert!(w.call("Snapshots", json!({})).is_null());
        w.finish();
    }
    let mut bad = start(Access::Both);
    bad.token = "invalid".into();
    assert!(bad.call("Backup", json!({})).is_null());
    bad.finish();
    let mut r = start(Access::Read);
    assert!(r.call("Backup", json!({})).is_null());
    r.finish();
    let mut w = start(Access::Publish);
    assert!(w.call("Snapshots", json!({})).is_null());
    w.finish();
    let mut orphan = start(Access::Both);
    let abandoned = orphan.call("Backup", json!({}));
    orphan.finish();
    let mut w = start(Access::Both);
    assert_eq!(
        w.call(
            "Confirm",
            json!({"batch":abandoned["data"]["batch"],"choice":"mask"})
        ),
        false
    );
    assert_eq!(w.call("Snapshots", json!({})), false);
    assert_eq!(w.call("Backup", json!({"project":projects[1]})), false);
    let preview = w.call("Backup", json!({}));
    let batch = &preview["data"]["batch"];
    assert!(batch.is_string());
    let cancel = w.call(
        "Confirm",
        json!({"batch":batch,"choice":"cancel","reading":"grant"}),
    );
    assert_eq!(cancel["data"]["published"], false);
    assert_eq!(
        w.call("Confirm", json!({"batch":batch,"choice":"mask"})),
        false
    );
    assert_eq!(w.call("Snapshots", json!({})), false);
    assert_eq!(files(target), before);
    w
}
fn verify_writer_exclusion(
    w: &mut Wire,
    dir: &Path,
    target: &Path,
    batch: &Value,
    saved: &std::collections::BTreeMap<PathBuf, Vec<u8>>,
) {
    // A configuration writer excludes both history and batch lookups.
    // The same connection must recover once the writer releases the directory.
    #[cfg(unix)]
    let writer = {
        let file = fs::File::open(dir).unwrap();
        file.try_lock().unwrap();
        file
    };
    #[cfg(windows)]
    let writer = macaron_adapters::storage::local::ntfs::lock(dir).unwrap();
    assert_eq!(w.call("Snapshots", json!({})), false);
    assert_eq!(w.call("Batch", json!({"batch":batch})), false);
    assert_eq!(&files(target), saved);
    drop(writer);
    assert_eq!(w.call("Snapshots", json!({}))["success"], true);
}

// TEST-31: rejection must precede bind.pending consumption on both entrances.
#[test]
#[ignore = "official host"]
fn binding_contention() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, _, _) = Machine::new(&tmp.0);
    let root = tmp.0.join("second");
    private_dir(&root);
    let id = rpc(
        &mut host,
        10,
        "project/create",
        json!({"name":"second","roots":[{"path":root}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    drop(host);
    let bind = ["project", "bind", text(&id), root.to_str().unwrap()];
    let token = answer(&m.run(&bind, 1), 0, "bind");
    let save = [&bind[..], &["--confirm", &token]].concat();
    let dir = m.home.join(".macaron");
    let state = || ["setup.json", "bind.pending"].map(|name| fs::read(dir.join(name)).unwrap());
    let before = state();
    let (server, addr, key) = Server::bind(
        Local {
            home: m.home.clone(),
            source: m.host.clone(),
            target: m.store.clone(),
            program: m.program.clone(),
            host: crate::bootstrap::host(),
        },
        Parent::default(),
    )
    .unwrap();
    let mut cfg = Wire::connect(addr, key, text(&id), move || server.serve_one().unwrap());
    cfg.init();
    let lock =
        macaron_runtime::setup::writer::acquire(macaron_adapters::PLATFORM, &m.home, &m.host)
            .unwrap();
    for args in [&save[..], &bind[..]] {
        let denied = m.run(args, 1);
        assert_eq!(denied["data"]["code"], "BUSY");
        assert_eq!(denied["data"]["published"], false);
    }
    assert_eq!(
        cfg.call("Bind", json!({"root":root}))["data"]["code"],
        "BUSY"
    );
    assert!(before == state());
    drop(lock);
    // The original confirmation must re-check the root even after contention.
    let moved = tmp.0.join("moved");
    fs::rename(&root, &moved).unwrap();
    let rejected = m.run(&save, 1);
    assert_ne!(rejected["data"]["code"], "BUSY");
    assert!(before[0] == fs::read(dir.join("setup.json")).unwrap());
    fs::rename(&moved, &root).unwrap();
    let q = cfg.call("Bind", json!({"root":root}));
    let decision = json!({"confirmation":q["confirmation"],"choice":"bind"});
    let ticket = state();
    let lock =
        macaron_runtime::setup::writer::acquire(macaron_adapters::PLATFORM, &m.home, &m.host)
            .unwrap();
    assert_eq!(cfg.call("Decide", decision.clone())["data"]["code"], "BUSY");
    assert!(ticket == state());
    drop(lock);
    let saved = cfg.call("Decide", decision);
    let setup = m.run(&["setup"], 0);
    assert!(setup["data"]["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|b| b["syncId"] == saved["syncId"] && b["nativeProject"] == id));
    assert!(!dir.join("bind.pending").exists());
    cfg.finish();
}

#[test]
fn setup_lock_failure() {
    if let Ok(target) = env::var("TEST31_TARGET") {
        static FILES: macaron_runtime::local::Files = macaron_runtime::local::Files {
            task_lock: |_| Err(std::io::ErrorKind::PermissionDenied.into()),
            ..macaron_adapters::storage::local::FILES
        };
        let mut host = crate::bootstrap::host();
        host.platform.files = &FILES;
        println!();
        let code = macaron_cli::dispatch(
            &["setup", "--storage", "local", "--path", &target, "--json"],
            host,
            crate::bootstrap::credentials,
        );
        assert_eq!(code, std::process::ExitCode::FAILURE);
        return;
    }
    let tmp = Temp(rpc_temp());
    let m = Machine {
        home: tmp.0.join("home"),
        host: tmp.0.join("host"),
        store: tmp.0.join("target"),
        root: tmp.0.join("root"),
        program: env::current_exe().unwrap(),
    };
    for p in [&m.home, &m.host, &m.store] {
        private_dir(p)
    }
    let out = m
        .command(&m.program)
        .env("TEST31_TARGET", &m.store)
        .args(["--exact", "data_rpc::setup_lock_failure", "--nocapture"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let result: Value = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .find_map(|l| serde_json::from_str(l).ok())
        .unwrap();
    assert_eq!(result["data"]["code"], "LOCK_UNAVAILABLE");
    assert_eq!(result["success"], false);
    assert_eq!(result["schemaVersion"], 1);
    assert!(files(&m.store).is_empty() && !m.home.join(".macaron").exists());
    let setup = m.configure(&m.store);
    assert_eq!(m.run(&["setup"], 0)["data"], setup);
}
