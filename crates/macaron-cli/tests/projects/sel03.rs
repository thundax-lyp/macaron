//! Local CLI and native service, isolated official App Server per machine.
//! Identical assertions on macOS and Linux.
use super::*;
use macaron_core::backup::sources::Policy;
pub(super) fn list(m: &Machine) -> Value {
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

use crate::wire::Wire;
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
    let original = scope::add(&mut s, 10, &b.root, &p);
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
    let threads = a.host_threads();
    let archive = files(&b.store);
    let records = files_for_intent(&a.home);
    let base = records
        .keys()
        .find(|p| p.extension().is_none() && p.with_extension("created").exists())
        .unwrap();
    let opts = ["--project", &sync];
    let source = preview(&a, &opts, 0);
    assert_eq!(source["changed"], 0);
    assert_eq!(source["actions"][0]["threadId"], original);
    assert_eq!(source["actions"][0]["reason"], "dependencyReview");
    assert!(!source.to_string().contains(text(id)));
    assert!(
        records == files_for_intent(&a.home)
            && threads == a.host_threads()
            && archive == files(&b.store)
    );
    for path in [
        base.clone(),
        base.with_extension("created"),
        base.with_extension("ready"),
    ] {
        fs::remove_file(&path).unwrap();
        let damaged = files_for_intent(&a.home);
        let failure = preview(&a, &opts, 1);
        assert_eq!(failure["changed"], 0);
        assert_eq!(
            failure["actions"],
            json!([{"projectId":sync,"action":"pause","reason":"observationFailed"}])
        );
        assert!(
            damaged == files_for_intent(&a.home)
                && threads == a.host_threads()
                && archive == files(&b.store)
        );
        fs::write(&path, &records[&path]).unwrap();
        mode(&path, 0o600);
    }
    assert_eq!(preview(&a, &opts, 0), source);
    a.confirm(&["setup", "--revoke-device", text(&bid)], "save");
    let before = files(&b.store);
    let report = preview(&a, &["--project", &target], 0);
    assert_eq!(report["sourceDeviceIds"], json!([]));
    assert_eq!(report["changed"], 0);
    assert_eq!(report["actions"][0]["threadId"], *id);
    assert_eq!(report["actions"][0]["reason"], "dependencyReview");
    assert!(before == files(&b.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn restored_default_is_not_new() {
    let tmp = Temp(rpc_temp());
    let (b, mut host, _, _) = Machine::new(&tmp.0.join("b"));
    let original = scope::add(&mut host, 10, &b.root, &Value::Null);
    drop(host);
    b.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    let (a, host, p, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let map = format!("default={}", a.root.display());
    let args = ["restore", "--project", "default", "--map", &map];
    let before = preview(&a, &["--project", "default"], 0);
    assert_eq!(before["actions"][0]["action"], "restore");
    let done = a.confirm(&args, "restore");
    assert_ne!(done["results"][0]["targetThreadId"], original);
    let files_before = files(&b.store);
    let threads = a.host_threads();
    for opts in [&[][..], &["--project", "default"][..]] {
        let plan = preview(&a, opts, 0);
        assert_eq!(plan["sourceDeviceIds"], json!([bid]));
        let source = plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == original)
            .unwrap();
        assert_eq!(source["reason"], "dependencyReview");
        assert_eq!(source["action"], "pause");
        assert_eq!(plan["changed"], 0);
        assert!(a.host_threads() == threads && files_before == files(&b.store));
    }
    let mut host = a.start();
    let target = &done["results"][0]["targetThreadId"];
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":target,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, target, "AFTER_HANDOFF");
    let (q, other, path) = scope::bind(&a, &mut host, 50);
    let independent = scope::add(&mut host, 51, &path, &q);
    drop(host);
    let threads = a.host_threads();
    let intent = files_for_intent(&a.home);
    let base = intent
        .keys()
        .find(|p| p.extension().is_none() && p.with_extension("created").exists())
        .unwrap();
    let v2: Value = serde_json::from_slice(&intent[base]).unwrap();
    let legacy = &v2["association"];
    let ready = base.with_extension("ready");
    let write = |value: &Value| {
        fs::write(base, value.to_string()).unwrap();
        fs::write(&ready, json!([value, target]).to_string()).unwrap();
    };
    let registration = |prefix: &str| {
        fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_str().unwrap().starts_with(prefix))
            .unwrap()
            .path()
    };
    let series = registration("confirmation-series-");
    let slot = registration("confirmation-local-");
    let check_damage = || {
        let failed = preview(&a, &["--project", "default"], 1);
        assert_eq!(failed["changed"], 0);
        assert_eq!(failed["actions"][0]["reason"], "observationFailed");
        assert_eq!(preview(&a, &["--project", &other], 0)["changed"], 1);
        assert!(threads == a.host_threads() && files_before == files(&b.store));
    };
    let created = base.with_extension("created");
    let saved = fs::read(&created).unwrap();
    for invalid in ["null", "{}", "[]", "false", "42", "invalid"] {
        fs::write(&created, invalid).unwrap();
        check_damage();
    }
    fs::write(&created, saved).unwrap();
    for (file, wrong) in [
        (&ready, json!([v2, independent])),
        (&created, independent.clone()),
    ] {
        let bytes = fs::read(file).unwrap();
        fs::write(file, wrong.to_string()).unwrap();
        check_damage();
        fs::write(file, bytes).unwrap();
    }
    for path in [&series, &slot, &base.with_extension("scope")] {
        let saved = fs::read(path).unwrap();
        fs::remove_file(path).unwrap();
        check_damage();
        fs::write(path, saved).unwrap();
        mode(path, 0o600);
    }
    for path in intent.keys() {
        fs::remove_file(path).unwrap();
    }
    check_damage();
    for (path, bytes) in &intent {
        fs::write(path, bytes).unwrap();
        mode(path, 0o600);
    }
    for record in [&v2, legacy] {
        if record.is_array() {
            fs::remove_file(base.with_extension("handed")).unwrap();
            write(record);
            check_damage();
            fs::remove_file(&series).unwrap();
            fs::remove_file(base.with_extension("scope")).unwrap();
            check_damage();
            fs::remove_file(&slot).unwrap();
        }
        write(record);
        let before = files_for_intent(&a.home);
        let plan = preview(&a, &[], 0);
        let rows = plan["actions"].as_array().unwrap();
        for id in [&original, target] {
            assert!(rows.iter().any(|row| row["threadId"] == *id
                && row["action"] == "pause"
                && row["reason"] == "dependencyReview"));
        }
        assert_eq!(plan["changed"], 1);
        assert!(rows
            .iter()
            .any(|row| row["threadId"] == independent && row["action"] == "publish"));
        assert_eq!(preview(&a, &["--project", &other], 0)["changed"], 1);
        assert!(
            before == files_for_intent(&a.home)
                && threads == a.host_threads()
                && files_before == files(&b.store)
        );
        for missing in [base.with_extension("created"), ready.clone(), base.clone()] {
            let bytes = fs::read(&missing).unwrap();
            fs::remove_file(&missing).unwrap();
            let damaged = files_for_intent(&a.home);
            let failed = preview(&a, &["--project", "default"], 1);
            assert_eq!(failed["changed"], 0);
            assert_eq!(
                failed["actions"],
                json!([{"projectId":"default","action":"pause","reason":"observationFailed"}])
            );
            assert!(
                damaged == files_for_intent(&a.home)
                    && threads == a.host_threads()
                    && files_before == files(&b.store)
            );
            fs::write(&missing, bytes).unwrap();
            mode(&missing, 0o600);
        }
        assert!(before == files_for_intent(&a.home));
    }
    let mut invalid = v2.clone();
    invalid["v"] = json!(3);
    for record in [invalid, json!([legacy[0]]), legacy.clone()] {
        write(&record);
        if record == *legacy {
            fs::write(&ready, json!([legacy, original]).to_string()).unwrap();
        }
        let before = files_for_intent(&a.home);
        let failed = preview(&a, &["--project", "default"], 1);
        assert_eq!(failed["changed"], 0);
        assert_eq!(failed["actions"][0]["reason"], "observationFailed");
        assert!(
            before == files_for_intent(&a.home)
                && threads == a.host_threads()
                && files_before == files(&b.store)
        );
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn source_switch() {
    let tmp = Temp(rpc_temp());
    let (mut a, mut host, _, _) = Machine::new(&tmp.0.join("a"));
    let first = scope::add(&mut host, 10, &a.root, &Value::Null);
    drop(host);
    a.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    let (b, mut host, _, _) = Machine::new(&tmp.0.join("b"));
    let second = scope::add(&mut host, 10, &b.root, &Value::Null);
    drop(host);
    let before = files(&a.store);
    let state = macaron_state(config(&a), false);
    let threads = (a.host_threads(), b.host_threads());
    let opts = ["--project", "default"];
    let expected = preview(&a, &opts, 0);
    assert_eq!(expected["unchanged"], 1);
    let original = std::mem::replace(&mut a.host, b.host.clone());
    let plain = a
        .command(binary())
        .args(["sync", "--dry-run"])
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(plain.stdout).unwrap().trim(),
        "同步预演暂停，当前采集来源与已有批次不一致。请核对 CODEX_HOME。"
    );
    assert!(plain.stderr.is_empty());
    let report = preview(&a, &opts, 1);
    assert_eq!(report["changed"], 0);
    assert_eq!(
        report["actions"],
        json!([{"action":"pause","reason":"sourceMismatch"}])
    );
    for id in [&first, &second] {
        assert!(!report.to_string().contains(text(id)));
    }
    let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
    let response = w.call("SyncPreview", json!({}));
    w.finish();
    assert_eq!(response["success"], false);
    assert_eq!(response["data"], report);
    a.host = original;
    assert_eq!(preview(&a, &opts, 0), expected);
    assert!(before == files(&a.store) && state == macaron_state(config(&a), false));
    assert!(threads == (a.host_threads(), b.host_threads()));
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn project_moves() {
    use macaron_core::{local::Local, storage::ObjectStore};
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, old) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &m.root, &p);
    let (q, new, path) = scope::bind(&m, &mut host, 15);
    scope::add(&mut host, 16, &path, &q);
    let (r, other, root) = scope::bind(&m, &mut host, 20);
    let stable = scope::add(&mut host, 21, &root, &r);
    m.confirm(&["backup", "--redaction", "original"], "original");
    rpc(
        &mut host,
        25,
        "thread/metadata/update",
        json!({"threadId":id,"projectId":q}),
    );
    drop(host);
    let before = files(&m.store);
    let threads = m.host_threads();
    let origin = preview(&m, &["--project", &old], 0);
    assert_eq!(origin["changed"], 0);
    assert_eq!(origin["actions"][0]["threadId"], id);
    assert_eq!(origin["actions"][0]["action"], "pause");
    assert_eq!(origin["actions"][0]["reason"], "moveNeedsBoth");
    assert!(!origin.to_string().contains(&new));
    assert!(before == files(&m.store) && threads == m.host_threads());
    for (opts, reason) in [
        (vec!["--project", new.as_str()], "moveNeedsBoth"),
        (vec!["--project", &new, "--project", &old], "moveReview"),
        (vec![], "moveReview"),
    ] {
        let plan = preview(&m, &opts, 0);
        let moved: Vec<_> = plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["threadId"] == id)
            .collect();
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0]["projectId"], new);
        assert_eq!(moved[0]["action"], "pause");
        assert_eq!(moved[0]["reason"], reason);
        if opts.len() == 2 {
            assert!(!plan.to_string().contains(&old));
        }
        assert!(before == files(&m.store));
    }
    // Simulate a surviving pending-move entry in a sealed, private test
    // directory. It concerns P and Q, not R. Do not change version members.
    let name = before
        .values()
        .filter_map(|v| serde_json::from_slice::<Value>(v).ok())
        .find(|v| v["name"].as_str().is_some_and(|n| n.starts_with("device:")))
        .unwrap()["name"]
        .as_str()
        .unwrap()
        .to_string();
    let mut store = Local::open(&m.store).unwrap();
    let head = store.read_ref(&name).unwrap();
    let mut directory: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    directory["pending_moves"] = json!({("a".repeat(64)):[old,new]});
    let mut encoded = directory.to_string().into_bytes();
    let key = ObjectRef::seal(&encoded).key();
    store.put(&key, &encoded).unwrap();
    let macaron_core::storage::Key::Named(hash) = key else {
        panic!()
    };
    let (path, raw) = before
        .iter()
        .find(|(_, v)| serde_json::from_slice::<Value>(v).is_ok_and(|v| v["name"] == name))
        .unwrap();
    let mut record: Value = serde_json::from_slice(raw).unwrap();
    let target = record["target"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .next()
        .unwrap();
    *target = json!(hash);
    encoded = record.to_string().into_bytes();
    fs::write(path, encoded).unwrap();
    let changed = files(&m.store);
    let plan = preview(&m, &["--project", &other], 0);
    assert_eq!(plan["actions"][0]["threadId"], stable);
    assert_eq!(plan["actions"][0]["action"], "unchanged");
    assert!(changed == files(&m.store) && threads == m.host_threads());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn archived_and_broken_in_both_orders() {
    let tmp = Temp(rpc_temp());
    let (a, s, _, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let empty = files(&a.store);
    // Independent replicas of the same empty synthetic dataset. Keep both
    // immutable histories and their own device heads for this read-only test.
    let mut peers = Vec::new();
    for name in ["b", "c"] {
        let (m, mut s, p, _) = Machine::new(&tmp.0.join(name));
        let root = m.home.parent().unwrap().join("replica");
        private_dir(&root);
        for (path, data) in &empty {
            let file = root.join(path.file_name().unwrap());
            fs::write(&file, data).unwrap();
            mode(&file, 0o600);
        }
        join(&m, &root, &p);
        scope::add(&mut s, 10, &m.root, &Value::Null);
        drop(s);
        m.confirm(&["backup", "--project", "default"], "mask");
        let report = m.confirm(&["project", "archive", "default"], "archive");
        let snapshot = &report["data"]["versions"][0]["snapshot"];
        assert!(snapshot.is_string());
        let mut marker = None;
        for (path, data) in files(&root) {
            let target = a.store.join(path.file_name().unwrap());
            if !target.exists() {
                fs::write(&target, &data).unwrap();
                mode(&target, 0o600);
            }
            if serde_json::from_slice::<Value>(&data)
                .is_ok_and(|v| v["version"]["snapshot"] == *snapshot && v["generation"].is_number())
            {
                marker = Some(target);
            }
        }
        peers.push((list(&m)["device"].clone(), marker.unwrap()));
    }
    a.confirm(
        &[
            "setup",
            "--authorize-device",
            text(&peers[0].0),
            "--authorize-device",
            text(&peers[1].0),
        ],
        "save",
    );
    let all = files(&a.store);
    let opts = ["--project", "default"];
    assert_eq!(preview(&a, &opts, 0)["skipped"], 2);
    for (i, (broken, path)) in peers.iter().enumerate() {
        fs::remove_file(path).unwrap();
        let before = files(&a.store);
        let report = preview(&a, &opts, 1);
        assert_eq!(report["changed"], 0);
        let rows = report["actions"].as_array().unwrap();
        assert!(rows
            .iter()
            .any(|r| r["device"] == *broken && r["reason"] == "observationFailed"));
        assert!(rows
            .iter()
            .any(|r| r["device"] == peers[1 - i].0 && r["reason"] == "incompleteOrArchived"));
        assert!(before == files(&a.store));
        fs::write(path, &all[path]).unwrap();
        mode(path, 0o600);
    }
    for (i, (missing, _)) in peers.iter().enumerate() {
        let (head, bytes) = all
            .iter()
            .find(|(p, v)| {
                p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                    && String::from_utf8_lossy(v).contains(text(missing))
            })
            .unwrap();
        for corrupt in [false, true] {
            if corrupt {
                fs::write(head, b"invalid").unwrap();
            } else {
                fs::remove_file(head).unwrap();
            }
            let (other, marker) = &peers[1 - i];
            for reason in ["incompleteOrArchived", "observationFailed"] {
                if reason == "observationFailed" {
                    fs::remove_file(marker).unwrap();
                }
                let before = files(&a.store);
                let state = macaron_state(config(&a), false);
                if corrupt && reason == "incompleteOrArchived" {
                    let only = preview(&a, &["--project", "default", "--from", text(other)], 0);
                    assert_eq!(only["sourceDeviceIds"], json!([other]));
                    assert_eq!(only["sourceReason"], "discoveryIncomplete");
                    assert!(!only.to_string().contains(text(missing)));
                }
                let report = preview(&a, &opts, 1);
                let explicit = preview(
                    &a,
                    &[
                        "--project",
                        "default",
                        "--from",
                        text(missing),
                        "--from",
                        text(other),
                    ],
                    1,
                );
                assert_eq!(explicit, report);
                assert_eq!(report["sourceReason"] == "discoveryIncomplete", corrupt);
                assert_eq!(report["sourceDeviceIds"].as_array().unwrap().len(), 2);
                let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
                let response = w.call("SyncPreview", json!({"sourceDeviceIds":[missing,other]}));
                w.finish();
                assert_eq!(response["success"], false);
                assert_eq!(response["data"], report);
                assert!(state == macaron_state(config(&a), false));
                assert!(a.host_threads().is_empty());
                assert_eq!(report["changed"], 0);
                let rows = report["actions"].as_array().unwrap();
                for (device, why) in [(missing, "sourceUnavailable"), (other, reason)] {
                    assert!(rows.iter().any(|r| r["device"] == *device
                        && r["reason"] == why
                        && r["action"] == "pause"));
                }
                assert!(before == files(&a.store));
            }
            for (file, data) in [(head, bytes), (marker, &all[marker])] {
                fs::write(file, data).unwrap();
                mode(file, 0o600);
            }
        }
    }
    assert!(all == files(&a.store) && a.host_threads().is_empty());
    let mut denied = wire(&a, &a.store, "default", Access::SyncPreview);
    assert!(denied.call("Sources", json!({})).is_null());
    denied.finish();
    let mut stale = wire(&a, &a.store, "default", Access::SyncPreview);
    a.confirm(&["setup", "--exclude-device", text(&peers[0].0)], "save");
    assert_eq!(stale.call("SyncPreview", json!({})), false);
    stale.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn isolated_manifest_and_empty_mapping() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("m"));
    let (q, y, path) = scope::bind(&m, &mut s, 6);
    let moved = scope::add(&mut s, 10, &path, &p);
    let stable = scope::add(&mut s, 12, &path, &q);
    let both = [
        "backup",
        "--project",
        &x,
        "--project",
        &y,
        "--redaction",
        "original",
    ];
    m.confirm(&both, "original");
    let all = files(&m.store);
    let (file, _) = all
        .iter()
        .find(|(_, data)| {
            serde_json::from_slice::<Value>(data)
                .is_ok_and(|v| v["sync_id"] == x && v["members"][0]["thread"] == moved)
        })
        .unwrap();
    fs::write(file, b"damaged").unwrap();
    let before = files(&m.store);
    let threads = m.host_threads();
    let healthy = preview(&m, &["--project", &y], 0);
    assert_eq!(healthy["actions"][0]["threadId"], stable);
    assert_eq!(healthy["actions"][0]["action"], "unchanged");
    assert_eq!(healthy["changed"], 0);
    assert_eq!(preview(&m, &["--project", &x], 1)["skipped"], 1);
    assert!(before == files(&m.store) && threads == m.host_threads());
    rpc(
        &mut s,
        15,
        "thread/metadata/update",
        json!({"threadId":moved,"projectId":q}),
    );
    drop(s);
    let unclear = preview(&m, &["--project", &y], 0);
    assert_eq!(unclear["changed"], 0);
    assert!(unclear["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["threadId"] == moved && r["reason"] == "ownershipUnknown"));
    assert!(before == files(&m.store));
    fs::write(file, &all[file]).unwrap();
    assert!(all == files(&m.store));
    m.confirm(&both, "original");
    let (a, host, target, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &m.store, &target);
    let bid = list(&m)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let before = files(&m.store);
    let empty = preview(&a, &["--project", &x], 0);
    assert_eq!(empty["projects"], json!([x]));
    assert_eq!(empty["threads"], 0);
    assert_eq!(empty["skipped"], 1);
    assert_eq!(empty["actions"][0]["reason"], "mappingRequired");
    assert_eq!(empty["actions"][0]["action"], "pause");
    assert!(before == files(&m.store) && a.host_threads().is_empty());
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn project_rename() {
    let tmp = Temp(rpc_temp());
    let (m, mut s, p, x) = Machine::new(&tmp.0.join("m"));
    scope::add(&mut s, 10, &m.root, &p);
    let args = ["backup", "--project", &x, "--redaction", "original"];
    let first = m.confirm(&args, "original");
    let select = ["--project", x.as_str()];
    let before = files(&m.store);
    let threads = m.host_threads();
    assert_eq!(preview(&m, &select, 0)["changed"], 0);
    rpc(
        &mut s,
        15,
        "project/update",
        json!({"projectId":p,"name":"RENAMED_FIXTURE"}),
    );
    drop(s);
    let changed = preview(&m, &select, 0);
    assert_eq!(changed["changed"], 1);
    assert_eq!(changed["actions"][0]["reason"], "projectMetadataChanged");
    assert!(before == files(&m.store) && threads == m.host_threads());
    let second = m.confirm(&args, "original");
    assert_ne!(first["data"]["snapshotId"], second["data"]["snapshotId"]);
    let after = files(&m.store);
    assert!(after
        .values()
        .any(|bytes| serde_json::from_slice::<Value>(bytes)
            .is_ok_and(|v| v["project"]["name"] == "RENAMED_FIXTURE"
                && v["snapshot"] == second["data"]["snapshotId"])));
    assert_eq!(preview(&m, &select, 0)["changed"], 0);
    assert!(after == files(&m.store) && threads == m.host_threads());
}

// Forward every request to the real isolated App Server. The fixture performs
// exactly one independent move just before collection of the second project.
struct Between {
    captures: std::rc::Rc<std::cell::Cell<usize>>,
    actor: StdioServer,
    server: StdioServer,
    change: Option<Value>,
}
impl Transport for Between {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> std::io::Result<()> {
        if frame["method"] == "thread/attachment/list" {
            self.captures.set(self.captures.get() + 1);
            if let Some(change) = self.change.take() {
                rpc(&mut self.actor, 90001, "thread/metadata/update", change);
            }
        }
        self.server.send(frame)
    }
    fn receive(&mut self) -> std::io::Result<Value> {
        self.server.receive()
    }
    fn take_frame(&mut self) -> Option<String> {
        self.server.take_frame()
    }
    fn close(&mut self) {
        self.server.close()
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn first_move() {
    use macaron_core::{
        backup::sources,
        local::{try_directory_lock, LockMode},
        provider::Client,
    };
    let tmp = Temp(rpc_temp());
    for outside in [false, true] {
        let (m, mut host, p, sync) = Machine::new(&tmp.0.join(outside.to_string()));
        let (q, next, path) = scope::bind(&m, &mut host, 20);
        let (hidden, unselected, _) = scope::bind(&m, &mut host, 30);
        let mut pair = [(sync, p, m.root.clone()), (next, q, path)];
        pair.sort_by(|a, b| a.0.cmp(&b.0));
        let [(old, first, root), (new, second, _)] = pair;
        let id = scope::add(&mut host, 40, &root, &first);
        drop(host);
        let before = files(&m.store);
        let state = macaron_state(config(&m), false);
        let threads = m.host_threads();
        let args = ["--project", &old, "--project", &new];
        let stable = preview(&m, &args, 0);
        assert_eq!(stable["changed"], 1);
        let target = if outside { &hidden } else { &second };
        let captures = std::rc::Rc::new(std::cell::Cell::new(0));
        let adapter = Between {
            captures: captures.clone(),
            actor: m.start(),
            server: StdioServer::spawn(&m.program, &m.host).unwrap(),
            change: Some(json!({"threadId":id,"projectId":target})),
        };
        let dir = config(&m);
        let report = {
            let _lock = try_directory_lock(&dir, LockMode::Shared).unwrap();
            sources::preview(&dir, &m.host, Some(&[&old, &new]), None, || {
                Client::connect_capture(adapter).ok()
            })
            .unwrap()
        };
        assert_eq!(captures.get(), if outside { 1 } else { 2 });
        assert_eq!(report["success"], true, "{:?}", report["data"]["actions"]);
        let data = &report["data"];
        assert_eq!(data["changed"], 0);
        assert_eq!(data["threads"], 1);
        assert_eq!(data["skipped"], 1);
        assert!(data["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| *r == json!({"threadId":id,"action":"pause","reason":"ownershipUnknown"})));
        for value in [&unselected, text(&hidden)] {
            assert!(!report.to_string().contains(value));
        }
        let mut host = m.start();
        let row = rpc(
            &mut host,
            5,
            "thread/read",
            json!({"threadId":id,"includeTurns":false}),
        );
        assert_eq!(row["thread"]["projectId"], *target);
        drop(host);
        assert!(
            threads == m.host_threads()
                && state == macaron_state(config(&m), false)
                && before == files(&m.store)
        );
    }
}

#[cfg(unix)]
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn final_owner_disconnect() {
    let tmp = Temp(rpc_temp());
    let (m, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &m.root, &p);
    drop(host);
    let before = files(&m.store);
    let state = macaron_state(config(&m), false);
    let threads = m.host_threads();
    let bin = m.home.join("fault");
    private_dir(&bin);
    let executable = bin.join("codex");
    std::os::unix::fs::symlink(&m.program, bin.join("official")).unwrap();
    // Forward all requests unchanged until the final membership recheck.
    fs::write(
        &executable,
        r#"#!/bin/sh
while IFS= read -r frame; do
    case "$frame" in
        *thread/attachment/list*) observed=1 ;;
        *thread/list*includedThreadIds*) if [ "$observed" = 1 ]; then exit 0; fi ;;
    esac
    printf '%s\n' "$frame"
done | "${0%/*}/official" "$@"
"#,
    )
    .unwrap();
    mode(&executable, 0o700);
    let out = m
        .command(binary())
        .env("PATH", &bin)
        .args(["sync", "--dry-run", "--project", &sync, "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["success"], false);
    let data = &report["data"];
    assert_eq!(data["changed"], 0);
    assert_eq!(
        data["actions"],
        json!([{"action":"pause","reason":"ownershipUnknown","threadId":id}])
    );
    assert_eq!(preview(&m, &["--project", &sync], 0)["changed"], 1);
    assert!(
        threads == m.host_threads()
            && state == macaron_state(config(&m), false)
            && before == files(&m.store)
    );
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn revoke_with_broken_ref() {
    let tmp = Temp(rpc_temp());
    let (b, _, _) = publish(&tmp.0.join("b"), None);
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&b.store));
    let (a, s, p, _) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let sync = join(&a, &b.store, &p);
    let bid = list(&b)["device"].clone();
    let cid = list(&c)["device"].clone();
    let (bi, ci) = (text(&bid), text(&cid));
    let original = files(&b.store);
    let (path, bytes) = original
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(bi)
        })
        .unwrap();
    let unknown = Uuid::new_v4().to_string();
    let grant = ["setup", "--authorize-device", bi];
    let revoke = ["setup", "--revoke-device", bi];
    let threads = a.host_threads();
    for via_rpc in [false, true] {
        a.confirm(&grant, "save");
        let stale = answer(&a.run(&revoke, 1), 0, "save");
        fs::write(path, b"invalid").unwrap();
        let broken = files(&b.store);
        let mut w = wire(&a, &b.store, &sync, Access::Sources);
        let state = macaron_state(config(&a), false);
        for args in [
            vec!["setup", "--authorize-device", ci],
            vec!["setup", "--revoke-device", &unknown],
            vec!["setup", "--revoke-device", bi, "--authorize-device", ci],
        ] {
            assert!(a.run(&args, 1).get("confirmations").is_none());
        }
        for changes in [
            json!({"authorize":[cid]}),
            json!({"revoke":[unknown]}),
            json!({"revoke":[bid],"authorize":[cid]}),
        ] {
            assert_eq!(w.call("Sources", json!({"changes":changes})), false);
        }
        let dry = a.run(&["setup", "--revoke-device", bi, "--dry-run"], 0);
        assert_eq!(dry["data"]["localPolicyOnly"], true);
        assert!(dry["data"]["items"][0]["available"].is_null());
        assert!(state == macaron_state(config(&a), false));
        let changes = json!({"revoke":[bid]});
        let question = w.call("Sources", json!({"changes":changes}));
        let ticket = &question["confirmations"][0]["id"];
        assert!(ticket.is_string());
        a.run(&["setup", "--revoke-device", bi, "--confirm", &stale], 1);
        assert!(Policy::load(&config(&a))
            .unwrap()
            .allows(bi.parse().unwrap()));
        let result = if via_rpc {
            w.call(
                "Sources",
                json!({"changes":changes,"confirmation":ticket,"choice":"save"}),
            )
        } else {
            assert_eq!(
                w.call(
                    "Sources",
                    json!({"changes":changes,"confirmation":ticket,"choice":"cancel"})
                )["data"]["cancelled"],
                true
            );
            a.confirm(&revoke, "save")
        };
        w.finish();
        assert_eq!(result["data"]["authorized"], json!([]));
        assert_eq!(result["data"]["localPolicyOnly"], true);
        assert!(!Policy::load(&config(&a))
            .unwrap()
            .allows(bi.parse().unwrap()));
        assert!(broken == files(&b.store));
        fs::write(path, bytes).unwrap();
        assert_eq!(list(&a)["authorized"], json!([]));
        let plan = preview(&a, &[], 0);
        assert_eq!(plan["sourceDeviceIds"], json!([]));
        assert!(plan["pendingAuthorization"]
            .as_array()
            .unwrap()
            .contains(&bid));
        preview(&a, &["--from", bi], 1);
        assert!(threads == a.host_threads() && original == files(&b.store));
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn pack_registry() {
    let tmp = Temp(rpc_temp());
    let (b, mut s, p, sync) = Machine::new(&tmp.0.join("b"));
    let original = scope::add(&mut s, 10, &b.root, &p);
    let other = scope::add(&mut s, 20, &b.root, &p);
    drop(s);
    let saved = b.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let pack = tmp.0.join("pack");
    b.confirm(
        &[
            "backup",
            "--thread",
            text(&original),
            "--snapshot",
            text(&saved["data"]["snapshotId"]),
            "--output",
            pack.to_str().unwrap(),
            "--redaction",
            "original",
        ],
        "original",
    );
    let (a, host, ap, _) = Machine::new(&tmp.0.join("a"));
    drop(host);
    join(&a, &b.store, &ap);
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    a.confirm(
        &[
            "restore",
            "--source",
            pack.to_str().unwrap(),
            "--map",
            &sync,
            b.root.to_str().unwrap(),
            a.root.to_str().unwrap(),
        ],
        "restore",
    );
    // Reproduce pre-registration single-package receipts in the synthetic home.
    let dir = config(&a);
    let find = |prefix: &str| {
        fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .find(|e| {
                e.file_name().to_str().unwrap().starts_with(prefix)
                    && e.path().extension().is_none()
            })
            .unwrap()
            .path()
    };
    let base = find("single-");
    let series = find("confirmation-series-");
    let read = |p: &Path| serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap();
    let complete = read(&base);
    let target = read(&base.with_extension("created"));
    let mut old = complete.clone();
    for name in ["registered", "received", "turnHashes", "association"] {
        old.as_object_mut().unwrap().remove(name);
    }
    let payload =
        macaron_core::objects::ObjectRef::seal(json!([old, target]).to_string().as_bytes())
            .sha256
            .map(|n| format!("{n:02x}"))
            .concat();
    let ready = json!({"target":target,"payload":payload});
    let legacy_files = [
        (base.clone(), old.clone()),
        (base.with_extension("ready"), ready.clone()),
        (
            base.with_extension(text(&old["version"])),
            json!([ready, old["sha256"]]),
        ),
    ];
    let mut backup = Vec::new();
    for (path, data) in legacy_files {
        backup.push((path.clone(), fs::read(&path).unwrap()));
        fs::write(path, data.to_string()).unwrap();
    }
    let opts = ["--project", &sync];
    let prior = files(&b.store);
    let ids = a.host_threads();
    assert_eq!(preview(&a, &opts, 1)["changed"], 0);
    let keep = tmp.0.join("saved");
    private_dir(&keep);
    let scope = base.with_extension("scope");
    let received = find("received");
    for path in [&scope, &series, &received] {
        fs::rename(path, keep.join(path.file_name().unwrap())).unwrap();
    }
    let legacy = preview(&a, &opts, 0);
    assert!(legacy["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["threadId"] == original && r["reason"] == "dependencyReview"));
    assert!(files(&b.store) == prior && ids == a.host_threads());
    for path in [&scope, &series, &received] {
        fs::rename(keep.join(path.file_name().unwrap()), path).unwrap();
    }
    for (path, data) in backup {
        fs::write(path, data).unwrap();
    }
    // Add a newer in-place handoff to the same source series.
    let mut host = b.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":original,"cwd":b.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, &original, "LATER");
    drop(host);
    let latest = b.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    a.confirm(
        &[
            "restore",
            "--thread",
            text(&original),
            "--snapshot",
            text(&latest["data"]["snapshotId"]),
            "--map",
            &sync,
            b.root.to_str().unwrap(),
            a.root.to_str().unwrap(),
        ],
        "restore",
    );
    let before = files(&b.store);
    let threads = a.host_threads();
    let opts = ["--project", &sync];
    let run = |broken: bool| {
        let report = preview(&a, &opts, i32::from(broken));
        let rows = report["actions"].as_array().unwrap();
        assert!(rows
            .iter()
            .any(|r| r["threadId"] == other && r["reason"] == "mappingRequired"));
        assert!(rows.iter().any(|r| r["reason"]
            == if broken {
                "observationFailed"
            } else {
                "dependencyReview"
            }));
        assert_eq!(report["changed"], 0);
        assert!(before == files(&b.store) && threads == a.host_threads());
    };
    run(false);
    let paths: Vec<_> = fs::read_dir(config(&a))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_str().unwrap().starts_with("single-"))
        .map(|e| e.path())
        .collect();
    assert!(paths.len() >= 5);
    for path in &paths {
        let data = fs::read(path).unwrap();
        if path.extension().is_some_and(|e| e == "ready") {
            let mut wrong: Value = serde_json::from_slice(&data).unwrap();
            wrong["target"] = other.clone();
            fs::write(path, wrong.to_string()).unwrap();
            run(true);
            fs::write(path, &data).unwrap();
        }
        if path.extension().is_some_and(|e| e == "created") {
            fs::write(path, other.to_string()).unwrap();
            run(true);
            for invalid in ["null", "{}", "[]", "false", "42", "invalid"] {
                fs::write(path, invalid).unwrap();
                run(true);
            }
        }
        fs::remove_file(path).unwrap();
        run(true);
        fs::write(path, data).unwrap();
        mode(path, 0o600);
    }
    run(false);
    for path in paths {
        fs::remove_file(path).unwrap();
    }
    run(true);
    fs::remove_file(series).unwrap();
    // The received slot alone still detects the lost earlier package.
    run(true);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn source_switch_with_unavailable_peer() {
    use macaron_core::{
        backup::sources,
        local::{try_directory_lock, LockMode},
    };
    let tmp = Temp(rpc_temp());
    let (mut a, mut host, _, hidden) = Machine::new(&tmp.0.join("a"));
    let first = scope::add(&mut host, 10, &a.root, &Value::Null);
    drop(host);
    let replica = tmp.0.join("replica");
    private_dir(&replica);
    let copy_missing = |from: &Path, to: &Path| {
        for (path, data) in files(from) {
            let dest = to.join(path.file_name().unwrap());
            if !dest.exists() {
                fs::write(&dest, data).unwrap();
                mode(&dest, 0o600);
            }
        }
    };
    copy_missing(&a.store, &replica);
    let (b, project, remote) = publish(&tmp.0.join("b"), Some(&replica));
    a.confirm(
        &["backup", "--project", "default", "--redaction", "original"],
        "original",
    );
    copy_missing(&replica, &a.store);
    let bid = list(&b)["device"].clone();
    let bi = text(&bid);
    a.confirm(&["setup", "--authorize-device", bi], "save");
    let (mut alternate, mut host, _, _) = Machine::new(&tmp.0.join("alternate"));
    let second = scope::add(&mut host, 10, &alternate.root, &Value::Null);
    drop(host);
    let before = files(&a.store);
    let (head, bytes) = before
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(bi)
        })
        .unwrap();
    let dir = config(&a);
    let state = macaron_state(dir.clone(), false);
    let threads = (a.host_threads(), alternate.host_threads(), b.host_threads());
    let fixed = ["--project", "default"];
    let healthy = preview(&a, &fixed, 0);
    let mismatch = json!({"action":"pause","reason":"sourceMismatch"});
    let unavailable = json!({"action":"pause","device":bid,"reason":"sourceUnavailable"});
    for corrupt in [false, true] {
        if corrupt {
            fs::write(head, b"invalid").unwrap();
        } else {
            fs::remove_file(head).unwrap();
        }
        let broken = files(&a.store);
        std::mem::swap(&mut a.host, &mut alternate.host);
        for explicit in [false, true] {
            let mut opts = fixed.to_vec();
            if explicit {
                opts.extend(["--from", bi]);
            }
            let data = preview(&a, &opts, 1);
            assert_eq!(data["changed"], 0);
            assert_eq!(data["skipped"], 2);
            assert_eq!(data["actions"], json!([mismatch, unavailable]));
            let plain = a
                .command(binary())
                .args(["sync", "--dry-run"])
                .args(&opts)
                .output()
                .unwrap();
            assert_eq!(plain.status.code(), Some(1));
            let output = String::from_utf8(plain.stdout).unwrap();
            assert!(
                output.contains("采集来源与已有批次不一致")
                    && output.contains("无法读取来源")
                    && output.contains(bi)
            );
            assert!(plain.stderr.is_empty());
            let mut w = wire(&a, &a.store, "default", Access::SyncPreview);
            let params = if explicit {
                json!({"sourceDeviceIds":[bid]})
            } else {
                json!({})
            };
            let reply = w.call("SyncPreview", params);
            w.finish();
            assert_eq!(reply["success"], false);
            assert_eq!(reply["data"], data);
            for private in [
                text(&first),
                text(&second),
                text(&remote),
                &hidden,
                &project,
            ] {
                assert!(!output.contains(private) && !data.to_string().contains(private));
            }
            let _lock = try_directory_lock(&dir, LockMode::Shared).unwrap();
            let denied = sources::preview::<StdioServer>(
                &dir,
                &a.host,
                Some(&fixed),
                explicit.then_some(&[bi][..]),
                || panic!("unexpected capture"),
            )
            .unwrap();
            assert_eq!(denied["data"], data);
        }
        assert!(broken == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert!(threads == (alternate.host_threads(), a.host_threads(), b.host_threads()));
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 1)["actions"], json!([unavailable]));
        fs::write(head, bytes).unwrap();
        mode(head, 0o600);
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 1)["actions"], json!([mismatch]));
        std::mem::swap(&mut a.host, &mut alternate.host);
        assert_eq!(preview(&a, &fixed, 0), healthy);
        assert!(before == files(&a.store) && state == macaron_state(dir.clone(), false));
        assert!(threads == (a.host_threads(), alternate.host_threads(), b.host_threads()));
    }
}

#[path = "syn03.rs"]
mod syn03;

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_join_publication_probe() {
    for batch in [false, true] {
        let tmp = Temp(rpc_temp());
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
        scope::add(&mut host, 10, &a.root, &p);
        drop(host);
        if batch {
            a.confirm(&["backup", "--redaction", "original"], "original");
        } else {
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            );
        }
        let (b, mut host, p, _) = Machine::new(&tmp.0.join("b"));
        scope::add(&mut host, 10, &b.root, &p);
        drop(host);
        let local = join(&b, &a.store, &p);
        let device = list(&a)["device"].clone();
        b.confirm(&["setup", "--authorize-device", text(&device)], "save");
        assert_eq!(preview(&b, &["--project", &sync], 0)["threads"], 1);
        let before = files(&a.store);
        let prompt = b.run(
            &["backup", "--project", &local, "--redaction", "original"],
            1,
        );
        assert!(before == files(&a.store));

        let answer = answer(&prompt, 0, "original");
        let args = [
            "backup",
            "--project",
            &local,
            "--redaction",
            "original",
            "--confirm",
            &answer,
        ];
        if batch {
            let before_local = macaron_state(config(&b), false);
            let rejected = || {
                let broken = files(&a.store);
                assert!(b.run(&args, 1)["confirmations"].is_null());
                assert!(
                    files(&a.store) == broken && before_local == macaron_state(config(&b), false)
                );
            };
            for field in ["intent", "catalog", "source_tag"] {
                let (path, raw) = before
                    .iter()
                    .find(|(_, r)| {
                        serde_json::from_slice::<Value>(r).is_ok_and(|v| {
                            if field == "intent" {
                                v[0].get(field).is_some()
                            } else {
                                v.get(field).is_some()
                            }
                        })
                    })
                    .unwrap();
                fs::write(path, b"broken").unwrap();
                rejected();
                fs::write(path, raw).unwrap();
                if field == "intent" {
                    fs::remove_file(path).unwrap();
                    rejected();
                    fs::write(path, raw).unwrap();
                    mode(path, 0o600);
                }
            }
            let foreign = a.store.join("obj-unknown");
            fs::write(&foreign, b"unknown").unwrap();
            mode(&foreign, 0o600);
            rejected();
            fs::remove_file(foreign).unwrap();
        }
        let saved = b.run(&args, 0);
        let after = files(&a.store);
        let again = b.run(&args, 0);
        assert_eq!(again["data"]["snapshotId"], saved["data"]["snapshotId"]);
        assert!(after == files(&a.store));
        assert!(before.iter().all(|(p, v)| after.get(p) == Some(v)));
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_roundtrip() {
    roundtrip(None)
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_pairs() {
    for last_mask in [true, false] {
        roundtrip(Some(last_mask))
    }
}
fn verify_created(b: &Machine, row: &Value) {
    let created = fs::read_dir(config(b))
        .unwrap()
        .filter_map(|e| {
            let path = e.unwrap().path();
            if path.extension()? != "created"
                || serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).ok()?
                    != row["targetThreadId"]
            {
                return None;
            }
            Some(
                path.file_stem()?
                    .to_str()?
                    .strip_prefix("restore-")?
                    .to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(created.len(), 1);
    b.verify_handoff(
        &json!({"data":{"operationId":created[0],"targetThreadId":row["targetThreadId"]}}),
    );
}
fn scope_fields(data: &Value, selected: Value, excluded: Value, pending: Value) {
    assert_eq!(data["sourceDeviceIds"], selected);
    assert_eq!(data["excluded"], excluded);
    assert_eq!(data["pendingAuthorization"], pending);
    assert!(data.get("sourceReason").is_some());
}
fn roundtrip(pair: Option<bool>) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let cmd = ["sync", "--project", &sync];
    let before = files(&a.store);
    let empty = a.run(&cmd, 0);
    assert_eq!(empty["data"]["changed"], 0);
    scope_fields(&empty["data"], json!([]), json!([]), json!([]));
    assert_eq!(empty["data"]["sourceReason"], "noOtherDevices");
    assert!(before == files(&a.store));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let mut original = Value::Null;
    let mut lost = None;
    let report = if let Some(last_mask) = pair {
        let mask = ["backup", "--project", &sync];
        if !last_mask {
            a.confirm(&mask, "mask");
        }
        original = a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        )["results"][0]["snapshotId"]
            .clone();
        assert!(original.is_string());
        if last_mask {
            a.confirm(&mask, "mask");
            let journal = config(&a).join("publication.journal");
            let full = fs::read(&journal).unwrap();
            fs::write(&journal, &full[..full.len() - 129]).unwrap();
            lost = Some((journal, full));
        }
        let before = files(&a.store);
        let r = a.run(&cmd, 0);
        if let Some((path, full)) = lost {
            assert!(fs::read(path).unwrap() == full);
        }
        assert_eq!(r["data"]["commonVersions"][0]["snapshotId"], original);
        assert!(before == files(&a.store));
        r
    } else {
        a.confirm(&cmd, "original")
    };
    assert_eq!(report["data"]["commonVersions"][0]["threadId"], id);
    let before = files(&a.store);
    assert_eq!(a.run(&cmd, 0)["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store));
    let source_project = p;
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let (excluded, pending) = if pair.is_none() {
        let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
        let cid = list(&c)["device"].clone();
        b.confirm(
            &[
                "setup",
                "--authorize-device",
                text(&cid),
                "--exclude-device",
                text(&cid),
            ],
            "save",
        );
        let (d, _, _) = publish(&tmp.0.join("d"), Some(&a.store));
        (json!([cid]), json!([list(&d)["device"]]))
    } else {
        (json!([]), json!([]))
    };
    let before = files(&a.store);
    let check = |r: &Value| {
        scope_fields(
            &r["data"],
            json!([device]),
            excluded.clone(),
            pending.clone(),
        )
    };
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);

    let permit = answer(&q, 0, "restore");
    let received = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);

    check(&q);
    check(&received);
    assert_eq!(received["results"][0]["prepared"], true);
    assert!(before == files(&a.store));
    let q = b.run(&cmd, 1);

    let permit = answer(&q, 0, "original");
    let result = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 0);
    check(&q);
    check(&result);
    assert_eq!(result["data"]["commonVersions"][0]["threadId"], id);
    assert_eq!(
        result["data"]["commonVersions"][0]["targetThreadId"],
        received["results"][0]["targetThreadId"]
    );
    // Reopen both publications and local baselines independently of the CLI.
    use macaron_core::{identity::Device, local::Local, storage::ObjectStore};
    let store = Local::open(&a.store).unwrap();
    let inspect = |m: &Machine, project: &str| {
        let path = config(m).join("identity");
        let identity = Local::open(&path).unwrap();
        let ns = Device::open(Local::open(&path).unwrap())
            .unwrap()
            .namespace(Policy::load(&config(m)).unwrap().dataset())
            .unwrap();
        let head = store.read_ref(&ns.device_ref()).unwrap();
        let paired = pair.is_some() && project == sync;
        assert_eq!(head.version, if paired { 2 } else { 1 });
        let raw = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let catalog: Value = serde_json::from_slice(&raw).unwrap();
        let name = files(&path)
            .values()
            .filter_map(|r| serde_json::from_slice::<Value>(r).ok())
            .find_map(|v| {
                v["name"]
                    .as_str()
                    .filter(|s| s.starts_with(&ns.baseline()))
                    .map(String::from)
            })
            .unwrap();
        assert_eq!(catalog["sync_id"], project);
        let record = identity.read_ref(&name).unwrap();
        assert_eq!(record.version, 1);
        let baseline: Value =
            serde_json::from_slice(&identity.get(&record.object).unwrap()).unwrap();
        assert_eq!(baseline[1], id);
        let i = usize::from(paired && pair == Some(false));
        assert_eq!(baseline[2], catalog["versions"][i]);
        if paired {
            assert_eq!(baseline[2]["snapshot"], original);
            let read = |n: usize| {
                let obj: ObjectRef =
                    serde_json::from_value(catalog["versions"][n]["manifest"].clone()).unwrap();
                let bytes = store.get(&obj.key()).unwrap();
                assert!(ObjectRef::seal(&bytes) == obj);
                serde_json::from_slice::<Value>(&bytes).unwrap()
            };
            let raw = read(i);
            let mask = read(1 - i);
            assert_eq!(raw["publication"], "original");
            assert_eq!(raw["snapshot"], original);
            assert_eq!(mask["publication"], "mask");
            assert_eq!(
                raw["members"][0]["business"],
                mask["members"][0]["business"]
            );
            assert!(!raw["members"][0]["original"].is_null());
            assert_eq!(catalog["versions"].as_array().unwrap().len(), 2);
            assert_ne!(catalog["versions"][1 - i]["snapshot"], original);
        }
        baseline
    };
    let left = inspect(&a, &sync);
    let right = inspect(&b, &local);
    assert_ne!(left[2], right[2]);
    assert!(left[4].is_null());
    assert_eq!(
        right[4],
        json!([left[2], received["results"][0]["targetThreadId"]])
    );
    let before = files(&a.store);
    let target = &received["results"][0]["targetThreadId"];
    assert_ne!(target, &id);
    let read = || {
        for (m, t, project, n) in [(&a, &id, &source_project, 1), (&b, target, &p, 0)] {
            let mut host = m.start();
            let r = rpc(
                &mut host,
                80,
                "thread/read",
                json!({"threadId":t,"includeTurns":true}),
            );
            let h = &r["thread"];
            assert_eq!(h["id"], *t);
            assert_eq!(h["projectId"], *project);
            assert_eq!(h["turns"].as_array().unwrap().len(), n);
            if n == 1 {
                assert!(h["turns"].to_string().contains("SCOPE_TEST"));
            }
        }
        verify_created(&b, &received["results"][0]);
    };
    read();
    for (m, project) in [(&a, &sync), (&b, &local)] {
        let plan = preview(m, &["--project", project], 0);
        assert_eq!(plan["unchanged"], 1, "{:?}", plan["actions"]);
        assert_eq!(plan["changed"], 0);
        let source = project == &sync;
        let r = m.run(&["sync", "--project", project], 0);
        assert_eq!(r["data"]["baselineAdvanced"], false);
        for key in [
            "sourceDeviceIds",
            "excluded",
            "pendingAuthorization",
            "sourceReason",
        ] {
            assert_eq!(r["data"][key], plan[key]);
        }
        if source {
            assert_eq!(r["data"]["sourceDeviceIds"], json!([]));
            assert!(r["data"]["pendingAuthorization"]
                .as_array()
                .unwrap()
                .contains(&list(&b)["device"]));
        } else {
            check(&r);
        }
    }
    read();
    assert_eq!(inspect(&b, &local), right);
    assert_eq!(inspect(&a, &sync), left);
    assert!(before == files(&a.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_independent() {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let aid = list(&a)["device"].clone();
    let (b, mut host, p, _) = Machine::new(&tmp.0.join("b"));
    let id = scope::add(&mut host, 10, &b.root, &p);
    let local = join(&b, &a.store, &p);
    let cmd = ["sync", "--project", &local];
    let before = files(&a.store);
    let refused = b.run(&[&cmd[..], &["--from", text(&aid)]].concat(), 1);
    assert!(refused["confirmations"].is_null());
    assert!(before == files(&a.store));
    let first = b.confirm(&cmd, "original");
    scope_fields(&first["data"], json!([]), json!([]), json!([aid]));
    b.confirm(&["setup", "--exclude-device", text(&aid)], "save");
    turn(&mut host, 33, &id, "LOCAL_ONLY");
    drop(host);
    let next = b.confirm(&cmd, "original");
    assert_ne!(first["data"]["snapshotId"], next["data"]["snapshotId"]);
    assert_eq!(next["data"]["commonVersions"][0]["threadId"], id);
    scope_fields(&next["data"], json!([]), json!([aid]), json!([aid]));
    b.confirm(&["setup", "--authorize-device", text(&aid)], "save");
    let stable = files(&a.store);
    let base = files(&config(&b).join("identity"));
    let again = b.run(&cmd, 0);
    scope_fields(&again["data"], json!([]), json!([aid]), json!([]));
    assert_eq!(again["data"]["sourceReason"], "allExcluded");
    assert!(stable == files(&a.store) && base == files(&config(&b).join("identity")));
    assert!(before
        .iter()
        .all(|(path, bytes)| fs::read(path).unwrap() == *bytes));
    assert_eq!(b.host_threads().len(), 1);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_rename() {
    for published in [false, true] {
        renamed_target(published)
    }
}
fn renamed_target(published: bool) {
    let tmp = Temp(rpc_temp());
    let (a, _, _) = publish(&tmp.0.join("a"), None);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let done = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    let id = &done["results"][0]["targetThreadId"];
    let pending = answer(&b.run(&cmd, 1), 0, "original");
    if published {
        b.run(&[&cmd[..], &["--confirm", &pending]].concat(), 0);
    }
    let before = files(&a.store);
    let base = files(&config(&b).join("identity"));
    let mut host = b.start();
    rpc(
        &mut host,
        31,
        "thread/name/set",
        json!({"threadId":id,"name":"LOCAL_NAME"}),
    );
    drop(host);
    if published {
        let plan = preview(&b, &["--project", &local], 1);
        assert!(plan["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["reason"] == "observationFailed"));
    }
    for args in [cmd.to_vec(), [&cmd[..], &["--confirm", &pending]].concat()] {
        let r = b.run(&args, 1);
        assert_eq!(r["data"]["reason"], "dependencyReview");
        scope_fields(
            &r["data"],
            json!([list(&a)["device"]]),
            json!([]),
            json!([]),
        );
        assert_eq!(r["data"]["baselineAdvanced"], false);
    }
    let mut host = b.start();
    let h = rpc(
        &mut host,
        32,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(h["thread"]["name"], "LOCAL_NAME");
    assert_eq!(h["thread"]["turns"], json!([]));
    assert!(before == files(&a.store) && base == files(&config(&b).join("identity")));
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_rpc() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let mut w = wire(&a, &a.store, &sync, Access::Sync);
    let q = w.call("Sync", json!({}));
    assert_eq!(q["success"], false);
    let token = &q["confirmations"][0]["id"];
    let r = w.call("Sync", json!({"confirmation":token,"choice":"original"}));
    assert_eq!(r["data"]["commonVersions"][0]["threadId"], id);
    w.finish();
    let mut w = wire(&a, &a.store, &sync, Access::SyncPreview);
    assert!(w.call("Sync", json!({})).is_null());
    w.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_missing_and_restore() {
    for restore_only in [true, false] {
        missing(restore_only)
    }
}
fn missing(restore_only: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let ids = [10, 20, 30].map(|n| scope::add(&mut host, n, &a.root, &p));

    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    rpc(&mut host, 42, "thread/delete", json!({"threadId":ids[0]}));
    drop(host);
    assert!(!a.host_threads().iter().any(|(_, t)| ids[0] == *t));
    let (b, mut host, q, _) = Machine::new(&tmp.0.join("b"));
    let d = scope::add(&mut host, 12, &b.root, &q);
    drop(host);
    let local = join(&b, &a.store, &q);
    let q_project = q;
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let cmd = ["sync", "--project", &local];
    let permit = answer(&b.run(&cmd, 1), 0, "restore");
    let start = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert!(start["results"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["prepared"] == true));
    let saved = b.confirm(&cmd, "original");
    assert_eq!(saved["data"]["commonVersions"].as_array().unwrap().len(), 4);
    let bid = list(&b)["device"].clone();
    a.confirm(&["setup", "--authorize-device", text(&bid)], "save");
    let before = files(&a.store);
    let restore = [
        "restore",
        "--from",
        text(&bid),
        "--map",
        &local,
        b.root.to_str().unwrap(),
        a.root.to_str().unwrap(),
    ];
    let bases = [&a, &b].map(|m| files(&config(m).join("identity")));
    let plan = a.run(&restore, 1);
    let held = |v: &Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["threadId"] == ids[0])
            .unwrap()["decision"]
            .clone()
    };
    assert_eq!(held(&plan), "localMissing");
    let cmd = ["sync", "--project", &sync];
    let action = if restore_only { &restore[..] } else { &cmd[..] };
    let q = a.run(action, 1);
    let permit = answer(&q, 0, "restore");
    let received = a.run(&[action, &["--confirm", &permit]].concat(), 1);
    if restore_only {
        assert_eq!(held(&received), "localMissing");
    }
    assert_eq!(
        received["results"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["prepared"] == true)
            .count(),
        1
    );
    let target = received["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["threadId"] == d)
        .unwrap()["targetThreadId"]
        .clone();
    assert_ne!(target, d);
    let paused = a.run(&cmd, 1);
    assert_eq!(paused["data"]["paused"], json!([ids[0]]));
    assert_eq!(paused["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store));
    assert!(bases == [&a, &b].map(|m| files(&config(m).join("identity"))));
    assert_eq!(
        fs::read_dir(config(&a))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "created"))
            .count(),
        1
    );
    assert!(!a.host_threads().iter().any(|(_, t)| ids[0] == *t));
    let mut host = a.start();
    for (i, id) in ids.iter().chain([&target]).enumerate().skip(1) {
        let t = rpc(
            &mut host,
            i as u64 + 50,
            "thread/read",
            json!({"threadId":id,"includeTurns":true}),
        )["thread"]
            .clone();
        assert_eq!(t["projectId"], p);
        assert_eq!(t["turns"].as_array().unwrap().len(), usize::from(i != 3));
    }
    drop(host);
    let mut peer = b.start();
    for (n, item) in saved["data"]["commonVersions"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let tid = if item["threadId"] == d {
            &d
        } else {
            &item["targetThreadId"]
        };
        let t = rpc(
            &mut peer,
            80 + n as u64,
            "thread/read",
            json!({"threadId":tid,"includeTurns":true}),
        )["thread"]
            .clone();
        assert_eq!(t["projectId"], q_project);
        assert_eq!(t["turns"].as_array().unwrap().len(), usize::from(*tid == d));
    }
    drop(peer);
    assert!(before == files(&a.store));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_lost_receipt() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let cmd = ["sync", "--project", &sync];
    let token = answer(&a.run(&cmd, 1), 0, "original");
    let apply = [&cmd[..], &["--confirm", &token]].concat();
    let saved = a.run(&apply, 0);
    let before = files(&a.store);
    let journal = config(&a).join("publication.journal");
    let full = fs::read(&journal).unwrap();
    assert_eq!(scope::points(&journal).last(), Some(&4));
    fs::write(&journal, &full[..full.len() - 129]).unwrap();
    let repaired = a.run(&apply, 0);
    assert_eq!(repaired["data"]["publicationStatus"], "verified");
    assert_eq!(repaired["data"]["snapshotId"], saved["data"]["snapshotId"]);
    assert_eq!(repaired["data"]["changed"], false);
    assert_eq!(repaired["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store) && fs::read(&journal).unwrap() == full);
    let mut host = a.start();
    rpc(
        &mut host,
        12,
        "thread/resume",
        json!({"threadId":id,"cwd":a.root,"projectId":p,"modelProvider":"fixture"}),
    );
    turn(&mut host, 13, &id, "SYNTHETIC_UPDATE");
    drop(host);
    let updated = a.confirm(&cmd, "original");
    assert_ne!(updated["data"]["snapshotId"], saved["data"]["snapshotId"]);
    assert_eq!(updated["data"]["baselineAdvanced"], true);
    assert_eq!(preview(&a, &["--project", &sync], 0)["changed"], 0);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_masked_and_revoked() {
    for old in [None, Some(true), Some(false)] {
        masked(old)
    }
}
fn masked(old: Option<bool>) {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    if old == Some(true) {
        a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        );
    }
    turn(&mut host, 13, &id, "password=RISK_TEST_VALUE");
    drop(host);
    let risk = if old == Some(false) {
        Some(
            a.confirm(
                &["backup", "--project", &sync, "--redaction", "original"],
                "original",
            )["results"][0]["snapshotId"]
                .clone(),
        )
    } else {
        None
    };
    let saved = a.confirm(&["backup", "--project", &sync], "mask");
    assert_eq!(saved["results"][0]["queryOnly"], true);
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);
    if let Some(original) = risk {
        assert!(original.is_string());
        assert_eq!(q["data"]["snapshotId"], original);
        assert_eq!(q["results"][0]["decision"], "risk");
    } else {
        assert_eq!(q["data"]["reason"], "queryOnly");
    }
    assert!(b.host_threads().is_empty());
    assert!(before == files(&a.store) && state == macaron_state(config(&b), false));
    if old.is_some() {
        return;
    }
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let cid = list(&c)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&cid)], "save");
    assert_eq!(b.run(&cmd, 1)["data"]["reason"], "ambiguousSources");
    let selected = [&cmd[..], &["--from", text(&cid)]].concat();
    let permit = answer(&b.run(&selected, 1), 0, "restore");
    b.confirm(&["setup", "--revoke-device", text(&cid)], "save");
    let before = files(&a.store);
    let state = macaron_state(config(&b), false);
    b.run(&[&selected[..], &["--confirm", &permit]].concat(), 1);
    assert!(b.host_threads().is_empty());
    assert!(before == files(&a.store) && state == macaron_state(config(&b), false));
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_partial_retry() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let short = scope::add(&mut host, 10, &a.root, &p);
    let long = scope::add(&mut host, 20, &a.root, &p);
    turn(&mut host, 24, &long, &"SYNTHETIC ".repeat(250));
    drop(host);
    a.confirm(
        &["backup", "--project", &sync, "--redaction", "original"],
        "original",
    );
    let (b, host, q, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &q);
    b.confirm(
        &["setup", "--authorize-device", text(&list(&a)["device"])],
        "save",
    );
    let before = files(&a.store);
    let baseline = files(&config(&b).join("identity"));
    let budget = config(&b).join("context-budget.json");
    let full = fs::read(&budget).unwrap();
    let mut limits: Value = serde_json::from_slice(&full).unwrap();
    limits["reserve"] = json!(999000);
    fs::write(&budget, limits.to_string()).unwrap();
    let cmd = ["sync", "--project", &local];
    let receive = || {
        let permit = answer(&b.run(&cmd, 1), 0, "restore");
        b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1)
    };
    let first = receive();
    let item = |r: &Value, id: &Value| {
        r["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["threadId"] == *id)
            .unwrap()
            .clone()
    };
    let held = item(&first, &short);
    assert_eq!(held["prepared"], true);
    assert_eq!(item(&first, &long)["prepared"], false);
    assert_eq!(first["data"]["baselineAdvanced"], false);
    assert!(before == files(&a.store) && baseline == files(&config(&b).join("identity")));
    fs::write(&budget, full).unwrap();
    let second = receive();
    assert_eq!(
        item(&second, &short)["targetThreadId"],
        held["targetThreadId"]
    );
    assert_eq!(item(&second, &short)["reused"], true);
    assert_eq!(item(&second, &long)["prepared"], true);
    for row in second["results"].as_array().unwrap() {
        verify_created(&b, row);
    }
    assert!(before == files(&a.store) && baseline == files(&config(&b).join("identity")));
    let saved = b.confirm(&cmd, "original");
    assert_eq!(saved["data"]["commonVersions"].as_array().unwrap().len(), 2);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_unknown_before_receive() {
    use macaron_core::{
        contracts::{Action, Failure, Item, LogicalThreadId, Revision, Task},
        journal::{Error, Intent, Journal},
    };
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
    let id = scope::add(&mut host, 10, &a.root, &p);
    drop(host);
    let cmd = ["sync", "--project", &sync];
    a.confirm(&cmd, "original");
    let (b, _, _) = publish(&tmp.0.join("b"), Some(&a.store));
    a.confirm(
        &["setup", "--authorize-device", text(&list(&b)["device"])],
        "save",
    );
    let permit = answer(&a.run(&cmd, 1), 0, "restore");
    let task = Task {
        action: Action::Sync,
        selected: vec![Item {
            operation_id: sync.clone(),
            target_thread_id: None,
            revision: Revision {
                logical_thread_id: LogicalThreadId(text(&id).into()),
                source_revision: "pending".into(),
            },
        }],
    };
    let i = Intent::new("pending", a.store.to_str().unwrap(), "test", &task).unwrap();
    let journal = config(&a).join("publication.journal");
    assert_eq!(
        Journal::run(
            &journal,
            &i,
            |_| None,
            |_| Err(Failure::Unknown("lost".into()))
        ),
        Err(Error::Unknown)
    );
    let state = macaron_state(config(&a), false);
    let before = files(&a.store);
    let threads = a.host_threads();
    for args in [cmd.to_vec(), [&cmd[..], &["--confirm", &permit]].concat()] {
        let denied = a.run(&args, 1);
        assert_eq!(denied["data"]["reason"], "verifyCurrentBatch");
        assert!(denied["confirmations"].is_null());
        assert!(state == macaron_state(config(&a), false) && before == files(&a.store));
        assert_eq!(threads, a.host_threads());
    }
}
