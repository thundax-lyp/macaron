// macOS, Linux and Windows: identical isolated bare repository and host expectations.
use super::*;
pub(super) fn git(dir: &Path, args: &[&str]) -> String {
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
pub(super) fn bare() -> (Temp, String) {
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
pub(super) fn attach(m: &Machine, project: &Value, url: &str) -> String {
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
    let mut first = String::new();
    for (i, msg) in ["FIRST_RST", "SECOND_RST"].into_iter().enumerate() {
        turn(&mut s, 3 + i as u64, &id, msg);
        let pending = a.run(&backup, 1);
        let mut token = answer(&pending, 0, "mask");
        let journal = a.home.join(".macaron").join(format!(
            "publication.journal-{}",
            text(&dataset["repository"])
        ));
        if i == 0 {
            token = interrupt_before_push(&a, &repo.0, &tmp.0, &journal, &backup, &token);
        }
        if i == 0 {
            first = token.clone();
        }
        let confirmed = [&backup[..], &["--confirm", &token]].concat();
        let r = if i == 0 {
            delayed_push(&a, &repo.0, &journal, &confirmed)
        } else {
            a.run(&confirmed, 0)
        };
        if i == 1 {
            // Simulate a process loss after the ref is updated, before the
            // final journal frame is durable. A new process must find this batch.
            let bytes = fs::read(&journal).unwrap();
            assert_eq!(bytes[bytes.len() - 129], 4);
            fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
        }
        let again = a.run(&confirmed, 0);
        assert_eq!(again["data"]["snapshotId"], r["data"]["snapshotId"]);
        assert_eq!(again["data"]["changed"], false);
        for report in [&r, &again] {
            assert_eq!(report["data"]["storage"], "git");
            assert!(report["data"]["offlineRead"].is_null());
        }
        let terminal = Command::new(binary())
            .env_clear()
            .env("PATH", a.program.parent().unwrap())
            .env("HOME", &a.home)
            .env("CODEX_HOME", &a.host)
            .current_dir(&a.home)
            .args(&confirmed)
            .output()
            .unwrap();
        let message = String::from_utf8(terminal.stdout).unwrap();
        assert!(
            terminal.status.success()
                && message.contains("Git 备份")
                && !message.contains("--offline-read")
                && !message.contains("本地备份")
        );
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
        if i == 1 {
            let head = git(&repo.0, &["rev-parse", "main"]);
            let old = a.run(&[&backup[..], &["--confirm", &first]].concat(), 0);
            assert_eq!(old["data"]["snapshotId"], snapshots[0]);
            assert_eq!(old["data"]["publicationStatus"], "verified");
            assert_eq!(git(&repo.0, &["rev-parse", "main"]), head);
        }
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
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {service:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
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
        let ticket = answer(&q, 0, "restore");
        b.budget_gate(|| b.run(&[&args[..], &["--confirm", &ticket]].concat(), 1));
        let done = b.confirm(&args, "restore");
        let retry = b.without_budget(|| b.confirm(&args, "restore"));
        assert_eq!(
            retry["data"]["targetThreadId"],
            done["data"]["targetThreadId"]
        );
        assert_eq!(retry["data"]["reused"], true);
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

fn interrupt_before_push(
    a: &Machine,
    repo: &Path,
    base: &Path,
    journal: &Path,
    backup: &[&str],
    token: &str,
) -> String {
    let tip = git(repo, &["rev-parse", "main"]);
    let initial = git(repo, &["ls-tree", "-r", "main"]);
    let disconnected = base.join("unavailable.git");
    let submission = [backup, &["--confirm", token]].concat();
    std::thread::scope(|scope| {
        let child = scope.spawn(|| a.run(&submission, 1));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(45);
        while !fs::metadata(journal).is_ok_and(|m| m.len() >= 129) {
            assert!(!child.is_finished() && std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        fs::rename(repo, &disconnected).unwrap();
        let out = child.join().unwrap();
        assert!(text(&out["error"]).contains("回执未确认"));
    });
    let pending = fs::read(journal).unwrap();
    assert_eq!(pending[pending.len() - 129], 6);
    assert!(a.run(&submission, 1)["confirmations"].is_null());
    assert_eq!(fs::read(journal).unwrap(), pending);
    // A different tip is inconclusive even if it has exactly the same tree.
    // Serve a second private bare store temporarily, without rewinding either.
    private_dir(repo);
    git(
        repo,
        &["init", "--bare", "--template=", "--initial-branch=main"],
    );
    git(
        repo,
        &[
            "fetch",
            "--no-tags",
            disconnected.to_str().unwrap(),
            "refs/heads/main",
        ],
    );
    let tree = git(repo, &["rev-parse", "FETCH_HEAD^{tree}"]);
    let changed = git(
        repo,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@localhost",
            "commit-tree",
            &tree,
            "-p",
            &tip,
            "-m",
            "advanced",
        ],
    );
    git(repo, &["update-ref", "refs/heads/main", &changed]);
    let blocked = a.run(&submission, 1);
    assert!(text(&blocked["error"]).contains("暂停发布") && blocked["confirmations"].is_null());
    assert_eq!(fs::read(journal).unwrap(), pending);
    assert_eq!(git(repo, &["rev-parse", "main"]), changed);
    fs::rename(repo, base.join("advanced.git")).unwrap();
    fs::rename(&disconnected, repo).unwrap();
    assert_eq!(git(repo, &["rev-parse", "main"]), tip);
    assert_eq!(git(repo, &["ls-tree", "-r", "main"]), initial);
    assert_eq!(initial.lines().count(), 2);
    assert!(initial.lines().all(|l| l.contains("repository/")));
    let retry = answer(&a.run(&submission, 1), 0, "mask");
    assert_ne!(retry, token);
    let resolved = fs::read(journal).unwrap();
    assert_eq!(resolved[resolved.len() - 129], 3);
    assert_eq!(git(repo, &["rev-list", "--count", "main"]), "1");
    assert_eq!(git(repo, &["ls-tree", "-r", "main"]), initial);
    retry
}

// Stage the exact CLI candidate in a private relay. The destination starts
// at the original parent and never rewinds. Drop the local completion frame
// to model client loss while receive-pack is still running.
fn delayed_push(a: &Machine, repo: &Path, journal: &Path, args: &[&str]) -> Value {
    let (relay, _) = bare();
    let parent = git(repo, &["rev-parse", "main"]);
    git(&relay.0, &["fetch", repo.to_str().unwrap(), "main:main"]);
    let result = a.run(args, 0);
    let candidate = git(repo, &["rev-parse", "main"]);
    let staging = relay.0.with_extension("staging");
    fs::rename(repo, &staging).unwrap();
    fs::rename(&relay.0, repo).unwrap();
    fs::rename(staging, &relay.0).unwrap();
    let mut pending = fs::read(journal).unwrap();
    assert_eq!(pending[pending.len() - 129], 4);
    pending.truncate(pending.len() - 129);
    assert_eq!(pending[pending.len() - 129], 5);
    assert_eq!(pending[pending.len() - 258], 6);
    fs::write(journal, &pending).unwrap();

    let hooks = relay.0.join("test-hooks");
    private_dir(&hooks);
    let hook = hooks.join("pre-receive");
    fs::write(
        &hook,
        br#"#!/bin/sh
read -r old new name || exit 1
echo "$new" > received
i=0
while test ! -f release; do
    i=$((i+1))
    test "$i" -lt 120 || exit 1
    sleep 1
done
"#,
    )
    .unwrap();
    #[cfg(unix)]
    mode(&hook, 0o700);
    let path = hooks
        .to_str()
        .unwrap()
        .replace('\\', "/")
        .replace(char::from(39), "'\"'\"'");
    let command = format!("--receive-pack=git -c core.hooksPath='{path}' receive-pack");
    std::thread::scope(|scope| {
        let child = scope.spawn(|| {
            git(
                &relay.0,
                &["push", &command, repo.to_str().unwrap(), "main:main"],
            )
        });
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !fs::read_to_string(repo.join("received")).is_ok_and(|v| v.trim() == candidate) {
            assert!(!child.is_finished() && std::time::Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let blocked = a.run(args, 1);
        assert!(text(&blocked["error"]).contains("暂停发布") && blocked["confirmations"].is_null());
        assert_eq!(fs::read(journal).unwrap(), pending);
        assert_eq!(git(repo, &["rev-parse", "main"]), parent);
        assert_eq!(git(repo, &["rev-list", "--count", "main"]), "1");
        assert!(git(repo, &["ls-tree", "-r", "--name-only", "main"])
            .lines()
            .all(|l| l.starts_with("repository/")));
        fs::write(repo.join("release"), []).unwrap();
        child.join().unwrap();
    });
    assert_eq!(git(repo, &["rev-parse", "main"]), candidate);
    assert_eq!(git(repo, &["rev-parse", "main^"]), parent);
    let receipt = a.run(args, 0);
    assert_eq!(receipt["data"]["changed"], false);
    assert_eq!(receipt["data"]["snapshotId"], result["data"]["snapshotId"]);
    let resolved = fs::read(journal).unwrap();
    assert!(resolved.starts_with(&pending));
    assert_eq!(resolved.len(), pending.len() + 129);
    assert_eq!(resolved[pending.len()], 4);
    result
}
