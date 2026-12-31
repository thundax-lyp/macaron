// macOS/Linux/Windows share assertions. Site supplies platform-specific privacy.
use super::*;
use macaron_runtime::{
    capture::Candidate,
    identity::Device,
    query::offline,
    setup::{select, Outcome, Selection},
    storage::{probe, Error, Key, Memory, ObjectStore, Repository},
};
use uuid::Uuid;

// Equality covers paths, permissions and bytes. Only counts are printable.
// Never enumerate the enclosing fixture: it also owns the live CODEX_HOME.
#[derive(PartialEq)]
struct Snapshot(Vec<(PathBuf, u32, Vec<u8>)>);
impl std::fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} protected entries", self.0.len())
    }
}
impl Snapshot {
    fn capture(path: &Path) -> Self {
        Self(tree(path))
    }
}
fn protected(site: &Site, target: &Path) -> [Option<Snapshot>; 4] {
    [
        site.0.join("home/.macaron"),
        site.0.join("target"),
        site.0.join("second"),
        target.to_owned(),
    ]
    .map(|p| p.try_exists().unwrap().then(|| Snapshot::capture(&p)))
}

fn ask(site: &Site, target: &Path) -> String {
    let before = protected(site, target);
    let out = command(site, target).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let prompt = &v["confirmations"][0];
    assert!(prompt["question"]
        .as_str()
        .unwrap()
        .contains("可直接读取已保存的会话及附件"));
    assert_eq!(before, protected(site, target));
    format!("{}=save", prompt["id"].as_str().unwrap())
}
fn command(site: &Site, target: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_macaron"));
    c.env_clear()
        .current_dir(&site.0)
        .env("HOME", site.0.join("home"))
        .env("CODEX_HOME", site.0.join("source"))
        .args(["setup", "--storage", "local", "--json", "--path"])
        .arg(target);
    c
}
fn status(site: &Site) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", site.0.join("home"))
        .env("CODEX_HOME", site.0.join("source"))
        .args(["setup", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    serde_json::from_slice(&out.stdout).unwrap()
}
fn commit(site: &Site, target: &Path) -> Value {
    let out = command(site, target)
        .args(["--confirm", &ask(site, target)])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "setup failed: {:?}",
        out.status.code()
    );
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v == status(site), "saved configuration differs from status");
    v["data"].clone()
}
fn device(site: &Site) -> Device {
    Device::open(
        macaron_adapters::PLATFORM
            .open(site.0.join("home/.macaron/identity"))
            .unwrap(),
    )
    .unwrap()
}
#[test]
fn join_reinstall_and_rename_never_take_a_source_ref() {
    let a = Site::new();
    let b = Site::new();
    let first = a.save();
    let dataset = first["data"]["repository"].as_str().unwrap();
    let target = a.0.join("target");
    let mut repo = macaron_adapters::PLATFORM.open(&target).unwrap();
    let old = device(&a);
    let name = old.namespace(dataset).unwrap().device_ref();
    let object = Key::Named("synthetic".into());
    repo.put(&object, b"history").unwrap();
    repo.compare_exchange(&name, None, &object).unwrap();
    let original = Snapshot::capture(&target);
    let joined = commit(&b, &target);
    assert_eq!(joined["repository"], dataset);
    let second = device(&b);
    assert_eq!(second.source().name(), old.source().name());
    let id = second.source().id();
    assert_ne!(id, old.source().id());
    assert_eq!(joined["device"], id.to_string());
    let new = second.namespace(dataset).unwrap().device_ref();
    assert_ne!(new, name);
    assert_eq!(repo.read_ref(&new), Err(Error::Missing));
    second.rename("renamed".to_string()).unwrap();
    assert_eq!(device(&b).source().id(), id);
    assert_eq!(b.json(&[], 0)["data"], joined);
    b.json(&["--device", &old.source().id().to_string()], 2);
    fs::rename(b.0.join("home/.macaron"), b.0.join("retired")).unwrap();
    let third = commit(&b, &target);
    assert_eq!(device(&b).source().name(), old.source().name());
    assert_ne!(third["device"], joined["device"]);
    assert_ne!(third["device"], first["data"]["device"]);
    assert_eq!(Snapshot::capture(&target), original);
    assert_eq!(
        macaron_adapters::PLATFORM
            .open(target)
            .unwrap()
            .read_ref(&name)
            .unwrap()
            .object,
        object
    );
}
fn bind(site: &Site) -> String {
    let root = site.0.join("project");
    if !root.exists() {
        fs::create_dir(&root).unwrap();
        mode(&root, 0o700);
    }
    let p = Candidate {
        id: "native".into(),
        name: "same".into(),
        roots: vec![root.to_str().unwrap().into()],
    };
    let run = |answer: Option<&str>| {
        select(
            macaron_runtime::setup::Access {
                platform: macaron_adapters::PLATFORM,
                connection: None,
            },
            &site.0.join("home"),
            &site.0.join("source"),
            macaron_runtime::setup::comparison_key,
            Selection {
                project: &p,
                sync: None,
                answer,
            },
        )
        .unwrap()
    };
    let Outcome::Candidate(id) = run(None) else {
        panic!()
    };
    let Outcome::Saved(v) = run(Some(&format!("{id}=bind"))) else {
        panic!()
    };
    v["syncId"].as_str().unwrap().to_owned()
}
#[test]
fn round_trip_isolates_grants_and_invalidates_reader() {
    if !isolated_core_case() {
        return;
    }
    let a = Site::new();
    let b = Site::new();
    a.save();
    let home = a.0.join("home");
    let dir = home.join(".macaron");
    let target = a.0.join("target");
    let other = b.0.join("target");
    let sync = bind(&a);
    let pin = offline::Binding::pin(macaron_adapters::PLATFORM, &dir, &sync, &target).unwrap();
    let _ = offline::manage(macaron_adapters::PLATFORM, &home, &sync, "grant", &[]).unwrap();
    let original = status(&a);
    let state = fs::read(dir.join("offline.json")).unwrap();
    let key = fs::read(dir.join("comparison")).unwrap();
    let data = commit(&a, &other);
    assert_eq!(data["device"], original["data"]["device"]);
    assert_ne!(data["repository"], original["data"]["repository"]);
    assert_eq!(data["bound"], false);
    assert!(pin.check(macaron_adapters::PLATFORM, &dir, &sync).is_none());
    let second = bind(&a);
    #[cfg(unix)]
    {
        let guard = File::open(&dir).unwrap();
        guard.try_lock().unwrap();
        let inherited = guard.try_clone().unwrap();
        drop(guard);
        let before = Snapshot::capture(&dir);
        assert!(
            offline::manage(macaron_adapters::PLATFORM, &home, &second, "grant", &[]).is_none()
        );
        assert_eq!(Snapshot::capture(&dir), before);
        drop(inherited);
    }
    let _ = offline::manage(macaron_adapters::PLATFORM, &home, &second, "grant", &[]).unwrap();
    let suffix = data["repository"].as_str().unwrap();
    assert_ne!(
        fs::read(dir.join(format!("offline.json-{suffix}"))).unwrap(),
        state
    );
    assert_ne!(
        fs::read(dir.join(format!("comparison-{suffix}"))).unwrap(),
        key
    );
    assert_eq!(fs::read(dir.join("offline.json")).unwrap(), state);
    let back = commit(&a, &target);
    assert_eq!(back, original["data"]);
    assert_eq!(fs::read(dir.join("comparison")).unwrap(), key);
    pin.check(macaron_adapters::PLATFORM, &dir, &sync).unwrap();
    assert_eq!(commit(&a, &other)["bindings"][0]["syncId"], second);
}
#[test]
fn temporary_probe_cancel_and_failed_switch_keep_default() {
    let a = Site::new();
    let b = Site::new();
    let original = a.save();
    let other = b.save();
    let target = b.0.join("target");
    let before = protected(&a, &target);
    let repo = Snapshot::capture(&target);
    let out = command(&a, &target).arg("--dry-run").output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["data"]["repository"], other["data"]["repository"]);
    assert_eq!(v["data"]["previous"], original["data"]["repository"]);
    let reply = ask(&a, &target);
    assert!(!command(&a, &target)
        .args(["--confirm", &reply.replace("=save", "=cancel")])
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(protected(&a, &target), before);
    assert_eq!(a.json(&[], 0), original);
    let blocked = a.0.join("home/.macaron").join(format!(
        "comparison-{}",
        v["data"]["repository"].as_str().unwrap()
    ));
    fs::write(&blocked, b"invalid").unwrap();
    let reply = ask(&a, &target);
    let out = command(&a, &target)
        .args(["--confirm", &reply])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(Snapshot::capture(&target), repo);
    assert_eq!(a.json(&[], 0), original);
}
#[test]
fn two_switches_can_only_commit_once() {
    let a = Site::new();
    let b = Site::new();
    let c = Site::new();
    a.save();
    let targets = [b.0.join("target"), c.0.join("target")];
    let replies = targets.each_ref().map(|t| ask(&a, t));
    let children = [0, 1].map(|i| {
        command(&a, &targets[i])
            .args(["--confirm", &replies[i]])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    });
    let status = children.map(|child| child.wait_with_output().unwrap().status.success());
    assert_ne!(status[0], status[1]);
    for (i, path) in targets.iter().enumerate() {
        assert_eq!(
            macaron_adapters::PLATFORM
                .open(path)
                .unwrap()
                .is_empty()
                .unwrap(),
            !status[i]
        );
    }
    assert_eq!(a.json(&[], 0)["data"]["configured"], true);
}
#[test]
fn incomplete_capabilities_and_unknown_header_are_not_empty() {
    for i in 0..3 {
        let mut store = Memory::default();
        store.access.read = i != 0;
        store.access.write = i != 1;
        store.access.conditional = i != 2;
        assert_eq!(probe(&store), Err(Error::Unsupported));
        store.access.read = true;
        assert_eq!(store.object_count(), Ok(0));
    }
    let s = Site::new();
    let mut store = macaron_adapters::PLATFORM.open(s.0.join("target")).unwrap();
    let id = Uuid::new_v4();
    let key = Key::Named(id.to_string());
    store
        .put(
            &key,
            serde_json::json!({"version":999,"dataset":id})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    store.compare_exchange("repository", None, &key).unwrap();
    assert_eq!(probe(&store), Ok(Repository::Unknown));
    let before = protected(&s, &s.0.join("target"));
    assert!(s.preview("target", 1)["error"]
        .as_str()
        .unwrap()
        .contains("目录非空"));
    assert_eq!(before, protected(&s, &s.0.join("target")));
}

#[path = "host.rs"]
mod host;

#[test]
fn late_failure_after_preparation_keeps_the_original_pointer() {
    use macaron_runtime::setup::{configure_local, Preview};
    let a = Site::new();
    let b = Site::new();
    let old = a.save();
    b.save();
    let home = a.0.join("home");
    let config = home.join(".macaron/setup.json");
    let before = fs::read(&config).unwrap();
    let other = b.0.join("target");
    let contents = Snapshot::capture(&other);
    let reply = ask(&a, &other);
    let result = configure_local(
        macaron_runtime::setup::Access {
            platform: macaron_adapters::PLATFORM,
            connection: None,
        },
        &home,
        &a.0.join("source"),
        &other,
        Some(&reply),
        |platform, dir, uid, new, c| {
            let bytes = macaron_runtime::setup::comparison_key(platform, dir, uid, new, c)?;
            // Simulate an unavailable prepared comparison at final verification.
            (new || c["version"] == 2).then_some(bytes)
        },
        &mut Preview::default(),
    );
    assert!(result.is_err());
    assert!(fs::read_dir(home.join(".macaron"))
        .unwrap()
        .flatten()
        .any(|f| f.file_name().to_string_lossy().starts_with("pending-")));
    assert!(before == fs::read(config).unwrap(), "configuration changed");
    assert_eq!(a.json(&[], 0), old);
    assert_eq!(contents, Snapshot::capture(&other));
    assert_eq!(commit(&a, &other)["device"], old["data"]["device"]);
}
