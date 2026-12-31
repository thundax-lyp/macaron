use super::*;

pub(super) fn retry_after_publication() {
    use macaron_runtime::restore::{Replica, Restore};
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut source, project, sync) = Machine::new(&tmp.0.join("source"));
    let (b, server, _, _) = Machine::new(&tmp.0.join("target"));
    drop(server);
    let endpoint = responder();
    let start = json!({"cwd":a.root,"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}});
    let thread = rpc(&mut source, 2, "thread/start", start.clone())["thread"]["id"].clone();
    turn(&mut source, 3, &thread, "V1");
    let publish =
        || a.confirm(&["backup", "--project", &sync], "mask")["data"]["snapshotId"].clone();
    let v1 = publish();
    let args = [
        "restore",
        "--snapshot",
        text(&v1),
        "--thread",
        text(&thread),
        "--replica",
        a.store.to_str().unwrap(),
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let op = Restore {
        home: &b.home,
        host: &b.host,
        from_default: false,
        replica: Replica {
            connection: None,
            root: &a.store,
            thread: text(&thread),
            snapshot: text(&v1),
        },
        map: &[(&sync, Some(args[9]), args[10])],
    };
    let lost = std::rc::Rc::new(std::cell::Cell::new(false));
    let ask = || b.run(&args, 1);
    let q = ask();
    let pending = op
        .execute(
            macaron_adapters::PLATFORM,
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(Lost {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    method: "thread/attachment/add",
                    before: true,
                    drop_id: None,
                    observed: lost.clone(),
                })
                .ok()
            },
        )
        .unwrap();
    assert!(lost.get() && pending["data"]["frozen"] == true);
    let state = || files_for_intent(&b.home);
    let initial = state();
    let created = initial
        .keys()
        .find(|p| p.extension().is_some_and(|e| e == "created"))
        .unwrap();
    let id: Value = serde_json::from_slice(&initial[created]).unwrap();
    let stale = answer(&ask(), 0, "restore");
    turn(&mut source, 4, &thread, "V2");
    let v2 = publish();
    assert_ne!(v1, v2);
    let archive = files(&a.store);
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert_eq!(state(), initial);
    let links = || {
        rpc(
            &mut b.start(),
            1,
            "thread/attachment/list",
            json!({"threadId":id}),
        )["data"]
            .clone()
    };
    assert_eq!(links(), json!([]));
    let fresh = ask();
    assert_eq!(fresh["confirmations"][0]["subject"], "restore");
    assert_ne!(answer(&fresh, 0, "restore"), stale);
    let retry = |q: &Value, readonly: bool| {
        op.execute(
            macaron_adapters::PLATFORM,
            &[(text(&q["confirmations"][0]["id"]), "restore")],
            false,
            || {
                Client::connect_restore(RetryGuard {
                    host: StdioServer::spawn(&b.program, &b.host).ok()?,
                    readonly,
                })
                .ok()
            },
        )
        .unwrap()
    };
    // A new marker after injection must not admit an unfinished writer.
    let marker = b.root.join(".git");
    private_dir(&marker);
    let cfg = || fs::read(b.host.join("config.toml")).unwrap();
    let trust = || {
        rpc(
            &mut b.start(),
            2,
            "config/read",
            json!({"cwd":b.root,"includeLayers":false}),
        )["config"]["projects"]
            .clone()
    };
    let before = cfg();
    let projects = trust();
    let blocked = retry(&fresh, true);
    assert_eq!(blocked["data"]["frozen"], true);
    assert!(text(&blocked["error"]).contains("原生项目信任"));
    assert_eq!(links(), json!([]));
    assert!(state() == initial && files(&a.store) == archive);
    assert!(cfg() == before && trust() == projects);
    let prior = rpc(
        &mut b.start(),
        2,
        "thread/read",
        json!({"threadId":id,"includeTurns":true}),
    );
    assert_eq!(prior["thread"]["id"], id);
    assert_eq!(prior["thread"]["turns"], json!([]));
    fs::remove_dir(marker).unwrap();
    let done = retry(&fresh, false);
    assert_eq!(done["data"]["targetThreadId"], id);
    assert_eq!(done["data"]["reused"], true);
    assert!(files(&a.store) == archive);
    let linked = links();
    assert_eq!(linked.as_array().unwrap().len(), 1);
    let owners = rpc(
        &mut b.start(),
        1,
        "thread/attachmentOwner/list",
        json!({"identityKey":linked[0]["identityKey"],"attachmentType":linked[0]["attachmentType"]}),
    );
    assert_eq!(owners["data"], json!([{"threadId":id,"archived":false}]));
    let handed = state();
    assert_eq!(handed.len(), initial.len() + 1);
    turn(&mut source, 5, &thread, "V3");
    let v3 = publish();
    assert_ne!(v3, v2);
    let reused = retry(&ask(), true);
    assert_eq!(reused["data"]["targetThreadId"], id);
    assert_eq!(b.confirm(&args, "restore")["data"]["targetThreadId"], id);
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);

    let other = rpc(&mut source, 6, "thread/start", start)["thread"]["id"].clone();
    turn(&mut source, 7, &other, "remaining");
    let v4 = publish();
    assert_ne!(v4, v3);
    let previous = ask();
    rpc(
        &mut source,
        8,
        "thread/metadata/update",
        json!({"threadId":thread,"projectId":""}),
    );
    // The CLI correctly refuses to publish inferred deletion. Exercise an
    // incoming catalog that actually omits this member via the Local adapter.
    let refused = a.run(&["backup", "--project", &sync], 1);
    assert!(text(&refused["error"]).contains("本机枚举缺少已保存会话"));
    assert_eq!(ask()["confirmations"], previous["confirmations"]);
    append_without_member(
        &a.store,
        &previous["data"],
        text(&project),
        text(&thread),
        text(&other),
    );
    let stale = answer(&previous, 0, "restore");
    b.run(&[&args[..], &["--confirm", &stale]].concat(), 1);
    assert!(ask()["confirmations"].is_null());
    assert_eq!(state(), handed);
    assert_eq!(links(), linked);
    assert_eq!(
        rpc(
            &mut b.start(),
            1,
            "thread/read",
            json!({"threadId":id,"includeTurns":true})
        )["thread"]["turns"],
        json!([])
    );
}

fn append_without_member(root: &Path, preview: &Value, project: &str, removed: &str, other: &str) {
    use macaron_runtime::{repository::Scope, storage::ObjectStore};
    let mut store = macaron_adapters::PLATFORM.open(root).unwrap();
    let scope = Scope {
        dataset: text(&preview["dataset"]),
        device: Uuid::parse_str(text(&preview["sourceDevice"])).unwrap(),
        sync_id: text(&preview["projectId"]),
        native_project: project,
        threads: &[other],
    };
    let name = format!(
        "device:{}:{}",
        scope.device,
        ObjectRef::seal(scope.dataset.as_bytes())
            .sha256
            .map(|x| format!("{x:02x}"))
            .concat()
    );
    let head = store.read_ref(&name).unwrap();
    let mut catalog: Value = serde_json::from_slice(&store.get(&head.object).unwrap()).unwrap();
    let mut version = macaron_runtime::repository::versions(&store, &scope)
        .unwrap()
        .pop()
        .unwrap();
    let mut manifest: Value =
        serde_json::from_slice(&store.get(&version.manifest.key()).unwrap()).unwrap();
    let members = manifest["members"].as_array_mut().unwrap();
    assert_eq!(members.len(), 2);
    members.retain(|m| m["thread"] != removed);
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["thread"], other);
    version.snapshot = Uuid::new_v4().to_string();
    manifest["snapshot"] = json!(version.snapshot);
    let mut put = |v: Value| {
        let raw = serde_json::to_vec(&v).unwrap();
        let object = ObjectRef::seal(&raw);
        store.put(&object.key(), &raw).unwrap();
        object
    };
    version.manifest = put(manifest);
    catalog["versions"]
        .as_array_mut()
        .unwrap()
        .push(json!(version));
    let next = put(catalog);
    store
        .compare_exchange(&name, Some(head.version), &next.key())
        .unwrap();
    assert_eq!(
        macaron_runtime::repository::skipped(&store, &scope, &version).unwrap(),
        0
    );
}
