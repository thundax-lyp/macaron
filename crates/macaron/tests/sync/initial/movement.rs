use super::*;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_original() {
    exchange(false, "append")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_received() {
    exchange(true, "append")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_diverged() {
    exchange(false, "fork")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_rewritten() {
    exchange(false, "rewrite")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_published() {
    exchange(false, "published")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_retired() {
    exchange(false, "retired")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_sibling() {
    exchange(false, "sibling")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_original_continue_first() {
    exchange(false, "continue")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_received_continue_first() {
    exchange(true, "continue")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_changed_retired() {
    exchange(false, "changed_retired")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_unrelated_project() {
    exchange(true, "unrelated")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_two() {
    exchange(false, "two")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_republish() {
    exchange(false, "republish")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_republish_changed() {
    exchange(false, "republish_changed")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_partial() {
    exchange(false, "partial")
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_multi_root() {
    exchange(true, "roots")
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn moved_append_later_batch() {
    exchange(false, "later")
}

fn exchange(reverse: bool, case: &str) {
    let tmp = Temp(rpc_temp());
    let (mut a, mut s, ap, x) = Machine::new(&tmp.0.join("a"));
    let roots = case == "roots";
    let multi_project = |m: &mut Machine, s: &mut StdioServer| {
        m.root = m.home.join("mapped");
        private_dir(&m.root.join("nested"));
        let extra = m.home.join("extra");
        private_dir(&extra);
        rpc(s,89,"project/create",json!({"name":"multiroot","roots":[{"path":extra},{"path":m.root}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone()
    };
    let (ap, x) = if roots {
        let id = multi_project(&mut a, &mut s);
        let bound = a.confirm(
            &[
                "project",
                "bind",
                text(&id),
                a.home.join("extra").to_str().unwrap(),
                a.root.to_str().unwrap(),
            ],
            "bind",
        );
        (id, text(&bound["data"]["syncId"]).to_owned())
    } else {
        (ap, x)
    };
    let t = scope::add(&mut s, 10, &a.root.join("nested"), &ap);
    let partial_case = case == "partial" || case.starts_with("republish");
    let multi = case == "two" || partial_case;
    let sibling = case == "sibling" || multi;
    let uroot = if sibling {
        a.root.join("nested")
    } else {
        a.root.clone()
    };
    let u = scope::add(&mut s, 20, &uroot, &ap);
    drop(s);
    let ac = ["sync", "--project", &x];
    a.confirm(&ac, "original");
    let (mut b, mut s, bp, _) = Machine::new(&tmp.0.join("b"));
    let bp = if roots {
        multi_project(&mut b, &mut s)
    } else {
        bp
    };
    drop(s);
    let ax = a.home.join("extra");
    let bx = b.home.join("extra");
    let pairs = [
        "--map",
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
        "--map",
        ax.to_str().unwrap(),
        bx.to_str().unwrap(),
    ];
    let y = if roots {
        b.configure(&a.store);
        let bound = b.confirm(
            &[&["project", "bind", text(&bp)][..], &pairs].concat(),
            "bind",
        );
        text(&bound["data"]["syncId"]).to_owned()
    } else {
        join(&b, &a.store, &bp)
    };
    let bc = ["sync", "--project", &y];
    let allow = |m: &Machine, n: &Machine| {
        m.confirm(
            &["setup", "--authorize-device", text(&list(n)["device"])],
            "save",
        );
    };
    allow(&b, &a);
    b.confirm(&["init", "--project", &y], "initialize");
    let r = if roots {
        b.confirm(
            &[
                "restore",
                "--project",
                &x,
                "--map",
                &x,
                pairs[1],
                pairs[2],
                "--map",
                &x,
                pairs[4],
                pairs[5],
            ],
            "restore",
        )
    } else {
        let token = answer(&b.run(&bc, 1), 0, "restore");
        b.run(&[bc.as_slice(), &["--confirm", &token]].concat(), 1)
    };
    let target = |id: &Value| {
        r["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["threadId"] == *id)
            .unwrap()["targetThreadId"]
            .clone()
    };
    let bt = target(&t);
    let bu = target(&u);
    b.confirm(&bc, "original");
    allow(&a, &b);
    a.confirm(&["init", "--project", &x], "initialize");
    let append = |m: &Machine, project: &Value, id: &Value, msg: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        let endpoint = observed_fixture(false, Some(tx));
        let mut s = m.start();
        rpc(
            &mut s,
            25,
            "thread/resume",
            json!({"threadId":id,"cwd":m.root.join("nested"),"projectId":project,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
        );
        turn(&mut s, 26, id, msg);
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()
    };
    let retired = matches!(case, "retired" | "changed_retired");
    let current = if retired {
        append(&b, &bp, &bt, "PRIOR");
        b.confirm(&bc, "original");
        let token = answer(&a.run(&ac, 1), 0, "restore");
        let r = a.run(&[ac.as_slice(), &["--confirm", &token]].concat(), 1);
        let next = r["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["threadId"] == t)
            .unwrap()["targetThreadId"]
            .clone();
        assert_ne!(next, t);
        a.confirm(&ac, "original");
        next
    } else {
        t.clone()
    };
    let (m, old, p, id, other, n, np, nt, cmd) = if reverse {
        (&b, &y, &bp, &bt, &bu, &a, &ap, &t, ac)
    } else {
        (&a, &x, &ap, &current, &u, &b, &bp, &bt, bc)
    };
    let read = |m: &Machine, id: &Value| {
        rpc(
            &mut m.start(),
            81,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        )["thread"]
            .clone()
    };
    let before = read(m, other);
    assert_eq!(before["projectId"], *p);
    let nested = m.root.join("nested");
    assert_eq!(read(m, id)["cwd"], json!(nested));
    let mut s = m.start();
    let new = rpc(
        &mut s,
        22,
        "project/create",
        json!({"name":"nested","roots":[{"path":nested}],"idempotencyKey":Uuid::new_v4()}),
    )["project"]["id"]
        .clone();
    let bound = m.confirm(
        &["project", "bind", text(&new), nested.to_str().unwrap()],
        "bind",
    );
    let dest = text(&bound["data"]["syncId"]);
    rpc(
        &mut s,
        24,
        "thread/metadata/update",
        json!({"threadId":id,"projectId":new}),
    );
    if sibling {
        rpc(
            &mut s,
            27,
            "thread/metadata/update",
            json!({"threadId":other,"projectId":new}),
        );
    }
    drop(s);
    append(n, np, nt, "REMOTE_ONE");
    let second = if partial_case {
        "another turn ".repeat(350)
    } else {
        "REMOTE_TWO".into()
    };
    if multi {
        append(n, np, &bu, &second);
    }
    n.confirm(&cmd, "original");
    if case == "unrelated" {
        let mut other_host = n.start();
        let (unrelated, extra, path) = scope::bind(n, &mut other_host, 92);
        let extra_id = scope::add(&mut other_host, 94, &path, &unrelated);
        drop(other_host);
        n.confirm(
            &["backup", "--project", &extra, "--redaction", "original"],
            "original",
        );
        assert_eq!(read(n, &extra_id)["projectId"], unrelated);
    }
    let peer = list(n);
    let pair = [
        "sync",
        "--project",
        old,
        "--project",
        dest,
        "--from",
        text(&peer["device"]),
    ];
    if matches!(case, "published" | "later") {
        m.confirm(&["setup", "--revoke-device", text(&peer["device"])], "save");
        let saved = m.confirm(&pair[..5], "original");
        assert_eq!(saved["data"]["moves"][0]["threadId"], t);
        if case == "later" {
            let mut h = m.start();
            let (project, extra, path) = scope::bind(m, &mut h, 90);
            let other_id = scope::add(&mut h, 94, &path, &project);
            drop(h);
            m.confirm(
                &["backup", "--project", &extra, "--redaction", "original"],
                "original",
            );
            assert_eq!(read(m, &other_id)["projectId"], project);
        }
        allow(m, n);
        m.confirm(&["init", "--project", old], "initialize");
    }
    let choice = if case == "unrelated" {
        format!("initialize:{}", cmd[2])
    } else {
        "initialize".into()
    };
    m.confirm(&["init", "--project", dest], &choice);
    if matches!(case, "fork" | "rewrite") {
        if case == "rewrite" {
            let turn = read(m, id)["turns"][0]["id"].clone();
            let mut s = m.start();
            rpc(
                &mut s,
                40,
                "thread/resume",
                json!({"threadId":id,"cwd":nested,"projectId":new}),
            );
            rpc(
                &mut s,
                41,
                "thread/revert",
                json!({"threadId":id,"beforeTurnId":turn}),
            );
            drop(s);
            assert_eq!(read(m, id)["turns"], json!([]));
        }
        append(m, &new, id, "LOCAL_FORK");
        let changed = read(m, id);
        assert_eq!(
            changed["turns"].as_array().unwrap().len(),
            if case == "rewrite" { 1 } else { 2 }
        );
        let state = files_for_intent(&m.home);
        let r = m.run(&pair, 1);
        assert!(r.get("confirmations").is_none());
        assert!(state == files_for_intent(&m.home));
        return;
    }

    let mappings = || {
        fs::read_dir(config(m))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_file())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("roots-")
            })
            .map(|p| (p.clone(), fs::read(p).unwrap()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let original_maps = mappings();
    if reverse {
        assert!(!original_maps.is_empty());
    }
    let prior = files_for_intent(&m.home);
    if !reverse && matches!(case, "append" | "two") {
        let store = files(&m.store);
        let original = read(m, id);
        let report = crate::candidates::unattended(m, &pair);
        let items = report["data"]["pending"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["decision"], "deferred");
        if multi {
            assert_eq!(items[0]["subject"], "restoreProjects");
            assert!(items[0].get("threadId").is_none());
            assert_eq!(report["results"].as_array().unwrap().len(), 2);
        } else {
            assert_eq!(items[0]["subject"], "restore");
            assert_eq!(items[0]["threadId"], t);
            assert_eq!(report["results"][0]["threadId"], t);
        }
        assert!(report["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["prepared"] != true && row["targetThreadId"].is_null()));
        assert!(prior == files_for_intent(&m.home));
        assert!(store == files(&m.store));
        assert!(original_maps == mappings());
        let after = read(m, id);
        for key in ["id", "projectId", "cwd", "turns"] {
            assert!(original[key] == after[key], "{key}");
        }
    }
    let q = m.run(&pair, 1);
    if multi {
        assert_eq!(q["results"].as_array().unwrap().len(), 2);
        let apply = |plan: &Value, code| {
            let token = answer(plan, 0, "restore");
            m.run(&[pair.as_slice(), &["--confirm", &token]].concat(), code)
        };
        let find = |r: &Value, id: &Value| {
            r["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["threadId"] == *id)
                .unwrap()["targetThreadId"]
                .clone()
        };
        let r = if partial_case {
            let budget = config(m).join("context-budget.json");
            let saved = fs::read(&budget).unwrap();
            let mut limit: Value = serde_json::from_slice(&saved).unwrap();
            limit["reserve"] = json!(998000);
            fs::write(&budget, limit.to_string()).unwrap();
            let partial = apply(&q, 1);
            let done = find(&partial, &t);
            assert!(done.is_string() && find(&partial, &u).is_null());
            assert_eq!(read(m, &done)["projectId"], new);
            let intermediate = files_for_intent(&m.home);
            fs::write(&budget, saved).unwrap();
            assert_ne!(apply(&q, 1)["success"], true);
            assert!(intermediate == files_for_intent(&m.home));
            if case.starts_with("republish") {
                let old_plan = m.run(&pair, 1);
                if case == "republish_changed" {
                    append(n, np, nt, "CHANGED");
                } else {
                    let mut host = n.start();
                    scope::add(&mut host, 101, &n.root, np);
                }
                n.confirm(&cmd, "original");
                assert_ne!(apply(&old_plan, 1)["success"], true);
                assert!(intermediate == files_for_intent(&m.home));
                if case == "republish_changed" {
                    assert!(m.run(&pair, 1).get("confirmations").is_none());
                    assert!(intermediate == files_for_intent(&m.home));
                    return;
                }
            }
            let retry = m.run(&pair, 1);
            assert_eq!(find(&retry, &t), done);
            let completed = apply(&retry, 0);
            assert_eq!(find(&completed, &t), done);
            let now = files_for_intent(&m.home);
            assert!(intermediate.iter().all(|(p, b)| now.get(p) == Some(b)));
            completed
        } else {
            apply(&q, 0)
        };
        let state = files_for_intent(&m.home);
        let created = state
            .keys()
            .filter(|p| p.extension().is_some_and(|e| e == "created") && !prior.contains_key(*p))
            .collect::<Vec<_>>();
        assert_eq!(created.len(), 2);
        let repeated = m.run(&pair, 0);
        assert_ne!(find(&r, &t), find(&r, &u));
        for (logical, extra) in [(&t, "REMOTE_ONE"), (&u, second.as_str())] {
            let next = find(&r, logical);
            assert_eq!(find(&repeated, logical), next);
            let path = created
                .iter()
                .find(|p| serde_json::from_slice::<Value>(&state[**p]).unwrap() == next)
                .unwrap();
            let ready: Value =
                serde_json::from_slice(&state[&path.with_extension("ready")]).unwrap();
            assert_eq!(ready[0]["association"][4], *logical);
            assert_eq!(ready[0]["association"][1]["project"]["nativeProject"], new);
            assert_eq!(ready[0]["turnHashes"].as_array().unwrap().len(), 2);
            assert_eq!(ready[1], next);
            assert!(state.contains_key(&path.with_extension("handed")));
            let thread = read(m, &next);
            assert_eq!(thread["projectId"], new);
            assert_eq!(thread["turns"], json!([]));
            let req = append(m, &new, &next, "PROBE");
            let user = req["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| v["role"] == "user")
                .map(|v| text(&v["content"][0]["text"]))
                .collect::<Vec<_>>();
            assert!(user.ends_with(&["SCOPE_TEST", extra, "PROBE"]));
            assert_eq!(user.iter().filter(|v| **v == extra).count(), 1);
        }
        let resumed = m.run(&pair, 0);
        for id in [&t, &u] {
            assert_eq!(find(&resumed, id), find(&r, id));
        }
        assert!(state == files_for_intent(&m.home));
        assert!(mappings() == original_maps);
        let unknown = created
            .iter()
            .find(|p| serde_json::from_slice::<Value>(&state[**p]).unwrap() == find(&r, &t))
            .unwrap();
        for ext in ["handed", "ready"] {
            fs::remove_file(unknown.with_extension(ext)).unwrap();
        }
        let uncertain = files_for_intent(&m.home);
        let refused = m.run(&pair, 1);
        assert!(refused.get("confirmations").is_none());
        assert_ne!(apply(&q, 1)["success"], true);
        assert!(uncertain == files_for_intent(&m.home));
        return;
    }
    assert_eq!(q["data"]["targetProject"], new);
    let token = answer(&q, 0, "restore");
    if reverse {
        for (step, project) in [(60, p), (61, &new)] {
            rpc(
                &mut m.start(),
                step,
                "thread/metadata/update",
                json!({"threadId":id,"projectId":project}),
            );
            if step == 60 {
                let stale = m.run(&[pair.as_slice(), &["--confirm", &token]].concat(), 1);
                assert_ne!(stale["success"], true);
                assert!(prior == files_for_intent(&m.home));
            }
        }
    }
    if case == "changed_retired" {
        append(&a, &ap, &t, "RETIRED_EDIT");
        let denied = m.run(&[pair.as_slice(), &["--confirm", &token]].concat(), 1);
        assert_ne!(denied["success"], true);
        assert!(prior == files_for_intent(&m.home));
        assert!(m.run(&pair, 1).get("confirmations").is_none());
        return;
    }
    let r = m.run(&[pair.as_slice(), &["--confirm", &token]].concat(), 0);
    let row = &r["results"][0];
    assert_eq!(row["threadId"], t);
    let successor = &row["targetThreadId"];
    assert_ne!(successor, id);
    let state = files_for_intent(&m.home);

    let created = state
        .iter()
        .filter(|(p, _)| p.extension().is_some_and(|e| e == "created") && !prior.contains_key(*p))
        .collect::<Vec<_>>();
    assert_eq!(created.len(), 1);
    let path = created[0].0;
    let load =
        |ext: &str| serde_json::from_slice::<Value>(&state[&path.with_extension(ext)]).unwrap();
    let intent = load("");
    assert_eq!(intent["association"][4], t);
    assert_eq!(intent["association"][1]["project"]["nativeProject"], new);
    assert_eq!(
        intent["turnHashes"].as_array().unwrap().len(),
        if retired { 3 } else { 2 }
    );
    assert_eq!(load("ready"), json!([intent, successor]));
    assert!(load("handed").is_string());
    if case != "continue" {
        let again = m.run(&pair, 0);
        assert_eq!(again["results"][0]["reused"], true);
        assert!(original_maps == mappings());
        assert_eq!(again["results"][0]["targetThreadId"], *successor);
        assert!(state == files_for_intent(&m.home));
    }
    let next = read(m, successor);
    assert_eq!(next["projectId"], new);
    assert_eq!(next["cwd"], json!(nested));
    assert_eq!(next["turns"], json!([]));
    assert_eq!(read(m, id)["projectId"], new);
    let after = read(m, other);
    assert_eq!(
        after["projectId"],
        if sibling { new.clone() } else { p.clone() }
    );
    assert_eq!(after["turns"], before["turns"]);
    let request = append(m, &new, successor, "PROBE");
    let users = request["input"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["role"] == "user")
        .map(|i| text(&i["content"][0]["text"]))
        .collect::<Vec<_>>();
    let expected = if retired {
        vec!["SCOPE_TEST", "PRIOR", "REMOTE_ONE", "PROBE"]
    } else {
        vec!["SCOPE_TEST", "REMOTE_ONE", "PROBE"]
    };
    assert!(users.ends_with(&expected));
    assert_eq!(users.iter().filter(|v| **v == "REMOTE_ONE").count(), 1);

    let common = common_rows(m);
    let shared = files(&a.store);
    let synced = m.run(&pair, 0);
    assert_eq!(synced["data"]["localTurns"], 1);
    assert_eq!(synced["data"]["published"], false);
    assert!(shared == files(&a.store));
    assert!(common == common_rows(m));
    assert!(original_maps == mappings());
    assert_eq!(synced["results"][0]["threadId"], t);
    assert_eq!(synced["results"][0]["targetThreadId"], *successor);
    assert_eq!(synced["data"]["baselineAdvanced"], false);
    assert!(state == files_for_intent(&m.home));
    let continued = read(m, successor);
    assert_eq!(continued["projectId"], new);
    assert_eq!(continued["turns"].as_array().unwrap().len(), 1);
    let next = append(m, &new, successor, "READBACK");
    let messages = next["input"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["role"] == "user")
        .map(|v| text(&v["content"][0]["text"]))
        .collect::<Vec<_>>();
    let mut expected = expected;
    expected.push("READBACK");
    assert!(messages.ends_with(&expected));
    for msg in &expected {
        assert_eq!(messages.iter().filter(|v| *v == msg).count(), 1);
    }
    if retired {
        assert_eq!(read(m, &t)["projectId"], ap);
    }
}
