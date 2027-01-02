#[path = "archive/fixture.rs"]
mod fixture;
use fixture::remove_host;
#[cfg(windows)]
#[path = "support/windows.rs"]
mod windows;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
#[cfg(windows)]
#[path = "../../tests/windows_links.rs"]
mod windows_links;
#[cfg(windows)]
use windows::mode;
#[cfg(windows)]
use windows_links::link_file as symlink;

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
        h.mark("home");
        h.configure(&["a"], &["a"]);
        h
    }
    fn dataset(&self) -> &str {
        self.0.file_name().unwrap().to_str().unwrap()
    }
    fn configure(&self, threads: &[&str], images: &[&str]) {
        let p = self.0.join(".macaron/local.json");
        fs::write(&p,json!({"version":1,"dataset":self.dataset(),"syncId":"sync","nativeProject":"p","threads":threads,"inlineImages":images,"target":self.0.join("local"),"confirmMasked":true}).to_string()).unwrap();
        mode(&p, 0o600)
    }
    fn run(&self, line: &str, code: i32) -> Value {
        let mut args: Vec<_> = line.split_whitespace().collect();
        let index = args.iter().position(|a| *a == "--").unwrap_or(args.len());
        args.insert(index, "--json");
        self.mark("cli");
        let r = Command::new(crate::reader::reader())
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
        let mut input = String::from("capture\n");
        let mut n = 0;
        let mut send = |method: &str, result: Value| {
            input.push_str(method);
            input.push('\t');
            if method != "initialized" {
                input.push_str(&json!({"id":n,"result":result}).to_string());
                n += 1
            }
            input.push('\n');
        };
        send(
            "initialize",
            json!({"userAgent":"macaron/0.180.0-alpha.5.1"}),
        );
        send("initialized", Value::Null);
        let page = |rows: Value| json!({"nextCursor":null,"data":rows});
        let mut rows:Vec<_>=threads.iter().map(|t|json!({"id":t,"title":title,"projectId":"p","source":"cli","updatedAt":updated(t),"status":{"type":"idle"},"turns":[],"historyMode":"paginated"})).collect();
        if title.starts_with("shared-") {
            for row in &mut rows {
                row["cwd"] = json!("/private/test");
                row["title"] = json!("shared");
            }
        }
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
                let mut content = vec![match title
                    .strip_prefix("shared-")
                    .or_else(|| title.strip_prefix("unproven-"))
                {
                    Some(message) => json!({"type":"text","text":message}),
                    None => text,
                }];
                if image && !(answer == "shared-asset" && row["id"] == "c") {
                    content
                        .push(json!({"type":"image","url":format!("data:image/png;base64,{PNG}")}));
                }
                let reply = match answer {
                    "by-id" | "shared-asset" => format!("reply-{}", row["id"].as_str().unwrap()),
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
        fixture::install(&self.0, &input)
    }
}

fn check_damage(corrupt: bool, intact_index: bool) {
    use macaron_runtime::{objects::ObjectRef, segments::Index};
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
    let failure = h.run(&format!("verify --snapshot {id}"), 1);
    let impact = &failure["data"]["impact"];
    assert_eq!(impact["unknown"], false);
    assert_eq!(impact["issues"].as_array().unwrap().len(), 1);
    assert_eq!(impact["issues"][0]["kind"], "messageIndex");
    assert_eq!(impact["issues"][0]["threadId"], "a");
    let search = h.run(&format!("thread search FIRST --snapshot {id}"), 0);
    assert_eq!(search["data"]["messageIndexDegraded"], true);
    assert_eq!(search["data"]["items"][0]["snippet"], "first");
    let report = h.run(read, 0);
    let version = &report["data"]["versions"][0];
    assert_eq!(version["degradedMessageIndexParts"], json!([0]));
    assert_eq!(version["records"][2]["event"]["item"]["text"], "first");
    let text = Command::new(crate::reader::reader())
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

fn human(h: &Home, line: &str) -> String {
    let r = Command::new(crate::reader::reader())
        .env_clear()
        .env("HOME", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(line.split_whitespace())
        .output()
        .unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap()
}

#[path = "archive/listing.rs"]
mod listing;

fn unknown_creation_time(ms: Option<i64>) {
    use macaron_runtime::{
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
    let mut store = macaron_adapters::PLATFORM.open(dir).unwrap();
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

#[path = "archive/offline.rs"]
mod offline;

#[path = "archive/saving.rs"]
mod saving;

#[path = "archive/damage.rs"]
mod damage;

#[path = "archive/search.rs"]
mod search;

#[cfg(unix)]
#[path = "archive/plugin.rs"]
mod plugin;

#[path = "fixtures/reader.rs"]
mod reader;

#[test]
fn redirected_history_never_inherits_personal_consent() {
    let h = Home::new();
    h.host("clean", &["a"]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    assert!(h.run(&format!("thread read a --snapshot {id}"), 0)["data"]["versions"].is_array());
    for args in [
        vec!["thread", "read", "a", "--snapshot", id],
        vec!["thread", "list", "--snapshot", id],
        vec!["snapshot", "list"],
        vec!["thread", "search", "first", "--snapshot", id],
        vec!["thread", "turns", "a", "--snapshot", id],
        vec!["thread", "items", "a", "t", "--snapshot", id],
        vec!["thread", "occurrences", "a", "first", "--snapshot", id],
        vec!["project", "list", "--source", "archive"],
    ] {
        let r = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env("MACARON_HOST", "personal")
            .args(&args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(1), "{args:?}");
        let report: Value = serde_json::from_slice(&r.stdout).unwrap();
        assert_eq!(
            report,
            json!({"schemaVersion":1,"success":false,"error":"无法核验本机阅读接收方。请在可信终端本人确认。"})
        );
        assert!(r.stderr.is_empty());
    }
}
