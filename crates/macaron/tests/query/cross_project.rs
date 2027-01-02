use super::*;

#[path = "cross_project/capture_gap.rs"]
mod capture_gap;
#[path = "cross_project/device_access.rs"]
mod device_access;
#[path = "cross_project/pagination.rs"]
mod pagination;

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

fn check_stale_access(
    b: &Machine,
    mut w: Wire,
    uuid: &str,
    allow: &[&str],
    [search, more, denied, located_read]: [&[&str]; 4],
    next: Value,
    params: &Value,
) {
    b.confirm(&["setup", "--revoke-device", uuid], "save");
    for cmd in [search, more, denied, located_read] {
        assert!(b.run(cmd, 1).get("data").is_none())
    }
    assert_eq!(w.call("thread/search", next.clone()), false);
    b.confirm(allow, "save");
    assert!(b.run(more, 1).get("data").is_none());
    assert_eq!(w.call("thread/search", next), false);
    assert_eq!(w.call("thread/search", params.clone()), false);
    w.finish();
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
    // Same display name as y, with no binding or permission on B.
    let (pz, z, hidden_root) = scope::bind(&a, &mut host, 30);
    scope::add(&mut host, 31, &hidden_root, &pz);
    let save = ["backup", "--project", &x, "--project", &y, "--project", &z];
    a.confirm(&save, "mask");
    let archive = |id: &str| {
        a.confirm(&["project", "archive", id], "archive")["data"]["versions"][0]["snapshot"].clone()
    };
    let old = archive(&x);
    let second = archive(&y);
    let hidden = archive(&z);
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
    // Only the unpublished local device is readable so far.
    let empty = b.run(&["project", "list", "--source", "archive"], 0);
    assert_eq!(empty["data"]["items"], json!([]));
    assert_eq!(empty["data"]["total"], 0);
    assert_eq!(empty["data"]["nextCursor"], Value::Null);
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
    let list = ["project", "list", "--from", uuid, "--limit", "1"];
    let first = b.run(&list, 0);
    private_dir(&b.home.join("archive"));
    let all = b.run(&["project", "list", "--source", "archive"], 0);
    assert_eq!(all["data"]["total"], 2);
    let cursor = text(&first["data"]["nextCursor"]);
    let project_more = [&list[..], &["--cursor", cursor]].concat();
    let last = b.run(&project_more, 0);
    let mut expected = [&x, &y];
    expected.sort();
    assert_eq!(
        all["data"]["items"],
        json!([first["data"]["items"][0], last["data"]["items"][0]])
    );
    for (page, id) in [(&first, expected[0]), (&last, expected[1])] {
        assert_eq!(page["data"]["total"], 2);
        assert_eq!(page["data"]["items"].as_array().unwrap().len(), 1);
        let item = &page["data"]["items"][0];
        assert_eq!(item["id"], *id);
        assert_eq!(item["name"], if id == &x { "fixture" } else { "Default" });
        for secret in [
            z.as_str(),
            text(&hidden),
            hidden_root.to_str().unwrap(),
            text(&pz),
        ] {
            assert!(!page.to_string().contains(secret));
        }
    }
    assert_eq!(last["data"]["nextCursor"], Value::Null);
    let pinned = b.run(&["project", "list", "--snapshot", text(&second)], 0);
    assert_eq!(pinned["data"]["total"], 1);
    assert_eq!(pinned["data"]["items"][0]["id"], y);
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
    check_stale_access(
        &b,
        w,
        uuid,
        &allow,
        [&search, &more, &denied, &located_read],
        next,
        &params,
    );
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
    assert!(b.run(&project_more, 1).get("data").is_none());
    let denied_snapshot = |id: &str| b.run(&["project", "list", "--snapshot", id], 1);
    let revoked = denied_snapshot(text(&second));
    let missing = denied_snapshot(&Uuid::new_v4().to_string());
    assert_eq!(revoked, missing);
    assert_eq!(revoked["success"], false);
    assert!(revoked.get("data").is_none());
    for secret in [
        x.as_str(),
        y.as_str(),
        z.as_str(),
        "fixture",
        "Default",
        text(&second),
        text(&p2),
        path.to_str().unwrap(),
    ] {
        assert!(!revoked.to_string().contains(secret));
    }
    let reduced = b.run(&list, 0);
    assert_eq!(reduced["data"]["total"], 1);
    assert_eq!(reduced["data"]["items"][0]["id"], x);
    assert_eq!(reduced["data"]["nextCursor"], Value::Null);
    for secret in [
        y.as_str(),
        z.as_str(),
        "Default",
        text(&second),
        text(&hidden),
    ] {
        assert!(!reduced.to_string().contains(secret));
    }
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
    pagination::verify_page_limits()
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn both_devices() {
    device_access::verify_device_isolation()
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
    capture_gap::verify_search_coverage()
}

#[path = "cross_project/model.rs"]
mod model;
