use super::*;
// BND-01..03. Same expectations on macOS, Linux and Windows with a working shell sandbox.
#[test]
#[ignore = "LA03_CODEX 0.180.0 and sandbox required"]
fn root_mapping() {
    let tmp = Temp(rpc_temp());
    let (a, mut src, _, _) = Machine::new(&tmp.0.join("a"));
    let (b, mut dst, _, _) = Machine::new(&tmp.0.join("b"));
    let outer = a.home.parent().unwrap().join("outer");
    let inner = outer.join("inner");
    let original = inner.join("leaf");
    let left = b.home.parent().unwrap().join("left");
    let right = b.home.parent().unwrap().join("right");
    let expected = right.join("leaf");
    for p in [&original, &left.join("inner").join("leaf"), &right] {
        private_dir(p)
    }
    let create = |server: &mut StdioServer, roots: Vec<&Path>| {
        rpc(server,20,"project/create",json!({"name":"fixture","roots":roots.iter().map(|p|json!({"path":p})).collect::<Vec<_>>(),"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone()
    };
    let ap = create(&mut src, vec![&inner, &outer]);
    let bp = create(&mut dst, vec![&right, &left]);
    let x = outer.to_str().unwrap();
    let y = inner.to_str().unwrap();
    let l = left.to_str().unwrap();
    let r = right.to_str().unwrap();
    let sync = a.confirm(&["project", "bind", text(&ap), x, y], "bind")["data"]["syncId"].clone();
    let bind = ["project", "bind", text(&bp), "--map", y, r, "--map", x, l];
    let before = b.run(&["setup"], 0)["data"]["bindings"].clone();
    let pending = answer(&b.run(&bind, 1), 0, "bind");
    let lost = tmp.0.join("lost");
    fs::rename(&right, &lost).unwrap();
    b.run(&[&bind[..], &["--confirm", &pending]].concat(), 1);
    assert!(!right.exists());
    assert_eq!(b.run(&["setup"], 0)["data"]["bindings"], before);
    fs::rename(&lost, &right).unwrap();
    let bsync = b.confirm(&bind, "bind")["data"]["syncId"].clone();
    let again = b.run(
        &["project", "bind", text(&bp), "--map", x, l, "--map", y, r],
        0,
    );
    assert_eq!(again["data"]["mappings"][x], l);
    assert_eq!(again["data"]["mappings"][y], r);
    let endpoint = responder();
    let id=rpc(&mut src,21,"thread/start",json!({"cwd":original,"projectId":ap,"runtimeWorkspaceRoots":[outer,inner],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut src, 22, &id, "BND_SOURCE");
    let ordinary = outer.join("ordinary");
    private_dir(&ordinary);
    let mut others = vec![];
    for (index, path) in [&outer, &ordinary].into_iter().enumerate() {
        let n = 40 + index as u64 * 2;
        let source=rpc(&mut src,n,"thread/start",json!({"cwd":path,"projectId":ap,"runtimeWorkspaceRoots":[outer,inner],"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
        turn(&mut src, n + 1, &source, "BND_OTHER");
        others.push(source)
    }
    let snap =
        a.confirm(&["backup", "--project", text(&sync)], "mask")["data"]["snapshotId"].clone();
    let original_snap = a.confirm(
        &[
            "backup",
            "--project",
            text(&sync),
            "--redaction",
            "original",
        ],
        "original",
    )["data"]["snapshotId"]
        .clone();
    let out = tmp.0.join("exports");
    private_dir(&out);
    let file = out.join("one.bin");
    let name = file.to_str().unwrap();
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&id),
            "--snapshot",
            text(&original_snap),
            "--output",
            name,
            "--redaction",
            "original",
        ],
        "original",
    );
    a.confirm(
        &[
            "backup",
            "--project",
            text(&sync),
            "--offline-read",
            "grant",
        ],
        "grant",
    );
    let archive = files(&a.store);
    drop(src);
    drop(dst);
    let base = [
        "restore",
        "--replica",
        a.store.to_str().unwrap(),
        "--thread",
        text(&id),
        "--snapshot",
        text(&snap),
    ];
    let map = ["--map", text(&sync), y, r, "--map", text(&sync), x, l];
    let args = [&base[..], &map].concat();
    let setup = b.run(&["setup"], 0);
    let state = || target_state(&b, text(&setup["data"]["repository"]));
    let baseline = state();
    b.run(&base, 1);
    assert!(b.run(&[&base[..], &map[4..]].concat(), 1)["confirmations"].is_null());
    assert!(b.run(&args, 1)["confirmations"].is_null());
    assert!(!expected.exists());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&left, &expected).unwrap();
        assert!(b.run(&args, 1)["confirmations"].is_null());
        fs::remove_file(&expected).unwrap();
    }
    assert!(baseline == state() && files_for_intent(&b.home).is_empty());
    private_dir(&expected);
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["cwd"], json!(expected));
    assert_eq!(q["data"]["mappings"][x], l);
    assert_eq!(q["data"]["mappings"][y], r);
    let permit = answer(&q, 0, "restore");
    fs::rename(&left, &lost).unwrap();
    b.run(&[&args[..], &["--confirm", &permit]].concat(), 1);
    assert!(!left.exists());
    fs::rename(&lost, &left).unwrap();
    assert!(baseline == state() && files_for_intent(&b.home).is_empty());
    let read = a.run(&["thread", "read", text(&id), "--snapshot", text(&snap)], 0);
    assert!(read.to_string().contains("BND_SOURCE"));
    let (tx, rx) = std::sync::mpsc::channel();
    let url = command_fixture(
        true,
        Some(tx),
        if cfg!(windows) {
            "Copy-Item probe.txt actual.txt; Get-Content actual.txt"
        } else {
            "/bin/cp probe.txt actual.txt && /bin/cat actual.txt"
        },
    );
    fs::write(b.host.join("config.toml"), format!("approval_policy = \"never\"\nsandbox_mode = \"workspace-write\"\nmodel = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n{SHELL_BACKEND}")).unwrap();
    let granted = answer(&q, 1, "grant");
    let restored = b.run(
        &[&args[..], &["--confirm", &permit, "--confirm", &granted]].concat(),
        0,
    );
    let target = &restored["data"]["targetThreadId"];
    let retry = b.confirm(&base, "restore");
    assert_eq!(retry["data"]["targetThreadId"], *target);
    fs::write(expected.join("probe.txt"), "BND_ACTUAL_LEAF").unwrap();
    let mut restarted = b.start();
    let resumed = rpc(
        &mut restarted,
        23,
        "thread/resume",
        json!({"threadId":target}),
    );
    assert_eq!(resumed["thread"]["cwd"], json!(expected));
    assert_eq!(resumed["runtimeWorkspaceRoots"], json!([left, right]));
    // Supply an explicit sandbox override for this synthetic turn only.
    rpc(
        &mut restarted,
        24,
        "turn/start",
        json!({"threadId":target,"input":[{"type":"text","text":"BND_RETURN"}],"sandboxPolicy":{"type":"workspaceWrite","writableRoots":[right],"networkAccess":false,"excludeTmpdirEnvVar":true,"excludeSlashTmp":true}}),
    );
    loop {
        let frame = restarted.receive().unwrap();
        if frame["method"] == "turn/completed" && frame["params"]["threadId"] == *target {
            assert_eq!(frame["params"]["turn"]["status"], "completed");
            break;
        }
    }
    let seen = rx.try_iter().map(|v| v.to_string()).collect::<String>();
    assert_eq!(
        fs::read_to_string(expected.join("actual.txt")).unwrap(),
        "BND_ACTUAL_LEAF"
    );
    for wrong in [&left, &right, &left.join("inner").join("leaf")] {
        assert!(!wrong.join("actual.txt").exists())
    }
    assert!(seen.contains("BND_ACTUAL_LEAF") && seen.contains("BND_SOURCE"));
    drop(restarted);
    let backup = [
        "backup",
        "--project",
        text(&bsync),
        "--redaction",
        "original",
    ];
    let uploaded = b.confirm(&backup, "original");
    assert!(uploaded["data"]["snapshotId"].is_string());
    let read = rpc(
        &mut b.start(),
        25,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(read["thread"]["cwd"], json!(expected));
    assert!(read["thread"]["turns"].to_string().contains("BND_RETURN"));
    assert!(archive == files(&a.store));
    let again = b.run(&backup, 0);
    assert_eq!(again["data"]["snapshotId"], uploaded["data"]["snapshotId"]);
    let archived = |store: &Path, snapshot: &Value, thread: &Value| {
        files(store)
            .values()
            .filter_map(|v| serde_json::from_slice::<Value>(v).ok())
            .find(|m| m["snapshot"] == *snapshot && m["members"].is_array())
            .unwrap()["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["thread"] == *thread)
            .unwrap()["original"]["cwd"]
            .clone()
    };
    assert_eq!(archived(&a.store, &snap, &id), json!(original));
    assert_eq!(
        archived(&b.store, &uploaded["data"]["snapshotId"], target),
        json!(expected)
    );
    let (c, mut host, _, _) = Machine::new(&tmp.0.join("third"));
    let first = tmp.0.join("first");
    let second = tmp.0.join("second");
    private_dir(&first.join("ordinary"));
    private_dir(&second.join("leaf"));
    let cp = create(&mut host, vec![&first, &second]);
    drop(host);
    c.configure(&a.store);
    let one = first.to_str().unwrap();
    let two = second.to_str().unwrap();
    c.confirm(&["project", "bind", text(&cp), two, one], "bind");
    let request = [
        "restore",
        "--project",
        text(&sync),
        "--map",
        text(&sync),
        x,
        one,
        "--map",
        text(&sync),
        y,
        two,
    ];
    let project = c.confirm(&request, "restore");
    let restarted = c.confirm(&request[..3], "restore");
    let find = |report: &Value, source: &Value| {
        report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["threadId"] == *source)
            .unwrap()
            .clone()
    };
    for (source, path) in [
        (&id, second.join("leaf")),
        (&others[0], first.clone()),
        (&others[1], first.join("ordinary")),
    ] {
        let row = find(&project, source);
        assert_eq!(row["prepared"], true);
        let retry = find(&restarted, source);
        assert_eq!(retry["targetThreadId"], row["targetThreadId"]);
        assert_eq!(retry["preview"]["cwd"], json!(path));
        let resumed = rpc(
            &mut c.start(),
            62,
            "thread/resume",
            json!({"threadId":row["targetThreadId"]}),
        );
        assert_eq!(resumed["thread"]["cwd"], json!(path));
        assert_eq!(resumed["runtimeWorkspaceRoots"], json!([first, second]));
    }
    let (d, mut host, _, _) = Machine::new(&tmp.0.join("fourth"));
    let dp = create(&mut host, vec![&first, &second]);
    drop(host);
    d.confirm(&["project", "bind", text(&dp), one, two], "bind");
    let pack = [
        "restore",
        "--source",
        name,
        "--map",
        text(&sync),
        x,
        one,
        "--map",
        text(&sync),
        y,
        two,
    ];
    assert!(d.run(&pack[..3], 1)["confirmations"].is_null());
    assert!(d.run(&pack[..7], 1)["confirmations"].is_null());
    let initial = d.confirm(&pack, "restore");
    let retry = d.confirm(&pack[..3], "restore");
    assert_eq!(
        retry["data"]["targetThreadId"],
        initial["data"]["targetThreadId"]
    );
    assert_eq!(retry["data"]["reused"], true);
    assert_eq!(retry["data"]["cwd"], json!(second.join("leaf")));
    assert_eq!(
        retry["data"]["previousMappings"],
        initial["data"]["mappings"]
    );
    assert!(archive == files(&a.store));
    let old = rpc(
        &mut a.start(),
        26,
        "thread/read",
        json!({"threadId":id,"includeTurns":false}),
    );
    assert_eq!(old["thread"]["cwd"], json!(original));
}

// BND-01-01, BND-01-03 and BND-02-01..03. All three platforms require local Git.
#[test]
#[ignore = "LA03_CODEX 0.180.0, git"]
fn root_mapping_clones() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, _, _) = Machine::new(&tmp.0);
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .args(args)
            .current_dir(&tmp.0)
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap())
            .env("HOME", &m.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap()
            .status
            .success())
    };
    git(&["init", "--bare", "origin"]);
    let mut projects = vec![];
    for i in 0..3 {
        let name = format!("p{i}/same");
        git(&["clone", "origin", &name]);
        let root = tmp.0.join(format!("p{i}")).join("same");
        let extra = tmp.0.join(format!("extra{i}"));
        let spare = tmp.0.join(format!("spare{i}"));
        private_dir(&spare);
        private_dir(&extra);
        let id=rpc(&mut s,31+i,"project/create",json!({"name":"same","roots":[{"path":extra},{"path":root},{"path":spare}],"idempotencyKey":Uuid::new_v4()}))["project"]["id"].clone();
        projects.push((id, root, extra, spare));
    }
    let mut ids = std::collections::HashSet::new();
    let mut saved = vec![];
    for (id, root, extra, spare) in &projects {
        let x = root.to_str().unwrap();
        let y = extra.to_str().unwrap();
        let bind = [
            "project",
            "bind",
            text(id),
            "--map",
            "/src",
            x,
            "--map",
            "/web",
            y,
        ];
        let before = m.run(&["setup"], 0)["data"]["bindings"].clone();
        m.run(&[&bind[..], &["--non-interactive"]].concat(), 1);
        assert_eq!(before, m.run(&["setup"], 0)["data"]["bindings"]);
        m.confirm(
            &["project", "bind", text(id), x, y, spare.to_str().unwrap()],
            "bind",
        );
        let row = m.confirm(&bind, "bind")["data"].clone();
        assert!(ids.insert(row["syncId"].clone()));
        saved.push(row);
    }
    let reload = |i: usize| {
        let (id, x, y, z) = &projects[i];
        m.run(
            &[
                "project",
                "bind",
                text(id),
                y.to_str().unwrap(),
                x.to_str().unwrap(),
                z.to_str().unwrap(),
            ],
            0,
        )["data"]
            .clone()
    };
    let (id, x, y, z) = &projects[0];
    let rebind = [
        "project",
        "bind",
        text(id),
        "--map",
        "/src",
        z.to_str().unwrap(),
    ];
    let q = m.run(&rebind, 1);
    let question = text(&q["confirmations"][0]["question"]);
    assert!(question.contains("same") && question.contains("spare0"));
    assert_eq!(reload(0), saved[0]);
    let q = m.run(&rebind, 1);
    let cancel = answer(&q, 0, "cancel");
    m.run(&[&rebind[..], &["--confirm", &cancel]].concat(), 1);
    assert_eq!(reload(0), saved[0]);
    m.confirm(&rebind, "bind");
    let mut updated = saved[0].clone();
    updated["mappings"]["/src"] = json!(z);
    assert_eq!(reload(0), updated);
    let gone = tmp.0.join("gone");
    fs::rename(x, &gone).unwrap();
    let snapshot = files(&m.store);
    m.run(
        &[
            "backup",
            "--project",
            text(&updated["syncId"]),
            "--non-interactive",
        ],
        1,
    );
    assert!(!x.exists() && files(&m.store) == snapshot);
    assert_eq!(reload(1), saved[1]);
    assert_eq!(reload(2), saved[2]);
    fs::rename(gone, x).unwrap();
    assert_eq!(reload(0), updated);
    let offline = Command::new(binary())
        .env_clear()
        .env("HOME", &m.home)
        .env("CODEX_HOME", &m.host)
        .env("PATH", "")
        .current_dir(&m.home)
        .args([
            "project",
            "bind",
            text(id),
            x.to_str().unwrap(),
            y.to_str().unwrap(),
            z.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(offline.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&offline.stdout).contains("无法核验项目"));
    assert_eq!(reload(0), updated);
    let absent = Uuid::new_v4().to_string();
    let err = m.run(&["project", "bind", &absent, y.to_str().unwrap()], 1);
    assert!(err.to_string().contains("绑定失效"));
}

// BND-02-01 / BND-03-01: all platforms must report the mapped root, even when
// the destination project has another authorized root sorting before it.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn root_mapping_nonfirst() {
    let tmp = Temp(rpc_temp());
    let (a, mut src, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, mut dst, _, _) = Machine::new(&tmp.0.join("b"));
    let left = tmp.0.join("left");
    let right = tmp.0.join("right");
    let expected = right.join("nested");
    private_dir(&left.join("nested"));
    private_dir(&expected);
    let dest = rpc(
        &mut dst,
        2,
        "project/create",
        json!({
            "name":"fixture","roots":[{"path":right},{"path":left}],"idempotencyKey":Uuid::new_v4()
        }),
    )["project"]["id"]
        .clone();
    drop(dst);
    let id=rpc(&mut src,2,"thread/start",json!({
        "projectId":project,"cwd":a.root.join("nested"),"modelProvider":"fixture",
        "config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}
    }))["thread"]["id"].clone();
    turn(&mut src, 3, &id, "NONFIRST");
    a.confirm(&["backup", "--project", &sync], "mask");
    drop(src);
    b.configure(&a.store);
    let source = a.root.to_str().unwrap();
    let to = right.to_str().unwrap();
    b.confirm(
        &["project", "bind", text(&dest), to, left.to_str().unwrap()],
        "bind",
    );
    b.confirm(
        &["project", "bind", text(&dest), "--map", source, to],
        "bind",
    );
    let before = files(&a.store);
    let request = ["restore", "--project", &sync, "--map", &sync, source, to];
    let execute = |args: &[&str]| {
        let preview = b.run(&[args, &["--dry-run"]].concat(), 0);
        let q = b.run(args, 1);
        for report in [&preview, &q] {
            let data = &report["data"];
            assert_eq!(data["targetProject"], dest);
            assert_eq!(data["targetRoots"], json!([left, right]));
            assert_eq!(data["mappings"][source], json!(right));
            assert_eq!(
                data["targetRoot"], data["mappings"][source],
                "single source must select the mapped root"
            );
            assert_eq!(report["results"][0]["preview"]["cwd"], json!(expected));
        }
        let result = b.run(
            &[args, &["--confirm", &answer(&q, 0, "restore")]].concat(),
            0,
        );
        let row = &result["results"][0];
        assert_eq!(row["prepared"], true);
        assert_eq!(row["reused"], args.len() == 3);
        row["targetThreadId"].clone()
    };
    let target = execute(&request);
    let read = rpc(
        &mut b.start(),
        5,
        "thread/read",
        json!({"threadId":target,"includeTurns":false}),
    );
    assert_eq!(read["thread"]["cwd"], json!(expected));
    assert_eq!(execute(&request[..3]), target);
    let resumed = rpc(
        &mut b.start(),
        6,
        "thread/resume",
        json!({"threadId":target}),
    );
    assert_eq!(resumed["thread"]["projectId"], dest);
    assert_eq!(resumed["thread"]["cwd"], json!(expected));
    assert_eq!(resumed["runtimeWorkspaceRoots"], json!([left, right]));
    assert!(before == files(&a.store));
}
