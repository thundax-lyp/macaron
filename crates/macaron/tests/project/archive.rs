use super::*;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn archive_default() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let free = add(&mut s, 10, &a.root, &Value::Null);
    let t = add(&mut s, 12, &a.root, &p);
    a.confirm(&["backup"], "mask");
    let archived = a.confirm(&["project", "archive", "default"], "archive");
    let rows = manifests(&a, &archived);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["project"]["archived"], true);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert!(owners(&rows, &t).is_empty());
    let (b, h, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(h);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let map = format!("default={}", b.root.display());
    let skip = b.run(&["restore", "--project", "default", "--map", &map], 1);
    assert!(text(&skip["error"]).contains("归档"));
    assert!(files_for_intent(&b.home).is_empty());
    let normal = b.run(&["restore", "--project", &x, "--dry-run"], 1);
    assert_eq!(normal["data"]["projectId"], x);
    let r = b.confirm(
        &[
            "restore",
            "--project",
            "default",
            "--map",
            &map,
            "--include-archived",
        ],
        "restore",
    );
    assert_eq!(r["results"][0]["threadId"], free);
    assert_eq!(r["results"][0]["association"], "verified");
    assert_eq!(a.run(&["backup"], 0)["data"]["changed"], false);
    let active = a.confirm(&["project", "unarchive", "default"], "unarchive");
    assert_ne!(manifests(&a, &active)[0]["project"]["archived"], true);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn archive_preserves_replica_grant() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0.join("source"));
    let t = add(&mut s, 2, &m.root, &a);
    let free = add(&mut s, 4, &m.root, &Value::Null);
    let saved = m.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&m, &saved);
    for (id, sync) in [(&t, x.as_str()), (&free, "default")] {
        let (d, h, target, _) = Machine::new(&tmp.0.join(sync));
        drop(h);
        let snap = text(&rows.iter().find(|r| r["sync_id"] == sync).unwrap()["snapshot"]);
        let map = format!("{sync}={}", d.root.display());
        let root = m.store.to_str().unwrap();
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(id),
            "--replica",
            root,
            "--map",
            &map,
        ];
        let read = [
            "thread",
            "read",
            text(id),
            "--snapshot",
            snap,
            "--replica",
            root,
        ];
        d.run(&read, 1);
        let q = d.run(&args, 1);
        let permit = answer(&q, 1, "grant");
        d.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 1);
        let old = d.run(&read, 0);
        assert!(old.to_string().contains("SCOPE_TEST"));
        m.confirm(&["project", "archive", sync], "archive");
        let before = files(&m.store);
        assert_eq!(old, d.run(&read, 0));
        let skip = d.run(&args, 1);
        assert_eq!(skip["confirmations"].as_array().unwrap().len(), 1);
        assert_eq!(skip["confirmations"][0]["subject"], "offlineRead");
        assert!(files_for_intent(&d.home).is_empty());
        let included = d.confirm(
            &[args.as_slice(), &["--include-archived"]].concat(),
            "restore",
        );
        assert_eq!(included["data"]["association"], "verified");
        let mut h = d.start();
        let r = rpc(
            &mut h,
            44,
            "thread/read",
            json!({"threadId":included["data"]["targetThreadId"],"includeTurns":false}),
        );
        assert_eq!(r["thread"]["projectId"], target);
        drop(h);
        let again = d.run(&args, 1);
        assert_eq!(again["confirmations"].as_array().unwrap().len(), 1);
        d.run(
            &[
                args.as_slice(),
                &["--confirm", &answer(&again, 0, "revoke")],
            ]
            .concat(),
            0,
        );
        d.run(&read, 1);
        assert_eq!(before, files(&m.store));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn archive_local_images() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let (q, y, root) = bind(&m, &mut s, 2);
    add(&mut s, 3, &root, &q);
    let other = ["backup", "--project", &y];
    m.confirm(&other, "mask");
    let raw=STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap();
    let paths = ["one.png", "two.png"].map(|name| m.root.join(name));
    for path in &paths {
        fs::write(path, &raw).unwrap();
        mode(path, 0o600);
    }
    let [one, two] = &paths;
    let id=rpc(&mut s,5,"thread/start",json!({"cwd":m.root,"projectId":p,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    rpc(
        &mut s,
        6,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"PRJ_MEDIA"},{"type":"localImage","path":one},{"type":"localImage","path":two}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
    drop(s);
    let grants = [
        "--allow-image",
        one.to_str().unwrap(),
        "--allow-image",
        two.to_str().unwrap(),
    ];
    let backup = ["backup", "--project", &x, "--redaction", "original"];
    let saved = m.confirm(&[backup.as_slice(), &grants].concat(), "original");
    let old = manifests(&m, &saved);
    assert_eq!(old[0]["members"][0]["thread"], id);
    let initial = current(&m);
    let project = |head: &Value, sync: &str| {
        head["projects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["sync_id"] == sync)
            .unwrap()
            .clone()
    };
    for (action, archived) in [("archive", true), ("unarchive", false)] {
        let base = ["project", action, &x];
        let args = [base.as_slice(), &grants].concat();
        let before = files(&m.store);
        let head = current(&m);
        let plan = m.run(&args, 1);
        let ticket = answer(&plan, 0, action);
        let confirm = ["--confirm", &ticket];
        let probe =
            |sync: &str, paths: &[&str], expected_read: bool| {
                use macaron_runtime::backup::formal::Selection;
                let hit = std::cell::Cell::new(false);
                let result = Selection {
                    platform: macaron_adapters::PLATFORM,
                    log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                    connection: None,
                    home: &m.home,
                    source: &m.host,
                    key: macaron_runtime::setup::comparison_key,
                    sync,
                }
                .projects(
                    &[sync],
                    (Some(archived), false),
                    paths,
                    || {
                        Client::connect_capture(UnavailableImage {
                            host: StdioServer::spawn(&m.program, &m.host).ok()?,
                            hit: &hit,
                        })
                        .ok()
                    },
                    &[(&ticket, action)],
                    None,
                );
                assert_eq!(hit.get(), expected_read);
                assert!(result.is_none_or(
                    |v| v["data"]["published"] != true && v.get("confirmations").is_none()
                ));
                assert!(before == files(&m.store));
            };
        let authorized = [grants[1], grants[3]];
        probe(&x, &authorized, true);
        probe(&x, &authorized[..1], false);
        probe(&y, &authorized, false);
        for supplied in [&grants[..0], &grants[..2]] {
            m.run(&[base.as_slice(), supplied, &confirm].concat(), 1);
        }
        m.run(&[&["project", action, &y][..], &grants].concat(), 1);
        let extra = root.join("unknown.png");
        m.run(
            &[args.as_slice(), &["--allow-image", extra.to_str().unwrap()]].concat(),
            1,
        );
        probe(&x, &[grants[1], grants[3], extra.to_str().unwrap()], false);
        fs::write(one, b"changed").unwrap();
        m.run(&[args.as_slice(), &confirm].concat(), 1);
        fs::remove_file(one).unwrap();
        m.run(&[args.as_slice(), &confirm].concat(), 1);
        fs::write(one, &raw).unwrap();
        mode(one, 0o600);
        assert!(before == files(&m.store));
        assert_eq!(current(&m), head);
        let result = m.confirm(&args, action);
        let rows = manifests(&m, &result);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["project"]["archived"] == true, archived);
        assert_eq!(
            rows[0]["members"][0]["original"],
            old[0]["members"][0]["original"]
        );
        let now = current(&m);
        assert_eq!(now.0, head.0 + 1);
        assert_eq!(project(&now.1, &y), project(&initial.1, &y));
        assert_eq!(
            project(&now.1, &x)["versions"].as_array().unwrap().len(),
            if archived { 2 } else { 3 }
        );
        assert_eq!(manifests(&m, &saved), old);
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn empty_archive() {
    use macaron_runtime::{
        contracts::{Action, Task},
        journal::{Error, Intent},
    };
    for action in [Action::Backup, Action::Sync] {
        assert!(matches!(
            Intent::new(
                "batch",
                "local",
                "scope",
                &Task {
                    action,
                    selected: vec![]
                }
            ),
            Err(Error::InvalidIntent)
        ));
    }
    for default in [false, true] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (other, y, path) = bind(&m, &mut s, 2);
        let sync = if default { "default" } else { x.as_str() };
        let source = if default { Value::Null } else { p };

        let mut both = vec!["backup", "--project", sync, "--project", &y];
        let policy = if default {
            both.extend(["--redaction", "original"]);
            "original"
        } else {
            "mask"
        };
        let before = files(&m.store);
        let archive = ["project", "archive", sync];
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(before == files(&m.store));
        let t = add(&mut s, 4, &path, &source);
        add(&mut s, 6, &path, &other);
        let saved = m.confirm(&both, policy);
        let first = manifests(&m, &saved);
        if !default {
            let grant = ["backup", "--project", sync, "--offline-read", "grant"];
            m.confirm(&grant, "grant");
        }
        rpc(
            &mut s,
            8,
            "thread/metadata/update",
            json!({"threadId":t,"projectId":other}),
        );
        let before = files(&m.store);
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(before == files(&m.store));
        let moved = m.confirm(&both, policy);
        let rows = manifests(&m, &moved);
        assert_eq!(owners(&rows, &t), [y.as_str()]);
        let empty = rows.iter().find(|r| r["sync_id"] == sync).unwrap();
        assert_eq!(empty["members"], json!([]));
        let verify_empty = |row: &Value| {
            if default {
                return;
            }
            let id = text(&row["snapshot"]);
            let report = m.run(&["verify", "--snapshot", id], 0);
            assert_eq!(report["data"]["snapshotId"], id);
            assert_eq!(report["data"]["complete"], true);
            assert_eq!(report["results"], json!([]));
            m.run(&["verify", "--snapshot", id, "--thread", text(&t)], 1);
        };
        let journal = m.home.join(".macaron/publication.journal");
        let stable = files(&m.store);
        verify_empty(empty);
        assert_eq!(files(&m.store), stable);
        let (file, _) = stable
            .iter()
            .find(|(_, b)| serde_json::from_slice::<Value>(b).is_ok_and(|v| v == *empty))
            .unwrap();
        let held = tmp.0.join("held");
        fs::rename(file, &held).unwrap();
        let incomplete = files(&m.store);
        assert!(m.run(&archive, 1).get("confirmations").is_none());
        assert!(incomplete == files(&m.store));
        fs::rename(&held, file).unwrap();
        for (action, state) in [("archive", true), ("unarchive", false)] {
            let base = ["project", action, sync];
            let head = current(&m);
            let before = files(&m.store);
            let preview = m.run(&base, 1);
            assert_eq!(preview["data"]["selected"], 0);
            assert_eq!(preview["data"]["projectVersions"][0]["members"], 0);
            let permit = answer(&preview, 0, action);
            let args = [base.as_slice(), &["--confirm", &permit]].concat();
            let cancel = answer(&preview, 0, "cancel");
            m.run(&[base.as_slice(), &["--confirm", &cancel]].concat(), 1);
            m.run(&args, 1);
            assert!(before == files(&m.store));
            let failed = m.run(&base, 1);
            let failed_id = text(&failed["confirmations"][0]["id"]);
            fail_scan_for(&m, &[sync], failed_id, Some(state));
            assert!(points(&journal).ends_with(&[0, 2]));
            assert_eq!(current(&m), head);
            let staged = files(&m.store);
            let full = fs::read(&journal).unwrap();
            let pending = &full[..full.len() - 129];
            fs::write(&journal, pending).unwrap();
            assert!(m.run(&base, 1).get("confirmations").is_none());
            assert_eq!(fs::read(&journal).unwrap(), pending);
            fs::write(&journal, &full).unwrap();
            m.run(
                &[base.as_slice(), &["--confirm", &answer(&failed, 0, action)]].concat(),
                1,
            );
            assert!(staged == files(&m.store));
            let plan = m.run(&base, 1);
            assert_ne!(plan["confirmations"][0]["id"], failed_id);
            let ok = answer(&plan, 0, action);
            let confirm = [base.as_slice(), &["--confirm", &ok]].concat();
            let result = m.run(&confirm, 0);
            let versions = manifests(&m, &result);
            assert_eq!(versions.len(), 1);
            assert_eq!(versions[0]["sync_id"], sync);
            assert_eq!(versions[0]["members"], json!([]));
            assert_eq!(versions[0]["project"]["archived"] == true, state);
            let now = current(&m);
            assert_eq!(now.0, head.0 + 1);
            let catalog = |h: &Value, id: &str| {
                h["projects"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|v| v["sync_id"] == id)
                    .unwrap()
                    .clone()
            };
            assert_eq!(catalog(&now.1, &y), catalog(&head.1, &y));
            assert_eq!(
                catalog(&now.1, sync)["versions"].as_array().unwrap().len(),
                if state { 3 } else { 4 }
            );
            let batch = now.1["batches"].as_array().unwrap().last().unwrap();
            assert_eq!(batch["action"], action);
            assert_eq!(batch["covered"], json!({(sync):versions[0]["snapshot"]}));
            assert_eq!(
                batch["id"],
                now.1["receipts"].as_array().unwrap().last().unwrap()["snapshot"]
            );
            let frozen = files(&m.store);
            verify_empty(&versions[0]);
            let log = fs::read(&journal).unwrap();
            assert_eq!(m.run(&confirm, 0)["data"]["batchId"], batch["id"]);
            assert_eq!(m.run(&base, 0)["data"]["changed"], false);
            assert_eq!(m.run(&both, 0)["data"]["changed"], false);
            assert!(m
                .run(&["backup", "--project", sync], 1)
                .get("confirmations")
                .is_none());
            let restore = ["restore", "--project", sync, "--dry-run"];
            let check = m.run(&restore, i32::from(state));
            assert_eq!(check["success"], !state);
            assert_eq!(
                m.run(&[restore.as_slice(), &["--include-archived"]].concat(), 0)["data"]["empty"],
                true
            );
            assert!(log == fs::read(&journal).unwrap());
            assert!(frozen == files(&m.store));
            assert_eq!(rows, manifests(&m, &moved));
            assert_eq!(first, manifests(&m, &saved));
        }
    }
}

use macaron_adapters::provider::Client;
