// macOS / Linux / Windows: identical assertions, isolated official RPC hosts.
use super::*;
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
fn start(m: &Machine, s: &mut StdioServer, p: &Value) -> Value {
    let endpoint = responder();
    rpc(s,20,"thread/start",json!({"cwd":m.root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone()
}
fn state(m: &Machine) -> std::collections::BTreeMap<PathBuf, ObjectRef> {
    let setup: Value =
        serde_json::from_slice(&fs::read(m.home.join(".macaron/setup.json")).unwrap()).unwrap();
    target_state(m, text(&setup["dataset"]))
}
fn members(m: &Machine, p: &Value) -> std::collections::BTreeMap<String, Value> {
    let mut s = m.start();
    let mut out = std::collections::BTreeMap::new();
    let mut cursor = Value::Null;
    loop {
        let page = rpc(
            &mut s,
            100,
            "thread/list",
            json!({"projectId":p,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":2,"cursor":cursor}),
        );
        for row in page["data"].as_array().unwrap() {
            let id = text(&row["id"]);
            let thread = rpc(
                &mut s,
                101,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            let attachments = rpc(
                &mut s,
                102,
                "thread/attachment/list",
                json!({"threadId":id,"limit":100}),
            );
            assert!(out
                .insert(
                    id.into(),
                    json!([thread["thread"]["turns"], attachments["data"]])
                )
                .is_none());
        }
        cursor = page["nextCursor"].clone();
        if cursor.is_null() {
            return out;
        }
    }
}
#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses"]
fn single_pack_versions() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let parent = start(&a, &mut s, &project);
    let image = a.root.join("shared.png");
    let raw = STANDARD.decode(PNG).unwrap();
    fs::write(&image, &raw).unwrap();
    mode(&image, 0o600);
    rpc(
        &mut s,
        21,
        "turn/start",
        json!({"threadId":parent,"input":[{"type":"text","text":"PREFIX_SEL"},{"type":"localImage","path":image}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
    let id = rpc(
        &mut s,
        22,
        "thread/fork",
        json!({"threadId":parent,"cwd":a.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}),
    )["thread"]["id"]
        .clone();
    turn(&mut s, 23, &parent, "PARENT_PRIVATE");
    let other = start(&a, &mut s, &project);
    turn(&mut s, 24, &other, "UNSELECTED_PRIVATE");

    let save = [
        "backup",
        "--project",
        &sync,
        "--redaction",
        "original",
        "--allow-image",
        image.to_str().unwrap(),
    ];
    let denied = a.run(&save[..5], 1);
    assert_eq!(denied["data"]["mediaIssues"][0]["reason"], "Denied");
    let partial = a.run(
        &[&save[..5], &["--confirm", &answer(&denied, 0, "original")]].concat(),
        1,
    );
    assert_eq!(partial["data"]["published"], true);
    assert_eq!(partial["data"]["skipped"], 2);
    partial_project(&a, &sync, &other, text(&partial["data"]["snapshotId"]));
    let first = a.confirm(&save, "original");
    let segments = || {
        files(&a.store)
            .into_values()
            .filter(|b| b.starts_with(b"{\"ordinal\":"))
            .collect::<std::collections::BTreeSet<_>>()
    };
    let original_segments = segments();
    assert!(!original_segments.is_empty());
    rpc(
        &mut s,
        29,
        "thread/name/set",
        json!({"threadId":id,"name":"RENAMED_SEL"}),
    );
    let renamed = a.confirm(&save, "original");
    assert_ne!(renamed["data"]["snapshotId"], first["data"]["snapshotId"]);
    assert!(original_segments == segments());
    turn(&mut s, 31, &id, "LATER_ONE");
    turn(&mut s, 32, &id, "LATER_TWO");
    drop(s);
    let last = a.confirm(&save, "original");
    let appended = segments();
    assert!(original_segments.is_subset(&appended));
    assert_eq!(appended.len() - original_segments.len(), 4);
    let early = tmp.0.join("early");
    let late = tmp.0.join("late");
    let blob = files(&a.store)
        .into_iter()
        .find(|(_, data)| *data == raw)
        .unwrap()
        .0;
    let request = [
        "backup",
        "--thread",
        text(&id),
        "--snapshot",
        text(&first["data"]["snapshotId"]),
        "--output",
        early.to_str().unwrap(),
        "--redaction",
        "original",
    ];
    let yes = answer(&a.run(&request, 1), 0, "original");
    fs::write(&blob, b"bad").unwrap();
    a.run(&[&request[..], &["--confirm", &yes]].concat(), 1);
    assert!(!early.exists());
    fs::write(&blob, &raw).unwrap();
    let before = files(&a.store);
    for (saved, path) in [(&first, &early), (&last, &late)] {
        let args = [
            "backup",
            "--thread",
            text(&id),
            "--snapshot",
            text(&saved["data"]["snapshotId"]),
            "--output",
            path.to_str().unwrap(),
            "--redaction",
            "original",
        ];
        let preview = a.run(&[&args[..], &["--dry-run"]].concat(), 0);
        assert!(!path.exists());
        if path == &late {
            a.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
            assert!(!path.exists());
        }
        let written = a.confirm(&args, "original");
        assert_eq!(preview["data"], written["data"]);
        let bytes = fs::read(path).unwrap();
        let pack: Value = serde_json::from_slice(&bytes).unwrap();
        let objects = pack[1]["objects"].as_object().unwrap();
        let mut all = bytes.clone();
        let mut images = 0;
        for (digest, obj) in objects {
            let data = STANDARD.decode(text(obj)).unwrap();
            let sha = ObjectRef::seal(&data)
                .sha256
                .map(|b| format!("{b:02x}"))
                .concat();
            assert_eq!(digest, &sha);
            images += usize::from(data == raw);
            all.extend(data);
        }
        assert_eq!(images, 1);
        let content = String::from_utf8_lossy(&all);
        assert!(content.contains("PREFIX_SEL"));
        for excluded in [
            "PARENT_PRIVATE",
            "UNSELECTED_PRIVATE",
            text(&parent),
            text(&other),
        ] {
            assert!(!content.contains(excluded));
        }
        assert_eq!(content.contains("LATER_TWO"), path == &late);
    }
    both(&a, &sync, &id, text(&first["data"]["snapshotId"]), &early);
    assert!(before == files(&a.store));
    fs::rename(&a.store, tmp.0.join("detached")).unwrap();
    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    fs::remove_file(image).unwrap();
    for (n, paths) in [[&late, &early], [&early, &late]].iter().enumerate() {
        let (b, mut s, dest, _) = Machine::new(&tmp.0.join(format!("b{n}")));
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let existing = start(&b, &mut s, &dest);
        turn(&mut s, 40, &existing, "KEEP_LOCAL");
        drop(s);
        let initial = members(&b, &dest);
        let store = files(&b.store);
        let original = state(&b);
        let damaged = tmp.0.join(format!("broken{n}"));
        let mut broken = fs::read(&early).unwrap();
        let mid = broken.len() / 2;
        broken[mid] ^= 1;
        fs::write(&damaged, broken).unwrap();
        mode(&damaged, 0o600);
        b.run(&["verify", "--source", damaged.to_str().unwrap()], 1);
        b.run(&["restore", "--source", damaged.to_str().unwrap()], 1);
        b.run(&["sync", "--thread", text(&id)], 2);
        assert!(state(&b) == original);
        assert!(initial == members(&b, &dest));
        let mut imported = Value::Null;
        for (i, path) in paths.iter().enumerate() {
            let name = path.to_str().unwrap();
            let verify = b.run(&["verify", "--source", name], 0);
            assert_eq!(verify["data"]["coverage"], json!([id]));
            assert_eq!(verify["data"]["resources"], 1);
            assert_eq!(verify["data"]["original"], true);
            assert_eq!(
                verify["data"]["sha256"],
                ObjectRef::seal(&fs::read(path).unwrap())
                    .sha256
                    .map(|b| format!("{b:02x}"))
                    .concat()
            );
            let read = b.run(&["thread", "read", text(&id), "--source", name], 0);
            assert_eq!(
                read["data"]["records"].as_array().unwrap().len(),
                if **path == late { 6 } else { 2 }
            );
            assert_eq!(
                read["data"]["resources"][0]["url"],
                format!("data:image/png;base64,{PNG}")
            );
            let args = [
                "restore",
                "--source",
                name,
                "--map",
                &sync,
                a.root.to_str().unwrap(),
                b.root.to_str().unwrap(),
            ];
            if n == 1 && i == 1 {
                let paused = b.run(&args, 1);
                assert!(text(&paused["error"]).contains("追加"));
                continue;
            }
            if i == 0 {
                let wrong = answer(&b.run(&args, 1), 0, "restore");
                let mut swapped = args;
                swapped[2] = paths[1].to_str().unwrap();
                b.run(&[&swapped[..], &["--confirm", &wrong]].concat(), 1);
                assert!(state(&b) == original);
                assert!(initial == members(&b, &dest));
            }
            let restored = b.confirm(&args, "restore");
            if i == 0 {
                imported = restored["data"]["targetThreadId"].clone();
            }
            assert_eq!(restored["data"]["targetThreadId"], imported);
            let retry = b.confirm(&args[..3], "restore");
            assert_eq!(retry["data"]["reused"], true);
            assert_eq!(retry["data"]["targetThreadId"], imported);
            if i == 0 {
                let ready = fs::read_dir(b.home.join(".macaron"))
                    .unwrap()
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| p.extension().is_some_and(|x| x == "ready"))
                    .unwrap();
                let paused = tmp.0.join(format!("frozen{n}"));
                fs::rename(&ready, &paused).unwrap();
                let before = state(&b);
                let blocked = b.run(&args, 1);
                assert!(text(&blocked["error"]).contains("未决"));
                assert!(before == state(&b));
                fs::rename(&paused, ready).unwrap();
            }
        }
        follow(&b, &imported, &dest, n == 0);
        let after = members(&b, &dest);
        assert_eq!(after[text(&existing)], initial[text(&existing)]);
        assert_eq!(after.len(), initial.len() + 1);
        assert_eq!(after[text(&imported)][1].as_array().unwrap().len(), 1);
        let args = [
            "restore",
            "--source",
            paths[0].to_str().unwrap(),
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let replay = answer(&b.run(&args, 1), 0, "restore");
        let before = state(&b);
        let paused = b.run(&[&args[..], &["--confirm", &replay]].concat(), 1);
        assert!(text(&paused["error"]).contains("新增"));
        assert!(before == state(&b));
        assert!(after == members(&b, &dest));
        b.run(&["sync", "--thread", text(&id)], 2);
        assert!(before == state(&b));
        assert!(after == members(&b, &dest));
        let receipts = fs::read_dir(b.home.join(".macaron"))
            .unwrap()
            .flatten()
            .filter(|e| {
                let name = e.file_name();
                name.to_str().unwrap().starts_with("single-")
                    && e.path()
                        .extension()
                        .is_some_and(|v| Uuid::parse_str(v.to_str().unwrap()).is_ok())
            })
            .count();
        assert_eq!(receipts, 2 - n);
        assert!(store == files(&b.store));
    }
}

#[test]
#[ignore = "isolated Codex 0.180.0 and loopback Responses"]
fn single_pack_mask() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, sync) = Machine::new(&tmp.0.join("a"));
    let (b, other, dest, _) = Machine::new(&tmp.0.join("b"));
    drop(other);
    let id = start(&a, &mut s, &project);
    turn(&mut s, 21, &id, "password=RISK_TEST_VALUE");
    let saved = a.confirm(&["backup", "--project", &sync], "mask");
    let snap = text(&saved["data"]["snapshotId"]);
    let path = tmp.0.join("masked");
    let name = path.to_str().unwrap();
    let args = [
        "backup",
        "--thread",
        text(&id),
        "--snapshot",
        snap,
        "--output",
        name,
    ];
    a.run(&[&args[..], &["--redaction", "original"]].concat(), 1);
    assert!(!path.exists());
    a.confirm(&args, "mask");
    for i in 0..2 {
        if i == 1 {
            turn(&mut s, 22, &id, "APPENDED_LOCAL");
        }
        let before = members(&a, &project);
        let archive = state(&a);
        let report = a.run(&["restore", "--source", name], 1);
        assert_eq!(report["data"]["queryOnly"], true);
        assert!(report["confirmations"].is_null());
        assert!(archive == state(&a));
        assert!(before == members(&a, &project));
        assert_eq!(before[text(&id)][0].as_array().unwrap().len(), i + 1);
    }
    drop(s);
    fs::rename(&a.store, tmp.0.join("removed")).unwrap();
    let empty = members(&b, &dest);
    let archive = state(&b);
    assert!(empty.is_empty());
    let report = b.run(&["verify", "--source", name], 0);
    assert_eq!(report["data"]["original"], false);
    let read = b.run(&["thread", "read", text(&id), "--source", name], 0);
    assert!(read.to_string().contains("password"));
    assert!(!read.to_string().contains("RISK_TEST_VALUE"));
    assert!(!read.to_string().contains("APPENDED_LOCAL"));
    b.run(&["thread", "read", text(&project), "--source", name], 1);
    b.run(&["restore", "--source", name], 1);
    b.run(
        &["restore", "--source", name, "--confirm", "fake=restore"],
        1,
    );
    b.run(&["sync", "--thread", text(&id)], 2);
    b.run(&["sync", "--source", name], 2);
    assert!(empty == members(&b, &dest));
    assert!(archive == state(&b));
}

// No RPC required. All hosts must keep a canonical v1 context out of the
// publication reader, including when an attacker supplies a project map.
#[test]
fn single_pack_legacy() {
    use macaron_core::{backup::restore::single::inspect, portable::Context};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let home = tmp.0.join("home");
    let host = tmp.0.join("host");
    private_dir(&home);
    private_dir(&host);
    let old = home.join("old");
    let id = Uuid::new_v4().to_string();
    let ctx=Context::capture(&json!({"id":id,"turns":[{"status":"completed","items":[{"type":"userMessage","content":[{"type":"text","text":"request"}]},{"type":"agentMessage","text":"response"}]}]})).unwrap();
    let bytes = ctx.encode();
    assert!(inspect(&bytes).is_none());
    fs::write(&old, &bytes).unwrap();
    mode(&old, 0o600);
    let run = |args: &[&str], code| {
        let o = Command::new(binary())
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &host)
            .current_dir(&home)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(code));
        serde_json::from_slice::<Value>(&o.stdout).unwrap()
    };
    let source = old.to_str().unwrap();
    let verify = run(&["verify", "--source", source], 0);
    assert_eq!(verify["data"]["format"], "context.1");
    let dry = run(&["restore", "--source", source, "--dry-run"], 0);
    assert_eq!(dry["data"]["messages"], 2);
    assert_eq!(dry["data"]["sha256"], verify["data"]["sha256"]);
    run(&["restore", "--source", source, "--map", "s=t"], 1);
    run(&["thread", "read", &id, "--source", source], 1);
    let mut damaged = bytes;
    damaged.push(b' ');
    fs::write(&old, damaged).unwrap();
    run(&["verify", "--source", source], 1);
    run(&["restore", "--source", source, "--dry-run"], 1);
    assert!(!home.join(".macaron-imports").exists());
}

// SEL-02-02 on all hosts: two members without image grants must stay out.
fn partial_project(a: &Machine, sync: &str, covered: &Value, snap: &str) {
    let (b, mut host, dest, _) = Machine::new(&a.home.parent().unwrap().join("partial"));
    let keep = start(&b, &mut host, &dest);
    turn(&mut host, 41, &keep, "KEEP_PARTIAL");
    drop(host);
    b.configure(&a.store);
    b.confirm(
        &["project", "bind", text(&dest), b.root.to_str().unwrap()],
        "bind",
    );
    let initial = members(&b, &dest);
    assert_eq!(initial.len(), 1);
    let before = state(&b);
    let storage = files(&a.store);
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--map",
        sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let yes = answer(&b.run(&args, 1), 0, "restore");
    let result = b.run(&[&args[..], &["--confirm", &yes]].concat(), 1);
    assert_eq!(result["data"]["skipped"], 2);
    assert_eq!(result["data"]["baselineAdvanced"], false);
    let [only] = result["results"].as_array().unwrap().as_slice() else {
        panic!("scope")
    };
    assert_eq!(only["threadId"], *covered);
    assert_eq!(only["prepared"], true);
    assert_eq!(only["association"], "verified");
    let id = &only["targetThreadId"];
    let observe = || {
        let mut s = b.start();
        let t = rpc(
            &mut s,
            60,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        );
        assert_eq!(t["thread"]["projectId"], dest);
        let links = rpc(
            &mut s,
            61,
            "thread/attachment/list",
            json!({"threadId":id,"limit":100}),
        );
        assert_eq!(links["data"].as_array().unwrap().len(), 1);
        json!([t["thread"]["turns"], links["data"]])
    };
    let got = observe();
    let after = members(&b, &dest);
    assert_eq!(after[text(&keep)], initial[text(&keep)]);
    assert!(after.keys().all(|k| k == text(&keep) || k == text(id)));
    assert!(before == state(&b));
    let operations = files_for_intent(&b.home);
    assert!(!operations.is_empty());
    b.run(&["sync", "--thread", text(covered)], 2);
    assert!(after == members(&b, &dest));
    assert!(got == observe());
    assert!(before == state(&b));
    assert!(operations == files_for_intent(&b.home));
    assert!(storage == files(&a.store));
}

// macOS/Linux/Windows: CLI confirmation + instrumented official RPC transport.
use macaron_core::{
    backup::restore::{single::inspect, Replica, Restore},
    provider::Client,
};
struct Counted<'a>(StdioServer, &'a std::cell::Cell<[u32; 2]>);
impl Transport for Counted<'_> {
    fn send(&mut self, v: Value) -> std::io::Result<()> {
        let mut n = self.1.get();
        n[0] += u32::from(v["method"] == "thread/start");
        n[1] += u32::from(v["method"] == "thread/inject_items");
        self.1.set(n);
        self.0.send(v)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.0.receive()
    }
    fn close(&mut self) {
        self.0.close()
    }
}
fn both(a: &Machine, sync: &str, id: &Value, snap: &str, file: &Path) {
    let pack = inspect(&fs::read(file).unwrap()).unwrap();
    for first in [true, false] {
        let (b, mut s, p, _) = Machine::new(&file.with_extension(first.to_string()));
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let keep = start(&b, &mut s, &p);
        turn(&mut s, 70, &keep, "OTHER");
        drop(s);
        let before = members(&b, &p);
        let _ = state(&b);
        let old = a.root.to_str().unwrap();
        let new = b.root.to_str().unwrap();
        let calls = std::cell::Cell::new([0; 2]);
        let connect = || {
            Client::connect_restore(Counted(
                StdioServer::spawn(&b.program, &b.host).ok()?,
                &calls,
            ))
            .ok()
        };
        let apply = |formal| {
            let map = ["--map", sync, old, new];
            let args = if formal {
                [
                    &[
                        "restore",
                        "--thread",
                        text(id),
                        "--snapshot",
                        snap,
                        "--replica",
                        a.store.to_str().unwrap(),
                    ][..],
                    &map,
                ]
                .concat()
            } else {
                [&["restore", "--source", file.to_str().unwrap()][..], &map].concat()
            };
            let q = b.run(&args, 1);
            assert_eq!(q["data"]["newThread"], calls.get() == [0, 0]);
            let token = (text(&q["confirmations"][0]["id"]), "restore");
            let req = Restore {
                home: &b.home,
                host: &b.host,
                from_default: false,
                map: &[(sync, Some(old), new)],
                replica: Replica {
                    thread: text(id),
                    snapshot: snap,
                    root: if formal { &a.store } else { file },
                },
            };
            let report = if formal {
                req.execute(&[token], false, connect)
            } else {
                req.import(&pack, Some(token), false, connect)
            }
            .unwrap();
            assert_eq!(calls.get(), [1, 1]);
            report
        };
        let initial = apply(first);
        assert_eq!(initial["success"], true);
        let target = &initial["data"]["targetThreadId"];
        let snapshot = || (state(&b), files_for_intent(&b.home), members(&b, &p));
        let saved = snapshot();
        let retry = apply(!first);
        assert_eq!(retry["success"], true);
        assert_eq!(retry["data"]["targetThreadId"], *target);
        assert_eq!(retry["data"]["reused"], true);
        assert_eq!(retry["data"]["association"], "verified");
        assert!(saved == snapshot());
        follow(&b, target, &p, false);
        let changed = snapshot();
        assert_eq!(changed.2.len(), before.len() + 1);
        assert_eq!(changed.2[text(&keep)], before[text(&keep)]);
        assert_eq!(changed.2[text(target)][1].as_array().unwrap().len(), 1);
        assert_eq!(apply(!first)["success"], false);
        assert!(changed == snapshot());
    }
}

fn follow(b: &Machine, imported: &Value, dest: &Value, late: bool) {
    let (tx, rx) = std::sync::mpsc::channel();
    let url = observed_fixture(false, Some(tx));
    let mut reopened = b.start();
    rpc(
        &mut reopened,
        51,
        "thread/resume",
        json!({"threadId":imported,"projectId":dest,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut reopened, 52, imported, "FOLLOW_UP");
    drop(reopened);
    let request = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap()
        .to_string();
    assert!(request.contains(PNG));
    assert_eq!(request.matches("PREFIX_SEL").count(), 1);
    assert_eq!(request.contains("LATER_TWO"), late);
    assert!(!request.contains("PARENT_PRIVATE"));
}

// SEC-03-05: the title is in the archive but never in the injected messages.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn representation_title() {
    for first in [true, false] {
        let tmp = Temp(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        let (a, mut s, p, sync) = Machine::new(&tmp.0.join("a"));
        let (b, t, dest, _) = Machine::new(&tmp.0.join("b"));
        drop(t);
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
        let id = start(&a, &mut s, &p);
        turn(&mut s, 21, &id, "SAFE_BODY_SEC");
        rpc(
            &mut s,
            22,
            "thread/name/set",
            json!({"threadId":id,"name":"password=TITLE_SYNTHETIC"}),
        );
        let mask = || a.confirm(&["backup", "--project", &sync], "mask");
        let orig = || {
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            )
        };
        let (o, m) = if first {
            (orig(), mask())
        } else {
            let m = mask();
            (orig(), m)
        };
        assert_eq!(m["results"][0]["maskedCount"], 1);
        assert_eq!(m["results"][0]["queryOnly"], true);
        assert_eq!(o["results"][0]["originalVerified"], true);
        let all = files(&a.store);
        let manifest = |r: &Value| {
            all.values()
                .filter_map(|raw| serde_json::from_slice::<Value>(raw).ok())
                .find(|v| v["snapshot"] == r["data"]["snapshotId"] && v["members"].is_array())
                .unwrap()["members"][0]
                .clone()
        };
        let original = manifest(&o);
        let masked = manifest(&m);
        assert!(original["business"].is_array() && original["business"] == masked["business"]);
        assert!(original["info"].to_string().contains("TITLE_SYNTHETIC"));
        assert!(masked["info"].to_string().contains("***************"));
        assert!(masked["original"].is_null() && original["original"].is_object());
        b.configure(&a.store);
        b.confirm(
            &["project", "bind", text(&dest), b.root.to_str().unwrap()],
            "bind",
        );
        let args = [
            "restore",
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        let before = state(&b);
        let denied = b.run(
            &[&args[..], &["--snapshot", text(&m["data"]["snapshotId"])]].concat(),
            1,
        );
        assert_eq!(denied["results"][0]["decision"], "queryOnly");
        assert!(
            denied["confirmations"].is_null()
                && b.host_threads().is_empty()
                && files_for_intent(&b.home).is_empty()
        );
        assert!(before == state(&b));
        let q = b.run(&args, 1);
        assert_eq!(q["data"]["snapshotId"], o["data"]["snapshotId"]);
        assert_eq!(q["results"][0]["decision"], "prepare");
        let done = b.run(
            &[&args[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
            0,
        );
        // A complete formal project handoff now saves exactly its confirmed
        // source-to-target mapping. Pin this file as well for the later refusal.
        let mut expected = before;
        let current = state(&b);
        let added = current
            .keys()
            .filter(|path| !expected.contains_key(*path))
            .collect::<Vec<_>>();
        let [path] = added.as_slice() else {
            panic!("expected one mapping")
        };
        assert!(path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("roots-"));
        let local = b.run(&["setup"], 0)["data"]["bindings"][0]["syncId"].clone();
        let value = json!({"target":local,"pairs":{(a.root.to_str().unwrap()):b.root},"pin":[sync,a.root,b.root]});
        expected.insert(
            (*path).clone(),
            ObjectRef::seal(&serde_json::to_vec(&value).unwrap()),
        );
        assert!(current == expected);
        let before = expected;
        let item = &done["results"][0];
        assert_eq!(item["association"], "verified");
        assert_eq!(item["prepared"], true);
        let imported = &item["targetThreadId"];
        b.verify_handoff(&json!({"data":{"operationId":item["preview"]["operationId"],"targetThreadId":imported}}));
        let (tx, rx) = std::sync::mpsc::channel();
        let url = observed_fixture(false, Some(tx));
        let mut reopened = b.start();
        rpc(
            &mut reopened,
            51,
            "thread/resume",
            json!({"threadId":imported,"cwd":b.root,"projectId":dest,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut reopened, 52, imported, "SAFE_FOLLOW_UP");
        drop(reopened);
        let request = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .to_string();
        assert_eq!(request.matches("SAFE_BODY_SEC").count(), 1);
        assert!(!request.contains("TITLE_SYNTHETIC") && !request.contains("***************"));
        let after = members(&b, &dest);
        assert_eq!(after.len(), 1);
        assert_eq!(after[text(imported)][1].as_array().unwrap().len(), 1);
        assert!(after[text(imported)][0]
            .to_string()
            .contains("SAFE_FOLLOW_UP"));
        let receipts = files_for_intent(&b.home);
        assert!(!receipts.is_empty());
        turn(&mut s, 23, &id, "LATER_TITLE_BODY");
        let later = mask();
        assert_eq!(later["results"][0]["queryOnly"], true);
        let stopped = b.run(&args, 1);
        assert_eq!(stopped["data"]["snapshotId"], later["data"]["snapshotId"]);
        assert!(stopped["confirmations"].is_null());
        assert!(
            after == members(&b, &dest)
                && receipts == files_for_intent(&b.home)
                && before == state(&b)
        );
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn representation_inherited_mask() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, p, sync) = Machine::new(&tmp.0.join("a"));
    let parent = start(&a, &mut s, &p);
    turn(&mut s, 21, &parent, "INHERITED password=REPEATED");
    let child=rpc(&mut s,22,"thread/fork",json!({"threadId":parent,"cwd":a.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":responder(),"wire_api":"responses","request_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 23, &parent, "EXCLUDED_PARENT");
    turn(&mut s, 24, &child, "BRANCH password=REPEATED");
    drop(s);
    let saved = a.confirm(&["backup", "--project", &sync], "mask");
    let file = tmp.0.join("child");
    let name = file.to_str().unwrap();
    a.confirm(
        &[
            "backup",
            "--thread",
            text(&child),
            "--snapshot",
            text(&saved["data"]["snapshotId"]),
            "--output",
            name,
        ],
        "mask",
    );
    fs::rename(&a.store, tmp.0.join("detached")).unwrap();
    let (b, mut t, dest, _) = Machine::new(&tmp.0.join("b"));
    let read = b.run(&["thread", "read", text(&child), "--source", name], 0);
    let rows = &read["data"]["records"];
    assert_eq!(rows.as_array().unwrap().len(), 4);
    assert!(rows[0].to_string().contains("INHERITED") && rows[2].to_string().contains("BRANCH"));
    assert_eq!(rows.to_string().matches("********").count(), 2);
    assert!(
        !rows.to_string().contains("REPEATED") && !rows.to_string().contains("EXCLUDED_PARENT")
    );
    for n in 0..2 {
        if n == 1 {
            let local = start(&b, &mut t, &dest);
            turn(&mut t, 31, &local, "KEEP_LOCAL");
        }
        let old = members(&b, &dest);
        let initial = b.host_threads();
        assert_eq!(initial.len(), n);
        assert_eq!(old.len(), n);
        let ledger = state(&b);
        let report = b.run(&["restore", "--source", name], 1);
        assert!(report["data"]["queryOnly"] == true && report["confirmations"].is_null());
        assert!(initial == b.host_threads() && old == members(&b, &dest));
        assert!(ledger == state(&b) && files_for_intent(&b.home).is_empty());
    }
}
