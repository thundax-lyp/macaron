use super::*;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn dynamic_and_fixed() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let old = m.confirm(&["backup", "--project", &x], "mask");
    let (b, y, path) = bind(&m, &mut s, 5);
    let u = add(&mut s, 6, &path, &b);
    let free = add(&mut s, 8, &m.root, &Value::Null);
    let list = m.run(&["project", "list"], 0);
    for expected in [
        "本机 Codex App Server",
        "SSH",
        "附属",
        "缺口数量未知",
        "不能据此判断删除",
    ] {
        assert!(text(&list["data"]["scopeWarning"]).contains(expected));
    }
    let fixed = ["backup", "--project", &x, "--project", &y, "--project", &y];
    let before = files(&m.store);
    let dry = m.run(&["backup", "--dry-run"], 0);
    assert_eq!(dry["data"]["selected"], 3);
    assert_eq!(dry["data"]["published"], false);
    assert_eq!(before, files(&m.store));
    let q = m.run(&fixed, 1);
    assert_eq!(q["data"]["selected"], 2, "{:?}", q["error"]);
    let all = m.run(&["backup"], 1);
    assert_eq!(all["data"]["selected"], 3, "{:?}", all["error"]);
    let (c, z, third) = bind(&m, &mut s, 10);
    let w = add(&mut s, 11, &third, &c);
    let before = files(&m.store);
    let stale = m.run(&["backup", "--confirm", &answer(&all, 0, "mask")], 1);
    assert_eq!(stale["data"]["selected"], 4);
    m.run(&["backup", "--project", &x, "--project", "all"], 1);
    m.run(&["backup", "--project", &x, "--project", "unknown"], 1);
    m.run(&["backup", "--project", ""], 2);
    assert_eq!(before, files(&m.store));
    let saved = m.run(
        &[fixed.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
        0,
    );
    // The fixed batch covers both the unchanged single-project snapshot
    // and the newly published version. Only the latter is in versions.
    let mut covered = saved.clone();
    covered["results"].as_array_mut().unwrap().push(json!({"projectId":x,"threadId":t,"snapshotId":old["data"]["snapshotId"],"queryOnly":false}));
    lost_receipt(&m, &m.store, &covered, || {
        m.run(
            &[fixed.as_slice(), &["--confirm", &answer(&q, 0, "mask")]].concat(),
            0,
        )
    });
    let rows = manifests(&m, &saved);
    assert_eq!(rows.len(), 1);
    assert_eq!(owners(&rows, &u), std::slice::from_ref(&y));
    let next = m.confirm(&["backup"], "mask");
    let rows = manifests(&m, &next);
    assert_eq!(rows.len(), 2);
    assert_eq!(owners(&rows, &w), [z]);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert!(owners(&rows, &t).is_empty());
    let before = files(&m.store);
    let retry = m.run(&["backup"], 0);
    assert_eq!(retry["data"]["changed"], false);
    assert_eq!(before, files(&m.store));
    let p = m.run(&["restore", "--project", &x, "--dry-run"], 1);
    assert_eq!(p["data"]["snapshotId"], old["data"]["snapshotId"]);
    let grant = ["backup", "--project", "default", "--offline-read", "grant"];
    m.confirm(&grant, "grant");
    let snaps = m.run(&["snapshot", "list", "--project", "default"], 0);
    let query = m.run(
        &[
            "thread",
            "list",
            "--project",
            "default",
            "--snapshot",
            text(&snaps["data"]["items"][0]["id"]),
        ],
        0,
    );
    assert_eq!(query["data"]["items"][0]["threadId"], free);
    let fixed_read = m.run(
        &[
            "restore",
            "--snapshot",
            text(&saved["data"]["batchId"]),
            "--dry-run",
        ],
        1,
    );
    assert_eq!(fixed_read["data"]["projects"], 2);
    let read = rpc(
        &mut s,
        14,
        "thread/read",
        json!({"threadId":free,"includeTurns":false}),
    );
    assert_eq!(read["thread"].get("projectId"), Some(&Value::Null));
}

// A v2 device ref contains two project catalogs, but #71 packages still
// describe exactly one immutable source member.
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn batch_and_single_package_share_target() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let t = add(&mut s, 3, &a.root, &p);
    let (b, y, path) = bind(&a, &mut s, 8);
    add(&mut s, 9, &path, &b);
    let saved = a.confirm(
        &[
            "backup",
            "--project",
            &x,
            "--project",
            &y,
            "--redaction",
            "original",
        ],
        "original",
    );
    let rows = manifests(&a, &saved);
    let snap = text(&rows.iter().find(|m| m["sync_id"] == x).unwrap()["snapshot"]);
    let package = tmp.0.join("single.bin");
    let file = package.to_str().unwrap();
    let before = files(&a.store);
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&t),
            "--snapshot",
            snap,
            "--output",
            file,
            "--redaction",
            "original",
        ],
        "original",
    );
    a.run(&["verify", "--source", file], 0);
    for formal_first in [true, false] {
        let (dest, h, project, _) = Machine::new(&tmp.0.join(formal_first.to_string()));
        drop(h);
        let mapping = [
            "--map",
            &x,
            a.root.to_str().unwrap(),
            dest.root.to_str().unwrap(),
        ];
        let run = |formal: bool| {
            let request = if formal {
                vec![
                    "restore",
                    "--snapshot",
                    snap,
                    "--replica",
                    a.store.to_str().unwrap(),
                    "--thread",
                    text(&t),
                ]
            } else {
                vec!["restore", "--source", file]
            };
            dest.confirm(
                &[request.as_slice(), mapping.as_slice()].concat(),
                "restore",
            )
        };
        let first = run(formal_first);
        let prior = files_for_intent(&dest.home);
        let again = run(!formal_first);
        assert_eq!(again["data"]["association"], "verified");
        assert_eq!(again["data"]["reused"], true);
        assert_eq!(
            first["data"]["targetThreadId"],
            again["data"]["targetThreadId"]
        );
        assert_eq!(files_for_intent(&dest.home), prior);
        let mut host = dest.start();
        let read = rpc(
            &mut host,
            45,
            "thread/read",
            json!({"threadId":again["data"]["targetThreadId"],"includeTurns":false}),
        );
        assert_eq!(read["thread"]["projectId"], project);
    }
    assert_eq!(before, files(&a.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn project_time_and_frozen_restore() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let (b, y, path) = bind(&m, &mut s, 5);
    let u = add(&mut s, 6, &path, &b);
    let first = m.confirm(&["backup"], "mask");
    let mut prior = manifests(&m, &first);
    let mut head = current(&m);
    for (n, id, sync) in [(10, &t, &x), (11, &u, &y)] {
        turn(&mut s, n, id, "UPDATE");
        let args = ["backup", "--project", sync];
        let saved = m.confirm(&args, "mask");
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), 1);
        let old = prior.iter_mut().find(|r| r["sync_id"] == *sync).unwrap();
        assert_eq!(rows[0]["sync_id"], *sync);
        assert_ne!(rows[0]["snapshot"], old["snapshot"]);
        assert!(
            rows[0]["created_at_ms"].as_i64().unwrap() > old["created_at_ms"].as_i64().unwrap()
        );
        *old = rows[0].clone();
        let after = current(&m);
        assert_eq!(after.0, head.0 + 1);
        for p in after.1["projects"].as_array().unwrap() {
            if p["sync_id"] != *sync {
                assert!(head.1["projects"].as_array().unwrap().contains(p));
            }
        }
        head = after;
        m.run(&args, 0);
        assert_eq!(head, current(&m));
    }
    let (d, mut h, target, _) = Machine::new(&tmp.0.join("destination"));
    d.configure(&m.store);
    d.confirm(
        &["project", "bind", text(&target), d.root.to_str().unwrap()],
        "bind",
    );
    let (_, _, other) = bind(&d, &mut h, 31);
    drop(h);
    let map1 = format!("{x}={}", d.root.display());
    let map2 = format!("{y}={}", other.display());
    let args = ["restore", "--map", &map1, "--map", &map2];
    let q = d.run(&args, 1);
    assert_eq!(q["data"]["projects"], 2);
    for r in &prior {
        assert!(q["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["data"]["snapshotId"] == r["snapshot"]));
    }
    let (c, _, root) = bind(&m, &mut s, 20);
    add(&mut s, 21, &root, &c);
    m.confirm(&["backup"], "mask");
    let intents = files_for_intent(&d.home);
    let stale = d.run(
        &[args.as_slice(), &["--confirm", &answer(&q, 0, "restore")]].concat(),
        1,
    );
    assert_ne!(stale["success"], true);
    assert_eq!(d.run(&args, 1)["data"]["projects"], 3);
    assert_eq!(intents, files_for_intent(&d.home));
    let old = m.run(
        &[
            "restore",
            "--snapshot",
            text(&first["data"]["batchId"]),
            "--dry-run",
        ],
        1,
    );
    assert_eq!(old["data"]["projects"], 2);
    for r in manifests(&m, &first) {
        assert!(old["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["data"]["snapshotId"] == r["snapshot"]));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn mixed_scan_failures() {
    use macaron_runtime::backup::formal::Selection;
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let denied = add(&mut s, 2, &m.root, &p);
    let mut projects = vec![];
    let mut blocked = vec![];
    for n in [10, 20, 30] {
        let (a, y, root) = bind(&m, &mut s, n);
        let id = add(&mut s, n + 1, &root, &a);
        projects.push(a);
        blocked.push((id, y));
    }
    let first = m.confirm(&["backup"], "mask");
    let prior = current(&m);
    let (normal, y, root) = bind(&m, &mut s, 40);
    let good = add(&mut s, 41, &root, &normal);
    let free = add(&mut s, 43, &root, &Value::Null);
    let run = |answers: &[(&str, &str)]| {
        Selection {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            home: &m.home,
            source: &m.host,
            sync: "",
            key: macaron_runtime::setup::comparison_key,
        }
        .projects(
            &[],
            (None, false),
            &[],
            || {
                Client::connect_capture(Faults {
                    host: StdioServer::spawn(&m.program, &m.host).ok()?,
                    projects: &projects,
                    denied: &denied,
                    pending: None,
                })
                .ok()
            },
            answers,
            None,
        )
        .unwrap()
    };
    let q = run(&[]);
    let r = run(&[(text(&q["confirmations"][0]["id"]), "mask")]);
    assert_eq!(r["success"], false);
    assert_eq!(r["data"]["published"], true);
    lost_receipt(&m, &m.store, &r, || {
        run(&[(text(&q["confirmations"][0]["id"]), "mask")])
    });
    let gaps = r["data"]["gaps"].as_array().unwrap();
    for (sync, reason) in [
        (&blocked[0].1, "Malformed"),
        (&blocked[1].1, "WrongIdentity"),
        (&blocked[2].1, "missingOrMoved"),
        (&x, "Unavailable"),
    ] {
        assert!(
            gaps.iter()
                .any(|g| g["projectId"] == *sync && text(&g["reason"]).starts_with(reason)),
            "{gaps:?}"
        );
    }
    let rows = manifests(&m, &r);
    assert_eq!(rows.len(), 2);
    assert_eq!(owners(&rows, &good), [y]);
    assert_eq!(owners(&rows, &free), ["default"]);
    let after = current(&m);
    assert_eq!(after.0, prior.0 + 1);
    for c in prior.1["projects"].as_array().unwrap() {
        assert!(after.1["projects"].as_array().unwrap().contains(c));
    }
    let old = manifests(&m, &first);
    blocked.push((denied, x));
    for (id, sync) in blocked {
        assert!(owners(&rows, &id).is_empty());
        assert_eq!(owners(&old, &id), [sync]);
    }
    for (id, project) in [(good, normal), (free, Value::Null)] {
        let t = rpc(
            &mut s,
            55,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(t["thread"].get("projectId"), Some(&project));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn root_only_receipt() {
    let tmp = temp();
    let (m, mut host, project, sync) = Machine::new(&tmp.0.join("password=SYNTHETIC_ROOT"));
    let id = add(&mut host, 2, &m.root, &project);
    drop(host);
    let args = ["backup", "--project", &sync];
    let token = answer(&m.run(&args, 1), 0, "mask");
    let apply = [&args[..], &["--confirm", &token]].concat();
    let first = m.run(&apply, 0);
    assert_eq!(first["results"][0]["queryOnly"], true);
    let before = files(&m.store);
    let journal = m.home.join(".macaron/publication.journal");
    let full = fs::read(&journal).unwrap();
    fs::write(&journal, &full[..full.len() - 129]).unwrap();
    for repaired in [true, false] {
        let r = m.run(&apply, 0);
        let d = &r["data"];
        assert_eq!(d["publicationStatus"], "verified");
        assert_eq!(d["snapshotId"], first["data"]["snapshotId"]);
        if repaired {
            assert_eq!(d["queryOnly"], 1);
            assert_eq!(d["batchItems"][0]["threadId"], id);
            assert_eq!(d["batchItems"][0]["queryOnly"], true);
        } else {
            assert_eq!(r["results"][0]["threadId"], id);
            assert_eq!(r["results"][0]["queryOnly"], true);
        }
        assert!(full == fs::read(&journal).unwrap());
        assert!(before == files(&m.store));
    }
}

use macaron_adapters::provider::Client;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn verify_ignores_unrelated_broken_manifest() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    let t = add(&mut s, 2, &m.root, &a);
    let old = m.confirm(&["backup", "--project", &x], "mask");
    let id = text(&old["data"]["snapshotId"]);
    let (b, y, path) = bind(&m, &mut s, 5);
    add(&mut s, 6, &path, &b);
    add(&mut s, 8, &m.root, &a);
    let batch = m.confirm(&["backup", "--project", &x, "--project", &y], "mask");
    let rows = manifests(&m, &batch);
    let other = rows.iter().find(|v| v["sync_id"] == y).unwrap();
    let grant = &["backup", "--project", &x, "--offline-read", "grant"];
    m.confirm(grant, "grant");
    let args = ["verify", "--snapshot", id, "--project", &x];
    let expected = m.run(&args, 0);
    assert_eq!(expected["data"]["snapshotId"], id);
    assert_eq!(expected["data"]["complete"], true);
    assert_eq!(expected["results"][0]["threadId"], t);
    assert_eq!(text(&expected["results"][0]["sha256"]).len(), 64);
    let intact = files(&m.store);
    let (file, raw) = intact
        .iter()
        .find(|(_, v)| serde_json::from_slice::<Value>(v).is_ok_and(|row| row == *other))
        .unwrap();
    fs::write(file, b"broken").unwrap();
    let damaged = files(&m.store);
    m.run(&["thread", "read", text(&t), "--snapshot", id], 1);
    assert_eq!(m.run(&args, 0), expected);
    assert_eq!(m.run(&["verify", "--snapshot", id], 0), expected);
    m.run(&["verify", "--snapshot", id, "--project", &y], 1);
    assert_eq!(files(&m.store), damaged);
    fs::write(file, raw).unwrap();
    assert_eq!(m.run(&args, 0), expected);
    assert_eq!(files(&m.store), intact);

    let (batch_file, batch_bytes) = intact
        .iter()
        .find(|(_, v)| {
            serde_json::from_slice::<Value>(v)
                .is_ok_and(|r| r["id"] == batch["data"]["batchId"] && r["changed"].is_array())
        })
        .unwrap();
    let latest = rows.iter().find(|v| v["sync_id"] == x).unwrap();
    let latest_args = ["verify", "--snapshot", text(&latest["snapshot"])];
    let latest_ok = m.run(&latest_args, 0);
    fs::write(batch_file, b"broken").unwrap();
    let broken = files(&m.store);
    assert!(m.run(&latest_args, 1).get("data").is_none());
    assert_eq!(m.run(&args, 0), expected);
    assert_eq!(broken, files(&m.store));
    fs::write(batch_file, batch_bytes).unwrap();
    assert_eq!(m.run(&latest_args, 0), latest_ok);
    assert_eq!(files(&m.store), intact);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn verify_with_adjacent_reuse() {
    let tmp = temp();
    let (m, mut s, p, x) = Machine::new(&tmp.0);
    let ordinary = add(&mut s, 2, &m.root, &p);
    let free = add(&mut s, 4, &m.root, &Value::Null);
    rpc(
        &mut s,
        6,
        "thread/name/set",
        json!({"threadId":free,"name":"password=TITLE_SYNTHETIC"}),
    );
    let mask = ["backup", "--project", &x, "--project", "default"];
    let initial = m.confirm(&mask, "mask");
    let rows = manifests(&m, &initial);
    let old = rows.iter().find(|r| r["sync_id"] == x).unwrap();
    let other = rows.iter().find(|r| r["sync_id"] == "default").unwrap();
    let original = m.confirm(&["backup", "--redaction", "original"], "original");
    let pair = manifests(&m, &original)
        .into_iter()
        .find(|r| r["sync_id"] == "default")
        .unwrap();
    turn(&mut s, 7, &ordinary, "ONLY_OTHER");
    let mixed = m.confirm(&mask, "mask");
    let head = current(&m);
    assert_eq!(
        head.1["batches"].as_array().unwrap().last().unwrap()["covered"]["default"],
        other["snapshot"]
    );
    let latest = manifests(&m, &mixed).remove(0);
    turn(&mut s, 8, &free, "NEW_DEFAULT");
    let next = m.confirm(&mask, "mask");
    let newest = manifests(&m, &next).remove(0);
    assert_eq!(newest["sync_id"], "default");
    for (target, thread, unrelated, tip) in [
        (old, &ordinary, other, &latest),
        (other, &free, &pair, &newest),
    ] {
        let project = text(&target["sync_id"]);
        let grant = &["backup", "--project", project, "--offline-read", "grant"];
        m.confirm(grant, "grant");
        let id = text(&target["snapshot"]);
        let args = ["verify", "--snapshot", id];
        let good = m.run(&args, 0);
        assert_eq!(good["data"]["snapshotId"], id);
        assert_eq!(good["data"]["complete"], true);
        let intact = files(&m.store);
        for row in [unrelated, tip] {
            let (path, raw) = intact
                .iter()
                .find(|(_, v)| serde_json::from_slice::<Value>(v).is_ok_and(|r| r == *row))
                .unwrap();
            fs::write(path, b"broken").unwrap();
            let before = files(&m.store);
            m.run(&["thread", "read", text(thread), "--snapshot", id], 1);
            if row == unrelated {
                assert_eq!(m.run(&args, 0), good);
            } else {
                assert!(m.run(&args, 1).get("data").is_none());
            }
            assert_eq!(files(&m.store), before);
            fs::write(path, raw).unwrap();
            assert_eq!(m.run(&args, 0), good);
            assert_eq!(files(&m.store), intact);
        }
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn missing_target_requires_separate_consent() {
    fn tree(root: &Path) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for entry in fs::read_dir(root).unwrap() {
            let entry = entry.unwrap();
            paths.push(entry.path());
            if entry.file_type().unwrap().is_dir() {
                paths.extend(tree(&entry.path()));
            }
        }
        paths.sort();
        paths
    }
    let tmp = temp();
    let (m, mut s, _, _) = Machine::new(&tmp.0);
    let target = m.root.join("new-project");
    private_dir(&target);
    let p = rpc(
        &mut s,
        2,
        "project/create",
        json!({"name":"child","roots":[{"path":target}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    fs::remove_dir(&target).unwrap();
    let args = ["project", "bind", text(&p), target.to_str().unwrap()];
    let ask = || m.run(&args, 1);
    let reply = |v: &Value, action: &str, code| {
        m.run(
            &[args.as_slice(), &["--confirm", &answer(v, 0, action)]].concat(),
            code,
        )
    };
    let preview = || {
        private_dir(&target);
        assert_eq!(ask()["confirmations"][0]["options"][0]["value"], "bind");
        fs::remove_dir(&target).unwrap();
        ask()
    };
    assert!(ask()["confirmations"][0].is_null());
    let before = tree(&m.root);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        let image = tmp.0.join("volume.dmg");
        let disk = |args: &[&str]| {
            let out = std::process::Command::new("/usr/bin/hdiutil")
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        let file = image.to_str().unwrap();
        disk(&[
            "create", "-size", "32m", "-fs", "HFS+", "-volname", "BNDTest", file,
        ]);
        let parent = || {
            let md = fs::metadata(&m.root).unwrap();
            (md.dev(), md.ino())
        };
        let identity = parent();
        let saved = m.run(&["setup"], 0)["data"]["bindings"].clone();
        let mount = || {
            private_dir(&target);
            disk(&[
                "attach",
                "-nobrowse",
                "-mountpoint",
                target.to_str().unwrap(),
                file,
            ]);
        };
        let offline = || {
            disk(&["detach", target.to_str().unwrap()]);
            if target.exists() {
                fs::remove_dir(&target).unwrap();
            }
        };
        // An unrelated volume temporarily covers a live, same-volume root.
        for remove in [false, true] {
            private_dir(&target);
            let original = fs::metadata(&target).unwrap();
            assert_eq!(original.dev(), identity.0);
            assert_eq!(ask()["confirmations"][0]["options"][0]["value"], "bind");
            mount();
            let overlay = fs::metadata(&target).unwrap().dev();
            let marker = target.join("overlay");
            fs::write(&marker, b"overlay").unwrap();
            disk(&["detach", target.to_str().unwrap()]);
            assert_ne!(overlay, identity.0);
            assert_eq!(fs::metadata(&target).unwrap().ino(), original.ino());
            if remove {
                fs::remove_dir(&target).unwrap();
            }
            let q = ask();
            let action = &q["confirmations"][0]["options"][0]["value"];

            if remove {
                assert_eq!(action, "create");
                let question = text(&q["confirmations"][0]["question"]);
                assert!(question.contains(&format!(
                    "原父目录 {:?} 所在卷（设备号 {}）",
                    m.root, identity.0
                )));
                assert!(question.contains("不会恢复覆盖挂载"));
                assert!(question.contains(target.to_str().unwrap()));
                assert!(!question.contains(&format!("设备号 {overlay}）")));
                assert_eq!(tree(&m.root), before);
                let next = reply(&q, "create", 1);
                assert_eq!(next["confirmations"][0]["options"][0]["value"], "bind");
                let mut expected = before.clone();
                expected.push(target.clone());
                expected.sort();
                assert_eq!(tree(&m.root), expected);
            } else {
                assert_eq!(action, "bind");
                assert_eq!(fs::metadata(&target).unwrap().ino(), original.ino());
            }
            assert_eq!(fs::metadata(&target).unwrap().dev(), identity.0);
            assert_eq!(parent(), identity);
            assert_eq!(m.run(&["setup"], 0)["data"]["bindings"], saved);
            fs::remove_dir(&target).unwrap();
            assert_eq!(tree(&m.root), before);
            mount();
            let content = fs::read(&marker);
            offline();
            assert_eq!(content.unwrap(), b"overlay");
        }
        for phase in 0..3 {
            let pending = if phase == 2 { Some(preview()) } else { None };
            mount();
            let dev = fs::metadata(&target).unwrap().dev();
            let marker = target.join("marker");
            fs::write(&marker, b"original").unwrap();
            let mounted_project = if phase == 0 {
                Some(rpc(&mut s, 4, "project/create", json!({"name":"mounted","roots":[{"path":target}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone())
            } else {
                None
            };
            let live = if phase == 1 { Some(ask()) } else { None };
            offline();
            assert_ne!(dev, identity.0);
            if let Some(q) = pending {
                assert_eq!(q["confirmations"][0]["options"][0]["value"], "create");
                reply(&q, "create", 1);
            } else {
                if let Some(q) = live {
                    assert_eq!(q["confirmations"][0]["options"][0]["value"], "bind");
                }
                let denied = if let Some(id) = mounted_project {
                    m.run(&["project", "bind", text(&id), target.to_str().unwrap()], 1)
                } else {
                    ask()
                };
                assert!(denied["confirmations"][0].is_null());
            }
            assert_eq!(parent(), identity);
            assert_eq!(tree(&m.root), before);
            assert_eq!(m.run(&["setup"], 0)["data"]["bindings"], saved);
            mount();
            let content = fs::read(&marker);
            offline();
            assert_eq!(content.unwrap(), b"original");
        }
    }
    let parked = m.root.with_file_name("parked");
    fs::rename(&m.root, &parked).unwrap();
    assert!(ask()["confirmations"][0].is_null());
    assert!(!m.root.exists());
    fs::rename(&parked, &m.root).unwrap();
    let q = preview();
    assert_eq!(
        q["confirmations"][0]["options"][0]["value"], "create",
        "{:?}",
        q["error"]
    );
    assert!(text(&q["confirmations"][0]["question"]).contains("new-project"));
    assert_eq!(tree(&m.root), before);
    reply(&q, "cancel", 1);
    reply(&q, "create", 1);
    reply(&preview(), "bind", 1);
    assert_eq!(tree(&m.root), before);
    for replace in [false, true] {
        let q = preview();
        fs::rename(&m.root, &parked).unwrap();
        let old = tree(&parked);
        if replace {
            private_dir(&m.root);
            assert!(ask()["confirmations"][0].is_null());
            fs::remove_dir(&m.root).unwrap();
            fs::rename(&parked, &m.root).unwrap();
            let q = preview();
            fs::rename(&m.root, &parked).unwrap();
            private_dir(&m.root);
            reply(&q, "create", 1);
            assert!(tree(&m.root).is_empty());
            fs::remove_dir(&m.root).unwrap();
        } else {
            reply(&q, "create", 1);
            assert!(!m.root.exists());
        }
        assert_eq!(tree(&parked), old);
        fs::rename(&parked, &m.root).unwrap();
    }
    let q = preview();
    fs::write(&target, b"keep").unwrap();
    reply(&q, "create", 1);
    assert_eq!(fs::read(&target).unwrap(), b"keep");
    fs::remove_file(&target).unwrap();
    let q = preview();
    let bind = reply(&q, "create", 1);
    assert_eq!(bind["confirmations"][0]["options"][0]["value"], "bind");
    let mut expected = before.clone();
    expected.push(target.clone());
    expected.sort();
    assert_eq!(tree(&m.root), expected);
    assert!(target.is_dir());
    assert_eq!(
        m.run(&["setup"], 0)["data"]["bindings"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    reply(&q, "create", 1);
    assert_eq!(tree(&m.root), expected);
    reply(&bind, "bind", 0);
    let saved = m.run(&["setup"], 0)["data"]["bindings"].clone();
    assert_eq!(saved.as_array().unwrap().len(), 2);
    fs::remove_dir(&target).unwrap();
    let alternate = m.root.join("NEW-PROJECT");
    private_dir(&alternate);
    let other = rpc(
        &mut s,
        3,
        "project/create",
        json!({"name":"other","roots":[{"path":alternate}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    assert_ne!(other, p);
    fs::remove_dir(&alternate).unwrap();
    let denied = m.run(
        &["project", "bind", text(&other), alternate.to_str().unwrap()],
        1,
    );
    assert!(denied["confirmations"][0].is_null());
    assert_eq!(m.run(&["setup"], 0)["data"]["bindings"], saved);
    assert_eq!(tree(&m.root), before);
    assert!(ask()["confirmations"][0].is_null());
    assert_eq!(tree(&m.root), before);
}

#[cfg(unix)]
#[test]
fn target_creation_uses_one_component_and_never_overwrites() {
    let tmp = temp();
    let parent = tmp.0.join("parent");
    private_dir(&parent);
    let handle = fs::File::open(&parent).unwrap();
    let create = macaron_adapters::storage::local::FILES.create_child;
    for invalid in ["", ".", "..", "../outside", "child/other", "/"] {
        assert_eq!(
            create(&handle, Path::new(invalid)).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);
    let leaf = Path::new("child");
    create(&handle, leaf).unwrap();
    let marker = parent.join(leaf).join("marker");
    fs::write(&marker, b"keep").unwrap();
    assert_eq!(
        create(&handle, leaf).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read(marker).unwrap(), b"keep");
}
