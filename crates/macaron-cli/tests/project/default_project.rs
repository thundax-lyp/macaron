use super::*;

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn default_binding_and_restore_set() {
    let tmp = temp();
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("source"));
    let free = add(&mut s, 10, &a.root, &Value::Null);
    let t = add(&mut s, 12, &a.root, &p);
    let saved = a.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &t), std::slice::from_ref(&x));
    assert_eq!(owners(&rows, &free), ["default"]);
    let row = rows.iter().find(|r| r["sync_id"] == "default").unwrap();
    assert_eq!(row["members"][0]["original"]["cwd"], json!(a.root));
    let (b, mut h, target, _) = Machine::new(&tmp.0.join("destination"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (other, _, path) = bind(&b, &mut h, 20);
    drop(h);
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
    let map = format!("default={}", path.display());
    let named = format!("{x}={}", b.root.display());
    let args = [
        "restore",
        "--project",
        &x,
        "--project",
        "default",
        "--map",
        &map,
        "--map",
        &named,
    ];
    let before = files(&a.store);
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["projects"], 2, "{:?}", q["error"]);
    let permit = answer(&q, 0, "restore");
    let invalid = b.run(
        &[
            "restore",
            "--project",
            &x,
            "--map",
            &named,
            "--confirm",
            &permit,
        ],
        1,
    );
    assert_ne!(invalid["success"], true);
    assert!(files_for_intent(&b.home).is_empty());
    let restored = b.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 0);
    let mut imported = Value::Null;
    let mut h = b.start();
    for r in restored["results"].as_array().unwrap() {
        let item = &r["results"][0];
        assert_eq!(item["association"], "verified");
        let read = rpc(
            &mut h,
            21,
            "thread/read",
            json!({"threadId":item["targetThreadId"],"includeTurns":false}),
        );
        let is_default = item["threadId"] == free;
        if is_default {
            imported = item["targetThreadId"].clone();
        }
        assert_eq!(
            &read["thread"]["projectId"],
            if is_default { &other } else { &target }
        );
        assert_eq!(
            read["thread"]["cwd"],
            json!(if is_default { &path } else { &b.root })
        );
    }
    drop(h);
    let retry = b.confirm(&["restore", "--project", "default"], "restore");
    assert_eq!(retry["results"][0]["reused"], true);
    assert_eq!(retry["results"][0]["threadId"], free);
    assert_eq!(retry["results"][0]["targetThreadId"], imported);
    let mut h = b.start();
    rpc(
        &mut h,
        31,
        "thread/resume",
        json!({"threadId":imported,"projectId":other,"cwd":path,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut h, 32, &imported, "FOLLOW_UP");
    drop(h);
    let mut h = b.start();
    let r = rpc(
        &mut h,
        33,
        "thread/read",
        json!({"threadId":imported,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["id"], imported);
    assert_eq!(r["thread"]["cwd"], json!(path));
    assert_eq!(r["thread"]["projectId"], other);
    assert!(r["thread"]["turns"].to_string().contains("FOLLOW_UP"));
    assert_eq!(rows, manifests(&a, &saved));
    assert_eq!(before, files(&a.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn default_package_refused() {
    let tmp = temp();
    let (m, mut s, initial, _) = Machine::new(&tmp.0);
    add(&mut s, 2, &m.root, &initial);
    let (p, y, root) = bind(&m, &mut s, 5);
    let t = add(&mut s, 6, &root, &p);
    let free = add(&mut s, 8, &root, &Value::Null);
    let saved = m.confirm(&["backup", "--redaction", "original"], "original");
    let rows = manifests(&m, &saved);
    assert_eq!(owners(&rows, &t), [y]);
    assert_eq!(owners(&rows, &free), ["default"]);
    let snap = &rows.iter().find(|r| r["sync_id"] == "default").unwrap()["snapshot"];
    let output = tmp.0.join("default.bin");
    let before = files(&m.store);
    fn settings(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut out = std::collections::BTreeMap::new();
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                out.extend(settings(&p));
            } else {
                out.insert(p.clone(), fs::read(p).unwrap());
            }
        }
        out
    }
    let config = m.home.join(".macaron");
    let state = settings(&config);
    for id in [&free, &t] {
        let r = m.run(
            &[
                "backup",
                "--thread",
                text(id),
                "--snapshot",
                text(snap),
                "--output",
                output.to_str().unwrap(),
                "--redaction",
                "original",
            ],
            1,
        );
        assert!(text(&r["error"]).contains("独立包不可用"));
        assert!(r.get("confirmations").is_none());
        assert!(!output.exists());
        assert_eq!(before, files(&m.store));
        assert!(state == settings(&config));
    }
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn multi_root_and_default() {
    let tmp = temp();
    let (a, mut s, _, _) = Machine::new(&tmp.0.join("src"));
    let create = |m: &Machine, h: &mut StdioServer| {
        let paths = ["left", "right"].map(|p| m.home.join(p));
        for p in &paths {
            private_dir(p);
        }
        let [l, r] = &paths;
        let id=rpc(h,20,"project/create",json!({"name":"Default","roots":[{"path":r},{"path":l}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone();
        let bound = m.confirm(
            &[
                "project",
                "bind",
                text(&id),
                l.to_str().unwrap(),
                r.to_str().unwrap(),
            ],
            "bind",
        );
        (id, text(&bound["data"]["syncId"]).to_owned(), paths)
    };
    let (p, x, [l, r]) = create(&a, &mut s);
    let t=rpc(&mut s,21,"thread/start",json!({"cwd":r,"projectId":p,"runtimeWorkspaceRoots":[l,r],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 22, &t, "BOTH_ROOTS");
    let free = add(&mut s, 24, &a.root, &Value::Null);
    let args = [
        "backup",
        "--project",
        &x,
        "--project",
        "default",
        "--redaction",
        "original",
    ];
    let masked = manifests(&a, &a.confirm(&args[..5], "mask"));
    let saved = a.confirm(&args, "original");
    let rows = manifests(&a, &saved);
    assert_eq!(owners(&rows, &t), [x.as_str()]);
    assert_eq!(owners(&rows, &free), ["default"]);
    assert_eq!(a.run(&args, 0)["data"]["changed"], false);
    for id in [x.as_str(), "default"] {
        a.confirm(
            &["backup", "--project", id, "--offline-read", "grant"],
            "grant",
        );
        a.run(
            &[
                "snapshot",
                "list",
                "--project",
                if id == "default" { &x } else { "default" },
            ],
            1,
        );
        let snap = a.run(&["snapshot", "list", "--project", id], 0);
        assert_eq!(snap["data"]["items"].as_array().unwrap().len(), 1);
        assert_eq!(
            snap["data"]["items"][0]["id"],
            masked.iter().find(|r| r["sync_id"] == id).unwrap()["snapshot"]
        );
        let list = a.run(
            &[
                "thread",
                "list",
                "--project",
                id,
                "--snapshot",
                text(&snap["data"]["items"][0]["id"]),
            ],
            0,
        );
        assert_eq!(
            &list["data"]["items"][0]["threadId"],
            if id == "default" { &free } else { &t }
        );
        a.confirm(
            &["backup", "--project", id, "--offline-read", "revoke"],
            "revoke",
        );
        a.run(&["snapshot", "list", "--project", id], 1);
    }
    let (b, mut h, target, _) = Machine::new(&tmp.0.join("dst"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let (other, _, [left, right]) = create(&b, &mut h);
    drop(h);
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
    let map = format!("default={}", b.root.display());
    let args = [
        "restore",
        "--project",
        &x,
        "--project",
        "default",
        "--map",
        &map,
        "--map",
        &x,
        l.to_str().unwrap(),
        left.to_str().unwrap(),
        "--map",
        &x,
        r.to_str().unwrap(),
        right.to_str().unwrap(),
    ];
    let before = files(&a.store);
    let q = b.run(&args, 1);
    let permit = answer(&q, 0, "restore");
    b.run(&[&args[..11], &["--confirm", &permit]].concat(), 1);
    assert!(files_for_intent(&b.home).is_empty());
    let saved = b.run(&[args.as_slice(), &["--confirm", &permit]].concat(), 0);
    let mut h = b.start();
    let results = saved["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    for result in results {
        let item = &result["results"][0];
        let read = rpc(
            &mut h,
            30,
            "thread/read",
            json!({"threadId":item["targetThreadId"],"includeTurns":false}),
        );
        let default = item["threadId"] == free;
        assert_eq!(
            &read["thread"]["projectId"],
            if default { &target } else { &other }
        );
        assert_eq!(
            read["thread"]["cwd"],
            json!(if default { &b.root } else { &right })
        );
    }
    assert!(before == files(&a.store));
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_default() {
    same_device_restore(false);
}

#[test]
#[ignore = "requires official Codex 0.180.0"]
fn same_device_default_project() {
    same_device_restore(true);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn default_trust_retry() {
    let tmp = temp();
    let (a, mut src, named, _) = Machine::new(&tmp.0.join("src"));
    let free = add(&mut src, 10, &a.root, &Value::Null);
    add(&mut src, 12, &a.root, &named);
    drop(src);
    a.confirm(&["backup"], "mask");
    let archive = files(&a.store);
    let (b, mut host, first, _) = Machine::new(&tmp.0.join("dst"));
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&first), b.root.to_str().unwrap()],
        "bind",
    );
    let (second, _, safe) = bind(&b, &mut host, 20);
    drop(host);
    private_dir(&b.root.join(".git"));
    let cfg = || fs::read(b.host.join("config.toml")).unwrap();
    let before = cfg();
    let restore = |path: &Path, code| {
        let map = format!("default={}", path.display());
        let args = ["restore", "--project", "default", "--map", &map];
        let q = b.run(&args, 1);
        b.run(
            &[&args[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
            code,
        )
    };
    let denied = restore(&b.root, 1);
    assert_eq!(denied["results"][0]["prepared"], false);
    assert!(text(&denied["results"][0]["error"]).contains("原生项目信任"));
    assert!(files_for_intent(&b.home).is_empty() && before == cfg());
    let ok = restore(&safe, 0);
    let row = &ok["results"][0];
    assert_eq!(row["threadId"], free);
    let id = &row["targetThreadId"];
    let read = rpc(
        &mut b.start(),
        2,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["projectId"], second);
    assert_eq!(read["thread"]["cwd"], json!(safe));
    let retry = b.confirm(&["restore", "--project", "default"], "restore");
    assert_eq!(retry["results"][0]["targetThreadId"], *id);
    assert!(before == cfg() && files(&a.store) == archive);
}
