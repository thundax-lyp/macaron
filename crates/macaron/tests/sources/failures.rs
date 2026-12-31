use super::*;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn failed_reads_and_lock_contention() {
    use macaron_adapters::storage::local::try_directory_lock;
    use macaron_runtime::local::LockMode;
    let tmp = Temp(rpc_temp());
    let (b, _, id) = publish(&tmp.0.join("b"), None);
    let (a, host, p, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let uuid = text(&bid);
    let grant = ["setup", "--authorize-device", uuid];
    let before = files(&b.store);
    let (path, data) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("obj-")
                && serde_json::from_slice::<Value>(v).is_ok_and(|v| v["members"][0]["thread"] == id)
        })
        .unwrap();
    fs::write(path, b"bad").unwrap();
    let broken = files(&b.store);
    let hidden = preview(&a, &[], 0);
    assert_eq!(hidden["sourceDeviceIds"], json!([]));
    assert_eq!(hidden["pendingAuthorization"], json!([bid]));
    let question = a.run(&grant, 1);
    let confirm = answer(&question, 0, "save");
    let cmd = [&grant[..], &["--confirm", &confirm]].concat();
    let guard = try_directory_lock(&config(&a), LockMode::Exclusive).unwrap();
    let state = macaron_state(config(&a), false);
    a.run(&cmd, 1);
    preview(&a, &[], 1);
    drop(guard);
    assert!(state == macaron_state(config(&a), false));
    assert_eq!(list(&a)["authorized"], json!([]));
    a.run(&cmd, 0);
    let selected = preview(&a, &[], 1);
    assert_eq!(selected["skipped"], 1);
    assert!(!selected.to_string().contains(text(&id)));
    a.confirm(&["setup", "--exclude-device", uuid], "save");
    assert_eq!(preview(&a, &[], 0)["sourceReason"], "allExcluded");
    assert!(files(&b.store) == broken);
    fs::write(path, data).unwrap();
    assert!(files(&b.store) == before);
    assert!(a.host_threads().is_empty());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn archived_and_broken_in_both_orders() {
    let tmp = Temp(rpc_temp());
    let (a, s, _, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let empty = files(&a.store);
    // Independent replicas of the same empty synthetic dataset. Keep both
    // immutable histories and their own device heads for this read-only test.
    let mut peers = Vec::new();
    for name in ["b", "c"] {
        let (m, mut s, p, _) = Machine::new(&tmp.0.join(name));
        let root = m.home.parent().unwrap().join("replica");
        private_dir(&root);
        for (path, data) in &empty {
            let file = root.join(path.file_name().unwrap());
            fs::write(&file, data).unwrap();
            mode(&file, 0o600);
        }
        join(&m, &root, &p);
        scope::add(&mut s, 10, &m.root, &Value::Null);
        drop(s);
        m.confirm(&["backup", "--project", "default"], "mask");
        let report = m.confirm(&["project", "archive", "default"], "archive");
        let snapshot = &report["data"]["versions"][0]["snapshot"];
        assert!(snapshot.is_string());
        let mut marker = None;
        for (path, data) in files(&root) {
            let target = a.store.join(path.file_name().unwrap());
            if !target.exists() {
                fs::write(&target, &data).unwrap();
                mode(&target, 0o600);
            }
            if serde_json::from_slice::<Value>(&data)
                .is_ok_and(|v| v["version"]["snapshot"] == *snapshot && v["generation"].is_number())
            {
                marker = Some(target);
            }
        }
        peers.push((list(&m)["device"].clone(), marker.unwrap()));
    }
    a.confirm(
        &[
            "setup",
            "--authorize-device",
            text(&peers[0].0),
            "--authorize-device",
            text(&peers[1].0),
        ],
        "save",
    );
    let all = files(&a.store);
    let opts = ["--project", "default"];
    assert_eq!(preview(&a, &opts, 0)["skipped"], 2);
    for (i, (broken, path)) in peers.iter().enumerate() {
        fs::remove_file(path).unwrap();
        let before = files(&a.store);
        let report = preview(&a, &opts, 1);
        assert_eq!(report["changed"], 0);
        let rows = report["actions"].as_array().unwrap();
        assert!(rows
            .iter()
            .any(|r| r["device"] == *broken && r["reason"] == "observationFailed"));
        assert!(rows
            .iter()
            .any(|r| r["device"] == peers[1 - i].0 && r["reason"] == "incompleteOrArchived"));
        assert!(before == files(&a.store));
        fs::write(path, &all[path]).unwrap();
        mode(path, 0o600);
    }
    for (i, (missing, _)) in peers.iter().enumerate() {
        let (head, bytes) = all
            .iter()
            .find(|(p, v)| {
                p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                    && String::from_utf8_lossy(v).contains(text(missing))
            })
            .unwrap();
        for corrupt in [false, true] {
            if corrupt {
                fs::write(head, b"invalid").unwrap();
            } else {
                fs::remove_file(head).unwrap();
            }
            let (other, marker) = &peers[1 - i];
            for reason in ["incompleteOrArchived", "observationFailed"] {
                if reason == "observationFailed" {
                    fs::remove_file(marker).unwrap();
                }
                let before = files(&a.store);
                let state = macaron_state(config(&a), false);
                if corrupt && reason == "incompleteOrArchived" {
                    let only = preview(&a, &["--project", "default", "--from", text(other)], 0);
                    assert_eq!(only["sourceDeviceIds"], json!([other]));
                    assert_eq!(only["sourceReason"], "discoveryIncomplete");
                    assert!(!only.to_string().contains(text(missing)));
                }
                let report = preview(&a, &opts, 1);
                let explicit = preview(
                    &a,
                    &[
                        "--project",
                        "default",
                        "--from",
                        text(missing),
                        "--from",
                        text(other),
                    ],
                    1,
                );
                assert_eq!(explicit, report);
                assert_eq!(report["sourceReason"] == "discoveryIncomplete", corrupt);
                assert_eq!(report["sourceDeviceIds"].as_array().unwrap().len(), 2);
                let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
                let response = w.call("SyncPreview", json!({"sourceDeviceIds":[missing,other]}));
                w.finish();
                assert_eq!(response["success"], false);
                assert_eq!(response["data"], report);
                assert!(state == macaron_state(config(&a), false));
                assert!(a.host_threads().is_empty());
                assert_eq!(report["changed"], 0);
                let rows = report["actions"].as_array().unwrap();
                for (device, why) in [(missing, "sourceUnavailable"), (other, reason)] {
                    assert!(rows.iter().any(|r| r["device"] == *device
                        && r["reason"] == why
                        && r["action"] == "pause"));
                }
                assert!(before == files(&a.store));
            }
            for (file, data) in [(head, bytes), (marker, &all[marker])] {
                fs::write(file, data).unwrap();
                mode(file, 0o600);
            }
        }
    }
    assert!(all == files(&a.store) && a.host_threads().is_empty());
    let mut denied = wire(&a, &a.store, "default", Access::SyncPreview);
    assert!(denied.call("Sources", json!({})).is_null());
    denied.finish();
    let mut stale = wire(&a, &a.store, "default", Access::SyncPreview);
    a.confirm(&["setup", "--exclude-device", text(&peers[0].0)], "save");
    assert_eq!(stale.call("SyncPreview", json!({})), false);
    stale.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn isolated_manifest_and_empty_mapping() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("m"));
    let (q, y, path) = scope::bind(&m, &mut s, 6);
    let moved = scope::add(&mut s, 10, &path, &p);
    let stable = scope::add(&mut s, 12, &path, &q);
    let both = [
        "backup",
        "--project",
        &x,
        "--project",
        &y,
        "--redaction",
        "original",
    ];
    m.confirm(&both, "original");
    let all = files(&m.store);
    let (file, _) = all
        .iter()
        .find(|(_, data)| {
            serde_json::from_slice::<Value>(data)
                .is_ok_and(|v| v["sync_id"] == x && v["members"][0]["thread"] == moved)
        })
        .unwrap();
    fs::write(file, b"damaged").unwrap();
    let before = files(&m.store);
    let threads = m.host_threads();
    let healthy = preview(&m, &["--project", &y], 0);
    assert_eq!(healthy["actions"][0]["threadId"], stable);
    assert_eq!(healthy["actions"][0]["action"], "unchanged");
    assert_eq!(healthy["changed"], 0);
    assert_eq!(preview(&m, &["--project", &x], 1)["skipped"], 1);
    assert!(before == files(&m.store) && threads == m.host_threads());
    rpc(
        &mut s,
        15,
        "thread/metadata/update",
        json!({"threadId":moved,"projectId":q}),
    );
    drop(s);
    let unclear = preview(&m, &["--project", &y], 0);
    assert_eq!(unclear["changed"], 0);
    assert!(unclear["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["threadId"] == moved && r["reason"] == "ownershipUnknown"));
    assert!(before == files(&m.store));
    fs::write(file, &all[file]).unwrap();
    assert!(all == files(&m.store));
    m.confirm(&both, "original");
    let (a, host, target, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &m.store, &target);
    let bid = list(&m)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let before = files(&m.store);
    let empty = preview(&a, &["--project", &x], 0);
    assert_eq!(empty["projects"], json!([x]));
    assert_eq!(empty["threads"], 0);
    assert_eq!(empty["skipped"], 1);
    assert_eq!(empty["actions"][0]["reason"], "mappingRequired");
    assert_eq!(empty["actions"][0]["action"], "pause");
    assert!(before == files(&m.store) && a.host_threads().is_empty());
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn final_owner_disconnect() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &m.root, &p);
    drop(host);
    let before = files(&m.store);
    let state = macaron_state(config(&m), false);
    let threads = m.host_threads();
    let bin = m.home.join("fault");
    private_dir(&bin);
    let executable = bin.join("codex");
    std::os::unix::fs::symlink(&m.program, bin.join("official")).unwrap();
    // Forward all requests unchanged until the final membership recheck.
    fs::write(
        &executable,
        r#"#!/bin/sh
while IFS= read -r frame; do
    case "$frame" in
        *thread/attachment/list*) observed=1 ;;
        *thread/list*includedThreadIds*) if [ "$observed" = 1 ]; then exit 0; fi ;;
    esac
    printf '%s\n' "$frame"
done | "${0%/*}/official" "$@"
"#,
    )
    .unwrap();
    mode(&executable, 0o700);
    let out = m
        .command(binary())
        .env("PATH", &bin)
        .args(["sync", "--dry-run", "--project", &sync, "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["success"], false);
    let data = &report["data"];
    assert_eq!(data["changed"], 0);
    assert_eq!(
        data["actions"],
        json!([{"action":"pause","reason":"ownershipUnknown","threadId":id}])
    );
    assert_eq!(preview(&m, &["--project", &sync], 0)["changed"], 1);
    assert!(
        threads == m.host_threads()
            && state == macaron_state(config(&m), false)
            && before == files(&m.store)
    );
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn revoke_with_broken_ref() {
    let tmp = Temp(rpc_temp());
    let (b, _, _) = publish(&tmp.0.join("b"), None);
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&b.store));
    let (a, s, p, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let sync = join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let cid = list(&c)["device"].clone();
    let (bi, ci) = (text(&bid), text(&cid));
    let original = files(&b.store);
    let (path, bytes) = original
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(bi)
        })
        .unwrap();
    let unknown = Uuid::new_v4().to_string();
    let grant = ["setup", "--authorize-device", bi];
    let revoke = ["setup", "--revoke-device", bi];
    let threads = a.host_threads();
    for via_rpc in [false, true] {
        a.confirm(&grant, "save");
        let stale = answer(&a.run(&revoke, 1), 0, "save");
        fs::write(path, b"invalid").unwrap();
        let broken = files(&b.store);
        let mut w = wire(&a, &b.store, &sync, Access::Sources);
        let state = macaron_state(config(&a), false);
        for args in [
            vec!["setup", "--authorize-device", ci],
            vec!["setup", "--revoke-device", &unknown],
            vec!["setup", "--revoke-device", bi, "--authorize-device", ci],
        ] {
            assert!(a.run(&args, 1).get("confirmations").is_none());
        }
        for changes in [
            json!({"authorize":[cid]}),
            json!({"revoke":[unknown]}),
            json!({"revoke":[bid],"authorize":[cid]}),
        ] {
            assert_eq!(w.call("Sources", json!({"changes":changes})), false);
        }
        let dry = a.run(&["setup", "--revoke-device", bi, "--dry-run"], 0);
        assert_eq!(dry["data"]["localPolicyOnly"], true);
        assert!(dry["data"]["items"][0]["available"].is_null());
        assert!(state == macaron_state(config(&a), false));
        let changes = json!({"revoke":[bid]});
        let question = w.call("Sources", json!({"changes":changes}));
        let ticket = &question["confirmations"][0]["id"];
        assert!(ticket.is_string());
        a.run(&["setup", "--revoke-device", bi, "--confirm", &stale], 1);
        assert!(Policy::load(macaron_adapters::PLATFORM, &config(&a))
            .unwrap()
            .allows(bi.parse().unwrap()));
        let result = if via_rpc {
            w.call(
                "Sources",
                json!({"changes":changes,"confirmation":ticket,"choice":"save"}),
            )
        } else {
            assert_eq!(
                w.call(
                    "Sources",
                    json!({"changes":changes,"confirmation":ticket,"choice":"cancel"})
                )["data"]["cancelled"],
                true
            );
            a.confirm(&revoke, "save")
        };
        w.finish();
        assert_eq!(result["data"]["authorized"], json!([]));
        assert_eq!(result["data"]["localPolicyOnly"], true);
        assert!(!Policy::load(macaron_adapters::PLATFORM, &config(&a))
            .unwrap()
            .allows(bi.parse().unwrap()));
        assert!(broken == files(&b.store));
        fs::write(path, bytes).unwrap();
        assert_eq!(list(&a)["authorized"], json!([]));
        let plan = preview(&a, &[], 0);
        assert_eq!(plan["sourceDeviceIds"], json!([]));
        assert!(plan["pendingAuthorization"]
            .as_array()
            .unwrap()
            .contains(&bid));
        preview(&a, &["--from", bi], 1);
        assert!(threads == a.host_threads() && original == files(&b.store));
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn source_switch_with_unavailable_peer() {
    use macaron_runtime::{local::LockMode, sync::sources};
    let tmp = Temp(rpc_temp());
    let (mut a, mut host, _, hidden) = Machine::new(&tmp.0.join("a"));
    let first = scope::add(&mut host, 10, &a.root, &Value::Null);
    drop(host);
    let replica = tmp.0.join("replica");
    private_dir(&replica);
    let copy_missing = |from: &Path, to: &Path| {
        for (path, data) in files(from) {
            let dest = to.join(path.file_name().unwrap());
            if !dest.exists() {
                fs::write(&dest, data).unwrap();
                mode(&dest, 0o600);
            }
        }
    };
    copy_missing(&a.store, &replica);
    let (b, project, remote) = publish(&tmp.0.join("b"), Some(&replica));
    a.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    copy_missing(&replica, &a.store);
    let bid = list(&b)["device"].clone();
    let bi = text(&bid);
    a.confirm(&["setup", "--authorize-device", bi], "save");
    let (mut alternate, mut host, _, _) = Machine::new(&tmp.0.join("alternate"));
    let second = scope::add(&mut host, 10, &alternate.root, &Value::Null);
    drop(host);
    let before = files(&a.store);
    let (head, bytes) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(bi)
        })
        .unwrap();
    let dir = config(&a);
    let state = macaron_state(dir.clone(), false);
    let threads = (a.host_threads(), alternate.host_threads(), b.host_threads());
    let fixed = ["--project", "default"];
    let healthy = preview(&a, &fixed, 0);
    let mismatch = json!({"action":"pause","reason":"sourceMismatch"});
    let unavailable = json!({"action":"pause","device":bid,"reason":"sourceUnavailable"});
    for corrupt in [false, true] {
        if corrupt {
            fs::write(head, b"invalid").unwrap();
        } else {
            fs::remove_file(head).unwrap();
        }
        let broken = files(&a.store);
        std::mem::swap(&mut a.host, &mut alternate.host);
        for explicit in [false, true] {
            let mut opts = fixed.to_vec();
            if explicit {
                opts.extend(["--from", bi]);
            }
            let data = preview(&a, &opts, 1);
            assert_eq!(data["changed"], 0);
            assert_eq!(data["skipped"], 2);
            assert_eq!(data["actions"], json!([mismatch, unavailable]));
            let plain = a
                .command(binary())
                .args(["sync", "--dry-run"])
                .args(&opts)
                .output()
                .unwrap();
            assert_eq!(plain.status.code(), Some(1));
            let output = String::from_utf8(plain.stdout).unwrap();
            assert!(
                output.contains("采集来源与已有批次不一致")
                    && output.contains("无法读取来源")
                    && output.contains(bi)
            );
            assert!(plain.stderr.is_empty());
            let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
            let params = if explicit {
                json!({"sourceDeviceIds":[bid]})
            } else {
                json!({})
            };
            let reply = w.call("SyncPreview", params);
            w.finish();
            assert_eq!(reply["success"], false);
            assert_eq!(reply["data"], data);
            for private in [
                text(&first),
                text(&second),
                text(&remote),
                &hidden,
                &project,
            ] {
                assert!(!output.contains(private) && !data.to_string().contains(private));
            }
            let _lock =
                (macaron_adapters::PLATFORM.files.try_directory_lock)(&dir, LockMode::Shared)
                    .unwrap();
            let denied = sources::preview::<macaron_adapters::provider::Client<StdioServer>>(
                macaron_adapters::PLATFORM,
                &dir,
                &a.host,
                Some(&fixed),
                explicit.then_some(&[bi][..]),
                || panic!("unexpected capture"),
            )
            .unwrap();
            assert_eq!(denied["data"], data);
        }
        assert!(broken == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert!(threads == (alternate.host_threads(), a.host_threads(), b.host_threads()));
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 1)["actions"], json!([unavailable]));
        fs::write(head, bytes).unwrap();
        mode(head, 0o600);
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 1)["actions"], json!([mismatch]));
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 0), healthy);
        assert!(before == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert!(threads == (a.host_threads(), alternate.host_threads(), b.host_threads()));
    }
}
