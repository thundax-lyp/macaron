#![cfg(unix)]
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};
use uuid::Uuid;

const BACKUP: &str = "backup --project sync";
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
struct Home(PathBuf);
impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn mode(p: &Path, m: u32) {
    fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap()
}
fn files(p: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = vec![];
    for f in fs::read_dir(p).unwrap() {
        let f = f.unwrap().path();
        if f.is_dir() {
            out.extend(files(&f))
        } else {
            out.push((f.clone(), fs::read(f).unwrap()))
        }
    }
    out.sort();
    out
}
impl Home {
    fn new() -> Self {
        let h = Self(
            std::env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        for name in ["", ".macaron", ".macaron/identity", "source", "local"] {
            let p = h.0.join(name);
            fs::create_dir(&p).unwrap();
            mode(&p, 0o700)
        }
        h.configure(&["a"]);
        h
    }
    fn configure(&self, threads: &[&str]) {
        let p = self.0.join(".macaron/local.json");
        fs::write(&p,json!({"version":1,"dataset":"set","syncId":"sync","nativeProject":"p","threads":threads,"inlineImages":["a"],"target":self.0.join("local"),"confirmMasked":true}).to_string()).unwrap();
        mode(&p, 0o600)
    }
    fn run(&self, line: &str, code: i32) -> Value {
        let r = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &self.0)
            .env("PATH", &self.0)
            .env("CODEX_HOME", self.0.join("source"))
            .args(line.split_whitespace())
            .arg("--json")
            .output()
            .unwrap();
        let body = String::from_utf8(r.stdout).unwrap();
        let notice = String::from_utf8(r.stderr).unwrap();
        if line.starts_with("thread read ") && code == 1 {
            assert!(notice.is_empty());
            assert!(!body.contains("history-default") && !body.contains("first"));
        }
        assert!(!body.contains("SYNTHETIC") && !notice.contains("SYNTHETIC"));
        if line.starts_with("backup") && code == 0 {
            assert!(notice.contains("仅供查询"))
        }
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(r.status.code(), Some(code), "{v}");
        assert_eq!(v["schemaVersion"], 1);
        assert_eq!(v["success"], code == 0);
        v
    }
    // One host process per capture. Serve two scans, checking the ordered RPCs.
    fn host(&self, answer: &str, threads: &[&str]) {
        self.host_with_title("history-default", answer, threads)
    }
    fn host_with_title(&self, title: &str, answer: &str, threads: &[&str]) {
        let mut script = String::from("#!/bin/sh\nset -eu\n");
        let mut n = 0;
        let mut send = |method: &str, result: Value| {
            script.push_str(&format!("IFS= read -r req\ncase \"$req\" in *'\"method\":\"{method}\"'*) ;; *) exit 1;; esac\n"));
            if method != "initialized" {
                script.push_str(&format!("echo '{}'\n", json!({"id":n,"result":result})));
                n += 1
            }
        };
        send(
            "initialize",
            json!({"userAgent":"macaron/0.180.0-alpha.5.1"}),
        );
        send("initialized", Value::Null);
        let page = |rows: Value| json!({"nextCursor":null,"data":rows});
        let rows:Vec<_>=threads.iter().map(|t|json!({"id":t,"title":title,"projectId":"p","source":"cli","updatedAt":7,"status":{"type":"idle"},"turns":[],"historyMode":"paginated"})).collect();
        for _ in 0..2 {
            send(
                "project/list",
                page(
                    json!([{"id":"p","updatedAt":1,"title":if answer=="meta"{"password=SYNTHETIC"}else{"title"}}]),
                ),
            );
            send("thread/list", page(json!(rows)));
            for row in &rows {
                let items = [
                    json!({"type":"userMessage","id":"u","content":[{"type":"text","text":if answer=="clean" {"hello"} else {"password=SYNTHETIC"}},{"type":"image","url":format!("data:image/png;base64,{PNG}")}]}),
                    json!({"type":"commandExecution","id":"x","command":"echo sample","aggregatedOutput":"sample","exitCode":0}),
                    json!({"type":"agentMessage","id":"v","text":answer}),
                ];
                let entries: Vec<_> = items
                    .iter()
                    .map(|i| json!({"item":i,"turnId":"t"}))
                    .collect();
                send("thread/read", json!({"thread":row}));
                send(
                    "thread/turns/list",
                    page(json!([{"id":"t","status":"completed","items":items}])),
                );
                send("thread/items/list", page(json!(entries)));
                send("thread/read", json!({"thread":row}));
            }
            send("thread/list", page(json!([])));
        }
        let p = self.0.join("codex");
        fs::write(&p, script).unwrap();
        mode(&p, 0o700)
    }
}
#[test]
fn offline_versions() {
    let h = Home::new();
    let mut versions = vec![];
    for (title, answer) in [("history-blue", "first"), ("history-gold", "second")] {
        h.host_with_title(title, answer, &["a"]);
        let v = h.run(BACKUP, 0);
        assert_eq!(v["data"]["maskedCount"], 1);
        assert_eq!(v["results"][0]["queryOnly"], true);
        let id = v["data"]["snapshotId"].as_str().unwrap().to_owned();
        let before = files(&h.0);
        assert_eq!(h.run(BACKUP, 0)["data"]["changed"], false);
        assert_eq!(files(&h.0), before);
        versions.push((title, answer, id));
    }
    assert_ne!(versions[0].2, versions[1].2);
    fs::remove_file(h.0.join("codex")).unwrap();
    fs::remove_dir(h.0.join("source")).unwrap();
    fs::remove_file(h.0.join(".macaron/comparison")).unwrap();
    let before = files(&h.0);
    h.run("thread read a --snapshot", 2);
    for (title, answer, id) in &versions {
        let v = h.run(&format!("thread read a --snapshot {id}"), 0);
        let version = &v["data"]["versions"][0];
        assert_eq!(v["data"]["title"], *title);
        assert_eq!(version["snapshotId"], *id);
        assert_eq!(
            h.run(&format!("thread read a --snapshot {id} --revision {id}"), 0),
            v
        );
        h.run(
            &format!("thread read a --snapshot {id} --revision wrong"),
            1,
        );
        assert_eq!(version["redacted"], true);
        let r = &version["records"];
        let text = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .args(["thread", "read", "a", "--snapshot", id])
            .output()
            .unwrap();
        assert!(text.status.success());
        let body = String::from_utf8(text.stdout).unwrap();
        let labeled = |prefix: &str| {
            body.lines()
                .filter_map(|line| line.strip_prefix(prefix))
                .map(|raw| serde_json::from_str::<Value>(raw).unwrap())
                .collect::<Value>()
        };
        assert_eq!(labeled("标题 "), json!([title]));
        let events: Vec<Value> = body
            .lines()
            .filter(|line| line.starts_with('{'))
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let check = |turns: &Value, tools: &Value, assets: &Value| {
            assert_eq!(turns.as_array().unwrap().len(), 1);
            assert_eq!(turns[0]["id"], "t");
            assert_eq!(turns[0]["status"], "completed");
            assert_eq!(tools, &json!([{"pair":[1,1]}]));
            // SHA-256 of the decoded PNG fixture.
            let expected = json!([{
                "location": r#"{"thread":"a","turn":"t","item":"u","pointer":"/content/1/url","source_key":null,"kind":"Inline"}"#,
                "blob":{"length":68,"sha256":[67,28,237,105,22,162,162,26,21,110,56,112,26,254,85,187,
                    215,248,137,105,251,191,197,109,127,224,153,212,127,38,84,96]}
            }]);
            assert_eq!(assets, &expected);
        };
        check(&version["turns"], &version["tools"], &r[0]["assets"]);
        let tools = labeled("工具配对 ");
        check(&labeled("轮次 "), &tools, &labeled("附件引用 "));
        let records = r.as_array().unwrap();
        let archived = records.iter().map(|row| row["event"].clone()).collect();
        for events in [events, archived] {
            assert_eq!(events.len(), 3);
            assert_eq!(events[0]["item"]["type"], "userMessage");
            let question = &events[0]["item"]["content"][0]["text"];
            assert_eq!(question, "password=*********");
            assert_eq!(events[1]["item"]["type"], "commandExecution");
            assert_eq!(events[1]["item"]["aggregatedOutput"], "sample");
            assert_eq!(events[2]["item"]["type"], "agentMessage");
            assert_eq!(events[2]["item"]["text"], *answer);
        }
        h.run(&format!("thread read b --snapshot {id}"), 1);
    }
    h.run("thread read a --snapshot bad", 1);
    assert_eq!(files(&h.0), before);
}
#[test]
fn clean_backup() {
    let h = Home::new();
    h.host("clean", &["a"]);
    let v = h.run("backup --project sync --non-interactive", 0);
    assert_eq!(v["data"]["redacted"], false);
    assert_eq!(v["data"]["maskedCount"], 0);
    assert_eq!(v["results"][0]["queryOnly"], false);
    h.host("meta", &["a"]);
    let masked = h.run("backup --project sync --non-interactive", 0);
    assert_eq!(masked["data"]["maskedCount"], 2);
    assert_eq!(masked["results"][0]["queryOnly"], true);
    let text = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(["backup", "--project", "sync", "--non-interactive"])
        .output()
        .unwrap();
    assert!(text.status.success());
    assert!(String::from_utf8(text.stdout)
        .unwrap()
        .contains("遮盖 2 处，仅供查询"));
}
#[test]
fn denied_only_keeps_previous_snapshot() {
    let h = Home::new();
    h.host("first", &["a"]);
    let saved = h.run(BACKUP, 0);
    let config = h.0.join(".macaron/local.json");
    let mut c: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    c["inlineImages"] = json!([]);
    fs::write(&config, c.to_string()).unwrap();
    let before = files(&h.0.join("local"));
    let v = h.run(BACKUP, 1);
    assert_eq!(v["data"]["published"], false);
    assert_eq!(v["data"]["skipped"], 1);
    assert!(v["data"].get("snapshotId").is_none());
    assert_eq!(v["results"][0]["success"], false);
    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(BACKUP.split_whitespace())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("未发布快照") && text.contains("Denied"));
    assert!(!text.contains("null") && !text.contains("SYNTHETIC"));
    assert_eq!(files(&h.0.join("local")), before);
    h.configure(&["a"]);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    h.run(&format!("thread read a --snapshot {id}"), 0);
}

#[test]
fn protection() {
    let h = Home::new();
    h.host("first", &["a", "b"]);
    let pristine = files(&h.0);
    for cmd in [
        "backup --project other",
        "backup --project sync --redaction original",
        BACKUP,
    ] {
        h.run(cmd, 1);
    }
    assert_eq!(files(&h.0), pristine);
    h.configure(&["a", "b"]);
    let v = h.run(BACKUP, 1);
    assert_eq!(v["results"][0]["threadId"], "b");
    assert!(v["results"][0]["error"]
        .as_str()
        .unwrap()
        .contains("Denied"));
    assert_eq!(v["data"]["skipped"], 1);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    h.run(&read, 0);
    let key = h.0.join(".macaron/comparison");
    let original = fs::read(&key).unwrap();
    let mut bad = original.clone();
    bad[0] ^= 1;
    fs::write(&key, bad).unwrap();
    let before = files(&h.0);
    h.run(BACKUP, 1);
    assert_eq!(files(&h.0), before);
    fs::remove_file(&key).unwrap();
    h.run(BACKUP, 1);
    assert!(!key.exists());
    symlink(h.0.join(".macaron/local.json"), &key).unwrap();
    h.run(BACKUP, 1);
    let config = h.0.join(".macaron/local.json");
    let raw = fs::read(&config).unwrap();
    for (field, value) in [
        ("device", json!("forged")),
        ("target", json!(h.0.join(".macaron"))),
        ("inlineImages", json!([])),
        ("confirmMasked", json!(false)),
    ] {
        let mut c: Value = serde_json::from_slice(&raw).unwrap();
        c[field] = value;
        fs::write(&config, c.to_string()).unwrap();
        let before = files(&h.0);
        h.run(&read, 1);
        assert_eq!(files(&h.0), before);
    }
    fs::write(&config, raw).unwrap();
    mode(&config, 0o644);
    h.run(&read, 1);
    mode(&config, 0o600);
    for (p, bytes) in files(&h.0.join("local")) {
        assert!(!bytes.windows(32).any(|b| b == &original[..32]));
        assert!(!String::from_utf8_lossy(&bytes).contains("SYNTHETIC"));
        fs::write(p, "corrupt").unwrap()
    }
    let before = files(&h.0);
    h.run(&read, 1);
    assert_eq!(files(&h.0), before);
}

#[test]
fn degraded_index() {
    check_damage(false);
}

#[test]
fn corrupt_index_and_segment() {
    check_damage(true);
}

#[test]
fn missing_segment_with_intact_index() {
    check_segment(false);
}

#[test]
fn truncated_segment_with_intact_index() {
    check_segment(true);
}

fn check_segment(truncate: bool) {
    let (h, id, messages, segment) = published_parts();
    let read = format!("thread read a --snapshot {id}");
    let intact = h.run(&read, 0);
    let version = &intact["data"]["versions"][0];
    assert_eq!(version["degradedMessageIndexParts"], json!([]));
    assert_eq!(version["records"][2]["event"]["item"]["text"], "first");
    let index = fs::read(&messages).unwrap();
    let unknown = h.run("thread read a --snapshot unknown", 1);
    assert!(unknown.get("data").is_none());
    if truncate {
        let len = fs::metadata(&segment).unwrap().len();
        fs::File::options()
            .write(true)
            .open(&segment)
            .unwrap()
            .set_len(len - 1)
            .unwrap();
    } else {
        fs::remove_file(&segment).unwrap();
    }
    assert_eq!(fs::read(messages).unwrap(), index);
    let before = files(&h.0);
    assert_eq!(h.run(&read, 1), unknown);
    assert_eq!(files(&h.0), before);
}

fn published_parts() -> (Home, String, PathBuf, PathBuf) {
    use macaron_core::{objects::ObjectRef, segments::Index};
    let h = Home::new();
    h.host("first", &["a"]);
    let v = h.run(BACKUP, 0);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    fs::remove_file(h.0.join("codex")).unwrap();
    let objects = files(&h.0.join("local"));
    let index = objects
        .iter()
        .find_map(|(_, b)| serde_json::from_slice::<Index>(b).ok())
        .unwrap();
    let part = &index.parts[0];
    let find = |r: &ObjectRef| {
        &objects
            .iter()
            .find(|(_, b)| ObjectRef::seal(b) == *r)
            .unwrap()
            .0
    };
    let messages = serde_json::from_value(part.messages["object"].clone()).unwrap();
    (
        h,
        id.to_owned(),
        find(&messages).clone(),
        find(&part.segment).clone(),
    )
}

fn check_damage(corrupt: bool) {
    let (h, id, messages, segment) = published_parts();
    let read = format!("thread read a --snapshot {id}");
    let damage = |path: &Path| {
        if corrupt {
            fs::write(path, b"truncated").unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    };
    damage(&messages);
    let before = files(&h.0);
    let report = h.run(&read, 0);
    let version = &report["data"]["versions"][0];
    assert_eq!(version["degradedMessageIndexParts"], json!([0]));
    assert_eq!(version["records"][2]["event"]["item"]["text"], "first");
    let text = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .args(read.split_whitespace())
        .output()
        .unwrap();
    assert!(
        text.status.success()
            && String::from_utf8(text.stdout)
                .unwrap()
                .contains("消息索引降级")
    );
    h.run(&format!("thread read b --snapshot {id}"), 1);
    assert_eq!(files(&h.0), before);
    damage(&segment);
    let before = files(&h.0);
    assert_eq!(
        h.run(&read, 1),
        h.run("thread read a --snapshot unknown", 1)
    );
    assert_eq!(files(&h.0), before);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn cancel() {
    use std::{io::Write, process::Stdio};
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    h.host("second", &["a"]);
    let before = files(&h.0);
    let mut script = Command::new("/usr/bin/script");
    let line = r#""$BIN" backup --project sync; echo status=$?"#;
    #[cfg(target_os = "macos")]
    script.args(["-q", "/dev/null", "/bin/sh", "-c", line]);
    #[cfg(target_os = "linux")]
    script.args(["-qc", line, "/dev/null"]);
    let mut child = script
        .env_clear()
        .env("BIN", env!("CARGO_BIN_EXE_macaron"))
        .env("SHELL", "/bin/sh")
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"n\n").unwrap();
    let body = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(
        body.contains("已取消备份，未发布快照")
            && body.contains("status=1")
            && !body.contains("结果不明"),
        "{body}"
    );
    assert_eq!(files(&h.0), before);
}

#[test]
fn offline_denials_are_indistinguishable() {
    let h = Home::new();
    h.host("first", &["a"]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    fs::write(
        h.0.join("codex"),
        "#!/bin/sh\n: > \"$HOME/started\"\nexit 1\n",
    )
    .unwrap();
    let before = files(&h.0);
    h.run(&read, 0);
    let denied = h.run("thread read a --snapshot unknown", 1);
    assert!(denied.get("data").is_none());
    assert!(!denied.to_string().contains("history-default"));
    assert_eq!(files(&h.0), before);
    let config = h.0.join(".macaron/local.json");
    let raw = fs::read(&config).unwrap();
    for (field, value) in [
        ("nativeProject", json!("other")),
        ("syncId", json!("other")),
        ("threads", json!(["b"])),
        ("inlineImages", json!([])),
    ] {
        let mut c: Value = serde_json::from_slice(&raw).unwrap();
        c[field] = value;
        if field == "threads" {
            c["inlineImages"] = json!([]);
        }
        fs::write(&config, c.to_string()).unwrap();
        let before = files(&h.0);
        assert_eq!(h.run(&read, 1), denied);
        assert_eq!(files(&h.0), before);
    }
    fs::write(config, raw).unwrap();
    fs::rename(h.0.join(".macaron/identity"), h.0.join("saved")).unwrap();
    let empty = h.0.join(".macaron/identity");
    fs::create_dir(&empty).unwrap();
    mode(&empty, 0o700);
    let before = files(&h.0);
    assert_eq!(h.run(&read, 1), denied);
    assert_eq!(files(&h.0), before);
    assert!(!h.0.join("started").exists() && !h.0.join("source").exists());
}
