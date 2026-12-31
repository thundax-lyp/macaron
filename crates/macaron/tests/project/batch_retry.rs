use super::*;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn first_batch_interrupted() {
    for window in ["failed", "objects", "prepared"] {
        interrupted_first(window);
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn first_batch_uncertain() {
    let tmp = temp();
    let (m, mut s, a, x) = Machine::new(&tmp.0);
    add(&mut s, 2, &m.root, &a);
    add(&mut s, 4, &m.root, &Value::Null);
    m.confirm(&["backup"], "mask");
    let journal = m.home.join(".macaron/publication.journal");
    assert_eq!(points(&journal), [7, 0, 4]);
    let raw = fs::read(&journal).unwrap();
    fs::write(&journal, &raw[..raw.len() - 129]).unwrap();
    for (p, b) in files(&m.store) {
        if serde_json::from_slice::<Value>(&b)
            .is_ok_and(|v| v["name"].as_str().is_some_and(|s| s.starts_with("device:")))
        {
            fs::remove_file(p).unwrap();
        }
    }
    let before = files(&m.store);
    let log = fs::read(&journal).unwrap();
    for args in [
        &["backup"][..],
        &["backup", "--project", &x],
        &["backup", "--project", "default"],
        &["backup", "--project", &x, "--project", "default"],
    ] {
        assert!(m.run(args, 1).get("confirmations").is_none());
        assert_eq!(points(&journal), [7, 0]);
        assert!(fs::read(&journal).unwrap() == log);
        assert!(before == files(&m.store));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn batch_representation_orders() {
    for original_first in [true, false] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0.join("source"));
        let ordinary = add(&mut s, 2, &m.root, &p);
        let free = add(&mut s, 4, &m.root, &Value::Null);
        rpc(
            &mut s,
            6,
            "thread/name/set",
            json!({"threadId":free,"name":"password=TITLE_SYNTHETIC"}),
        );
        let mask = ["backup", "--project", &x, "--project", "default"];
        let original = ["backup", "--redaction", "original"];
        let (o, k) = if original_first {
            (m.confirm(&original, "original"), m.confirm(&mask, "mask"))
        } else {
            let token = answer(&m.run(&mask, 1), 0, "mask");
            let apply = [&mask[..], &["--confirm", &token]].concat();
            let k = m.run(&apply, 0);
            lost_receipt(&m, &m.store, &k, || m.run(&apply, 0));
            (m.confirm(&original, "original"), k)
        };
        let version = |r: &Value| {
            manifests(&m, r)
                .into_iter()
                .find(|p| p["sync_id"] == "default")
                .unwrap()
        };
        for (r, policy, count) in [(&o, "original", 0), (&k, "mask", 1)] {
            let item = r["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["threadId"] == free)
                .unwrap();
            assert_eq!(item["publication"], policy);
            assert_eq!(item["maskedCount"], count);
            assert_eq!(item["queryOnly"], count > 0);
            assert_eq!(item["originalVerified"], count == 0);
        }
        let unmasked = version(&o);
        let masked = version(&k);
        let a = &unmasked["members"][0];
        let b = &masked["members"][0];
        assert_eq!(a["thread"], free);
        assert_eq!(a["business"], b["business"]);
        assert!(a["info"].to_string().contains("TITLE_SYNTHETIC"));
        assert!(b["info"].to_string().contains("***************"));
        assert!(a["original"].is_object() && b["original"].is_null());
        let before = files(&m.store);
        for (args, expected) in [(original.as_slice(), &unmasked), (mask.as_slice(), &masked)] {
            let retry = m.run(args, 0);
            assert_eq!(retry["data"]["changed"], false);
            let entry = retry["data"]["projectVersions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["projectId"] == "default")
                .unwrap();
            assert_eq!(entry["reusedSnapshot"], expected["snapshot"]);
            assert_eq!(entry["publication"], expected["publication"]);
        }
        assert!(before == files(&m.store));
        let head = current(&m);
        turn(&mut s, 7, &ordinary, "ONLY_OTHER");
        let mixed = if original_first {
            m.confirm(&original, "original")
        } else {
            m.confirm(&mask, "mask")
        };
        let changed = manifests(&m, &mixed);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0]["sync_id"], x);
        let after = current(&m);
        assert_eq!(after.0, head.0 + 1);
        let batch = after.1["batches"].as_array().unwrap().last().unwrap();
        let expected = if original_first { &unmasked } else { &masked };
        assert_eq!(batch["covered"]["default"], expected["snapshot"]);
        assert_eq!(batch["id"], mixed["data"]["batchId"]);
        let (d, h, target, _) = Machine::new(&tmp.0.join("target"));
        drop(h);
        d.configure(&m.store);
        d.confirm(
            &["project", "bind", text(&target), d.root.to_str().unwrap()],
            "bind",
        );
        fs::write(d.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let map = format!("default={}", d.root.display());
        let restore = ["restore", "--project", "default", "--map", &map];
        let pinned = |v: &Value| d.run(&[restore.as_slice(), &["--snapshot", text(v)]].concat(), 1);
        let frozen = pinned(&batch["id"]);
        assert_eq!(frozen["data"]["snapshotId"], expected["snapshot"]);
        for pin in [&masked["snapshot"], &k["data"]["batchId"]] {
            let denied = pinned(pin);
            assert_eq!(denied["results"][0]["decision"], "queryOnly");
            assert!(
                denied["confirmations"].is_null()
                    && d.host_threads().is_empty()
                    && files_for_intent(&d.home).is_empty()
            );
        }
        let q = d.run(&restore, 1);
        assert_eq!(q["data"]["snapshotId"], unmasked["snapshot"]);
        assert_eq!(q["results"][0]["decision"], "prepare");
        let r = d.run(
            &[
                restore.as_slice(),
                &["--confirm", &answer(&q, 0, "restore")],
            ]
            .concat(),
            0,
        );
        let item = &r["results"][0];
        assert_eq!(item["threadId"], free);
        assert_eq!(item["association"], "verified");
        let imported = &item["targetThreadId"];
        let (tx, rx) = std::sync::mpsc::channel();
        let url = observed_fixture(false, Some(tx));
        let mut host = d.start();
        rpc(
            &mut host,
            51,
            "thread/resume",
            json!({"threadId":imported,"projectId":target,"cwd":d.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut host, 52, imported, "FOLLOW_SEC");
        drop(host);
        let request = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .to_string();
        assert_eq!(request.matches("SCOPE_TEST").count(), 1);
        assert!(!request.contains("TITLE_SYNTHETIC") && !request.contains("***************"));
        let receipts = files_for_intent(&d.home);
        let threads = d.host_threads();
        assert_eq!(threads.len(), 1);
        turn(&mut s, 8, &free, "NEWER_BODY");
        let later = m.confirm(&mask, "mask");
        let latest = version(&later);
        assert_ne!(latest["members"][0]["business"], a["business"]);
        let stop = d.run(&restore, 1);
        assert_eq!(stop["data"]["snapshotId"], latest["snapshot"]);
        // RST-05-01: a masked new body has no recoverable original. The prior
        // native receipt cannot make this snapshot eligible or change the target.
        assert!(latest["members"][0]["original"].is_null());
        assert_eq!(stop["results"][0]["threadId"], free);
        assert_eq!(stop["results"][0]["decision"], "queryOnly");
        assert_eq!(stop["results"][0]["prepared"], false);
        assert!(stop["confirmations"].is_null());
        assert_eq!(threads, d.host_threads());
        assert!(receipts == files_for_intent(&d.home));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_new_first() {
    changed_first(false)
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_fixed_after_dynamic() {
    for pending in [false, true] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (q, y, path) = bind(&m, &mut s, 2);
        let t = add(&mut s, 3, &m.root, &p);
        let u = add(&mut s, 5, &path, &q);
        let ((a, omitted), (b, chosen)) = if x < y {
            ((x, t), (y, u))
        } else {
            ((y, u), (x, t))
        };
        let initial = files(&m.store);
        let old = m.run(&["backup"], 1);
        assert_eq!(old["data"]["projectVersions"][0]["projectId"], a);
        assert_eq!(old["data"]["selected"], 2);
        fail_final_scan(&m, &[], text(&old["confirmations"][0]["id"]));
        let journal = m.home.join(".macaron/publication.journal");
        assert_eq!(points(&journal), [7, 2]);
        if pending {
            let frames = fs::read(&journal).unwrap();
            fs::write(&journal, &frames[..frames.len() - 129]).unwrap();
            assert_eq!(points(&journal), [7]);
        }
        let staged = files(&m.store);
        let args = ["backup", "--project", &b];
        // Removing only synthetic staged files must not turn an interrupted
        // batch into a fresh single-project bootstrap.
        let held = tmp.0.join("held");
        private_dir(&held);
        let mut moved = vec![];
        for path in staged.keys().filter(|p| !initial.contains_key(*p)) {
            let dest = held.join(path.file_name().unwrap());
            fs::rename(path, &dest).unwrap();
            moved.push((path, dest));
        }
        let log = fs::read(&journal).unwrap();
        assert!(m.run(&args, 1).get("confirmations").is_none());
        assert!(initial == files(&m.store));
        assert!(fs::read(&journal).unwrap() == log);
        for (path, dest) in moved {
            fs::rename(dest, path).unwrap();
        }
        let stale = m.run(
            &[args.as_slice(), &["--confirm", &answer(&old, 0, "mask")]].concat(),
            1,
        );
        assert_ne!(stale["data"]["published"], true);
        assert_eq!(points(&journal), [7, 2]);
        let plan = m.run(&args, 1);
        assert_ne!(
            plan["confirmations"][0]["id"],
            old["confirmations"][0]["id"]
        );
        assert_eq!(plan["data"]["scope"], "fixed");
        assert_eq!(plan["data"]["selected"], 1);
        let projects = plan["data"]["projectVersions"].as_array().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0]["projectId"], b);
        assert!(staged == files(&m.store));
        let saved = m.run(
            &[args.as_slice(), &["--confirm", &answer(&plan, 0, "mask")]].concat(),
            0,
        );
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), 1);
        assert_eq!(owners(&rows, &chosen), std::slice::from_ref(&b));
        assert!(owners(&rows, &omitted).is_empty());
        let head = current(&m);
        assert_eq!(head.0, 1);
        assert_eq!(head.1["projects"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["projects"][0]["sync_id"], b);
        assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
        let batch = &head.1["batches"][0];
        assert_eq!(batch["dynamic"], false);
        assert_eq!(batch["selection"], json!([b]));
        assert_eq!(batch["covered"], json!({(b.clone()):rows[0]["snapshot"]}));
        assert_eq!(batch["id"], saved["data"]["batchId"]);
        assert_eq!(head.1["receipts"][0]["snapshot"], batch["id"]);
        assert_eq!(points(&journal), [7, 2, 7, 0, 4]);
        let mut count = 0;
        for v in staged
            .values()
            .filter_map(|b| serde_json::from_slice::<Value>(b).ok())
            .filter(|v| v["members"].is_array())
        {
            let snap = text(&v["snapshot"]);
            assert!(!head.1.to_string().contains(snap));
            assert!(
                m.run(&["restore", "--snapshot", snap, "--dry-run"], 1)["data"]["snapshotId"]
                    .is_null()
            );
            count += 1;
        }
        assert_eq!(count, 2);
        let before = files(&m.store);
        assert_eq!(m.run(&args, 0)["data"]["changed"], false);
        assert_eq!(current(&m), head);
        assert!(before == files(&m.store));
        assert_eq!(points(&journal), [7, 2, 7, 0, 4]);
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn retry_switch_batch_scope() {
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let tmp = temp();
        let (m, mut s, p, x) = Machine::new(&tmp.0);
        let (q, y, path) = bind(&m, &mut s, 2);
        let t = add(&mut s, 3, &m.root, &p);
        let u = add(&mut s, 5, &path, &q);
        let free = add(&mut s, 7, &m.root, &Value::Null);
        let modes = [vec![], vec![x.as_str(), y.as_str()], vec!["default"]];
        let args = |i: usize| {
            std::iter::once("backup")
                .chain(modes[i].iter().flat_map(|id| ["--project", *id]))
                .collect::<Vec<_>>()
        };
        let old = m.run(&args(from), 1);
        fail_final_scan(&m, &modes[from], text(&old["confirmations"][0]["id"]));
        let log = m.home.join(".macaron/publication.journal");
        assert_eq!(points(&log), [7, 2]);
        let staged = files(&m.store);
        let next = args(to);
        m.run(
            &[next.as_slice(), &["--confirm", &answer(&old, 0, "mask")]].concat(),
            1,
        );
        let plan = m.run(&next, 1);
        assert_ne!(
            plan["confirmations"][0]["id"],
            old["confirmations"][0]["id"]
        );
        assert_eq!(plan["data"]["selected"], [3, 2, 1][to]);
        assert!(files(&m.store) == staged);
        let saved = m.run(
            &[next.as_slice(), &["--confirm", &answer(&plan, 0, "mask")]].concat(),
            0,
        );
        let rows = manifests(&m, &saved);
        assert_eq!(rows.len(), [3, 2, 1][to]);
        for (thread, id) in [(&t, x.as_str()), (&u, y.as_str()), (&free, "default")] {
            let selected = to == 0 || modes[to].contains(&id);
            assert_eq!(
                owners(&rows, thread),
                if selected { vec![id] } else { vec![] }
            );
        }
        let head = current(&m);
        assert_eq!(head.0, 1);
        assert_eq!(head.1["receipts"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"].as_array().unwrap().len(), 1);
        assert_eq!(head.1["batches"][0]["dynamic"], to == 0);
        assert_eq!(points(&log), [7, 2, 7, 0, 4]);
        assert_eq!(m.run(&next, 0)["data"]["changed"], false);
        assert_eq!(current(&m), head);
    }
}
