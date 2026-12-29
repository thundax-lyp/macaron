#[cfg(windows)]
#[path = "support/host.rs"]
mod host;
#[cfg(windows)]
#[path = "support/windows.rs"]
mod windows;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
#[cfg(windows)]
#[path = "../../tests/windows_links.rs"]
mod windows_links;
#[cfg(windows)]
use windows_links::link_file as symlink;
#[cfg(windows)]
fn mode(p: &Path, bits: u32) {
    if p.file_name().unwrap() == "codex" {
        host::install(p)
    } else {
        windows::mode(p, bits)
    }
}
fn remove_host(root: &Path) {
    fs::remove_file(root.join("codex")).unwrap();
    #[cfg(windows)]
    fs::remove_file(root.join("codex.exe")).unwrap();
}

use serde_json::{json, Value};
use std::{
    fs,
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
#[cfg(unix)]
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
            let p = if name.is_empty() {
                h.0.clone()
            } else {
                h.0.join(name)
            };
            fs::create_dir(&p).unwrap();
            mode(&p, 0o700)
        }
        h.configure(&["a"], &["a"]);
        h
    }
    fn configure(&self, threads: &[&str], images: &[&str]) {
        let p = self.0.join(".macaron/local.json");
        fs::write(&p,json!({"version":1,"dataset":"set","syncId":"sync","nativeProject":"p","threads":threads,"inlineImages":images,"target":self.0.join("local"),"confirmMasked":true}).to_string()).unwrap();
        mode(&p, 0o600)
    }
    fn run(&self, line: &str, code: i32) -> Value {
        let mut args: Vec<_> = line.split_whitespace().collect();
        let index = args.iter().position(|a| *a == "--").unwrap_or(args.len());
        args.insert(index, "--json");
        let r = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &self.0)
            .env("PATH", &self.0)
            .env("CODEX_HOME", self.0.join("source"))
            .args(args)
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
        self.host_sample("history-default", answer, threads, true)
    }
    fn host_sample(&self, title: &str, answer: &str, threads: &[&str], image: bool) {
        self.host_at(title, answer, threads, image, |_| 7)
    }
    fn host_at(
        &self,
        title: &str,
        answer: &str,
        threads: &[&str],
        image: bool,
        updated: fn(&str) -> i64,
    ) {
        let mut script = String::from("#!/bin/sh\nset -eu\n");
        let mut n = 0;
        let mut send = |method: &str, result: Value| {
            script.push_str(&format!("IFS= read -r req\ncase \"$req\" in *'\"method\":\"{method}\"'*) ;; *) exit 1;; esac\n"));
            if method != "initialized" {
                script.push_str(&format!(
                    "printf '%s\\n' '{}'\n",
                    json!({"id":n,"result":result})
                ));
                n += 1
            }
        };
        send(
            "initialize",
            json!({"userAgent":"macaron/0.180.0-alpha.5.1"}),
        );
        send("initialized", Value::Null);
        let page = |rows: Value| json!({"nextCursor":null,"data":rows});
        let rows:Vec<_>=threads.iter().map(|t|json!({"id":t,"title":title,"projectId":"p","source":"cli","updatedAt":updated(t),"status":{"type":"idle"},"turns":[],"historyMode":"paginated"})).collect();
        for reverse in [false, true] {
            send(
                "project/list",
                page(
                    json!([{"id":"p","updatedAt":1,"title":if answer=="meta"{"password=SYNTHETIC"}else{"title"}}]),
                ),
            );
            send("thread/list", page(json!(rows)));
            for row in &rows {
                let text = json!({"type":"text","text":if answer=="clean" {"hello"} else {"password=SYNTHETIC"}});
                let mut content = vec![text];
                if image {
                    content
                        .push(json!({"type":"image","url":format!("data:image/png;base64,{PNG}")}));
                }
                let reply = match answer {
                    "by-id" => format!("reply-{}", row["id"].as_str().unwrap()),
                    _ => answer.to_owned(),
                };
                let items = [
                    json!({"type":"userMessage","id":"u","content":content}),
                    json!({"type":"commandExecution","id":"x","command":"echo sample","aggregatedOutput":"sample","exitCode":0,
                        "cwd":"/private/test","status":"completed","pluginId":"sample","scriptPath":"private/test","commandActions":[
                            {"type":"read","command":"cat a","name":"a","path":"/private/a"},
                            {"type":"listFiles","command":"ls","path":null},
                            {"type":"search","command":"rg x","query":"x","path":"/private/b"},
                            {"type":"unknown","command":"echo sample"}]}),
                    json!({"type":"agentMessage","id":"v","text":reply}),
                ];
                if answer == "timeline" {
                    let timeline = vec![
                        json!({"id":"before","status":"completed","startedAt":"2026-12-19T23:59:58Z","items":[
                          {"type":"userMessage","id":"q","content":[{"type":"text","text":"跨日NéeDle"}],"timestamp":"2026-12-20T00:00:00Z"},
                          items[1],
                          {"type":"agentMessage","id":"later","text":"beyond password=SYNTHETIC","timestamp":"2026-12-21T00:00:00Z"}
                        ]}),
                        json!({"id":"after","status":"completed","startedAt":"2026-12-20T02:00:00Z","items":[
                          {"type":"agentMessage","id":"a","text":"🙂NÉEDLE néedle","timestamp":"2026-12-20T02:01:00Z"},
                          {"type":"agentMessage","id":"old","text":"fallback","startedAtMs":1797724800000_i64}
                        ]}),
                    ];
                    send("thread/read", json!({"thread":row}));
                    let mut wire = timeline.clone();
                    if reverse {
                        wire.reverse()
                    }
                    send("thread/turns/list", page(json!(wire)));
                    for turn in timeline {
                        let entries: Vec<_> = turn["items"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|item| json!({"turnId":turn["id"],"item":item}))
                            .collect();
                        send("thread/items/list", page(json!(entries)));
                    }
                    send("thread/read", json!({"thread":row}));
                    continue;
                }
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
        h.host_sample(title, answer, &["a"], true);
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
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    fs::remove_file(h.0.join(".macaron/comparison")).unwrap();
    let before = files(&h.0);
    h.run("thread read a --snapshot", 2);
    for (title, answer, id) in &versions {
        let v = h.run(&format!("thread read a --snapshot {id}"), 0);
        let version = &v["data"]["versions"][0];
        assert_eq!(v["data"]["title"], *title);
        assert_eq!(version["snapshotId"], *id);
        let revision = format!("thread read a --snapshot {id} --revision");
        assert_eq!(h.run(&format!("{revision} {id}"), 0), v);
        h.run(&format!("{revision} wrong"), 1);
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
    assert!(human(&h, "snapshot list").contains("未遮盖"));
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
    h.configure(&["a"], &["a"]);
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
    h.configure(&["a", "b"], &["a"]);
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
    for term in ["first", "absent"] {
        let partial = h.run(&format!("thread search {term} --snapshot {id}"), 1);
        assert_eq!(
            partial["data"]["gaps"],
            json!([{"reason":"unreadableHistory"}])
        );
        assert_eq!(
            partial["data"]["items"].as_array().unwrap().len(),
            usize::from(term == "first")
        );
    }
    h.run(&format!("thread occurrences a first --snapshot {id}"), 0);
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
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    remove_host(&h.0);
    h.run(&read, 0);
    let denied = h.run("thread read a --snapshot unknown", 1);
    let config = h.0.join(".macaron/local.json");
    let raw = fs::read(&config).unwrap();
    for (field, value) in [
        ("nativeProject", json!("other")),
        ("syncId", json!("other")),
        ("device", json!("forged")),
        ("target", json!(h.0.join(".macaron"))),
        ("inlineImages", json!([])),
        ("confirmMasked", json!(false)),
    ] {
        let mut c: Value = serde_json::from_slice(&raw).unwrap();
        c[field] = value;
        fs::write(&config, c.to_string()).unwrap();
        let before = files(&h.0);
        assert_eq!(h.run(&read, 1), denied);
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
    check_damage(false, false);
}

#[test]
fn corrupt_index_and_segment() {
    check_damage(true, false);
}

#[test]
fn missing_or_truncated_segment_with_intact_index() {
    check_damage(false, true);
    check_damage(true, true);
}

fn check_damage(corrupt: bool, intact_index: bool) {
    use macaron_core::{objects::ObjectRef, segments::Index};
    let h = Home::new();
    h.host("first", &["a"]);
    let v = h.run(BACKUP, 0);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    remove_host(&h.0);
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
    let messages = find(&messages);
    let segment = find(&part.segment);
    let unknown = h.run("thread read a --snapshot unknown", 1);
    assert!(unknown.get("data").is_none());
    let damage = |path: &Path| {
        if corrupt {
            let mut bytes = fs::read(path).unwrap();
            bytes.pop().unwrap();
            fs::write(path, bytes).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    };
    if intact_index {
        let intact = h.run(&read, 0);
        let version = &intact["data"]["versions"][0];
        assert_eq!(version["degradedMessageIndexParts"], json!([]));
        assert_eq!(version["records"][2]["event"]["item"]["text"], "first");
        let index = fs::read(messages).unwrap();
        damage(segment);
        assert_eq!(fs::read(messages).unwrap(), index);
    } else {
        damage(messages);
        check_degraded(&h, &read, id);
        damage(segment);
    }
    let before = files(&h.0);
    assert_eq!(h.run(&read, 1), unknown);
    assert_eq!(files(&h.0), before);
}

fn check_degraded(h: &Home, read: &str, id: &str) {
    let before = files(&h.0);
    let search = h.run(&format!("thread search FIRST --snapshot {id}"), 0);
    assert_eq!(search["data"]["messageIndexDegraded"], true);
    assert_eq!(search["data"]["items"][0]["snippet"], "first");
    let report = h.run(read, 0);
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
    h.host_sample("history-default", "first", &["a", "b"], false);
    h.configure(&["a", "b"], &[]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    let trap = "#!/bin/sh\n: > \"$HOME/started\"\nexit 1\n";
    fs::write(h.0.join("codex"), trap).unwrap();
    let before = files(&h.0);
    let ok = h.run(&read, 0);
    let records = ok["data"]["versions"][0]["records"].as_array().unwrap();
    assert_eq!(records[2]["event"]["item"]["text"], "first");
    assert!(records.iter().all(|r| r["assets"] == json!([])));
    let denied = h.run("thread read a --snapshot unknown", 1);
    assert!(denied.get("data").is_none());
    assert_eq!(files(&h.0), before);
    let reject = || {
        let before = files(&h.0);
        assert_eq!(h.run(&read, 1), denied);
        assert_eq!(files(&h.0), before);
    };
    let setup = h.0.join(".macaron/setup.json");
    fs::write(&setup, br#"{"bound":false,"version":2}"#).unwrap();
    mode(&setup, 0o600);
    reject();
    fs::remove_file(setup).unwrap();
    h.configure(&["b"], &[]);
    reject();
    let before = files(&h.0);
    h.run(&format!("thread read b --snapshot {id}"), 0);
    assert_eq!(files(&h.0), before);
    h.configure(&["a", "b"], &[]);
    let empty = h.0.join(".macaron/identity");
    fs::rename(&empty, h.0.join("saved")).unwrap();
    fs::create_dir(&empty).unwrap();
    mode(&empty, 0o700);
    reject();
    assert!(!h.0.join("started").exists() && !h.0.join("source").exists());
}

#[test]
fn offline_pages() {
    let h = Home::new();
    let answer = format!("\u{9b}\u{202e}{}", "历史回答🙂".repeat(600));
    h.host(&answer, &["a"]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let turns = format!("thread turns a --snapshot {id}");
    let items = format!("thread items a t --snapshot {id}");
    let read = format!("thread read a --snapshot {id}");
    let terminal = |line: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .args(line.split_whitespace())
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let body = String::from_utf8(out.stdout).unwrap();
        assert!(
            !body.contains(['\u{9b}', '\u{202e}'])
                && !body.contains(PNG)
                && !body.contains("SYNTHETIC")
        );
        body
    };
    for (cmd, hint) in [
        (&read, "thread turns"),
        (&turns, "thread items"),
        (&items, "附件引用"),
    ] {
        let body = terminal(cmd);
        assert!(body.contains(hint) && body.contains(id));
        assert!(!h.run(cmd, 0).to_string().contains(PNG));
        assert!(!h
            .run(&format!("{cmd} --revision wrong"), 1)
            .to_string()
            .contains("sample"));
    }
    let filtered = format!("{turns} --since 2020-01-01T00:00:00Z");
    assert!(terminal(&filtered).contains("覆盖不完整"));
    assert_eq!(h.run(&filtered, 0)["data"]["items"], json!([]));
    assert!(!h
        .run(&format!("{items} --asset x"), 1)
        .to_string()
        .contains(PNG));
    let text = terminal(&items);
    assert!(text.contains("echo sample") && text.contains("已截断") && text.contains("--cursor"));
    let page = h.run(&items, 0);
    let rows = &page["data"]["items"];
    assert_eq!(page["data"]["versionId"], id);
    assert_eq!(
        page["data"]["sources"],
        h.run(&read, 0)["data"]["versions"][0]["sources"]
    );
    assert_eq!(rows[0]["assets"].as_array().unwrap().len(), 1);
    assert_eq!(rows[1]["itemId"], "x");
    let command: Value = serde_json::from_str(rows[1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        command,
        h.run(&read, 0)["data"]["versions"][0]["records"][1]["event"]["item"]
    );
    assert_eq!(
        command["commandActions"],
        json!([
            {"type":"read","command":"cat a","name":"a"},
            {"type":"listFiles","command":"ls"},
            {"type":"search","command":"rg x","query":"x"},
            {"type":"unknown","command":"echo sample"}
        ])
    );
    assert_eq!(command["pluginId"], "sample");
    assert!(!command.to_string().contains("private"));
    assert!(!text.contains("private") && !terminal(&read).contains("private"));
    let next = page["data"]["nextCursor"].as_str().unwrap();
    let resume = format!("{items} --cursor {next}");
    let more = h.run(&resume, 0);
    assert_eq!(more["data"]["items"][0]["byteStart"], rows[2]["byteEnd"]);
    for invalid in [
        "thread turns a --limit 0",
        "thread items a t --limit 101",
        "thread items a",
    ] {
        h.run(invalid, 2);
    }
    assert_eq!(files(&h.0), before);
    h.configure(&["a"], &[]);
    let before = files(&h.0);
    let denied = h.run(&read, 1);
    assert_eq!(h.run(&resume, 1), denied);
    assert_eq!(h.run(&turns, 1), denied);
    assert_eq!(files(&h.0), before);
}

fn human(h: &Home, line: &str) -> String {
    let r = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(line.split_whitespace())
        .output()
        .unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap()
}

#[test]
fn navigate_offline_by_lists_only() {
    let h = Home::new();
    let mut expected = Vec::new();
    for answer in ["first", "second"] {
        h.host_sample(answer, answer, &["a"], true);
        let id = h.run(BACKUP, 0)["data"]["snapshotId"].clone();
        let before = files(&h.0);
        let retry = h.run(BACKUP, 0);
        assert_eq!(retry["data"]["snapshotId"], id);
        assert_eq!(files(&h.0), before);
        expected.push((id, answer));
    }
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let page = h.run("snapshot list --project sync --project sync", 0);
    let rows = page["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, (want, answer)) in rows.iter().zip(expected.iter().rev()) {
        assert_eq!(row["id"], *want);
        let id = row["id"].as_str().unwrap();
        let cmd = format!("thread list --snapshot {id}");
        let device = row["device"].as_str().unwrap();
        assert_eq!(row.get("complete"), Some(&Value::Null));
        assert_eq!(row["redacted"], true);
        assert!(human(&h, "snapshot list")
            .contains(&format!("设备 {device}  已遮盖  完整性未知  {cmd}")));
        let list = h.run(&format!("{cmd} --title {} --project sync", &answer[1..]), 0);
        let t = &list["data"]["items"][0];
        assert_eq!(t["title"], *answer);
        let version = &t["versions"][0];
        assert_eq!(version["snapshotId"], id);
        assert_eq!(version["sources"], json!([device]));
        assert_eq!(version["redacted"], true);
        let read = format!(
            "thread read {} --snapshot {} --revision {}",
            t["threadId"].as_str().unwrap(),
            version["snapshotId"].as_str().unwrap(),
            version["versionId"].as_str().unwrap()
        );
        assert!(human(&h, &cmd).contains(&read));
        let opened = h.run(&read, 0);
        assert_eq!(opened["data"]["title"], *answer);
        assert_eq!(
            opened["data"]["versions"][0]["records"][2]["event"]["item"]["text"],
            *answer
        );
    }
    assert_eq!(files(&h.0), before);
}

#[test]
fn offline_media_boundaries() {
    for (answer, code) in [
        ("data:image/png;name=\"a\\\t\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\t\";base64,", 0),
        ("data:image/png;name=\"a\\\r\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\r\";base64,", 0),
        ("data:image/png;name=\"a\\\n\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\n\";base64,", 0),
        (r#"data:image/png;name="a;b.png";base64,QUJD"#, 1),
        ("metadata: use image/png and ;base64,QUJD", 0),
        ("data:image/png;name=a\u{3000}b;base64,QUJD", 1),
        ("data:image/png;name=a\u{3000}b;base64,", 0),
        ("data: opaque;base64,QUJD", 1),
        ("data:  op aque  ; name=x ; b ase64 , QUJD", 1),
        ("data:image/png AND ;base64,QUJD", 0),
        ("data:image/png followed by ;base64,QUJD", 0),
        ("data:image/p ng ;base64,QUJD", 1),
        ("data: im age / p n g  ; flag ; base64 , QUJD", 1),
    ] {
        let h = Home::new();
        h.host(answer, &["a"]);
        let saved = h.run(BACKUP, 0);
        let id = saved["data"]["snapshotId"].as_str().unwrap();
        remove_host(&h.0);
        fs::remove_dir(h.0.join("source")).unwrap();
        let before = files(&h.0);
        for cmd in ["read a", "turns a", "items a t"] {
            let result = h.run(&format!("thread {cmd} --snapshot {id}"), code);
            if code == 0 {
                assert!(human(&h, &format!("thread {cmd} --snapshot {id}"))
                    .contains(&json!(answer).to_string()));
            }
            assert_eq!(
                result.to_string().contains("QUJD"),
                code == 0 && answer.contains("QUJD")
            );
        }
        assert_eq!(files(&h.0), before);
    }
}

#[test]
fn list_time_boundaries_and_empty_results() {
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    let page = h.run("snapshot list", 0);
    let row = &page["data"]["items"][0];
    let threads = format!("thread list --snapshot {}", row["id"].as_str().unwrap());
    let instant = "1970-01-01T00:00:07Z";
    assert_eq!(h.run(&threads, 0)["data"]["items"][0]["updatedAt"], instant);
    for (cmd, t) in [
        ("snapshot list", row["createdAt"].as_str().unwrap()),
        (threads.as_str(), instant),
    ] {
        let first = h.run(&format!("{cmd} --since {t}"), 0);
        assert_eq!(first["data"]["items"].as_array().unwrap().len(), 1);
        for suffix in [format!("--until {t}"), "--project other".into()] {
            let empty = h.run(&format!("{cmd} {suffix}"), 0);
            assert_eq!(empty["data"]["items"], json!([]));
            assert_eq!(empty["data"]["nextCursor"], Value::Null);
        }
        let invalid = h.run(&format!("{cmd} --cursor bogus"), 1);
        assert!(invalid.get("data").is_none());
        h.run(&format!("{cmd} --since {t} --until {t}"), 2);
    }
    assert_eq!(
        h.run(&format!("{threads} --title absent"), 0)["data"]["items"],
        json!([])
    );
    h.run("thread list", 1);
    h.run("thread list --snapshot unknown", 1);
}

#[path = "archive/listing.rs"]
mod listing;

// Re-seal disposable catalogs with missing or out-of-range times.
#[test]
fn legacy_list_and_unchanged_retry() {
    for ms in [None, Some(-62_167_219_200_001), Some(253_402_300_800_000)] {
        unknown_creation_time(ms);
    }
}

fn unknown_creation_time(ms: Option<i64>) {
    use macaron_core::{
        local::Local,
        objects::ObjectRef,
        storage::{Key, ObjectStore},
    };
    let h = Home::new();
    let ids = ["a", "b"];
    h.configure(&ids, &ids);
    h.host("first", &ids);
    let saved = h.run(BACKUP, 0);
    let dir = h.0.join("local");
    let (path, bytes) = files(&dir)
        .into_iter()
        .find(|(p, _)| p.file_name().unwrap().to_str().unwrap().starts_with("ref-"))
        .unwrap();
    let mut head: Value = serde_json::from_slice(&bytes).unwrap();
    let mut store = Local::open(dir).unwrap();
    let load = |k| serde_json::from_slice::<Value>(&store.get(&k).unwrap()).unwrap();
    let mut catalog = load(Key::Named(head["target"]["Named"].as_str().unwrap().into()));
    let pin = &mut catalog["versions"][0]["manifest"];
    let reference: ObjectRef = serde_json::from_value(pin.clone()).unwrap();
    let mut manifest = load(reference.key());
    let strip =
        |v: &mut Value, key: &str| assert!(v.as_object_mut().unwrap().remove(key).is_some());
    strip(&mut manifest, "created_at_ms");
    if let Some(ms) = ms {
        manifest["created_at_ms"] = json!(ms);
    }
    for member in manifest["members"].as_array_mut().unwrap() {
        strip(member, "updated_at");
    }
    let mut put = |v: Value| {
        let bytes = serde_json::to_vec(&v).unwrap();
        let pin = ObjectRef::seal(&bytes);
        store.put(&pin.key(), &bytes).unwrap();
        pin
    };
    *pin = json!(put(manifest));
    let Key::Named(key) = put(catalog).key() else {
        unreachable!()
    };
    head["target"]["Named"] = json!(key);
    fs::write(path, head.to_string()).unwrap();
    let before = files(&h.0);
    let retry = h.run(BACKUP, 0);
    assert_eq!(retry["data"]["changed"], false);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    assert_eq!(retry["data"]["snapshotId"], id);
    let threads = format!("thread list --snapshot {id}");
    for (cmd, key) in [
        ("snapshot list", "createdAt"),
        (threads.as_str(), "updatedAt"),
    ] {
        let list = h.run(cmd, 0);
        assert_eq!(list["data"]["items"][0].get(key), Some(&Value::Null));
        assert!(human(&h, cmd).contains("时间未知"));
        let partial = h.run(&format!("{cmd} --since 1970-01-01"), 1);
        assert_eq!(partial["data"]["gaps"][0]["reason"], "unknownTime");
    }
    h.run(&format!("thread read a --snapshot {id}"), 0);
    assert_eq!(before, files(&h.0));
    let check_page = |cmd: &str, expected: &[&str]| {
        let mut page = h.run(cmd, 1);
        for id in expected {
            assert_eq!(page["data"]["items"], json!([]));
            assert_eq!(
                page["data"]["gaps"],
                json!([{"id":id,"reason":"unknownTime"}])
            );
            let Some(c) = page["data"]["nextCursor"].as_str() else {
                assert_eq!(id, expected.last().unwrap());
                return;
            };
            page = h.run(&format!("{cmd} --cursor {c}"), 1);
        }
        panic!("unexpected continuation");
    };
    check_page(&format!("{threads} --until 2000-01-01 --limit 1"), &ids);
    h.host("second", &ids);
    let new = h.run(BACKUP, 0);
    let mixed = h.run("snapshot list --since 1970-01-01", 1);
    assert_eq!(mixed["data"]["items"][0]["id"], new["data"]["snapshotId"]);
    assert_eq!(mixed["data"]["gaps"][0]["id"], id);
    let cmd = "snapshot list --since 1970-01-01 --limit 1";
    let first = h.run(cmd, 1);
    assert_eq!(first["data"]["items"], mixed["data"]["items"]);
    assert_eq!(first["data"]["gaps"], json!([]));
    let cursor = first["data"]["nextCursor"].as_str().unwrap();
    h.host("third", &ids);
    h.run(BACKUP, 0);
    check_page(&format!("{cmd} --cursor {cursor}"), &[id]);
}

#[test]
fn source_time_alone_does_not_publish() {
    let h = Home::new();
    h.host("first", &["a"]);
    let id = h.run(BACKUP, 0)["data"]["snapshotId"].clone();
    let host = h.0.join("codex");
    let script = fs::read_to_string(&host)
        .unwrap()
        .replace(r#""updatedAt":7"#, r#""updatedAt":8"#);
    assert!(script.contains(r#""updatedAt":8"#));
    fs::write(host, script).unwrap();
    let before = files(&h.0);
    assert_eq!(h.run(BACKUP, 0)["data"]["snapshotId"], id);
    assert_eq!(before, files(&h.0));
}

#[test]
fn empty_lists_preserve_count_and_prior_version() {
    for seeded in [false, true] {
        let home = Home::new();
        let previous = seeded.then(|| {
            home.host("first", &["a"]);
            home.run(BACKUP, 0)["data"]["snapshotId"]
                .as_str()
                .unwrap()
                .to_owned()
        });
        let state = || {
            (
                files(&home.0.join("local")),
                files(&home.0.join(".macaron")),
            )
        };
        let before = state();
        for (response, reason) in [
            (
                json!({"id":4,"result":{"thread":{"id":"a","projectId":"p","updatedAt":7,"turns":[],"status":{"type":"idle"},"source":"cli","historyMode":"paginated"}}}),
                "元数据可读",
            ),
            (
                json!({"id":4,"error":{"code":-32602,"message":"denied"}}),
                "无法核实",
            ),
        ] {
            let host = home.0.join("codex");
            fs::write(
                &host,
                format!(
                    r#"#!/bin/sh
set -eu
log="$HOME/requests"
: > "$log"
next() {{
    IFS= read -r req
    case "$req" in *"\"method\":\"$1\""*) ;; *) exit 1;; esac
    echo "$1" >> "$log"
}}
next initialize
echo '{{"id":0,"result":{{"userAgent":"sample/0.180.0"}}}}'
next initialized
next project/list
echo '{{"id":1,"result":{{"data":[{{"id":"p","updatedAt":1}}],"nextCursor":null}}}}'
for pair in 2:false 3:true; do
    next thread/list
    case "$req" in *"\"archived\":${{pair#*:}}"*) ;; *) exit 2;; esac
    echo "{{\"id\":${{pair%:*}},\"result\":{{\"data\":[],\"nextCursor\":null}}}}"
done
next thread/read
case "$req" in *'"includeTurns":false'*) ;; *) exit 3;; esac
case "$req" in *'"threadId":"a"'*) ;; *) exit 4;; esac
echo '{response}'
while IFS= read -r req; do echo unexpected >> "$log"; exit 5; done
"#
                ),
            )
            .unwrap();
            mode(&host, 0o700);
            for machine in [true, false] {
                let message = if machine {
                    let v = home.run(BACKUP, 1);
                    assert_eq!(
                        v["data"],
                        json!({"projectId":"sync","threads":0,"published":false,"enumeration":"unknown","complete":false})
                    );
                    v["error"].as_str().unwrap().to_owned()
                } else {
                    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
                        .env_clear()
                        .env("HOME", &home.0)
                        .env("PATH", &home.0)
                        .env("CODEX_HOME", home.0.join("source"))
                        .args(BACKUP.split_whitespace())
                        .output()
                        .unwrap();
                    assert_eq!(out.status.code(), Some(1));
                    String::from_utf8(out.stderr).unwrap()
                };
                assert!(
                    message.contains("观察到 0 条，覆盖未知，未发布") && message.contains(reason)
                );
                assert_eq!(fs::read_to_string(home.0.join("source/requests")).unwrap(),"initialize\ninitialized\nproject/list\nthread/list\nthread/list\nthread/read\n");
                assert_eq!(state(), before);
            }
        }
        if let Some(id) = previous {
            let read = home.run(&format!("thread read a --snapshot {id}"), 0);
            assert!(read.to_string().contains("first"));
            assert_eq!(state(), before);
        }
    }
}

#[cfg(windows)]
#[test]
fn cancel() {
    use std::os::windows::{io::AsRawHandle, process::CommandExt};
    use windows_sys::Win32::System::{Console::*, Threading::CREATE_NO_WINDOW};
    // Allocate a private console in a disposable child, never write to the
    // invoking terminal or the developer's input queue.
    if std::env::var_os("MACARON_CANCEL_CONSOLE").is_none() {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "cancel", "--nocapture"])
            .creation_flags(CREATE_NO_WINDOW)
            .env("MACARON_CANCEL_CONSOLE", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        return;
    }
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    h.host("second", &["a"]);
    let before = files(&h.0);
    // SAFETY: only a detached test process allocates this console.
    unsafe {
        FreeConsole();
    }
    assert_ne!(unsafe { AllocConsole() }, 0);
    let input = fs::File::options()
        .read(true)
        .write(true)
        .open("CONIN$")
        .unwrap();
    let events = (*b"n\r").map(|ch| INPUT_RECORD {
        EventType: KEY_EVENT as u16,
        Event: INPUT_RECORD_0 {
            KeyEvent: KEY_EVENT_RECORD {
                bKeyDown: 1,
                wRepeatCount: 1,
                wVirtualKeyCode: ch.to_ascii_uppercase().into(),
                uChar: KEY_EVENT_RECORD_0 {
                    UnicodeChar: ch.into(),
                },
                ..Default::default()
            },
        },
    });
    let mut count = 0;
    // SAFETY: valid console handle, live events array and count pointer.
    assert_ne!(
        unsafe { WriteConsoleInputW(input.as_raw_handle(), events.as_ptr(), 2, &mut count) },
        0
    );
    assert_eq!(count, 2);
    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .stdin(input)
        .args(BACKUP.split_whitespace())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let body = String::from_utf8(out.stderr).unwrap();
    assert!(
        body.contains("已取消备份，未发布快照") && !body.contains("结果不明"),
        "{body}"
    );
    assert_eq!(files(&h.0), before);
}

#[test]
fn snapshot_search_timeline() {
    let h = Home::new();
    h.host_at("OnlyTitle", "timeline", &["a"], false, |_| 1797897600);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let range = "--since 2026-12-20T08:00:00+08:00 --until 2026-12-21T00:00:00Z";
    let query = |line: &str| h.run(&format!("thread {line} --snapshot {id}"), 0)["data"].clone();
    assert_eq!(query("list --title OnlyTitle")["items"][0]["threadId"], "a");
    assert_eq!(query(&format!("list {range}"))["items"], json!([]));
    for term in ["OnlyTitle", "sample", "beyond", "absent"] {
        assert_eq!(query(&format!("search {term} {range}"))["items"], json!([]));
    }
    assert_eq!(
        query("search beyond --since 2026-12-21T00:00:00Z")["items"][0]["threadId"],
        "a"
    );
    assert_eq!(
        query("search néedle --until 2026-12-20T00:00:00Z")["items"],
        json!([])
    );
    assert_eq!(
        query(&format!("search fallback {range}"))["items"][0]["threadId"],
        "a"
    );
    let result = query(&format!("search néedle --project sync {range}"));
    assert_eq!(result["items"].as_array().unwrap().len(), 1);
    assert_eq!(result["items"][0]["versions"][0]["versionId"], id);
    assert_eq!(result["items"][0]["snippet"], "跨日NéeDle");
    assert_eq!(result["gaps"], json!([]));
    let occ = format!("occurrences a néedle --revision {id} {range} --limit 1");
    assert!(
        human(&h, &format!("thread search néedle --snapshot {id}")).contains("thread occurrences")
    );
    assert!(human(&h, &format!("thread {occ} --snapshot {id}")).contains("thread turns"));
    let mut page = query(&occ);
    for (i, (turn, item, byte)) in [("before", "q", 6), ("after", "a", 4), ("after", "a", 12)]
        .iter()
        .enumerate()
    {
        let row = &page["items"][0];
        assert_eq!(row["turnId"], *turn);
        assert_eq!(row["itemId"], *item);
        assert_eq!(row["byteStart"], *byte);
        let jump = row["turnCursor"].as_str().unwrap();
        let turns = query(&format!("turns a --cursor {jump} --limit 1"));
        assert_eq!(turns["items"][0]["turnId"], *turn);
        if i == 0 {
            assert_eq!(turns["items"][0]["startedAt"], "2026-12-19T23:59:58+00:00");
            assert_eq!(row["timestamp"], "2026-12-20T00:00:00Z");
            assert!(query("items a before").to_string().contains("sample"));
            assert_eq!(
                query(&format!("turns a {range}"))["items"][0]["turnId"],
                "after"
            );
        }
        if i < 2 {
            let next = page["nextCursor"].as_str().unwrap();
            for wrong in [
                "occurrences a néedle --limit 1",
                "occurrences a other --limit 1",
                "search néedle",
            ] {
                assert!(h
                    .run(
                        &format!("thread {wrong} --snapshot {id} --cursor {next}"),
                        1
                    )
                    .get("data")
                    .is_none());
            }
            for wrong in [
                occ.replace("08:00:00", "08:00:01"),
                occ.replace("limit 1", "limit 2"),
                occ.replace("néedle", "other"),
            ] {
                assert!(h
                    .run(
                        &format!("thread {wrong} --snapshot {id} --cursor {next}"),
                        1
                    )
                    .get("data")
                    .is_none());
            }
            page = query(&format!("{occ} --cursor {next}"));
        } else {
            assert!(page["nextCursor"].is_null())
        }
    }
    assert_eq!(files(&h.0), before);
}

#[test]
fn snapshot_search_unknown_and_paging() {
    let h = Home::new();
    h.configure(&["a", "b"], &[]);
    h.host_sample("title", "needle --json", &["a", "b"], false);
    let v = h.run(BACKUP, 0);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    let flags = format!("thread search --snapshot {id} -- --json");
    assert_eq!(
        h.run(&flags, 0)["data"]["items"].as_array().unwrap().len(),
        2
    );
    assert!(human(&h, &flags).contains("thread occurrences"));
    let line = format!("thread search needle --snapshot {id} --limit 1");
    let first = h.run(&line, 0);
    assert_eq!(first["data"]["items"][0]["threadId"], "a");
    let next = first["data"]["nextCursor"].as_str().unwrap();
    let second = h.run(&format!("{line} --cursor {next}"), 0);
    assert_eq!(second["data"]["items"][0]["threadId"], "b");
    assert!(second["data"]["nextCursor"].is_null());
    for cmd in ["search needle", "occurrences a needle"] {
        let partial = h.run(
            &format!("thread {cmd} --snapshot {id} --since 2026-12-20"),
            1,
        );
        assert_eq!(partial["data"]["gaps"][0]["reason"], "unknownTime");
        assert_eq!(partial["data"]["items"], json!([]));
    }
    let occ = h.run(&format!("thread occurrences a needle --snapshot {id}"), 0);
    assert!(occ["data"]["items"][0]["timestamp"].is_null());
    assert_eq!(occ["data"]["items"][0]["itemId"], "v");
    h.configure(&["a"], &[]);
    for suffix in [
        format!("{line} --cursor {next}"),
        format!("thread occurrences b needle --snapshot {id}"),
    ] {
        assert!(h.run(&suffix, 1).get("data").is_none());
    }
}

#[test]
fn folded_terms_keep_original_offsets() {
    let h = Home::new();
    h.host_sample("title", "🙂ΟΣ ﬀ Straße ΟΣ", &["a"], false);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    assert_eq!(
        h.run(&format!("thread occurrences a f --snapshot {id}"), 0)["data"]["items"],
        json!([])
    );
    for (term, positions) in [
        ("ος", vec![4, 21]),
        ("οσ", vec![4, 21]),
        ("FF", vec![9]),
        ("STRASSE", vec![13]),
    ] {
        let found = h.run(&format!("thread search {term} --snapshot {id}"), 0);
        assert_eq!(found["data"]["items"][0]["snippet"], "🙂ΟΣ ﬀ Straße ΟΣ");
        let hits = h.run(&format!("thread occurrences a {term} --snapshot {id}"), 0);
        let rows = hits["data"]["items"].as_array().unwrap();
        assert_eq!(rows.len(), positions.len());
        for (row, position) in rows.iter().zip(positions) {
            assert_eq!(row["byteStart"], position);
            assert_eq!(row["itemId"], "v");
            let jump = row["turnCursor"].as_str().unwrap();
            assert_eq!(
                h.run(
                    &format!("thread turns a --snapshot {id} --cursor {jump}"),
                    0
                )["data"]["items"][0]["turnId"],
                "t"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn copy_search_navigation_preserves_control_characters() {
    let h = Home::new();
    let term = "tab\tline\n\u{202e}end\n\n";
    h.host_sample("title", &format!("前{term}后"), &["a"], false);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let bin = Path::new(env!("CARGO_BIN_EXE_macaron"));
    let run = |program: &Path, args: &[&str]| {
        let out = Command::new(program)
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env("PATH", bin.parent().unwrap())
            .current_dir(&h.0)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains(['\t', '\u{202e}']));
        text
    };
    for needle in [term, "tab\tline", "line\n\u{202e}end"] {
        let output = run(bin, &["thread", "search", needle, "--snapshot", id]);
        let cmd = output
            .lines()
            .find_map(|l| l.strip_prefix("逐次定位 "))
            .unwrap();
        let copied = run(Path::new("/bin/sh"), &["-c", cmd]);
        let direct = run(
            bin,
            &["thread", "occurrences", "a", needle, "--snapshot", id],
        );
        assert_eq!(copied, direct);
        assert!(copied.contains("条目 \"v\"") && copied.contains("展开轮次"));
    }
}

#[test]
fn unknown_package_is_never_imported_or_rewritten() {
    let home = Home::new();
    let path = home.0.join("unknown.pack");
    fs::write(&path, b"unknown-format\nSYNTHETIC").unwrap();
    mode(&path, 0o600);
    let before = files(&home.0);
    for command in ["verify", "restore", "thread read a"] {
        home.run(&format!("{command} --source {}", path.display()), 1);
        assert_eq!(before, files(&home.0));
    }
}
