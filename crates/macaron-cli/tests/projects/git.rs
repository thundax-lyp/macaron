// macOS, Linux and Windows: identical isolated bare repository and host expectations.
use super::*;
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().trim().into()
}
fn bare() -> (Temp, String) {
    let dir = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("{}.git", Uuid::new_v4())),
    );
    private_dir(&dir.0);
    git(
        &dir.0,
        &["init", "--bare", "--template=", "--initial-branch=main"],
    );
    let url = format!(
        "file:///{}",
        dir.0
            .to_str()
            .unwrap()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    (dir, url)
}
fn setup(url: &str) -> [&str; 7] {
    [
        "setup",
        "--storage",
        "git",
        "--repository",
        url,
        "--encrypted",
        "false",
    ]
}
fn attach(m: &Machine, project: &Value, url: &str) -> String {
    let saved = m.confirm(&setup(url), "save");
    assert_eq!(saved["data"]["storage"], "git");
    assert_eq!(m.run(&["setup"], 0)["data"], saved["data"]);
    let row = m.confirm(
        &["project", "bind", text(project), m.root.to_str().unwrap()],
        "bind",
    );
    text(&row["data"]["syncId"]).into()
}
#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn git_restore() {
    let (repo, url) = bare();
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, _) = Machine::new(&tmp.0.join("source"));
    let sync = attach(&a, &project, &url);
    let dataset = a.run(&["setup"], 0)["data"].clone();
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    let backup = ["backup", "--project", &sync];
    let mut snapshots = vec![];
    for (i, msg) in ["FIRST_RST", "SECOND_RST"].into_iter().enumerate() {
        turn(&mut s, 3 + i as u64, &id, msg);
        let pending = a.run(&backup, 1);
        let token = answer(&pending, 0, "mask");
        let confirmed = [&backup[..], &["--confirm", &token]].concat();
        let r = a.run(&confirmed, 0);
        let again = a.run(&confirmed, 0);
        assert_eq!(again["data"]["snapshotId"], r["data"]["snapshotId"]);
        assert_eq!(again["data"]["changed"], false);
        let snap = text(&r["data"]["snapshotId"]).to_owned();
        assert_eq!(r["data"]["published"], true);
        assert_eq!(
            git(&repo.0, &["rev-list", "--count", "main"]),
            (i + 2).to_string()
        );
        let tree = git(&repo.0, &["ls-tree", "-r", "--name-only", "main"]);
        let prefix = format!("{}/ref-", text(&dataset["device"]));
        let reference = tree.lines().find(|l| l.starts_with(&prefix)).unwrap();
        let remote: Value =
            serde_json::from_str(&git(&repo.0, &["show", &format!("main:{reference}")])).unwrap();
        assert_eq!(remote["version"], i + 1);
        snapshots.push(snap);
    }
    assert_ne!(snapshots[0], snapshots[1]);
    drop(s);
    fs::rename(tmp.0.join("source"), tmp.0.join("disconnected")).unwrap();
    let tip = git(&repo.0, &["rev-parse", "main"]);
    for (i, snap) in snapshots.iter().enumerate() {
        let (b, other, dest, _) = Machine::new(&tmp.0.join(format!("target-{i}")));
        drop(other);
        attach(&b, &dest, &url);
        let joined = b.run(&["setup"], 0)["data"].clone();
        assert_eq!(joined["repository"], dataset["repository"]);
        assert_ne!(joined["device"], dataset["device"]);
        let (tx, rx) = std::sync::mpsc::channel();
        let service = observed_fixture(false, Some(tx));
        fs::write(b.host.join("config.toml"),format!("model_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {service:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(&id),
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        b.run(&args[..5], 1);
        let q = b.run(&args, 1);
        assert_eq!(q["data"]["messages"], (i + 1) * 2);
        let done = b.confirm(&args, "restore");
        let target = &done["data"]["targetThreadId"];
        assert!(target.is_string() && target != &id);
        let mut host = b.start();
        let nested = b.root.join("nested");
        let r = rpc(
            &mut host,
            10,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        assert_eq!(r["thread"]["projectId"], dest);
        assert_eq!(r["thread"]["turns"], json!([]));
        rpc(
            &mut host,
            11,
            "thread/resume",
            json!({"threadId":target,"projectId":dest,"cwd":nested,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":service,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut host, 12, target, "NEW_RST");
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let texts: Vec<_> = request["input"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["content"][0]["text"].as_str())
            .filter(|t| matches!(*t, "FIRST_RST" | "SECOND_RST" | "NEW_RST" | "LA05_CANARY"))
            .collect();
        let mut expected = vec!["FIRST_RST", "LA05_CANARY"];
        if i == 1 {
            expected.extend(["SECOND_RST", "LA05_CANARY"])
        }
        expected.push("NEW_RST");
        assert_eq!(texts, expected);
        assert_eq!(git(&repo.0, &["rev-parse", "main"]), tip);
    }
}

#[test]
fn setup_rechecks_before_writing() {
    let (dir, url) = bare();
    let base = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let m = Machine {
        home: base.0.join("home"),
        host: base.0.join("source"),
        root: base.0.join("project"),
        store: base.0.join("store"),
        program: env::current_exe().unwrap(),
    };
    for path in [&m.home, &m.host] {
        private_dir(path)
    }
    let args = setup(&url);
    let q = m.run(&args, 1);
    let token = answer(&q, 0, "save");
    assert_eq!(git(&dir.0, &["for-each-ref"]), "");
    assert!(!m.home.join(".macaron").exists());
    let dry = m.run(&[&args[..], &["--dry-run"]].concat(), 0);
    assert_eq!(dry["data"]["dryRun"], true);
    assert_eq!(git(&dir.0, &["for-each-ref"]), "");
    #[cfg(unix)]
    {
        mode(&dir.0, 0o500);
        m.run(&[&args[..], &["--confirm", &token]].concat(), 1);
        mode(&dir.0, 0o700);
        assert_eq!(git(&dir.0, &["for-each-ref"]), "");
        assert!(!m.home.join(".macaron").exists());
    }
    let tree = git(&dir.0, &["mktree"]);
    let foreign = git(
        &dir.0,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=test@localhost",
            "commit-tree",
            &tree,
            "-m",
            "other",
        ],
    );
    git(&dir.0, &["update-ref", "refs/heads/main", &foreign]);
    m.run(&[&args[..], &["--confirm", &token]].concat(), 1);
    assert_eq!(git(&dir.0, &["rev-parse", "main"]), foreign);
    assert_eq!(git(&dir.0, &["rev-list", "--count", "main"]), "1");
    assert!(!m.home.join(".macaron").exists());
}
