use super::*;
use macaron_runtime::{
    backup,
    capture::{History, Project, Verification, SOURCES},
    identity::Device,
    review::Decision,
};

use macaron_app_server::{
    local::{
        data::{Access, DataServer},
        Local as Host,
    },
    parent::Parent,
};
use macaron_runtime::binding::{Candidate, Root, Settings};
use std::time::Duration;

fn wire(m: &Machine, root: &Path, projects: &[String], multi: bool) -> Wire {
    let local = Host {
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
    let lifetime = Duration::from_secs(300);
    let (server, addr, token) = if multi {
        DataServer::bind_search(local, Parent::default(), projects, lifetime)
    } else {
        DataServer::bind(
            local,
            Parent::default(),
            projects[0].clone(),
            Access::Both,
            lifetime,
        )
    }
    .unwrap();
    let mut w = Wire::connect(addr, token, &projects[0], move || {
        server.serve_one().unwrap()
    });
    w.init();
    w
}

fn consent(m: &Machine, root: &Path, project: &str, source: &str) {
    let mut w = wire(m, root, &[project.into()], false);
    let q = w.call("Consent", json!({"sourceDeviceIds":[source]}));
    assert!(q["confirmations"][0]["question"]
        .as_str()
        .unwrap()
        .contains(source));
    assert_eq!(
        w.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    w.finish();
}

fn image(s: &mut StdioServer, n: u64, id: &Value, message: &str, png: &str) -> Value {
    rpc(
        s,
        n,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":message},{"type":"image","url":format!("data:image/png;base64,{png}")}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == *id {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            return e["params"]["turn"]["id"].clone();
        }
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn archived_sources() {
    let tmp = Temp(rpc_temp());
    let (a, mut host, p, x) = Machine::new(&tmp.0.join("a"));
    let (p2, y, path) = scope::bind(&a, &mut host, 3);
    let marker = tmp.0.join("never");
    let tool = format!("BEGIN{}END", "k".repeat(5200));
    fs::write(a.root.join("probe.txt"), &tool).unwrap();
    let t=rpc(&mut host,10,"thread/start",json!({"cwd":a.root,"projectId":p,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only","modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":fixture(true),"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let tid = image(
        &mut host,
        11,
        &t,
        &format!("CROSS_ONE {}", command_probe(&marker)),
        png,
    );
    let other = scope::add(&mut host, 14, &path, &p2);
    turn(&mut host, 17, &other, "CROSS_TWO");
    let save = ["backup", "--project", &x, "--project", &y];
    a.confirm(&save, "mask");
    let archive = |id: &str| {
        a.confirm(&["project", "archive", id], "archive")["data"]["versions"][0]["snapshot"].clone()
    };
    let old = archive(&x);
    let second = archive(&y);
    let source = a.run(&["device", "list"], 0)["data"]["device"].clone();
    let uuid = text(&source);
    let (b, mut bh, bp, _) = Machine::new(&tmp.0.join("b"));
    let (bp2, _, second_path) = scope::bind(&b, &mut bh, 2);
    drop(bh);
    b.configure(&a.store);
    let dir = b.home.join(".macaron");
    let policy =
        macaron_runtime::sync::sources::Policy::load(macaron_adapters::PLATFORM, &dir).unwrap();
    // Explicit fixture bindings via the production Core, no Restore or native writes.
    for (sync, native, local, origin) in
        [(&x, &bp, &b.root, &a.root), (&y, &bp2, &second_path, &path)]
    {
        let grants = [Candidate {
            native_id: text(native).into(),
            name: "fixture".into(),
            target: local.clone(),
        }];
        Settings::open(
            macaron_adapters::PLATFORM,
            &dir.join("identity"),
            policy.dataset(),
            &grants,
        )
        .unwrap()
        .confirm(
            Root {
                sync_id: sync,
                source: uuid.parse().unwrap(),
                path: origin.to_str().unwrap(),
            },
            Some(&grants[0]),
        )
        .unwrap();
    }
    let grant = ["backup", "--project", &x, "--offline-read", "grant"];
    b.confirm(&grant, "grant");
    let allow = ["setup", "--authorize-device", uuid];
    b.confirm(&allow, "save");
    let search = ["thread", "search", "CROSS_", "--from", uuid];
    assert!(b.run(&search, 1).get("data").is_none());
    b.confirm(&grant, "grant");
    let mut local = wire(&b, &a.store, std::slice::from_ref(&x), false);
    let q = local.call("Consent", json!({}));
    assert_eq!(
        local.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    local.finish();
    let mut rpc_only = wire(&b, &a.store, std::slice::from_ref(&x), true);
    assert_eq!(
        rpc_only.call(
            "thread/search",
            json!({"searchTerm":"CROSS_","sourceDeviceIds":[uuid]})
        ),
        false
    );
    rpc_only.finish();
    assert_eq!(
        b.run(&["thread", "read", text(&t), "--snapshot", text(&old)], 0)["data"]["threadId"],
        t
    );
    let one = b.run(&search, 0);
    assert_eq!(one["data"]["items"].as_array().unwrap().len(), 1);
    for secret in [text(&other), text(&second), &y, "CROSS_TWO"] {
        assert!(!one.to_string().contains(secret))
    }
    let denied = ["thread", "read", text(&other), "--snapshot", text(&second)];
    assert!(b.run(&denied, 1).get("data").is_none());
    consent(&b, &a.store, &x, uuid);
    consent(&b, &a.store, &y, uuid);
    b.confirm(
        &["backup", "--project", &y, "--offline-read", "grant"],
        "grant",
    );
    let projects = [x.clone(), y.clone()];
    let mut single = wire(&b, &a.store, &projects, false);
    let mut w = wire(&b, &a.store, &projects, true);
    let params = json!({"searchTerm":"CROSS_","sourceDeviceIds":[uuid],"limit":1});
    assert_eq!(single.call("thread/search", params.clone()), false);
    let local_only = single.call("Consent", json!({}));
    assert!(!local_only.to_string().contains(uuid));
    single.call(
        "Consent",
        json!({"confirmation":local_only["confirmations"][0]["id"],"choice":"cancel"}),
    );
    single.finish();
    assert_eq!(w.call("Snapshots", json!({})), false);
    let page = w.call("thread/search", params.clone());
    let first = b.run(&[&search[..], &["--limit", "1"]].concat(), 0);
    assert_eq!(page["data"]["items"], first["data"]["items"]);
    let c = text(&first["data"]["nextCursor"]);
    let more = [&search[..], &["--limit", "1", "--cursor", c]].concat();
    let mut next = params.clone();
    next["cursor"] = page["data"]["nextCursor"].clone();
    let mut restricted = wire(&b, &a.store, &projects[..1], true);
    assert_eq!(
        restricted.call(
            "thread/search",
            json!({"searchTerm":"CROSS_","projectIds":[y]})
        ),
        false
    );
    let incomplete = restricted.call("thread/search", json!({"searchTerm":"CROSS_"}));
    assert!(text(&incomplete["error"]).contains("不完整") && incomplete.get("data").is_none());
    let partial = restricted.call(
        "thread/search",
        json!({"searchTerm":"CROSS_","sourceDeviceIds":[uuid]}),
    );
    assert_eq!(partial["data"]["items"].as_array().unwrap().len(), 1);
    assert!(!partial.to_string().contains(&y));
    restricted.finish();
    let expected = b.run(&search, 0);
    assert_eq!(expected["data"]["items"].as_array().unwrap().len(), 2);
    a.confirm(&["project", "unarchive", &x], "unarchive");
    let png2="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGP49R8AAvYB+iHKH5cAAAAASUVORK5CYII=";
    let tid2 = image(&mut host, 20, &t, "CROSS_NEW", png2);
    drop(host);
    a.confirm(&["backup", "--project", &x], "mask");
    let new = archive(&x);
    for m in [&a, &b] {
        fs::rename(&m.host, m.host.with_extension("gone")).unwrap();
    }
    let before = files(&a.store);
    let resumed = b.run(&more, 0);
    assert_eq!(resumed["data"]["items"][0], expected["data"]["items"][1]);
    assert_eq!(resumed["data"]["coverage"], expected["data"]["coverage"]);
    assert_eq!(
        w.call("thread/search", next.clone())["data"]["items"],
        resumed["data"]["items"]
    );
    assert!(resumed["data"]["nextCursor"].is_null());
    let refreshed = b.run(&search, 0);
    assert!(refreshed.to_string().contains(text(&new)));
    assert_eq!(refreshed["data"]["items"].as_array().unwrap().len(), 2);
    let incomplete = b.run(&search[..3], 1);
    assert!(text(&incomplete["error"]).contains("不完整") && incomplete.get("data").is_none());
    let limited = b.run(&[&search[..], &["--project", &y]].concat(), 0);
    assert_eq!(limited["data"]["items"].as_array().unwrap().len(), 1);
    assert!(!limited.to_string().contains(&x));
    let uppercase = uuid.to_ascii_uppercase();
    let mut located_read = denied.to_vec();
    located_read.extend([
        "--dataset",
        policy.dataset(),
        "--project",
        &y,
        "--from",
        &uppercase,
        "--revision",
        text(&second),
    ]);
    let delivered = b.run(&located_read, 0);
    assert_eq!(delivered["data"]["threadId"], other);
    assert_eq!(delivered["data"]["datasetId"], policy.dataset());
    let mut wrong_project = located_read.clone();
    wrong_project[8] = &x;
    assert!(b.run(&wrong_project, 1).get("data").is_none());
    assert_eq!(
        b.run(
            &[&search[..], &["--project", &x, "--project", &y]].concat(),
            0
        )["data"]["items"],
        refreshed["data"]["items"]
    );
    for (snap, has_new) in [(&old, false), (&new, true)] {
        let hits = b.run(
            &["thread", "search", "CROSS_NEW", "--snapshot", text(snap)],
            0,
        );
        assert_eq!(
            hits["data"]["items"].as_array().unwrap().len(),
            usize::from(has_new)
        );
        if has_new {
            assert!(text(&hits["data"]["items"][0]["snippet"]).contains("CROSS_NEW"))
        }
        let locator = [
            "--dataset",
            policy.dataset(),
            "--project",
            &x,
            "--from",
            &uppercase,
            "--revision",
            text(snap),
        ];
        let turns = b.run(
            &[
                &["thread", "turns", text(&t), "--snapshot", text(snap)][..],
                &locator,
            ]
            .concat(),
            0,
        );
        assert_eq!(turns["data"]["datasetId"], policy.dataset());
        assert_eq!(turns.to_string().contains(text(&tid2)), has_new);
        let read = b.run(
            &[
                &["thread", "read", text(&t), "--snapshot", text(snap)][..],
                &locator,
            ]
            .concat(),
            0,
        );
        let records = read["data"]["versions"][0]["records"].as_array().unwrap();
        for turn in turns["data"]["items"].as_array().unwrap() {
            for msg in turn["messages"].as_array().unwrap() {
                let i = msg["recordIndex"].as_u64().unwrap() as usize;
                assert_eq!(records[i]["event"]["turnId"], turn["turnId"]);
            }
        }
        let mut index = 0;
        for (turn_id, expected_png) in [(&tid, png), (&tid2, png2)] {
            let args = [
                "thread",
                "items",
                text(&t),
                text(turn_id),
                "--snapshot",
                text(snap),
                "--limit",
                "1",
            ];
            if !has_new && turn_id == &tid2 {
                b.run(&args, 1);
                continue;
            }
            let bytes =
                base64::Engine::decode(&base64::engine::general_purpose::STANDARD, expected_png)
                    .unwrap();
            let digest = json!(ObjectRef::seal(&bytes)).to_string();
            let mut cursor = Value::Null;
            let mut content = String::new();
            let mut located = false;
            let mut truncated = false;
            let mut joined = String::new();
            loop {
                let mut cmd = args.to_vec();
                cmd.extend(locator);
                if let Some(token) = cursor.as_str() {
                    cmd.extend(["--cursor", token]);
                }
                let r = b.run(&cmd, 0);
                assert_eq!(r["data"]["datasetId"], policy.dataset());
                let item = &r["data"]["items"][0];
                assert_eq!(item["recordIndex"], index);
                let event = &records[index]["event"];
                assert_eq!(&event["turnId"], turn_id);
                assert_eq!(item["byteStart"], joined.len());
                joined.push_str(text(&item["content"]));
                assert_eq!(item["byteEnd"], joined.len());
                if item["truncated"] == false {
                    assert_eq!(item["totalBytes"], joined.len());
                    assert_eq!(
                        serde_json::from_str::<Value>(&joined).unwrap(),
                        event["item"]
                    );
                    joined.clear();
                    index += 1;
                }
                content.push_str(text(&item["content"]));
                located |= item["assets"].to_string().contains(&digest);
                truncated |= item["truncated"] == true;
                cursor = r["data"]["nextCursor"].clone();
                if cursor.is_null() {
                    break;
                }
            }
            assert!(joined.is_empty());
            assert!(located);
            if turn_id == &tid {
                assert!(truncated && content.contains(&tool) && content.contains("CROSS_ONE"))
            }
        }
        assert_eq!(index, records.len());
    }
    assert!(!marker.exists());
    assert!(before == files(&a.store));
    assert!(!b.host.exists());
    let stale = answer(&b.run(&grant, 1), 0, "grant");
    b.confirm(&["setup", "--revoke-device", uuid], "save");
    for cmd in [&search[..], &more, &denied, &located_read] {
        assert!(b.run(cmd, 1).get("data").is_none())
    }
    assert_eq!(w.call("thread/search", next.clone()), false);
    b.confirm(&allow, "save");
    assert!(b.run(&more, 1).get("data").is_none());
    assert_eq!(w.call("thread/search", next), false);
    assert_eq!(w.call("thread/search", params.clone()), false);
    w.finish();
    let read = ["thread", "read", text(&t), "--snapshot", text(&new)];
    b.run(&[&grant[..], &["--confirm", &stale]].concat(), 1);
    for cmd in [&search[..], &read, &denied] {
        assert!(b.run(cmd, 1).get("data").is_none());
    }
    let cancel = answer(&b.run(&grant, 1), 0, "cancel");
    b.run(&[&grant[..], &["--confirm", &cancel]].concat(), 1);
    assert!(b.run(&read, 1).get("data").is_none());
    b.confirm(&grant, "grant");
    let direct = |project: &str, snap: &Value| {
        let mut w = wire(&b, &a.store, &[project.into()], false);
        let result = w.call("Threads", json!({"snapshot":snap}));
        w.finish();
        result
    };
    assert_eq!(direct(&x, &new), false);
    let mut rpc = wire(&b, &a.store, &projects, true);
    assert_eq!(rpc.call("thread/search", params.clone()), false);
    rpc.finish();
    consent(&b, &a.store, &x, uuid);
    let mut w = wire(&b, &a.store, &projects, true);
    let approved = b.run(&[&search[..], &["--project", &x]].concat(), 0);
    let cli = b.run(&search, 0);
    assert_eq!(cli["data"]["items"], approved["data"]["items"]);
    assert_eq!(cli["data"]["coverage"], approved["data"]["coverage"]);
    assert!(!cli.to_string().contains(&y));
    assert_eq!(cli["data"]["items"].as_array().unwrap().len(), 1);
    let rpc = w.call("thread/search", params.clone());
    assert_eq!(rpc["data"]["items"], cli["data"]["items"]);
    assert_eq!(rpc["data"]["coverage"], cli["data"]["coverage"]);
    assert!(!rpc.to_string().contains(&y));
    assert!(rpc["data"]["nextCursor"].is_null());
    assert_eq!(b.run(&read, 0)["data"]["threadId"], t);
    assert_eq!(direct(&x, &new)["data"]["items"][0]["threadId"], t);
    assert_eq!(direct(&y, &second), false);
    assert!(b.run(&denied, 1).get("data").is_none());
    assert!(b.run(&more, 1).get("data").is_none());
    let mut old_rpc = params.clone();
    old_rpc["cursor"] = page["data"]["nextCursor"].clone();
    assert_eq!(w.call("thread/search", old_rpc), false);
    consent(&b, &a.store, &y, uuid);
    let active = w.call("thread/search", params.clone());
    assert!(active["data"]["nextCursor"].is_string());
    let _pending = b.run(&grant, 1);
    b.confirm(
        &["backup", "--project", &y, "--offline-read", "revoke"],
        "revoke",
    );
    assert_eq!(w.call("thread/search",json!({"searchTerm":"CROSS_","sourceDeviceIds":[uuid],"limit":1,"cursor":active["data"]["nextCursor"]})),false);
    let narrowed = w.call("thread/search", params);
    assert_eq!(narrowed["data"]["items"].as_array().unwrap().len(), 1);
    assert!(!narrowed.to_string().contains(&y));
    assert!(b.run(&located_read, 1).get("data").is_none());
    assert!(b.run(&denied, 1).get("data").is_none());
    assert!(before == files(&a.store));
    w.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn fixed_without_unrelated_source() {
    let tmp = Temp(rpc_temp());
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("a"));
    let t = scope::add(&mut s, 10, &a.root, &p);
    drop(s);
    let version = a.confirm(&["backup", "--project", &x], "mask");
    let snap = text(&version["data"]["snapshotId"]);
    let (b, mut host, p, _) = Machine::new(&tmp.0.join("b"));
    scope::add(&mut host, 20, &b.root, &p);
    drop(host);
    b.configure(&a.store);
    let bound = b.confirm(
        &["project", "bind", text(&p), b.root.to_str().unwrap()],
        "bind",
    );
    b.confirm(
        &[
            "backup",
            "--project",
            text(&bound["data"]["syncId"]),
            "--redaction",
            "original",
        ],
        "original",
    );
    let id = b.run(&["device", "list"], 0);
    let peer = text(&id["data"]["device"]);
    a.confirm(&["setup", "--authorize-device", peer], "save");
    let args = ["backup", "--project", &x, "--offline-read", "grant"];
    let prompt = a.run(&args, 1);
    assert!(text(&prompt["confirmations"][0]["question"]).contains(peer));
    a.run(
        &[&args[..], &["--confirm", &answer(&prompt, 0, "grant")]].concat(),
        0,
    );
    let read = ["thread", "read", text(&t), "--snapshot", snap];
    let expected = a.run(&read, 0);
    let turns = ["thread", "turns", text(&t), "--snapshot", snap];
    let rows = a.run(&turns, 0);
    let tid = text(&rows["data"]["items"][0]["turnId"]);
    let items = ["thread", "items", text(&t), tid, "--snapshot", snap];
    let content = a.run(&items, 0);
    let occurrence = [
        "thread",
        "occurrences",
        text(&t),
        "SCOPE_TEST",
        "--snapshot",
        snap,
    ];
    let hits = a.run(&occurrence, 0);
    let original = files(&a.store);
    let reference = |id: &str| {
        original
            .iter()
            .find(|(p, v)| {
                p.file_name().unwrap().to_str().unwrap().starts_with("ref-")
                    && String::from_utf8_lossy(v).contains(id)
            })
            .unwrap()
            .0
    };
    let own = a.run(&["device", "list"], 0);
    fs::rename(reference(peer), tmp.0.join("unavailable")).unwrap();
    let broken = files(&a.store);
    for (cmd, before) in [
        (&read[..], expected),
        (&turns[..], rows.clone()),
        (&items[..], content),
        (&occurrence[..], hits),
    ] {
        assert_eq!(a.run(cmd, 0), before);
    }
    assert!(a
        .run(&["thread", "search", "SCOPE_TEST"], 1)
        .get("data")
        .is_none());
    assert!(broken == files(&a.store));
    fs::rename(
        reference(text(&own["data"]["device"])),
        tmp.0.join("target"),
    )
    .unwrap();
    assert!(a.run(&read, 1).get("data").is_none());
}

// Native IDs don't normally reach the frame limit. Publish a synthetic
// boundary fixture through Core, then query the same store through both clients.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn long_page() {
    let tmp = Temp(rpc_temp());
    let (m, s, p, sync) = Machine::new(&tmp.0.join("reader"));
    drop(s);
    let dir = m.home.join(".macaron");
    let d = Device::open(
        macaron_adapters::PLATFORM
            .open(dir.join("identity"))
            .unwrap(),
    )
    .unwrap();
    let policy =
        macaron_runtime::sync::sources::Policy::load(macaron_adapters::PLATFORM, &dir).unwrap();
    let branch = tmp.0.join("branch");
    private_dir(&branch);
    let mut local = macaron_adapters::PLATFORM.open(&branch).unwrap();
    let names = ["a", "b", "c"].map(|prefix| format!("{prefix}{}", "z".repeat(30065)));
    let huge = "h".repeat(40100);
    let grouped = "g".repeat(39998);
    for n in 0..16 {
        let mut ids = if n == 0 {
            vec![names[0].as_str(), &names[1], &names[2], huge.as_str()]
        } else {
            vec!["filler"]
        };
        ids.push(&grouped);
        let sample = Project {
            metadata: json!({"id":p}),
            requested_sources: SOURCES,
            threads: ids
                .iter()
                .map(|id| {
                    let msg = if **id == grouped {
                        format!("{}qxy{} {n}", "\u{1}".repeat(48), "\u{1}".repeat(141))
                    } else if **id == huge {
                        "oversize".into()
                    } else if n == 0 {
                        "pagetest".into()
                    } else {
                        format!("other {n}")
                    };
                    let item = json!({"type":"agentMessage","id":"v","text":msg});
                    History {
                        raw_entries: None,
                        verification: Verification::BidirectionalPages,
                        archived: Some(false),
                        metadata: json!({"id":id,"projectId":p}),
                        turns: vec![json!({"id":"t","status":"completed","items":[item]})],
                        entries: vec![vec![json!({"turnId":"t","item":item})]],
                    }
                })
                .collect(),
        };
        let request = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: d.source().id(),
                sync_id: &sync,
                native_project: text(&p),
                threads: &ids,
            },
            device: &d,
            destination: "synthetic",
            comparison_key: &[17; 32],
            snapshot: Uuid::new_v4(),
            expected: (n > 0).then_some(n),
        };
        assert!(
            backup::publish(
                macaron_adapters::PLATFORM,
                &mut local,
                request,
                &sample,
                &mut Empty,
                |_| false,
                |_| Decision::Confirm
            )
            .unwrap()
            .changed
        );
    }
    drop(local);
    for (file, data) in files(&branch) {
        let path = m.store.join(file.file_name().unwrap());
        if !path.exists() {
            fs::write(&path, data).unwrap();
            mode(&path, 0o600)
        }
    }
    let ids = [sync];
    let mut both = wire(&m, &m.store, &ids, false);
    let q = both.call("Consent", json!({}));
    assert_eq!(
        both.call(
            "Consent",
            json!({"confirmation":q["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    both.finish();
    let mut w = wire(&m, &m.store, &ids, true);
    let mut cli = Value::Null;
    let mut rpc = Value::Null;
    let mut seen = vec![];
    for i in 0..3 {
        let mut cmd = vec!["thread", "search", "pagetest", "--limit", "2"];
        if let Some(token) = cli.as_str() {
            cmd.extend(["--cursor", token]);
        }
        let r = m.run(&cmd, 0);
        let mut page = w.call(
            "thread/search",
            json!({"searchTerm":"pagetest","limit":2,"cursor":rpc}),
        );
        assert!(r.to_string().len() < 65000 && page.to_string().len() < 65000);
        assert_eq!(r["data"]["items"], page["data"]["items"]);
        assert_eq!(page["data"]["coverage"].as_array().unwrap().len(), 16);
        cli = r["data"]["nextCursor"].clone();
        rpc = page["data"]["nextCursor"].clone();
        let hits = page["data"]["items"].as_array_mut().unwrap();
        seen.extend(hits.iter().map(|h| text(&h["threadId"]).to_string()));
        if i == 0 {
            assert_eq!(hits.len(), 1);
            hits.push(hits[0].clone());
            let full = page.to_string().len();
            page["data"]["nextCursor"] = json!(text(&rpc).split_once(':').unwrap().0);
            let short = page.to_string().len();
            assert!(full >= 65000 && short < 65000, "{full} {short}");
        }
        assert_eq!(cli.is_null(), rpc.is_null());
        if cli.is_null() {
            break;
        }
    }
    assert!(seen == names && rpc.is_null());
    // Fill the request independently of the matching IDs and response size.
    let width = ids[0].len() + 3;
    let wide = |size: usize| json!({"searchTerm":"pagetest","limit":2,"projectIds":vec![&ids[0];size/width]});
    let rejected = w.call("thread/search", wide(64800));
    assert_eq!(rejected["success"], false);
    assert!(text(&rejected["error"]).contains("续页") && rejected.get("data").is_none());
    let mut args = wide(63700);
    let mut read = Vec::new();
    for _ in 0..3 {
        let r = w.call("thread/search", args.clone());
        read.extend(
            r["data"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| text(&i["threadId"]).to_owned()),
        );
        args["cursor"] = r["data"]["nextCursor"].clone();
        if args["cursor"].is_null() {
            break;
        }
    }
    assert!(read == names && args["cursor"].is_null());
    let too_big = m.run(&["thread", "search", "qxy"], 1);
    assert!(too_big.get("data").is_none() && text(&too_big["error"]).contains("缩小范围"));
    assert_eq!(
        w.call("thread/search", json!({"searchTerm":"qxy"})),
        json!({"success":false,"error":too_big["error"]})
    );
    let gap = m.run(&["thread", "search", "oversize"], 1);
    let failed = w.call("thread/search", json!({"searchTerm":"oversize"}));
    assert_eq!(gap["data"], failed["data"]);
    assert_eq!(failed["data"]["gaps"][0]["reason"], "locatorTooLarge");
    assert_eq!(failed["success"], false);
    assert!(failed["error"].is_string() && !failed.to_string().contains(&huge));
    w.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn both_devices() {
    let tmp = Temp(rpc_temp());
    let (a, s, p, x) = Machine::new(&tmp.0.join("a"));
    drop(s);
    let (b, s, q, _) = Machine::new(&tmp.0.join("b"));
    drop(s);
    let device = |m: &Machine| {
        Device::open(
            macaron_adapters::PLATFORM
                .open(m.home.join(".macaron/identity"))
                .unwrap(),
        )
        .unwrap()
    };
    let da = device(&a);
    let db = device(&b);
    let own = da.source().id().to_string();
    let peer = db.source().id().to_string();
    let policy = macaron_runtime::sync::sources::Policy::load(
        macaron_adapters::PLATFORM,
        &a.home.join(".macaron"),
    )
    .unwrap();
    let one="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let two="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGP49R8AAvYB+iHKH5cAAAAASUVORK5CYII=";
    let publish = |d: &Device, native: &Value, root: &Path, prior, word: &str, png: &str| {
        let branch = tmp.0.join(d.source().id().to_string());
        if !branch.exists() {
            private_dir(&branch)
        }
        let ids = ["a", "b"];
        let sample=Project{metadata:json!({"id":native,"roots":[root]}), requested_sources:SOURCES,threads:ids.iter().map(|id|{
 let item=json!({"type":"userMessage","id":"u","content":[{"type":"text","text":word},{"type":"image","url":format!("data:image/png;base64,{png}")}]});
 History{raw_entries:None,verification:Verification::BidirectionalPages,archived:Some(false),metadata:json!({"id":id,"projectId":native,"cwd":root}),turns:vec![json!({"id":"t","status":"completed","items":[item]})],entries:vec![vec![json!({"turnId":"t","item":item})]]}
 }).collect()};
        let req = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: d.source().id(),
                sync_id: &x,
                native_project: text(native),
                threads: &ids,
            },
            device: d,
            destination: "synthetic",
            comparison_key: &[if native == &p { 17 } else { 19 }; 32],
            snapshot: Uuid::new_v4(),
            expected: prior,
        };
        let snap = backup::publish(
            macaron_adapters::PLATFORM,
            &mut macaron_adapters::PLATFORM.open(&branch).unwrap(),
            req,
            &sample,
            &mut Empty,
            |_| true,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap()
        .snapshot;
        for (file, data) in files(&branch) {
            let path = a.store.join(file.file_name().unwrap());
            if !path.exists()
                || path
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with("ref-")
            {
                fs::write(&path, data).unwrap();
                mode(&path, 0o600)
            }
        }
        snap
    };
    let remote = publish(&db, &q, &b.root, None, "duo same", one);
    let fork = publish(&db, &q, &b.root, Some(1), "duo fork", two);
    a.confirm(&["setup", "--authorize-device", &peer], "save");
    a.confirm(
        &["backup", "--project", &x, "--offline-read", "grant"],
        "grant",
    );
    consent(&a, &a.store, &x, &peer);
    let mut w = wire(&a, &a.store, std::slice::from_ref(&x), true);
    let all = ["thread", "search", "duo", "--limit", "1"];
    let params = json!({"searchTerm":"duo","limit":1});
    let incomplete = |w: &mut Wire| {
        for explicit in [false, true] {
            let mut cmd = all.to_vec();
            let mut args = params.clone();
            if explicit {
                cmd.extend(["--from", &own, "--from", &peer]);
                args["sourceDeviceIds"] = json!([own, peer]);
            }
            let plain = a.command(binary()).args(&cmd).output().unwrap();
            assert_eq!(plain.status.code(), Some(1));
            assert!(
                plain.stdout.is_empty()
                    && String::from_utf8(plain.stderr).unwrap().contains("不完整")
            );
            let cli = a.run(&cmd, 1);
            let rpc = w.call("thread/search", args);
            assert!(text(&cli["error"]).contains("不完整"));
            assert_eq!(rpc, json!({"success":false,"error":cli["error"]}));
            assert!(cli.get("data").is_none());
        }
        let only = a.run(&[&all[..], &["--from", &peer]].concat(), 0);
        let r = w.call(
            "thread/search",
            json!({"searchTerm":"duo","limit":1,"sourceDeviceIds":[peer]}),
        );
        assert_eq!(only["data"]["items"], r["data"]["items"]);
        assert_eq!(
            r["data"]["items"][0]["versions"].as_array().unwrap().len(),
            2
        );
        assert_eq!(
            a.run(&["thread", "read", "a", "--snapshot", &remote], 0)["data"]["threadId"],
            "a"
        );
    };
    incomplete(&mut w);
    let local = publish(&da, &p, &a.root, None, "duo same", one);
    let page = a.run(&all, 0);
    let other = w.call("thread/search", params.clone());
    assert_eq!(page["data"]["items"], other["data"]["items"]);
    let versions = page["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    let digest = |png: &str| {
        json!(ObjectRef::seal(
            &base64::Engine::decode(&base64::engine::general_purpose::STANDARD, png).unwrap()
        ))
        .to_string()
    };
    for (snap, source, word, png, wrong, count) in [
        (&local, &own, "duo same", one, two, 2),
        (&remote, &peer, "duo same", one, two, 2),
        (&fork, &peer, "duo fork", two, one, 1),
    ] {
        let v = versions
            .iter()
            .find(|v| text(&v["snippet"]).contains(word))
            .unwrap();
        let locations = v["locations"].as_array().unwrap();
        assert_eq!(locations.len(), count);
        assert!(locations.contains(&json!({"snapshotId":snap,"source":source,"projectId":x})));
        let r = a.run(&["thread", "items", "a", "t", "--snapshot", snap], 0);
        let item = &r["data"]["items"][0];
        assert!(text(&item["content"]).contains(word));
        let assets = item["assets"].to_string();
        assert!(assets.contains(&digest(png)) && !assets.contains(&digest(wrong)));
    }
    let reference = files(&a.store)
        .into_iter()
        .find(|(path, data)| {
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("ref-")
                && String::from_utf8_lossy(data).contains(&own)
        })
        .unwrap()
        .0;
    let moved = tmp.0.join("unavailable");
    fs::rename(&reference, &moved).unwrap();
    incomplete(&mut w);
    fs::rename(&moved, &reference).unwrap();
    assert_eq!(a.run(&all, 0), page);
    a.confirm(&["setup", "--revoke-device", &peer], "save");
    assert!(a
        .run(
            &[&all[..], &["--cursor", text(&page["data"]["nextCursor"])]].concat(),
            1
        )
        .get("data")
        .is_none());
    assert_eq!(
        w.call(
            "thread/search",
            json!({"searchTerm":"duo","limit":1,"cursor":other["data"]["nextCursor"]})
        ),
        false
    );
    let now = a.run(&all, 0);
    let r = w.call("thread/search", params);
    assert_eq!(now["data"]["items"], r["data"]["items"]);
    for result in [now, r] {
        let rows = result["data"]["items"][0]["versions"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0]["locations"],
            json!([{"snapshotId":local,"source":own,"projectId":x}])
        );
        assert_eq!(result["data"]["coverage"].as_array().unwrap().len(), 1);
        for denied in [&peer, &remote, &fork, "duo fork"] {
            assert!(!result.to_string().contains(denied))
        }
    }
    assert!(a
        .run(&["thread", "items", "a", "t", "--snapshot", &fork], 1)
        .get("data")
        .is_none());
    w.finish();
    let (c, host, _, _) = Machine::new(&tmp.0.join("c"));
    drop(host);
    let dc = device(&c);
    assert_eq!(dc.source().name(), db.source().name());
    let cid = dc.source().id().to_string();
    assert_ne!(cid, peer);
    let third = publish(&dc, &q, &b.root, None, "duo third", one);
    a.confirm(&["setup", "--authorize-device", &cid], "save");
    let read = ["thread", "read", "a", "--snapshot", &third];
    assert!(a.run(&read, 1).get("data").is_none());
    consent(&a, &a.store, &x, &cid);
    a.confirm(&["setup", "--authorize-device", &peer], "save");
    assert!(a
        .run(&["thread", "read", "a", "--snapshot", &fork], 1)
        .get("data")
        .is_none());
    consent(&a, &a.store, &x, &peer);
    assert_eq!(
        a.run(&["thread", "read", "a", "--snapshot", &fork], 0)["data"]["threadId"],
        "a"
    );
    a.confirm(&["setup", "--revoke-device", &peer], "save");
    assert_eq!(a.run(&read, 0)["data"]["threadId"], "a");
    a.confirm(&["setup", "--authorize-device", &peer], "save");
    assert_eq!(a.run(&read, 0)["data"]["threadId"], "a");
    let mut rpc = wire(&a, &a.store, std::slice::from_ref(&x), false);
    assert_eq!(rpc.call("Threads", json!({"snapshot":fork})), false);
    assert_eq!(
        rpc.call("Threads", json!({"snapshot":third}))["data"]["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    rpc.finish()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn oversized_consent() {
    use macaron_runtime::storage::ObjectStore;
    let tmp = Temp(rpc_temp());
    let (m, s, _, sync) = Machine::new(&tmp.0.join("reader"));
    drop(s);
    let dir = m.home.join(".macaron");
    let policy =
        macaron_runtime::sync::sources::Policy::load(macaron_adapters::PLATFORM, &dir).unwrap();
    let hash = ObjectRef::seal(policy.dataset().as_bytes())
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat();
    let mut store = macaron_adapters::PLATFORM.open(&m.store).unwrap();
    let key = ObjectRef::seal(b"fixture").key();
    store.put(&key, b"fixture").unwrap();
    let mut changes = macaron_runtime::sync::sources::Changes::default();
    for _ in 0..1800 {
        let id = Uuid::new_v4();
        store
            .compare_exchange(&format!("device:{id}:{hash}"), None, &key)
            .unwrap();
        changes.authorize.insert(id);
    }
    drop(store);
    let q = macaron_runtime::sync::sources::manage(
        macaron_adapters::PLATFORM,
        &dir,
        None,
        &changes,
        false,
        None,
    )
    .unwrap();
    let id = text(&q["confirmations"][0]["id"]);
    macaron_runtime::sync::sources::manage(
        macaron_adapters::PLATFORM,
        &dir,
        None,
        &changes,
        false,
        Some((id, "save")),
    )
    .unwrap();
    let ids = changes
        .authorize
        .iter()
        .map(|id| id.simple().to_string())
        .collect::<Vec<_>>();
    let mut first = wire(&m, &m.store, std::slice::from_ref(&sync), false);
    let mut second = wire(&m, &m.store, &[sync], false);
    let old = first.call("Consent", json!({}));
    let fail = second.call("Consent", json!({"sourceDeviceIds":ids}));
    assert_eq!(
        fail,
        json!({"success":false,"error":"确认响应超出帧限制，请缩小来源范围。"})
    );
    assert_eq!(
        first.call(
            "Consent",
            json!({"confirmation":old["confirmations"][0]["id"],"choice":"grant"})
        )["data"]["offlineRead"],
        "granted"
    );
    assert!(
        second.call("Consent", json!({"sourceDeviceIds":[ids[0]]}))["confirmations"][0]["id"]
            .is_string()
    );
    first.finish();
    second.finish();
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn capture_gap() {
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
