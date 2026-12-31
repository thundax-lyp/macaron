use super::*;

pub(super) fn verify_search_coverage() {
    use macaron_runtime::storage::ObjectStore;
    let tmp = Temp(rpc_temp());
    let (m, host, native, sync) = Machine::new(&tmp.0.join("reader"));
    drop(host);
    let dir = m.home.join(".macaron");
    let device = Device::open(
        macaron_adapters::PLATFORM
            .open(dir.join("identity"))
            .unwrap(),
    )
    .unwrap();
    let policy =
        macaron_runtime::sync::sources::Policy::load(macaron_adapters::PLATFORM, &dir).unwrap();
    let publish = |d: &Device, prior, partial: bool| {
        let branch = tmp.0.join(d.source().id().to_string());
        private_dir(&branch);
        let mut store = macaron_adapters::PLATFORM.open(&branch).unwrap();
        let ids = ["visible", "omitted"];
        let threads = ids
            .iter()
            .map(|id| {
                let word = if *id == "visible" {
                    "common"
                } else {
                    "uniqueQRY09"
                };
                let item = json!({"type":"agentMessage","id":"v","text":word});
                let mut metadata = json!({"id":id,"projectId":native});
                if partial && *id == "omitted" {
                    metadata["title"] = json!(["invalid"]);
                }
                History {
                    raw_entries: None,
                    verification: Verification::BidirectionalPages,
                    archived: Some(false),
                    metadata,
                    turns: vec![json!({"id":"t","status":"completed","items":[item]})],
                    entries: vec![vec![json!({"turnId":"t","item":item})]],
                }
            })
            .collect();
        let sample = Project {
            metadata: json!({"id":native}),
            requested_sources: SOURCES,
            threads,
        };
        let request = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: d.source().id(),
                sync_id: &sync,
                native_project: text(&native),
                threads: &ids,
            },
            device: d,
            destination: "synthetic",
            comparison_key: &[17; 32],
            snapshot: Uuid::new_v4(),
            expected: prior,
        };
        let v = backup::publish(
            macaron_adapters::PLATFORM,
            &mut store,
            request,
            &sample,
            &mut Empty,
            |_| false,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap();
        let manifest: Value =
            serde_json::from_slice(&store.get(&v.manifest.key()).unwrap()).unwrap();
        assert_eq!(manifest["skipped"], usize::from(partial));
        assert_eq!(
            manifest["members"].as_array().unwrap().len(),
            if partial { 1 } else { 2 }
        );
        drop(store);
        for (file, data) in files(&branch) {
            let name = file.file_name().unwrap();
            let path = m.store.join(name);
            if !path.exists() || name.to_str().unwrap().starts_with("ref-") {
                fs::write(&path, data).unwrap();
                mode(&path, 0o600);
            }
        }
        v.snapshot
    };
    let old = publish(&device, None, true);
    let foreign = tmp.0.join("foreign");
    private_dir(&foreign);
    let peer = Device::initialize_with(macaron_adapters::PLATFORM.open(&foreign).unwrap(), || {
        Some("peer".into())
    })
    .unwrap();
    let hidden = publish(&peer, None, true);
    m.confirm(
        &["backup", "--project", &sync, "--offline-read", "grant"],
        "grant",
    );
    let search = ["thread", "search", "uniqueQRY09"];
    let fixed = |id: &str, code| m.run(&[&search[..], &["--snapshot", id]].concat(), code);
    let check = |report: &Value| {
        assert_eq!(report["success"], false);
        assert_eq!(report["data"]["items"], json!([]));
        assert_eq!(
            report["data"]["gaps"],
            json!([{"reason":"incompleteCapture"}])
        );
        for excluded in [&hidden, &peer.source().id().to_string(), "omitted"] {
            assert!(!report.to_string().contains(excluded));
        }
    };
    let previous = fixed(&old, 1);
    check(&previous);
    assert_eq!(previous["data"]["coverage"]["captureIncomplete"], true);
    let agg = m.run(&search, 1);
    check(&agg);
    assert_eq!(
        agg["data"]["coverage"],
        json!([{"projectId":sync,"source":device.source().id(),"snapshotId":old,"captureIncomplete":true}])
    );
    let mut auth = wire(&m, &m.store, std::slice::from_ref(&sync), false);
    let q = auth.call("Consent", json!({}));
    assert_eq!(
        auth.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    auth.finish();
    let mut w = wire(&m, &m.store, std::slice::from_ref(&sync), true);
    assert_eq!(
        w.call("thread/search", json!({"searchTerm":search[2]}))["data"],
        agg["data"]
    );
    w.finish();
    let plain = m.command(binary()).args(search).output().unwrap();
    assert_eq!(plain.status.code(), Some(1));
    let msg = String::from_utf8(plain.stdout).unwrap();
    assert!(msg.contains("尚未采集") && msg.contains("本次可查范围内无匹配"));
    let range = ["--snapshot", &old, "--since", "2025-01-01"];
    let timed = m.run(&[&["thread", "search", "common"][..], &range].concat(), 1);
    assert_eq!(
        timed["data"]["gaps"],
        json!([{"reason":"incompleteCapture"},{"reason":"unknownTime"}])
    );
    let new = publish(&device, Some(1), false);
    let combined = m.run(&search, 1);
    assert_eq!(combined["data"]["items"][0]["threadId"], "omitted");
    assert_eq!(combined["data"]["gaps"], agg["data"]["gaps"]);
    assert_eq!(combined["data"]["coverage"].as_array().unwrap().len(), 2);
    let before = files(&m.store);
    assert_eq!(fixed(&new, 0)["data"]["items"][0]["threadId"], "omitted");
    assert_eq!(fixed(&old, 1), previous);
    let empty = m.run(&["thread", "search", "absent", "--snapshot", &new], 0);
    assert_eq!(empty["data"]["items"], json!([]));
    assert_eq!(empty["data"]["gaps"], json!([]));
    assert_ne!(empty["data"]["coverage"]["captureIncomplete"], true);
    assert!(fixed(&hidden, 1).get("data").is_none());
    assert!(before == files(&m.store));
}
