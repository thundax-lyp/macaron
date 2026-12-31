use super::*;

// DEV-01-04 / RST-04-03: same physical Local dataset, independent identities.
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn joined_first_original() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, ap, asyn) = Machine::new(&tmp.0.join("a"));
    let source = scope::add(&mut host, 10, &a.root, &ap);
    drop(host);
    let first = a.confirm(
        &["backup", "--project", &asyn, "--redaction", "original"],
        "original",
    );
    let snapshot = text(&first["data"]["snapshotId"]);
    let original = files(&a.store);
    let (b, host, bp, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    b.configure(&a.store);
    let bind = b.confirm(
        &["project", "bind", text(&bp), b.root.to_str().unwrap()],
        "bind",
    );
    let bsyn = text(&bind["data"]["syncId"]);
    let backup = ["backup", "--project", bsyn, "--redaction", "original"];
    let restore = [
        "restore",
        "--snapshot",
        snapshot,
        "--project",
        &asyn,
        "--map",
        &asyn,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let restored = b.confirm(&restore, "restore");
    assert_eq!(restored["results"][0]["threadId"], source);
    let id = &restored["results"][0]["targetThreadId"];
    let mut host = b.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":id,"cwd":b.root,"projectId":bp,"modelProvider":"fixture"}),
    );
    turn(&mut host, 3, id, "JOINED_B_NEW");
    drop(host);
    let denied = b.run(&backup, 1);
    assert!(denied["confirmations"].is_null(), "no inherited read grant");
    let grant = ["restore", "--snapshot", snapshot, "--thread", text(&source)];
    let permission = answer(&b.run(&grant, 1), 1, "grant");
    b.run(&[&grant[..], &["--confirm", &permission]].concat(), 1);
    assert!(original == files(&a.store));
    for args in [
        &["backup", "--dry-run"][..],
        &["backup", "--redaction", "original"],
        &["project", "archive", bsyn],
    ] {
        assert!(b.run(args, 1)["confirmations"].is_null());
        assert!(original == files(&a.store) && !joined_journal(&b).exists());
    }
    let preview = b.run(&backup, 1);
    assert!(
        preview["confirmations"].is_array(),
        "joined device must receive a preview: {}",
        preview["error"]
    );
    let (path, bytes) = original
        .iter()
        .find(|(_, data)| json!(ObjectRef::seal(data)) == first["data"]["manifest"])
        .unwrap();
    fs::write(path, b"damaged").unwrap();
    let damaged = files(&a.store);
    let rejected = b.run(
        &[
            &backup[..],
            &["--confirm", &answer(&preview, 0, "original")],
        ]
        .concat(),
        1,
    );
    assert!(rejected["confirmations"].is_null() && damaged == files(&a.store));
    fs::write(path, bytes).unwrap();
    let preview = b.run(&backup, 1);
    let saved = b.run(
        &[
            &backup[..],
            &["--confirm", &answer(&preview, 0, "original")],
        ]
        .concat(),
        0,
    );
    assert!(saved["data"]["snapshotId"].is_string());
    let after = files(&a.store);
    assert!(original.iter().all(|(p, data)| after.get(p) == Some(data)));
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let cfg: Value =
        serde_json::from_slice(&fs::read(b.home.join(".macaron/setup.json")).unwrap()).unwrap();
    let device = Device::open(
        macaron_adapters::PLATFORM
            .open(b.home.join(".macaron/identity"))
            .unwrap(),
    )
    .unwrap();
    let name = device
        .namespace(text(&cfg["dataset"]))
        .unwrap()
        .device_ref();
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let head = store.read_ref(&name).unwrap();
    assert_eq!(head.version, 1);
    let catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let version = &catalog["versions"][0];
    assert_eq!(version["device"], cfg["device"]);
    assert_eq!(version["snapshot"], saved["data"]["snapshotId"]);
    let manifest: ObjectRef = serde_json::from_value(version["manifest"].clone()).unwrap();
    let raw = store.get(&manifest.key()).unwrap();
    assert_eq!(ObjectRef::seal(&raw), manifest);
    let archived: Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(archived["members"][0]["thread"], *id);
    drop(store);
    let (c, host, cp, _) = Machine::new(&tmp.0.join("c"));
    drop(host);
    c.configure(&a.store);
    c.confirm(
        &["project", "bind", text(&cp), c.root.to_str().unwrap()],
        "bind",
    );
    let next = [
        "restore",
        "--snapshot",
        text(&version["snapshot"]),
        "--thread",
        text(id),
        "--map",
        bsyn,
        b.root.to_str().unwrap(),
        c.root.to_str().unwrap(),
    ];
    let offer = c.run(&next, 1);
    let result = c.run(
        &[
            &next[..],
            &[
                "--confirm",
                &answer(&offer, 0, "restore"),
                "--confirm",
                &answer(&offer, 1, "grant"),
            ],
        ]
        .concat(),
        0,
    );
    let target = &result["data"]["targetThreadId"];
    let (tx, rx) = std::sync::mpsc::channel();
    assert_ne!(target, id);
    let mut host = c.start();
    rpc(
        &mut host,
        2,
        "thread/resume",
        json!({"threadId":target,"cwd":c.root,"projectId":cp,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":observed_fixture(false,Some(tx)),"wire_api":"responses","request_max_retries":0}}}}),
    );
    turn(&mut host, 3, target, "JOINED_C_NEW");
    let input = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()["input"].to_string();
    for marker in ["SCOPE_TEST", "JOINED_B_NEW", "JOINED_C_NEW"] {
        assert_eq!(input.matches(marker).count(), 1);
    }
    assert!(
        input.find("SCOPE_TEST") < input.find("JOINED_B_NEW")
            && input.find("JOINED_B_NEW") < input.find("JOINED_C_NEW")
    );
    drop(host);
    assert!(after == files(&a.store));
    let token = answer(&preview, 0, "original");
    let confirm = [&backup[..], &["--confirm", &token]].concat();
    joined_recovery(&a, &b, &name, &confirm, &version["snapshot"]);
    assert!(after == files(&a.store));
    joined_competition(&tmp.0, &a.store);
    // Losing a published ref must never reopen its bootstrap.
    let lost = after
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|r| r["name"] == name))
        .unwrap()
        .0;
    let held = b.home.join("missing-ref");
    fs::rename(lost, &held).unwrap();
    let before = files(&a.store);
    assert!(b.run(&backup, 1)["confirmations"].is_null());
    assert!(before == files(&a.store));
    fs::rename(held, lost).unwrap();
    joined_batch(&a.store, &b, bsyn, &name, &cfg);
}

// Reconstruct the persisted boundary after CAS and before the Published frame.
// The negative cases are separate frozen images, never retries of unknown writes.
fn joined_recovery(a: &Machine, b: &Machine, name: &str, confirm: &[&str], snapshot: &Value) {
    use macaron_runtime::storage::{Key, ObjectStore};
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let head = store.read_ref(name).unwrap();
    let key = Key::Named(format!("{name}:backup:first:closed"));
    let seal = store.get(&key).unwrap();
    let root: ObjectRef = serde_json::from_slice(&seal).unwrap();
    assert_eq!(root.key(), head.object);
    assert_eq!(ObjectRef::seal(&store.get(&head.object).unwrap()), root);
    let committed = files(&a.store);
    let journal = joined_journal(b);
    let ack = fs::read(&journal).unwrap();
    let pending = &ack[..ack.len() - 129];
    let (marker, proof) = committed
        .iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw)
                .is_ok_and(|r| r["version"]["snapshot"] == *snapshot && r["generation"] == 1)
        })
        .unwrap();
    let reference = committed
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|v| v["name"] == name))
        .unwrap()
        .0;
    let digest = |raw: &[u8]| {
        ObjectRef::seal(raw)
            .sha256
            .map(|b| format!("{b:02x}"))
            .concat()
    };
    let trace = |stage: &str| {
        if env::var_os("MACARON_JOINED_EVIDENCE").is_none() {
            return;
        }
        let all = files(&a.store);
        let inventory = all
            .iter()
            .map(|(path, raw)| (path.file_name().unwrap().to_str().unwrap(), digest(raw)))
            .collect::<Vec<_>>();
        let reference_hash = all
            .get(reference)
            .map(|v| digest(v))
            .unwrap_or_else(|| "-".into());
        eprintln!(
            "JOIN {stage} {} {} {} {} {} {}",
            digest(&fs::read(&journal).unwrap()),
            digest(&store.get(&key).unwrap()),
            reference_hash,
            digest(&store.get(&head.object).unwrap()),
            all.len(),
            digest(&serde_json::to_vec(&inventory).unwrap())
        );
    };
    if env::var_os("MACARON_JOINED_EVIDENCE").is_some() {
        eprintln!(
            "JOIN cli {} {} {}",
            std::env::consts::OS,
            env!("CARGO_PKG_VERSION"),
            digest(&fs::read(binary()).unwrap())
        );
    }
    trace("committed");
    let reject = |stage: &str, record: &[u8], status: Option<&str>| {
        fs::write(&journal, record).unwrap();
        let before = files(&a.store);
        trace(&format!("{stage}-before"));
        let blocked = b.run(confirm, 1);
        trace(&format!("{stage}-after"));
        assert_eq!(
            blocked["data"].get("publicationStatus"),
            status.map(|s| json!(s)).as_ref()
        );
        assert!(blocked["error"].is_string());
        assert!(blocked["confirmations"].is_null());
        assert!(before == files(&a.store));
        assert!(fs::read(&journal).unwrap() == record);
        assert_eq!(store.read_ref(name).unwrap(), head);
        assert!(store.get(&key).unwrap() == seal);
    };
    fs::write(marker, b"damaged").unwrap();
    reject("damaged", pending, Some("unknown"));
    fs::remove_file(marker).unwrap();
    // At the pre-CAS boundary the seal alone is not proof of publication.
    let held = b.home.join("held-ref");
    fs::rename(reference, &held).unwrap();
    let sealed = files(&a.store);

    trace("pre-before");
    let unknown = b.run(&confirm[..confirm.len() - 2], 1);
    trace("pre-after");
    assert_eq!(unknown["data"]["publicationStatus"], "unknown");
    assert!(unknown["confirmations"].is_null());
    assert_eq!(
        store.read_ref(name),
        Err(macaron_runtime::storage::Error::Missing)
    );
    assert!(store.get(&key).unwrap() == seal && sealed == files(&a.store));
    assert!(fs::read(&journal).unwrap() == pending);
    fs::rename(held, reference).unwrap();
    let foreign = fs::read(a.home.join(".macaron/publication.journal")).unwrap();
    reject("foreign", &foreign, Some("unknown"));
    // A truncated frame fails journal decoding before a status can be recovered.
    reject("truncated", &pending[..pending.len() - 1], None);
    fs::write(&journal, pending).unwrap();
    trace("pending");
    let repaired = b.run(confirm, 0);
    assert_eq!(repaired["data"]["publicationStatus"], "verified");
    assert_eq!(repaired["data"]["snapshotId"], *snapshot);
    assert!(fs::read(marker).unwrap() == *proof);
    trace("repaired");
    let replay = b.run(confirm, 0);
    trace("replayed");
    assert_eq!(replay["data"]["snapshotId"], *snapshot);
    assert_eq!(replay["data"]["changed"], false);
    assert!(committed == files(&a.store));
    assert!(fs::read(&journal).unwrap() == ack);
    assert_eq!(store.read_ref(name).unwrap(), head);
    assert!(store.get(&key).unwrap() == seal);
}

fn joined_competition(base: &Path, root: &Path) {
    use macaron_runtime::{
        identity::Device,
        storage::{Error, Key, ObjectStore},
    };
    let prepare = |dir: &str| {
        let (m, mut host, p, _) = Machine::new(&base.join(dir));
        let id = scope::add(&mut host, 10, &m.root, &p);
        drop(host);
        m.configure(root);
        let cfg: Value =
            serde_json::from_slice(&fs::read(m.home.join(".macaron/setup.json")).unwrap()).unwrap();
        let row = m.confirm(
            &["project", "bind", text(&p), m.root.to_str().unwrap()],
            "bind",
        );
        let sync = text(&row["data"]["syncId"]).to_owned();
        let preview = m.run(
            &["backup", "--project", &sync, "--redaction", "original"],
            1,
        );
        let token = answer(&preview, 0, "original");
        let device = Device::open(
            macaron_adapters::PLATFORM
                .open(m.home.join(".macaron/identity"))
                .unwrap(),
        )
        .unwrap();
        let name = device
            .namespace(text(&cfg["dataset"]))
            .unwrap()
            .device_ref();
        (m, sync, id, token, name, json!(device.source().id()))
    };
    let writers = [prepare("d"), prepare("e")];
    assert_ne!(writers[0].4, writers[1].4);
    let prior = files(root);
    let children = writers.each_ref().map(|(m, sync, _, token, _, _)| {
        m.command(binary())
            .args([
                "backup",
                "--project",
                sync,
                "--redaction",
                "original",
                "--confirm",
                token,
                "--json",
            ])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    });
    let results = children.map(|child| child.wait_with_output().unwrap());
    eprintln!(
        "joined initial publications: {}",
        results.iter().filter(|r| r.status.success()).count()
    );
    assert!(results.iter().any(|o| o.status.success()));
    let store = macaron_adapters::PLATFORM.open(root).unwrap();
    for ((m, sync, id, _, name, owner), out) in writers.iter().zip(results) {
        let args = ["backup", "--project", sync, "--redaction", "original"];
        let result: Value = serde_json::from_slice(&out.stdout).unwrap();
        let saved = if out.status.success() {
            result
        } else {
            // A busy loser may only start fresh with no durable attempt.
            assert_eq!(out.status.code(), Some(1));
            assert_ne!(result["data"]["publicationStatus"], "unknown");
            assert_eq!(store.read_ref(name), Err(Error::Missing));
            assert_eq!(
                store.get(&Key::Named(format!("{name}:backup:first"))),
                Err(Error::Missing)
            );
            assert!(!joined_journal(m).exists());
            m.confirm(&args, "original")
        };
        let head = store.read_ref(name).unwrap();
        assert_eq!(head.version, 1);
        let raw = store.get(&head.object).unwrap();
        let seal = store
            .get(&Key::Named(format!("{name}:backup:first:closed")))
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<ObjectRef>(&seal).unwrap(),
            ObjectRef::seal(&raw)
        );
        let catalog: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(catalog["versions"].as_array().unwrap().len(), 1);
        let v = &catalog["versions"][0];
        assert_eq!(v["device"], *owner);
        assert_eq!(v["snapshot"], saved["data"]["snapshotId"]);
        let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
        let bytes = store.get(&manifest.key()).unwrap();
        assert_eq!(ObjectRef::seal(&bytes), manifest);
        let data: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(data["members"][0]["thread"], *id);
    }
    let after = files(root);
    assert!(prior.iter().all(|(p, bytes)| after.get(p) == Some(bytes)));
}

fn joined_journal(m: &Machine) -> PathBuf {
    let dir = m.home.join(".macaron");
    let cfg: Value = serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
    dir.join(format!("publication.journal-{}", text(&cfg["dataset"])))
}

fn joined_batch(root: &Path, b: &Machine, sync: &str, name: &str, cfg: &Value) {
    use macaron_runtime::storage::{Key, ObjectStore};
    let store = macaron_adapters::PLATFORM.open(root).unwrap();
    let prior = files(root);
    let state = || macaron_state(b.home.join(".macaron"), false);
    let local = state();
    let single = b.run(&["backup", "--project", sync, "--dry-run"], 0);
    assert_eq!(single["data"]["published"], false);
    assert!(files(root) == prior && state() == local);
    let dry = ["backup", "--dry-run"];
    let plan = b.run(&dry, 0);
    assert_eq!(plan["data"]["dryRun"], true);
    assert_eq!(plan["data"]["published"], false);
    assert!(files(root) == prior && state() == local);
    let intent = store
        .get(&Key::Named(format!("{name}:backup:first")))
        .unwrap();
    let slot = prior.iter().find(|(_, bytes)| **bytes == intent).unwrap().0;
    fs::write(slot, [0u8; 32]).unwrap();
    let damaged = files(root);
    assert!(b.run(&dry, 1)["confirmations"].is_null());
    assert!(b.run(&["project", "archive", sync], 1)["confirmations"].is_null());
    assert!(files(root) == damaged && state() == local);
    fs::write(slot, intent).unwrap();
    let reference = prior
        .iter()
        .find(|(_, raw)| serde_json::from_slice::<Value>(raw).is_ok_and(|v| v["name"] == name))
        .unwrap()
        .0;
    for (op, generation) in [("archive", 2), ("unarchive", 3)] {
        let result = b.confirm(&["project", op, sync], op);
        let head = store.read_ref(name).unwrap();
        assert_eq!(head.version, generation);
        let raw = store.get(&head.object).unwrap();
        assert_eq!(ObjectRef::seal(&raw).key(), head.object);
        let directory: Value = serde_json::from_slice(&raw).unwrap();
        let versions = directory["projects"][0]["versions"].as_array().unwrap();
        assert_eq!(versions.len(), generation as usize);
        let v = versions.last().unwrap();
        assert_eq!(v["device"], cfg["device"]);
        assert_eq!(v["snapshot"], result["data"]["versions"][0]["snapshot"]);
        let manifest: ObjectRef = serde_json::from_value(v["manifest"].clone()).unwrap();
        let bytes = store.get(&manifest.key()).unwrap();
        assert_eq!(ObjectRef::seal(&bytes), manifest);
        let snapshot: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(snapshot["project"]["archived"] == true, op == "archive");
        if env::var_os("MACARON_JOINED_EVIDENCE").is_some() {
            eprintln!(
                "BATCH {op} {generation} {}",
                manifest.sha256.map(|v| format!("{v:02x}")).concat()
            );
        }
        let after = files(root);
        assert!(prior
            .iter()
            .all(|(p, data)| p == reference || after.get(p) == Some(data)));
    }
}
