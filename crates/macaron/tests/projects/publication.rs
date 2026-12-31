use super::*;
#[cfg(windows)]
use crate::windows::mode;
use macaron_runtime::{
    backup, objects::ObjectRef, repository::published::Published, segments::Index,
};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
#[cfg(unix)]
fn mode(p: &Path, bits: u32) {
    fs::set_permissions(p, fs::Permissions::from_mode(bits)).unwrap()
}
fn owner(dir: &Path) -> u32 {
    #[cfg(unix)]
    {
        std::os::unix::fs::MetadataExt::uid(&dir.metadata().unwrap())
    }
    #[cfg(windows)]
    {
        macaron_adapters::storage::local::ntfs::private(dir, true).unwrap();
        0
    }
}
fn directory(p: &Path) -> [u64; 2] {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m = p.metadata().unwrap();
        [m.dev(), m.ino()]
    }
    #[cfg(windows)]
    {
        macaron_adapters::storage::local::ntfs::directory_id(p).unwrap()
    }
}

#[test]
#[ignore = "readback subprocess for publication tests"]
fn reopen() {
    let sample: Value = serde_json::from_str(&env::var("LA08_SAMPLE").unwrap()).unwrap();
    let get = |k: &str| sample[k].as_str().unwrap();
    let store = macaron_adapters::PLATFORM.open(get("target")).unwrap();
    let t = get("thread");
    let scope = || backup::Scope {
        dataset: get("dataset"),
        device: get("device").parse().unwrap(),
        native_project: get("native"),
        sync_id: get("sync"),
        threads: std::slice::from_ref(&t),
    };
    let versions = macaron_runtime::repository::versions(&store, &scope()).unwrap();
    let images = [t];
    let view = Published::new(&store, scope(), &images, &|| true);
    assert_eq!(versions.len(), 2);
    use macaron_runtime::repository::published::{Item, Query};
    let page = |snapshot: Option<String>| {
        let q = Query {
            snapshot: snapshot.as_deref(),
            projects: None,
            title: None,
            since: None,
            until: None,
            limit: 20,
        };
        let page = view.page(get("target"), q, None).unwrap();
        assert!(!page.unavailable && page.next.is_none());
        page.items
    };
    let snapshots = page(None);
    assert_eq!(snapshots.len(), 2);
    let mut expected = versions
        .iter()
        .map(|v| v.snapshot.as_str())
        .collect::<Vec<_>>();
    let mut previous = None;
    for row in snapshots {
        let Item::Snapshot(entry) = row else {
            panic!("expected snapshot")
        };
        let time = entry.created_at_ms.unwrap();
        assert!(previous.is_none_or(|p| p >= time));
        previous = Some(time);
        assert!(entry.masked());
        assert_eq!(entry.count(), 1);
        assert!(expected.contains(&entry.snapshot.as_str()));
        expected.retain(|&id| id != entry.snapshot);
        let rows = page(Some(entry.snapshot.clone()));
        let [Item::Thread(snapshot, summary)] = rows.as_slice() else {
            panic!("expected thread")
        };
        assert_eq!(snapshot, &entry.snapshot);
        assert_eq!(summary.thread, t);
        assert!(summary.masked && summary.updated_at.is_some());
        let (_, opened) = view.open(&summary.thread, snapshot).unwrap();
        assert_eq!(opened.updated_at, summary.updated_at);
    }
    assert!(expected.is_empty());
    eprintln!("offline snapshots=2 threads=1+1 masked=true");
    for i in [0, 1, 0] {
        let v = &versions[i];
        assert_eq!(sample["refs"][i]["snapshotId"], v.snapshot);
        assert_eq!(sample["refs"][i]["manifest"], json!(v.manifest));
        let (_, history) = view.open(t, &v.snapshot).unwrap();
        assert!(history.reading.masked);
        let records = json!(history.reading.records).to_string();
        assert!(!records.contains("SYNTHETIC"));
        assert_eq!(history.reading.records.len(), 2);
        {
            let answer = history
                .reading
                .records
                .iter()
                .find(|r| r.event["item"]["type"] == "agentMessage")
                .unwrap();
            assert_eq!(
                answer.event["item"]["text"],
                if get("native") == "p" {
                    ["first", "second"][i]
                } else {
                    "LA05_CANARY"
                }
            );
        }
        eprintln!(
            "version {i} {} manifest {:?} records {}",
            v.snapshot,
            v.manifest.sha256,
            history.reading.records.len()
        );
    }
}

pub(super) fn exercise(
    home: &Path,
    source: &Path,
    native: &str,
    thread: &str,
    sync: &str,
    cli: impl Fn(&[&str], i32) -> Value,
    change: impl Fn(usize),
) {
    let dir = home.join(".macaron");
    let c: Value = serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
    let target = Path::new(c["target"].as_str().unwrap());
    let snapshot = || {
        fs::read_dir(target)
            .unwrap()
            .map(|e| {
                let p = e.unwrap().path();
                (p.clone(), fs::read(p).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let backup = ["backup", "--project", sync];
    let confirm = |token: &str, code| {
        cli(
            &[
                "backup",
                "--project",
                sync,
                "--confirm",
                &format!("{token}=mask"),
            ],
            code,
        )
    };
    let prompt = || {
        cli(&backup, 1)["confirmations"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let before = snapshot();
    let token = prompt();
    for path in [&dir, target] {
        #[cfg(windows)]
        let _lock = macaron_adapters::storage::local::ntfs::lock(path).unwrap();
        #[cfg(unix)]
        let lock = fs::File::open(path).unwrap();
        #[cfg(unix)]
        lock.try_lock().unwrap();
        confirm(&token, 1);
    }
    let key = dir.join("comparison");
    mode(&key, 0o644);
    confirm(&token, 1);
    mode(&key, 0o600);
    fs::write(dir.join("local.json"), b"{}").unwrap();
    confirm(&token, 1);
    fs::remove_file(dir.join("local.json")).unwrap();
    assert_eq!(before, snapshot());
    let journal = dir.join("publication.journal");
    use macaron_runtime::{
        contracts::{Action, Failure, Item, LogicalThreadId, Revision, Task},
        journal::{Error, Intent, Journal},
    };
    let fail = |failed: &str| {
        let task = Task {
            action: Action::Backup,
            selected: vec![Item {
                operation_id: sync.into(),
                revision: Revision {
                    logical_thread_id: LogicalThreadId(thread.into()),
                    source_revision: failed.into(),
                },
                target_thread_id: None,
            }],
        };
        let intent = Intent::new(failed, target.to_str().unwrap(), failed, &task).unwrap();
        assert_eq!(
            Journal(&macaron_adapters::journal::Disk).run(
                &journal,
                &intent,
                |_| None,
                |_| Err(Failure::Failed("fixture".into()))
            ),
            Err(Error::Failed)
        );
    };

    // Reconstruct a failure after staging a real segment but before CLOSED.
    use macaron_runtime::storage::{Key, ObjectStore};
    confirm(&token, 0);
    let mut store = macaron_adapters::PLATFORM.open(target).unwrap();
    let marker = Key::Named("backup:first".into());
    let intent = store.get(&marker).unwrap();
    let closed = Key::Named("backup:first:closed".into());
    let seal = store.get(&closed).unwrap();
    let staged = snapshot();
    let index = staged
        .values()
        .find_map(|b| serde_json::from_slice::<Index>(b).ok())
        .unwrap();
    let part = index.parts[0].segment.key();
    let data = store.get(&part).unwrap();
    for path in staged.keys().filter(|p| !before.contains_key(*p)) {
        fs::remove_file(path).unwrap()
    }
    fs::remove_file(&journal).unwrap();
    store.put(&marker, &intent).unwrap();
    store.put(&part, &data).unwrap();
    let partial = snapshot();
    assert!(cli(&backup, 1).get("confirmations").is_none());
    Journal(&macaron_adapters::journal::Disk)
        .create(&journal)
        .unwrap();
    mode(&journal, 0o600);
    fail(&token);
    for (key, bytes) in [(closed, seal), (Key::Named("foreign".into()), vec![1])] {
        store.put(&key, &bytes).unwrap();
        let blocked = snapshot();
        assert!(cli(&backup, 1).get("confirmations").is_none());
        assert_eq!(blocked, snapshot());
        fs::remove_file(blocked.keys().find(|p| !partial.contains_key(*p)).unwrap()).unwrap();
    }
    confirm(&token, 1);
    assert_eq!(partial, snapshot());
    let token = prompt();
    // Reconstruct the exact boundary after CLOSED and before the first ref.
    let pre_cas = fs::read(&journal).unwrap();
    confirm(&token, 0);
    let committed = snapshot();
    let reference = committed
        .keys()
        .find(|p| {
            !before.contains_key(*p) && p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
        })
        .unwrap();
    fs::remove_file(reference).unwrap();
    // The post-CAS completion record cannot exist at this staging boundary.
    let completion = committed
        .iter()
        .find(|(_, raw)| {
            serde_json::from_slice::<Value>(raw)
                .is_ok_and(|v| v["generation"] == 1 && v["version"]["snapshot"].is_string())
        })
        .unwrap()
        .0;
    assert!(cli(&backup, 1).get("confirmations").is_none());
    fs::remove_file(completion).unwrap();
    let denied = snapshot();
    assert!(cli(&backup, 1).get("confirmations").is_none()); // published ref lost
    let ack = fs::read(&journal).unwrap();
    fs::write(&journal, &ack[..ack.len() - 129]).unwrap();
    assert!(cli(&backup, 1).get("confirmations").is_none()); // unknown
    fs::write(&journal, &pre_cas).unwrap();
    fail(&token);
    confirm(&token, 1);
    assert_eq!(snapshot(), denied);
    let segment = denied.iter().find(|(_, bytes)| **bytes == data).unwrap().0;
    fs::write(segment, &data[1..]).unwrap();
    assert!(cli(&backup, 1).get("confirmations").is_none());
    fs::write(segment, &data).unwrap();
    let renewed = cli(&backup, 1);
    assert!(renewed["confirmations"].is_array(), "retry after CLOSED");
    let renewed = renewed["confirmations"][0]["id"].as_str().unwrap();
    assert_ne!(renewed, token);
    let token = renewed.to_owned();
    let first = confirm(&token, 0);
    assert_eq!(first["data"]["offlineRead"], "unchanged");
    let list = ["snapshot", "list"];
    assert!(cli(&list, 1).get("data").is_none());
    let permit = |action: &str| {
        let args = ["backup", "--project", sync, "--offline-read", action];
        let q = cli(&args, 1);
        let reply = format!("{}={action}", q["confirmations"][0]["id"].as_str().unwrap());
        let mut cmd = args.to_vec();
        cmd.extend(["--confirm", &reply]);
        assert_eq!(cli(&cmd, 0)["data"]["published"], false);
        assert_eq!(cli(&cmd, 1)["data"]["offlineRead"], "failed");
    };
    permit("grant");
    let snapshots = cli(&list, 0);
    let id = snapshots["data"]["items"][0]["id"].as_str().unwrap();
    assert_eq!(id, first["data"]["snapshotId"]);
    let threads = cli(&["thread", "list", "--snapshot", id], 0);
    let t = threads["data"]["items"][0]["threadId"].as_str().unwrap();
    assert_eq!(t, thread);
    let read = ["thread", "read", t, "--snapshot", id];
    assert_eq!(cli(&read, 0)["data"]["versions"][0]["redacted"], true);
    permit("revoke");
    assert!(cli(&read, 1).get("data").is_none());
    for (path, bytes) in denied {
        assert_eq!(fs::read(path).unwrap(), bytes)
    }
    assert_eq!(first["results"][0]["queryOnly"], true);
    let after = snapshot();
    let saved = fs::read(&key).unwrap();
    fs::remove_file(&key).unwrap();
    macaron_runtime::setup::comparison_key(macaron_adapters::PLATFORM, &dir, owner(&dir), true, &c)
        .unwrap();
    assert!(cli(&backup, 1).get("confirmations").is_none());
    fs::write(&key, saved).unwrap();

    let bytes = fs::read(&journal).unwrap();
    // Local marker repair never advances the device ref. A mismatched
    // completion must not finalize the interrupted journal frame.
    let (marker, proof) = after
        .iter()
        .find(|(_, data)| {
            serde_json::from_slice::<Value>(data)
                .is_ok_and(|p| p["version"]["snapshot"] == id && p["generation"] == 1)
        })
        .unwrap();
    let pending = &bytes[..bytes.len() - 129];
    fs::write(&journal, pending).unwrap();
    let mut damaged: Value = serde_json::from_slice(proof).unwrap();
    damaged["generation"] = json!(2);
    fs::write(marker, damaged.to_string()).unwrap();
    let prior = snapshot();
    let refused = confirm(&token, 1);
    assert_eq!(refused["data"]["publicationStatus"], "unknown");
    assert_eq!(snapshot(), prior);
    assert_eq!(fs::read(&journal).unwrap(), pending);
    fs::remove_file(marker).unwrap();
    let recovered = confirm(&token, 0);
    assert_eq!(recovered["data"]["batchItems"][0]["threadId"], thread);
    assert_eq!(recovered["data"]["publicationStatus"], "verified");
    assert_eq!(snapshot(), after);
    assert_eq!(fs::read(&journal).unwrap(), bytes);
    // Crash after CAS, before durable Published. Remove only the final J1 frame.
    fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
    // Simulate a still-unresolved batch with no corresponding ref.
    for path in after.keys().filter(|p| !before.contains_key(*p)) {
        fs::remove_file(path).unwrap()
    }
    assert!(cli(&backup, 1).get("confirmations").is_none());
    assert_eq!(snapshot(), before);
    for (path, data) in &after {
        if !before.contains_key(path) {
            fs::write(path, data).unwrap();
            mode(path, 0o600)
        }
    }
    let broken = home.join("broken");
    fs::create_dir(&broken).unwrap();
    let host = broken.join("codex");
    fs::write(
        &host,
        r#"#!/bin/sh
read -r init
echo '{"id":0,"result":{"userAgent":"fixture/0.180.0"}}'
read -r initialized
read -r list
case "$list" in *project/list*) : > "$HOME/page-attempt";; *) exit 2;; esac
echo '{"id":1,"result":{"data":[]}}'
"#,
    )
    .unwrap();
    #[cfg(windows)]
    crate::host::install(&host);
    #[cfg(unix)]
    mode(&host, 0o700);
    let run = |path: &Path, args: &[&str]| {
        Command::new(crate::binary())
            .env_clear()
            .env("HOME", home)
            .env("CODEX_HOME", source)
            .env("PATH", path)
            .args(backup)
            .args(args)
            .output()
            .unwrap()
    };
    let receipt = |path: &Path, token: &str, code: i32, other: usize, initial: bool| {
        let value = format!("{token}=mask");
        let out = run(path, &["--confirm", &value, "--json"]);
        assert_eq!(out.status.code(), Some(code));
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["data"]["queryOnly"], 1);
        assert_eq!(report["data"]["restorePending"], other);
        assert!(report.get("results").is_none());
        if initial {
            assert!(!source.join("page-attempt").exists());
        }
        if initial || code == 1 {
            let frames = fs::read(&journal).unwrap();
            fs::write(&journal, &frames[..frames.len() - 129]).unwrap();
        }
        let out = run(path, &["--confirm", &value]);
        assert_eq!(out.status.code(), Some(code));
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("1 个遮盖会话仅供查询，不可恢复"));
        assert!(text.contains(&format!("{other} 个会话恢复资格待核验")));
        if code == 1 {
            assert_eq!(report["data"]["skipped"], 1);
            assert!(text.contains("部分会话未保存"));
        }
        report
    };
    for path in [Path::new(""), broken.as_path()] {
        fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
        let signal = source.join("page-attempt");
        let replay_offline = |initial| {
            let report = receipt(path, &token, 0, 0, initial);
            for key in ["manifest", "snapshotId"] {
                assert_eq!(report["data"][key], first["data"][key])
            }
            assert_eq!(report["data"]["changed"], false);
            assert_eq!(bytes, fs::read(&journal).unwrap());
        };
        replay_offline(true);
        replay_offline(false);
        if signal.exists() {
            fs::remove_file(&signal).unwrap()
        }
        fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
        assert_eq!(run(path, &[]).status.code(), Some(1));
        assert_eq!(signal.exists(), path == broken);
        replay_offline(false);
        assert_eq!(
            run(path, &["--confirm", "wrong=mask"]).status.code(),
            Some(1)
        );
        assert_eq!(bytes, fs::read(&journal).unwrap());
        assert_eq!(after, snapshot());
    }
    fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
    let replay = confirm(&token, 0);
    assert_eq!(replay["data"]["changed"], false);
    assert_eq!(replay["data"]["manifest"], first["data"]["manifest"]);
    assert_eq!(bytes, fs::read(&journal).unwrap());
    confirm("wrong", 1);
    let reuse = cli(&backup, 0);
    assert_eq!(reuse["data"]["changed"], false);
    assert_eq!(reuse["data"]["snapshotId"], first["data"]["snapshotId"]);
    assert_eq!(bytes, fs::read(&journal).unwrap());
    assert_eq!(after, snapshot());
    change(1);
    confirm(&token, 1);
    assert_eq!(after, snapshot());
    // Durable failure before any target write. A new preview must allow retry.
    let failed = prompt();
    fail(&failed);
    confirm(&failed, 1);
    assert_eq!(after, snapshot());
    let retry = prompt();
    assert_ne!(retry, failed);
    let second = confirm(&retry, 0);
    assert_ne!(first["data"]["snapshotId"], second["data"]["snapshotId"]);
    let sample = json!({"target":target,"device":c["device"],"dataset":c["dataset"],"native":native,"thread":thread,"sync":sync,"refs":[first["data"],second["data"]]});
    assert!(Command::new(env::current_exe().unwrap())
        .env_clear()
        .env("LA08_SAMPLE", sample.to_string())
        .args(["--ignored", "--exact", "publication::reopen", "--nocapture"])
        .status()
        .unwrap()
        .success());
    if native == "p" {
        let prior = snapshot();
        // Export only the synthetic fixture, never the host, identity or journal.
        // The destination must be a fresh directory under the isolated run root.
        if let Some(out) = env::var_os("MACARON_SYNTHETIC_EXPORT") {
            let out = PathBuf::from(out);
            fs::create_dir(&out).unwrap();
            let store = out.join("store");
            fs::create_dir(&store).unwrap();
            for (path, data) in &prior {
                if path.file_name().unwrap() != ".macaron.lock" {
                    fs::write(store.join(path.file_name().unwrap()), data).unwrap();
                }
            }
            let mut portable = sample.clone();
            portable.as_object_mut().unwrap().remove("target");
            fs::write(out.join("sample.json"), portable.to_string()).unwrap();
        }
        let log = fs::read(&journal).unwrap();
        for (step, reason) in [(5, "0 条"), (6, "缺少"), (7, "归属"), (8, "附属")] {
            change(step);
            let rejected = cli(&backup, 1);
            assert_eq!(rejected["success"], false);
            assert_eq!(rejected["data"]["published"], false);
            assert_eq!(rejected["data"]["complete"], false);
            assert!(rejected["data"].get("snapshotId").is_none());
            assert!(rejected["error"].as_str().unwrap().contains(reason));
            assert_eq!(snapshot(), prior);
            assert_eq!(fs::read(&journal).unwrap(), log);
        }
        for id in ["ssh://host/project", "unknown"] {
            cli(&["backup", "--project", id], 1);
            assert_eq!(snapshot(), prior);
            assert_eq!(fs::read(&journal).unwrap(), log);
        }
        change(1);
    }
    let objects = snapshot();
    assert!(objects
        .values()
        .all(|b| !String::from_utf8_lossy(b).contains("SYNTHETIC")));
    let idx = objects
        .values()
        .find_map(|b| serde_json::from_slice::<Index>(b).ok())
        .unwrap();
    let (path, data) = objects
        .iter()
        .find(|(_, data)| ObjectRef::seal(data) == idx.parts[0].segment)
        .unwrap();
    fs::write(path, &data[1..]).unwrap();
    let damaged = snapshot();
    assert!(cli(&backup, 1).get("confirmations").is_none());
    assert_eq!(damaged, snapshot());
    fs::write(path, data).unwrap();
    change(2);
    let lost = |token: &str, code, other| {
        let prior = snapshot();
        let bytes = fs::read(&journal).unwrap();
        fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
        receipt(Path::new(""), token, code, other, false);
        assert_eq!(bytes, fs::read(&journal).unwrap());
        assert_eq!(prior, snapshot());
    };
    if native == "p" {
        change(4);
        let mixed = prompt();
        confirm(&mixed, 0);
        lost(&mixed, 0, 1);
        change(2);
    }
    let token = prompt();
    let partial = confirm(&token, 1);
    let rows = partial["results"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.iter()
            .filter(|r| r["success"] == true && r["snapshotId"] == partial["data"]["snapshotId"])
            .count(),
        1
    );
    assert_eq!(
        rows.iter()
            .filter(|r| r["success"] == false && r["error"].is_string())
            .count(),
        1
    );
    let check_pending = |report: &Value| {
        let ids: Vec<_> = report["results"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["success"] == false)
            .filter_map(|row| Uuid::parse_str(row["threadId"].as_str()?).ok())
            .collect();
        let expected = if ids.is_empty() {
            Value::Null
        } else {
            json!(ids)
        };
        for _ in 0..2 {
            let status = cli(&["status", "--offline"], 0);
            let result = &status["data"]["lastResult"];
            assert_eq!(result["operation"], "backup");
            assert_eq!(result["success"], report["success"]);
            assert_eq!(result["pending"], expected);
        }
    };
    check_pending(&partial);
    lost(&token, 1, 0);
    assert_eq!(partial["data"]["skipped"], 1);
    assert_eq!(partial["data"]["published"], true);
    change(3);
    let prior = snapshot();
    let batch = fs::read(&journal).unwrap();
    let all = cli(&backup, 1);
    assert_eq!(batch, fs::read(&journal).unwrap());
    let program = env::var_os("LA03_CODEX").map(PathBuf::from);
    let path = if native == "p" {
        home
    } else {
        program.as_ref().unwrap().parent().unwrap()
    };
    let out = run(path, &[]);
    assert_eq!(out.status.code(), Some(1));
    let summary = String::from_utf8(out.stdout).unwrap();
    assert!(
        summary.contains("所有会话均已跳过，未发布快照")
            && summary.matches("未备份：").count() == 2
    );
    assert_eq!(batch, fs::read(&journal).unwrap());
    assert!(all["data"]["snapshotId"].is_null());
    let rows = all["results"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .all(|r| r["success"] == false && r["error"].is_string()));
    check_pending(&all);
    assert_eq!(all["data"]["skipped"], 2);
    assert_eq!(all["data"]["published"], false);
    assert_eq!(prior, snapshot());
}

#[test]
fn synthetic_local() {
    use macaron_runtime::{
        binding::{Candidate, Root, Settings},
        identity::Device,
        storage::{Key, ObjectStore},
    };
    let home = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    let dir = home.join(".macaron");
    let identity = dir.join("identity");
    let target = home.join("store");
    let source = home.join("source");
    let project = home.join("project");
    for p in [&home, &dir, &identity, &target, &source, &project] {
        #[cfg(windows)]
        fs::create_dir(p).unwrap();
        #[cfg(unix)]
        fs::DirBuilder::new().mode(0o700).create(p).unwrap();
    }
    let device =
        Device::initialize_with(macaron_adapters::PLATFORM.open(&identity).unwrap(), || {
            Some("fixture".into())
        })
        .unwrap()
        .source()
        .id();
    let dataset = Uuid::new_v4().to_string();
    let mut local = macaron_adapters::PLATFORM.open(&target).unwrap();
    let key = Key::Named(dataset.clone());
    local
        .put(
            &key,
            json!({"dataset":dataset,"version":1})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    local.compare_exchange("repository", None, &key).unwrap();

    let config = json!({"version":2,"target":target,"directory":directory(&target),"dataset":dataset,"device":device,"bound":false,"redaction":"mask"});
    let setup = dir.join("setup.json");
    fs::write(&setup, config.to_string()).unwrap();
    mode(&setup, 0o600);
    macaron_runtime::setup::comparison_key(
        macaron_adapters::PLATFORM,
        &dir,
        owner(&dir),
        true,
        &config,
    )
    .unwrap();
    let stamp = |p: &Path| {
        let m = p.metadata().unwrap();
        let [v, i] = directory(p);
        json!([p, v, i, m.created().unwrap()])
    };
    let boundary = json!([
        "local-project-v1",
        dataset,
        device,
        "p",
        stamp(&source),
        stamp(&project)
    ]);
    let sync = ObjectRef::seal(boundary.to_string().as_bytes())
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat();
    let grants = [Candidate {
        native_id: "p".into(),
        name: "sample".into(),
        target: project.clone(),
    }];
    Settings::open(macaron_adapters::PLATFORM, &identity, &dataset, &grants)
        .unwrap()
        .confirm(
            Root {
                sync_id: &sync,
                source: device,
                path: project.to_str().unwrap(),
            },
            Some(&grants[0]),
        )
        .unwrap();
    let node = Command::new("node")
        .args(["-p", "process.execPath"])
        .output()
        .unwrap();
    let host = home.join("codex");
    fs::write(
        &host,
        format!(
            "#!/bin/sh\nexec \"{}\" \"{}/../../scripts/tests/publication.mjs\"\n",
            String::from_utf8(node.stdout).unwrap().trim(),
            env!("CARGO_MANIFEST_DIR")
        ),
    )
    .unwrap();
    #[cfg(windows)]
    crate::host::install(&host);
    #[cfg(unix)]
    mode(&host, 0o700);
    let change = |step| {
        fs::write(
            source.join("sample.json"),
            json!({"step":step,"path":project}).to_string(),
        )
        .unwrap()
    };
    change(0);
    let cli = |args: &[&str], code| {
        let out = Command::new(crate::binary())
            .env_clear()
            .env("HOME", &home)
            .env("CODEX_HOME", &source)
            .env("PATH", &home)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?} {out:?}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("SYNTHETIC"));
        serde_json::from_slice(&out.stdout).unwrap()
    };
    exercise(&home, &source, "p", "a", &sync, cli, change);
    fs::remove_dir_all(home).unwrap()
}
