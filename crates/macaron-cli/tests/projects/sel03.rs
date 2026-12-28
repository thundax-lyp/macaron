//! Local CLI and native service, isolated official App Server per machine.
//! Identical assertions on macOS and Linux.
use super::*;
use macaron_core::backup::sources::Policy;
fn list(m: &Machine) -> Value {
    m.run(&["device", "list"], 0)["data"].clone()
}
fn config(m: &Machine) -> PathBuf {
    m.home.join(".macaron")
}
fn preview(m: &Machine, opts: &[&str], code: i32) -> Value {
    let before = macaron_state(config(m), false);
    let report = m.run(&[&["sync", "--dry-run"][..], opts].concat(), code);
    assert!(before == macaron_state(config(m), false));
    report["data"].clone()
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn single_device() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let before = files(&a.store);
    let empty = preview(&a, &[], 0);
    assert_eq!(empty["sourceReason"], "noOtherDevices");
    assert_eq!(empty["threads"], 0);
    assert_eq!(empty["changed"], 0);
    assert_eq!(empty["sourceDeviceIds"], json!([]));
    assert_eq!(empty["published"], false);
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let fixed = ["--project", &sync];
    let live = preview(&a, &fixed, 0);
    assert_eq!(live["projects"], json!([sync]));
    assert_eq!(live["actions"][0]["threadId"], id);
    assert_eq!(live["actions"][0]["action"], "publish");
    assert!(before == files(&a.store));
    a.run(&["sync"], 1);
    a.run(
        &["sync", "--dry-run", "--from", text(&list(&a)["device"])],
        1,
    );
    assert!(before == files(&a.store));
    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let before = files(&a.store);
    let same = preview(&a, &fixed, 0);
    assert_eq!(same["unchanged"], 1, "{:?}", same["actions"]);
    let mut host = a.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, &id, "UPDATED_SYNTHETIC");
    drop(host);
    let updated = preview(&a, &fixed, 0);
    assert_eq!(updated["actions"][0]["reason"], "localChanged");
    assert_eq!(updated["actions"][0]["action"], "publish");
    assert!(!updated.to_string().contains("UPDATED_SYNTHETIC"));
    assert!(before == files(&a.store));
}
fn join(m: &Machine, root: &Path, p: &Value) -> String {
    m.configure(root);
    let bound = m.confirm(
        &["project", "bind", text(p), m.root.to_str().unwrap()],
        "bind",
    );
    text(&bound["data"]["syncId"]).to_owned()
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn policy_and_preview() {
    let tmp = Temp(rpc_temp());
    let (b, mut host, p, sync) = Machine::new(&tmp.0.join("b"));
    let id = scope::add(&mut host, 10, &b.root, &p);
    drop(host);
    b.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (a, host, p, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    let local = join(&a, &b.store, &p);
    let before = files(&b.store);
    let bid = list(&b)["device"].clone();
    let uuid = text(&bid);
    let other = Uuid::new_v4().to_string();
    let grant = ["setup", "--authorize-device", uuid];
    let from = ["--from", uuid];
    let initial = preview(&a, &[], 0);
    assert_eq!(initial["pendingAuthorization"], json!([bid]));
    assert_eq!(initial["sourceReason"], "authorizationRequired");
    assert!(!initial.to_string().contains(text(&id)));
    preview(&a, &from, 1);
    preview(&a, &["--from", &other], 1);
    a.run(&["setup", "--authorize-device", &other], 1);
    let state = macaron_state(config(&a), false);
    a.run(&[&grant[..], &["--dry-run"]].concat(), 0);
    assert!(state == macaron_state(config(&a), false));
    let q = a.run(&grant, 1);
    let confirm = answer(&q, 0, "save");
    let cancel = answer(&q, 0, "cancel");
    let apply = |x: &str, code| a.run(&[&grant[..], &["--confirm", x]].concat(), code);
    assert_eq!(apply(&cancel, 1)["data"]["cancelled"], true);
    apply(&confirm, 1);
    assert_eq!(list(&a)["authorized"], json!([]));
    let stale = answer(&a.run(&grant, 1), 0, "save");
    let fresh = answer(&a.run(&grant, 1), 0, "save");
    apply(&stale, 1);
    assert_eq!(list(&a)["authorized"], json!([]));
    apply(&fresh, 0);
    apply(&fresh, 1);
    assert_eq!(list(&a)["authorized"], json!([bid]));
    let allowed = Policy::load(&config(&a)).unwrap();
    let parsed = uuid.parse().unwrap();
    assert!(allowed.participates(parsed));
    let result = preview(&a, &["--from", uuid, "--from", uuid, "--project", &sync], 0);
    assert_eq!(result["sourceDeviceIds"], json!([bid]));
    assert_eq!(result["projects"], json!([sync]));
    assert_eq!(result["actions"][0]["reason"], "mappingRequired");
    assert_eq!(result["actions"][0]["threadId"], id);
    assert_eq!(preview(&a, &["--project", &local], 0)["threads"], 0);
    a.confirm(&["setup", "--exclude-device", uuid], "save");
    assert!(!allowed.current(&config(&a)));
    let excluded = Policy::load(&config(&a)).unwrap();
    assert!(excluded.allows(parsed) && !excluded.participates(parsed));
    assert_eq!(preview(&a, &[], 0)["sourceReason"], "allExcluded");
    preview(&a, &from, 1);
    a.confirm(&["setup", "--revoke-device", uuid], "save");
    assert!(!Policy::load(&config(&a)).unwrap().allows(parsed));
    assert_eq!(list(&a)["excluded"], json!([bid]));
    a.confirm(&["setup", "--include-device", uuid], "save");
    assert_eq!(list(&a)["authorized"], json!([]));
    preview(&a, &from, 1);
    a.confirm(&grant, "save");
    a.configure(&a.store);
    assert_eq!(list(&a)["authorized"], json!([]));
    a.configure(&b.store);
    assert_eq!(list(&a)["authorized"], json!([bid]));
    assert!(before == files(&b.store));
}

use crate::data_rpc::Wire;
use macaron_app_server::{
    local::{
        data::{Access, DataServer},
        Local as Host,
    },
    parent::Parent,
};
fn wire(m: &Machine, root: &Path, sync: &str, access: Access) -> Wire {
    let host = Host {
        home: m.home.clone(),
        source: m.host.clone(),
        program: m.program.clone(),
        target: root.into(),
    };
    let (service, addr, token) = DataServer::bind(
        host,
        Parent::default(),
        sync.into(),
        access,
        std::time::Duration::from_secs(300),
    )
    .unwrap();
    let mut w = Wire::connect(addr, token, sync, move || {
        let _ = service.serve_one();
    });
    w.init();
    w
}
fn publish(base: &Path, root: Option<&Path>) -> (Machine, String, Value) {
    let (m, mut s, p, mut sync) = Machine::new(base);
    let id = scope::add(&mut s, 10, &m.root, &p);
    drop(s);
    if let Some(root) = root {
        sync = join(&m, root, &p);
    }
    m.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    (m, sync, id)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn service_boundaries() {
    let tmp = Temp(rpc_temp());
    let (b, _, _) = publish(&tmp.0.join("b"), None);
    let (a, s, p, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let sync = join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let mut cfg = wire(&a, &b.store, &sync, Access::Sources);
    let changes = json!({"authorize":[bid]});
    let prompt = cfg.call("Sources", json!({"changes":changes}));
    let ticket = &prompt["confirmations"][0]["id"];
    assert!(ticket.is_string());
    let answer = json!({"changes":changes,"confirmation":ticket,"choice":"save"});
    let mut other = wire(&a, &b.store, &sync, Access::Sources);
    assert_eq!(other.call("Sources", answer.clone()), false);
    other.finish();
    assert_eq!(list(&a)["authorized"], json!([]));
    let saved = cfg.call("Sources", answer.clone());
    assert_eq!(saved["data"]["authorized"], json!([bid]));
    assert_eq!(cfg.call("Sources", answer), false);
    assert!(cfg.call("Backup", json!({})).is_null());
    cfg.finish();
    assert_eq!(list(&a)["authorized"], json!([bid]));
    let mut w = wire(&a, &b.store, &sync, Access::SyncPreview);
    let before = macaron_state(config(&a), false);
    let snapshot = files(&b.store);
    for params in [
        json!({"sourceDeviceIds":[]}),
        json!({"sourceDeviceIds":null}),
        json!({"project":"default"}),
        json!({"sourceDeviceIds":[Uuid::new_v4()]}),
        json!({"confirm":"yes"}),
    ] {
        assert_eq!(w.call("SyncPreview", params), false);
    }
    let expected = preview(&a, &["--project", &sync], 0);
    let result = w.call("SyncPreview", json!({"sourceDeviceIds":[bid,bid]}));
    assert_eq!(result["data"], expected);
    assert!(before == macaron_state(config(&a), false));
    let mut revoke = wire(&a, &b.store, &sync, Access::Sources);
    let q = revoke.call("Sources", json!({"changes":{"revoke":[bid]}}));
    let c = &q["confirmations"][0]["id"];
    assert_eq!(
        revoke.call(
            "Sources",
            json!({"changes":{"revoke":[bid]},"confirmation":c,"choice":"cancel"})
        )["data"]["cancelled"],
        true
    );
    assert_eq!(list(&a)["authorized"], json!([bid]));
    revoke.finish();
    let before = macaron_state(config(&a), false);
    assert!(w.call("Sources", json!({"changes":{}})).is_null());
    w.finish();
    let mut old = wire(&a, &b.store, &sync, Access::Both);
    assert!(old.call("SyncPreview", json!({})).is_null());
    old.finish();
    assert!(before == macaron_state(config(&a), false));
    assert!(snapshot == files(&b.store));
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn multiple_peers() {
    let tmp = Temp(rpc_temp());
    let (b, bs, bt) = publish(&tmp.0.join("b"), None);
    let (c, cs, ct) = publish(&tmp.0.join("c"), Some(&b.store));
    let (a, s, p, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let cid = list(&c)["device"].clone();
    let (bi, ci) = (text(&bid), text(&cid));
    a.confirm(
        &[
            "setup",
            "--authorize-device",
            bi,
            "--authorize-device",
            ci,
            "--exclude-device",
            ci,
        ],
        "save",
    );
    let initial = preview(&a, &[], 0);
    assert_eq!(initial["sourceDeviceIds"], json!([bid]));
    assert!(initial.to_string().contains(text(&bt)));
    assert!(!initial.to_string().contains(text(&ct)));
    let (d, _, dt) = publish(&tmp.0.join("d"), Some(&b.store));
    let did = list(&d)["device"].clone();
    let di = text(&did);
    let before = files(&b.store);
    let next = preview(&a, &[], 0);
    assert_eq!(next["pendingAuthorization"], json!([did]));
    assert_eq!(next["sourceDeviceIds"], json!([bid]));
    assert!(!next.to_string().contains(text(&dt)));
    for bad in [
        ci,
        di,
        text(&list(&a)["device"]),
        &Uuid::new_v4().to_string(),
    ] {
        preview(&a, &["--from", bi, "--from", bad], 1);
    }
    a.confirm(&["setup", "--include-device", ci], "save");
    let fixed = ["--from", bi, "--from", ci, "--from", bi, "--project", &bs];
    let both = preview(&a, &fixed, 0);
    assert_eq!(both["sourceDeviceIds"].as_array().unwrap().len(), 2);
    assert_eq!(both["projects"], json!([bs]));
    assert!(!both.to_string().contains(&cs));
    assert!(!both.to_string().contains(text(&ct)));
    let identity = macaron_core::identity::Device::open(
        macaron_core::local::Local::open(config(&b).join("identity")).unwrap(),
    )
    .unwrap();
    preview(&a, &["--from", identity.source().name()], 1);
    a.confirm(&["setup", "--authorize-device", di], "save");
    assert_eq!(
        preview(&a, &[], 0)["sourceDeviceIds"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        preview(&a, &fixed, 0)["sourceDeviceIds"],
        both["sourceDeviceIds"]
    );
    assert!(before == files(&b.store));
    // Failure of a selected branch must not be interpreted as an empty peer.
    let (path, data) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(bi)
        })
        .unwrap();
    fs::remove_file(path).unwrap();
    let failed = preview(&a, &[], 1);
    assert!(failed["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["device"] == bid && r["reason"] == "sourceUnavailable"));
    assert_eq!(failed["changed"], 0);
    fs::write(path, data).unwrap();
    mode(path, 0o600);
    assert!(before == files(&b.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn failed_reads_and_lock_contention() {
    use macaron_core::local::{try_directory_lock, LockMode};
    let tmp = Temp(rpc_temp());
    let (b, _, id) = publish(&tmp.0.join("b"), None);
    let (a, host, p, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let uuid = text(&bid);
    let grant = ["setup", "--authorize-device", uuid];
    let before = files(&b.store);
    let (path, data) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("obj-")
                && serde_json::from_slice::<Value>(v).is_ok_and(|v| v["members"][0]["thread"] == id)
        })
        .unwrap();
    fs::write(path, b"bad").unwrap();
    let broken = files(&b.store);
    let hidden = preview(&a, &[], 0);
    assert_eq!(hidden["sourceDeviceIds"], json!([]));
    assert_eq!(hidden["pendingAuthorization"], json!([bid]));
    let question = a.run(&grant, 1);
    let confirm = answer(&question, 0, "save");
    let cmd = [&grant[..], &["--confirm", &confirm]].concat();
    let guard = try_directory_lock(&config(&a), LockMode::Exclusive).unwrap();
    let state = macaron_state(config(&a), false);
    a.run(&cmd, 1);
    preview(&a, &[], 1);
    drop(guard);
    assert!(state == macaron_state(config(&a), false));
    assert_eq!(list(&a)["authorized"], json!([]));
    a.run(&cmd, 0);
    let selected = preview(&a, &[], 1);
    assert_eq!(selected["skipped"], 1);
    assert!(!selected.to_string().contains(text(&id)));
    a.confirm(&["setup", "--exclude-device", uuid], "save");
    assert_eq!(preview(&a, &[], 0)["sourceReason"], "allExcluded");
    assert!(files(&b.store) == broken);
    fs::write(path, data).unwrap();
    assert!(files(&b.store) == before);
    assert!(a.host_threads().is_empty());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn changed_and_default() {
    let tmp = Temp(rpc_temp());
    let (a, mut s, p, sync) = Machine::new(&tmp.0.join("a"));
    let thread = scope::add(&mut s, 10, &a.root, &p);
    let free = scope::add(&mut s, 12, &a.root, &Value::Null);
    drop(s);
    let named = preview(&a, &["--project", "fixture"], 0);
    assert_eq!(named["projects"], json!([sync]));
    assert!(!named.to_string().contains(text(&free)));
    preview(&a, &["--project", &sync, "--project", "no-such-project"], 1);
    let fixed = preview(
        &a,
        &[
            "--project",
            &sync,
            "--project",
            "default",
            "--project",
            &sync,
        ],
        0,
    );
    assert_eq!(fixed["projects"].as_array().unwrap().len(), 2);
    assert_eq!(fixed["changed"], 2);
    let backup = a.confirm(&["backup"], "mask");
    assert_eq!(backup["results"].as_array().unwrap().len(), 2);
    let mut s = a.start();
    rpc(
        &mut s,
        2,
        "thread/resume",
        json!({"threadId":thread,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut s, 3, &thread, "SEL03_FOLLOWUP");
    drop(s);
    let before = files(&a.store);
    let threads = a.host_threads();
    let plan = preview(&a, &[], 0);
    assert_eq!(plan["threads"], 2);
    assert!(!plan.to_string().contains("SEL03_FOLLOWUP"));
    let check = plan["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["threadId"] == thread)
        .unwrap();
    assert!(check["reason"] == "localChanged" || check["reason"] == "queryOnly");
    let response = a
        .command(binary())
        .args(["sync", "--dry-run"])
        .output()
        .unwrap();
    assert!(response.status.success());
    let rendered = String::from_utf8(response.stdout).unwrap();
    assert!(
        rendered.contains(&sync) && rendered.contains("参与来源") && rendered.contains("reason")
    );
    assert!(a.host_threads() == threads && files(&a.store) == before);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn imported_dependency() {
    let tmp = Temp(rpc_temp());
    let (b, mut s, p, sync) = Machine::new(&tmp.0.join("b"));
    scope::add(&mut s, 10, &b.root, &p);
    drop(s);
    let saved = b.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (a, host, ap, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    let target = join(&a, &b.store, &ap);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let restored = a.confirm(
        &[
            "restore",
            "--snapshot",
            text(&saved["data"]["snapshotId"]),
            "--project",
            &sync,
            "--map",
            &sync,
            b.root.to_str().unwrap(),
            a.root.to_str().unwrap(),
        ],
        "restore",
    );
    let id = &restored["results"][0]["targetThreadId"];
    let mut host = a.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":ap,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, id, "AFTER_HANDOFF");
    drop(host);
    a.confirm(&["setup", "--revoke-device", text(&bid)], "save");
    let before = files(&b.store);
    let report = preview(&a, &["--project", &target], 0);
    assert_eq!(report["sourceDeviceIds"], json!([]));
    assert_eq!(report["changed"], 0);
    assert_eq!(report["actions"][0]["threadId"], *id);
    assert_eq!(report["actions"][0]["reason"], "dependencyReview");
    assert!(before == files(&b.store));
}
