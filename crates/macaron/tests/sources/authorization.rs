//! Local CLI and native service, isolated official App Server per machine.
//! Identical assertions on macOS and Linux.
use super::*;
use macaron_runtime::sync::sources::Policy;
fn device_ref<'a>(
    files: &'a std::collections::BTreeMap<PathBuf, Vec<u8>>,
    device: &str,
) -> (&'a PathBuf, &'a Vec<u8>) {
    files
        .iter()
        .find(|(p, v)| {
            p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                && String::from_utf8_lossy(v).contains(device)
        })
        .unwrap()
}

pub(super) fn by_thread<'a>(rows: &'a Value, id: &Value) -> &'a Value {
    rows.as_array()
        .unwrap()
        .iter()
        .find(|r| r["threadId"] == *id)
        .unwrap()
}
pub(super) fn list(m: &Machine) -> Value {
    m.run(&["device", "list"], 0)["data"].clone()
}
pub(super) fn config(m: &Machine) -> PathBuf {
    m.home.join(".macaron")
}
pub(super) fn preview(m: &Machine, opts: &[&str], code: i32) -> Value {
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
pub(super) fn join(m: &Machine, root: &Path, p: &Value) -> String {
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
    let allowed = Policy::load(macaron_adapters::PLATFORM, &config(&a)).unwrap();
    let parsed = uuid.parse().unwrap();
    assert!(allowed.access().participates(parsed));
    let result = preview(&a, &["--from", uuid, "--from", uuid, "--project", &sync], 0);
    assert_eq!(result["sourceDeviceIds"], json!([bid]));
    assert_eq!(result["projects"], json!([sync]));
    assert_eq!(result["actions"][0]["reason"], "mappingRequired");
    assert_eq!(result["actions"][0]["threadId"], id);
    assert_eq!(preview(&a, &["--project", &local], 0)["threads"], 0);
    a.confirm(&["setup", "--exclude-device", uuid], "save");
    assert!(!allowed.current(macaron_adapters::PLATFORM, &config(&a)));
    let excluded = Policy::load(macaron_adapters::PLATFORM, &config(&a)).unwrap();
    assert!(excluded.access().allows(parsed) && !excluded.access().participates(parsed));
    assert_eq!(preview(&a, &[], 0)["sourceReason"], "allExcluded");
    preview(&a, &from, 1);
    a.confirm(&["setup", "--revoke-device", uuid], "save");
    assert!(!Policy::load(macaron_adapters::PLATFORM, &config(&a))
        .unwrap()
        .access()
        .allows(parsed));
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

use macaron_app_server::{
    local::{
        data::{Access, DataServer},
        Local as Host,
    },
    parent::Parent,
};
pub(super) fn wire(m: &Machine, root: &Path, sync: &str, access: Access) -> Wire {
    let host = Host {
        host: macaron_app_server::in_process::Host {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            connect: macaron_adapters::provider::connect,
            diagnose: macaron_adapters::provider::diagnose,
        },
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
pub(super) fn publish(base: &Path, root: Option<&Path>) -> (Machine, String, Value) {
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
    let identity = macaron_runtime::identity::Device::open(
        macaron_adapters::PLATFORM
            .open(config(&b).join("identity"))
            .unwrap(),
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
    let (path, data) = device_ref(&before, bi);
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
        macaron_runtime::objects::ObjectRef::seal(json!([old, target]).to_string().as_bytes())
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

#[path = "failures.rs"]
mod failures;

#[path = "selection.rs"]
mod selection;
