use super::*;

pub(super) fn archive_case(append: Option<bool>, extra: bool) {
    named_archive(append, extra, None);
}
pub(super) fn named_archive(append: Option<bool>, extra: bool, named: Option<bool>) {
    archive_direction(append, extra, named, false);
}

pub(super) fn archive_direction(
    append: Option<bool>,
    extra: bool,
    named: Option<bool>,
    reverse: bool,
) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let rename = || {
        rpc(
            &mut a.start(),
            31,
            "thread/name/set",
            json!({"threadId":id,"name":"ARCHIVE_TITLE"}),
        );
    };
    if named == Some(true) {
        rename();
    }
    let masked = (extra && append.is_none() && !reverse)
        .then(|| a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone());
    let left = ["sync", "--project", &sync];
    a.confirm(&left, "original");
    let (b, host, q, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &q);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let right = ["sync", "--project", &local];
    let permit = answer(&b.run(&right, 1), 0, "restore");
    let done = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    let target = &done["results"][0]["targetThreadId"];
    b.confirm(&right, "original");
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    a.run(&left, 0);
    if let Some(first) = named {
        if !first {
            rename();
            a.confirm(&left, "original");
        }
        assert_eq!(b.run(&right, 1)["data"]["reason"], "titleVerified");
        if first {
            b.run(&right, 0);
        } else {
            b.confirm(&right, "original");
        }
        // Archive before the sender has synchronized the acknowledgement.
    }
    let baseline = |m: &Machine| {
        use macaron_runtime::{identity::Device, storage::ObjectStore};
        let path = config(m).join("identity");
        let identity = macaron_adapters::PLATFORM.open(&path).unwrap();
        let prefix = Device::open(macaron_adapters::PLATFORM.open(&path).unwrap())
            .unwrap()
            .namespace(
                Policy::load(macaron_adapters::PLATFORM, &config(m))
                    .unwrap()
                    .dataset(),
            )
            .unwrap()
            .baseline();
        let name = files(&path)
            .values()
            .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
            .find_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|n| n.starts_with(&prefix))
                    .map(str::to_owned)
            })
            .unwrap();
        let head = identity.read_ref(&name).unwrap();
        let raw = identity.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let row: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(row[1], id);
        if std::ptr::eq(m, &b) {
            assert_eq!(row[4][1], *target)
        }
        row
    };
    let read_pair = |archive: bool, peer_archive: bool| {
        assert!(a.host_threads().contains(&(archive, text(&id).into())));
        let mut state = vec![];
        for (m, native, project, n) in [(&a, &id, &p, 1), (&b, target, &q, 0)] {
            let mut host = m.start();
            let t = rpc(
                &mut host,
                51,
                "thread/read",
                json!({"threadId":native,"includeTurns":true}),
            );
            let thread = &t["thread"];
            if named.is_some() {
                assert_eq!(thread["name"], "ARCHIVE_TITLE");
            }
            assert_eq!(thread["id"], *native);
            assert_eq!(thread["projectId"], *project);
            assert_eq!(thread["turns"].as_array().unwrap().len(), n);
            if n == 0 {
                let links = rpc(
                    &mut host,
                    52,
                    "thread/attachment/list",
                    json!({"threadId":native}),
                );
                let link = &links["data"][0];
                let owners = rpc(
                    &mut host,
                    53,
                    "thread/attachmentOwner/list",
                    json!({"attachmentType":link["attachmentType"],"identityKey":link["identityKey"]}),
                );
                assert_eq!(owners["data"].as_array().unwrap().len(), 1);
                assert_eq!(owners["data"][0]["threadId"], *native);
                assert_eq!(owners["data"][0]["archived"], peer_archive);
            } else {
                assert!(thread["turns"].to_string().contains("SCOPE_TEST"))
            }
            let projects = rpc(&mut host, 54, "project/list", json!({}));
            let project = projects["data"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["id"] == *project)
                .unwrap();
            state.push(json!([
                thread["turns"],
                project["archived"],
                project["archivedAt"],
                project["metadata"]
            ]));
        }
        state
    };
    let read = |archive| read_pair(archive, archive);
    if let Some(left_receives) = append {
        if extra {
            let other = scope::add(&mut a.start(), 200, &a.root, &p);
            let (src, send, t, dst, recv) = if left_receives {
                (&b, right, target, &a, left)
            } else {
                (&a, left, &id, &b, right)
            };
            rpc(
                &mut src.start(),
                65,
                "thread/archive",
                json!({"threadId":t}),
            );
            src.confirm(&send, "original");
            if left_receives {
                a.confirm(
                    &["backup", "--project", &sync, "--redaction", "original"],
                    "original",
                );
            }
            let before = baseline(dst);
            let created = || {
                fs::read_dir(config(&b))
                    .unwrap()
                    .flatten()
                    .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
                    .count()
            };
            assert_eq!(created(), 1);
            let store = files(&a.store);
            let prompt = dst.run(&recv, 1);
            assert_eq!(prompt["data"]["reason"], "archiveConfirmation");
            if left_receives {
                let counts = dst.run(&["status", "--offline"], 0)["data"]["threads"].clone();
                assert_eq!(counts["total"], 1);
                assert_eq!(counts["synced"], 0, "{counts}");
                assert_eq!(counts["unverified"], 0);
                assert_eq!(counts["localChanged"], 0);
                assert_eq!(counts["remoteChanged"], 1);
                assert_eq!(baseline(dst), before);
                let rows = recount(dst);
                let row = rows.values().next().unwrap();
                assert_eq!(row["localChanged"], false);
                assert_eq!(row["remoteChanged"], true);
            }
            let permit = answer(&prompt, 0, "archive");
            let done = dst.run(&[&recv[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(done["data"]["reason"], "archiveVerified");
            let after = baseline(dst);
            assert_eq!(
                &before.as_array().unwrap()[..5],
                &after.as_array().unwrap()[..5]
            );
            assert_eq!(after[5][1], true);
            assert!(store == files(&a.store));
            assert!(a.host_threads().contains(&(false, text(&other).into())));
            assert_eq!(b.host_threads().len(), 1);
            assert_eq!(created(), 1);
            assert_eq!(read(true)[0][0].as_array().unwrap().len(), 1);
            if left_receives {
                let permit = answer(&b.run(&right, 1), 0, "restore");
                b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
                rpc(
                    &mut b.start(),
                    70,
                    "thread/unarchive",
                    json!({"threadId":target}),
                );
                b.confirm(&right, "original");
                rpc(
                    &mut a.start(),
                    71,
                    "thread/delete",
                    json!({"threadId":other}),
                );
                let before = files(&a.store);
                let select = ["sync", "--project", &sync, "--recover-thread", text(&other)];
                let prompt = a.run(&select, 1);
                assert_eq!(prompt["data"]["recoverThreadId"], other, "{prompt}");
                assert_eq!(
                    prompt["data"]["snapshotId"],
                    latest_version(&macaron_adapters::PLATFORM.open(&a.store).unwrap(), &b)
                        ["snapshot"]
                );
                let _ = answer(&prompt, 0, "restore");
                assert_eq!(baseline(&a), after);
                assert!(before == files(&a.store));
                assert!(a.host_threads().contains(&(true, text(&id).into())));
                let permit = answer(&a.run(&left, 1), 0, "unarchive");
                let observed = a.run(&["status", "--offline"], 0);
                assert_eq!(
                    observed["data"]["remoteVersion"],
                    prompt["data"]["snapshotId"]
                );
                let rows = recount(&a);
                assert_eq!(rows.len(), 2);
                assert!(rows[text(&other)]["pendingDeletion"].is_null());
                assert!(rows.contains_key(text(&id)));
                assert!(!a.host_threads().iter().any(|(_, key)| key == text(&other)));
                let done = a.run(&[&left[..], &["--confirm", &permit]].concat(), 1);
                assert_eq!(done["data"]["reason"], "archiveVerified");
                assert_eq!(baseline(&a)[5][1], false);
                assert!(a.host_threads().contains(&(false, text(&id).into())));
            }
            return;
        }
        let (src, send, t, dst, recv, native, project) = if left_receives {
            (&b, right, target, &a, left, &id, &p)
        } else {
            (&a, left, &id, &b, right, target, &q)
        };
        rpc(
            &mut src.start(),
            60,
            "thread/archive",
            json!({"threadId":t}),
        );
        src.confirm(&send, "original");
        let old = answer(&dst.run(&recv, 1), 0, "archive");
        let mut host = dst.start();
        let endpoint = observed_fixture(false, None);
        rpc(
            &mut host,
            120,
            "thread/resume",
            json!({"threadId":native,"projectId":project,"cwd":dst.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        turn(&mut host, 121, native, "APPEND_LOCAL");
        drop(host);
        let before = baseline(dst);
        let stale = dst.run(&[&recv[..], &["--confirm", &old]].concat(), 1);
        assert_eq!(
            stale["data"]["reason"], "archiveChanged",
            "left={left_receives}"
        );
        assert_eq!(before, baseline(dst));
        for (archived, choice) in [(true, "archive"), (false, "unarchive")] {
            if !archived {
                rpc(
                    &mut src.start(),
                    61,
                    "thread/unarchive",
                    json!({"threadId":t}),
                );
                src.confirm(&send, "original");
            }
            let prompt = dst.run(&recv, 1);
            if archived && left_receives {
                assert_eq!(prompt["data"]["reason"], "archiveConfirmation");
                let status = dst.run(&["status", "--offline"], 0);
                let counts = &status["data"]["threads"];
                assert_eq!(counts["total"], 1);
                assert_eq!(counts["synced"], 0);
                let rows = recount(dst);
                let row = &rows[text(&id)];
                assert_eq!(row["localChanged"], true);
                assert_eq!(row["remoteChanged"], true);
                assert_eq!(counts["localChanged"], 1);
                assert_eq!(counts["remoteChanged"], 1);
                assert_eq!(baseline(dst), before);
            }
            let permit = answer(&prompt, 0, choice);
            let done = dst.run(&[&recv[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(done["data"]["reason"], "archiveVerified");
            let after = baseline(dst);
            assert_eq!(after[5][1], archived);
            if archived && left_receives {
                dst.run(&recv, 1);
                let counts = dst.run(&["status", "--offline"], 0)["data"]["threads"].clone();
                assert_eq!(counts["localChanged"], 1, "{counts}");
                assert_eq!(counts["remoteChanged"], 0);
                assert_eq!(counts["synced"], 0);
                assert_eq!(baseline(dst), after);
            }
            assert_eq!(before[2], after[2]);
            assert!(dst
                .host_threads()
                .contains(&(archived, text(native).into())));
            let r = rpc(
                &mut dst.start(),
                122,
                "thread/read",
                json!({"threadId":native,"includeTurns":true}),
            );
            assert!(r["thread"]["turns"].to_string().contains("APPEND_LOCAL"));
        }
        return;
    }
    let initial = read(false);
    let apply = |m: &Machine, cmd: &[&str], archive: bool| {
        let status = || m.run(&["status", "--offline"], 0)["data"].clone();
        let previous = status();
        let request = m.run(cmd, 1);
        assert_eq!(request["data"]["reason"], "archiveConfirmation");
        assert_eq!(status()["lastResult"], previous["lastResult"]);
        let permit = answer(&request, 0, if archive { "archive" } else { "unarchive" });
        let base = baseline(m);
        let args = [cmd, &["--confirm", &permit]].concat();
        let done = m.run(&args, 1);
        assert_eq!(done["data"]["reason"], "archiveVerified");
        let after = baseline(m);
        assert_eq!(
            &base.as_array().unwrap()[..5],
            &after.as_array().unwrap()[..5]
        );
        assert_eq!(after[5][1], archive);
        assert_eq!(after[8], base[8]);
        assert_eq!(done["data"]["archiveBaselineAdvanced"], true);
        let pending = status();
        assert_eq!(pending["lastSyncAt"], previous["lastSyncAt"]);
        assert_eq!(pending["lastResult"]["operation"], "sync");
        assert_eq!(pending["lastResult"]["success"], false);
        assert_eq!(read(archive), initial);
        assert_eq!(m.run(&args, 1)["data"]["reason"], "archiveChanged");
        assert_eq!(status()["lastResult"], pending["lastResult"]);
        assert_eq!(baseline(m), after);
    };
    if extra {
        let publish = |method: &str| {
            rpc(&mut b.start(), 80, method, json!({"threadId":target}));
            let r = b.confirm(&right, "original");
            assert_eq!(r["data"]["commonVersions"][0]["threadId"], id);
        };
        let backup = ["backup", "--project", &sync, "--redaction", "original"];
        let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
        let preview = |same: bool| {
            let before = files(&a.store);
            let base = [baseline(&a), baseline(&b)];
            let diff = a.run(&["diff", "--project", &sync], 0);
            let row = by_thread(&diff["data"]["items"], &id);
            let versions = row["versions"].as_array().unwrap();
            assert_eq!(versions.len(), 2);
            for m in [&a, &b] {
                let v = latest_version(&store, m);
                assert!(
                    versions.contains(&json!({"device":v["device"],"snapshotId":v["snapshot"]}))
                );
            }
            let mut service = wire(&a, &a.store, &sync, Access::SyncPreview);
            let plan = service.call("SyncPreview", json!({}));
            service.finish();
            let action = by_thread(&plan["data"]["actions"], &id);
            assert_eq!(row["change"], if same { "unchanged" } else { "unknown" });
            assert_eq!(action["action"], if same { "unchanged" } else { "pause" });
            assert_eq!(base, [baseline(&a), baseline(&b)]);
            assert!(before == files(&a.store));
        };
        preview(true);
        let original = baseline(&a);
        let mut saved = original[2].clone();
        if let Some(masked) = masked {
            use macaron_adapters::storage::local::try_directory_lock;
            use macaron_runtime::local::LockMode;
            let before = files(&a.store);
            let mut consent = wire(&a, &a.store, &sync, Access::Both);
            let request = consent.call("Consent", json!({}));
            let grant = consent.call(
                "Consent",
                json!({"confirmation":request["confirmations"][0]["id"],"choice":"grant"}),
            );
            assert_eq!(grant["data"]["offlineRead"], "granted");
            consent.finish();
            let local = latest_version(&store, &a);
            let lookup = ["thread", "read", text(&id), "--snapshot", text(&masked)];
            assert!(a
                .run(
                    &[
                        "thread",
                        "read",
                        text(&id),
                        "--snapshot",
                        text(&local["snapshot"])
                    ],
                    1
                )
                .get("data")
                .is_none());
            let expected = a.run(&lookup, 0);
            assert_eq!(expected["data"]["threadId"], id);
            let mut service = wire(&a, &a.store, &sync, Access::Sync);
            let guard = try_directory_lock(&a.store, LockMode::Shared).unwrap();
            assert_eq!(service.call("Sync", json!({})), false);
            service.finish();
            let denied = a.run(&left, 1);
            assert!(denied["confirmations"].is_null());
            assert_eq!(a.run(&lookup, 0)["data"], expected["data"]);
            drop(guard);
            assert!(before == files(&a.store));
            assert_eq!(baseline(&a), original);
            let mut service = wire(&a, &a.store, &sync, Access::Sync);
            assert_eq!(service.call("Sync", json!({}))["success"], true);
            service.finish();
            a.run(&left, 0);
        }
        for archived in [true, false, true, false]
            .into_iter()
            .take(if reverse { 1 } else { 4 })
        {
            publish(if archived {
                "thread/archive"
            } else {
                "thread/unarchive"
            });
            preview(false);
            let prior = baseline(&a);
            let before = files(&a.store);
            apply(&a, &left, archived);
            let verified = baseline(&a);
            assert_eq!(verified[5][3], saved);
            let parent: ObjectRef = serde_json::from_value(verified[5][4].clone()).unwrap();
            use macaron_runtime::storage::ObjectStore;
            let identity = macaron_adapters::PLATFORM
                .open(config(&a).join("identity"))
                .unwrap();
            let raw = identity.get(&parent.key()).unwrap();
            assert_eq!(ObjectRef::seal(&raw), parent);
            assert_eq!(serde_json::from_slice::<Value>(&raw).unwrap(), prior);
            assert_eq!(verified[2], original[2]);
            assert_eq!(latest_version(&store, &a), saved);
            assert!(before == files(&a.store));
            a.confirm(&backup, "original");
            let next = latest_version(&store, &a);
            assert_ne!(next, saved);
            saved = next;
            preview(true);
            assert_eq!(baseline(&a), verified);
            assert_eq!(read(archived), initial);
        }

        // An unverified detour must not be hidden by equal endpoint values.
        let verified = baseline(&a);
        let mut detour = ["thread/archive", "thread/unarchive"];
        if reverse {
            detour.reverse();
        }
        for method in detour {
            rpc(&mut a.start(), 83, method, json!({"threadId":id}));
            a.confirm(&backup, "original");
            let next = latest_version(&store, &a);
            assert_ne!(next, saved);
            saved = next;
            assert_eq!(baseline(&a), verified);
        }
        publish(detour[0]);
        let before = files(&a.store);
        let refused = a.run(&left, 1);
        assert_eq!(refused["data"]["reason"], "archiveUnknown");
        assert!(refused["confirmations"].is_null());
        assert!(before == files(&a.store));
        assert_eq!(baseline(&a), verified);
        if reverse {
            assert_eq!(read_pair(true, false), initial);
            return;
        }
        assert!(a.host_threads().contains(&(false, text(&id).into())));
        rpc(
            &mut a.start(),
            81,
            "thread/name/set",
            json!({"threadId":id,"name":"PROTECTED_NAME"}),
        );
        a.confirm(&backup, "original");
        let before = files(&a.store);
        let base = baseline(&a);
        let refused = a.run(&left, 1);
        assert_eq!(refused["data"]["reason"], "noCommonVersion");
        assert!(refused["confirmations"].is_null());
        assert_eq!(base, baseline(&a));
        assert!(before == files(&a.store));
        assert!(a.host_threads().contains(&(false, text(&id).into())));
        let read = rpc(
            &mut a.start(),
            82,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(read["thread"]["name"], "PROTECTED_NAME");
        assert_eq!(read["thread"]["turns"], initial[0][0]);
        return;
    }
    for (src, t, send, dst, recv) in [(&a, &id, left, &b, right), (&b, target, right, &a, left)] {
        for archive in [true, false] {
            rpc(
                &mut src.start(),
                40,
                if archive {
                    "thread/archive"
                } else {
                    "thread/unarchive"
                },
                json!({"threadId":t}),
            );
            for (m, cmd) in [(src, send), (dst, recv)] {
                if std::ptr::eq(m, dst) {
                    apply(m, &cmd, archive)
                }
                let before = baseline(m);
                let prompt = m.run(&cmd, 1);
                assert_eq!(before, baseline(m));
                assert!(
                    prompt["confirmations"].is_array(),
                    "{:?} {:?}",
                    prompt["data"]["reason"],
                    prompt["error"]
                );
                let permit = answer(&prompt, 0, "original");
                let result = m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 0);
                assert_eq!(result["data"]["commonVersions"][0]["threadId"], id);
            }
            for (m, cmd) in [(src, send), (dst, recv)] {
                m.run(&cmd, 0);
                assert_eq!(baseline(m)[5][1], archive);
                let before = files(&a.store);
                let base = baseline(m);
                assert_eq!(m.run(&cmd, 0)["data"]["baselineAdvanced"], false);
                assert!(before == files(&a.store));
                assert_eq!(base, baseline(m));
                assert_eq!(read(archive), initial);
            }
        }
    }

    rpc(&mut a.start(), 60, "thread/archive", json!({"threadId":id}));
    a.confirm(&left, "original");
    apply(&b, &right, true);
    b.confirm(&right, "original");
    assert_eq!(read(true), initial);
    rpc(
        &mut b.start(),
        60,
        "thread/unarchive",
        json!({"threadId":target}),
    );
    b.confirm(&right, "original");
    apply(&a, &left, false);
    a.confirm(&left, "original");
    assert_eq!(read(false), initial);
    b.run(&right, 0);
    rpc(&mut a.start(), 60, "thread/archive", json!({"threadId":id}));
    a.confirm(&left, "original");
    let request = b.run(&right, 1);
    let permit = answer(&request, 0, "archive");
    let cancel = answer(&request, 0, "cancel");
    assert_eq!(
        b.run(&[&right[..], &["--confirm", &cancel]].concat(), 1)["data"]["reason"],
        "archiveCancelled"
    );
    assert_eq!(
        b.run(&[&right[..], &["--confirm", &permit]].concat(), 1)["data"]["reason"],
        "archiveChanged"
    );
    let permit = answer(&b.run(&right, 1), 0, "archive");
    let before = baseline(&b);
    rpc(
        &mut b.start(),
        61,
        "thread/name/set",
        json!({"threadId":target,"name":"changed"}),
    );
    let refused = b.run(&[&right[..], &["--confirm", &permit]].concat(), 1);
    assert_eq!(refused["data"]["reason"], "dependencyReview");
    assert_eq!(before, baseline(&b));
    let live = rpc(
        &mut b.start(),
        62,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(live["thread"]["name"], "changed");
    assert!(!b.host_threads().contains(&(true, text(target).into())));
}
