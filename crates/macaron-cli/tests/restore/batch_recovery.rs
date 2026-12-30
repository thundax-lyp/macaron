use super::*;
// Identical expectations on macOS, Linux and Windows.
#[test]
#[ignore = "requires official Codex 0.180.0"]
fn default_batch_replay() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut host, project, sync) = Machine::new(&tmp.0.join("publisher"));
    let repo = a.store.clone();
    let free = scope::add(&mut host, 10, &a.root, &Value::Null);
    scope::add(&mut host, 12, &a.root, &project);
    drop(host);
    let backup = ["backup"];
    let token = answer(&a.run(&backup, 1), 0, "mask");
    let apply = [&backup[..], &["--confirm", &token]].concat();
    let saved = a.run(&apply, 0);
    assert!(saved["data"].get("encrypted").is_none());
    assert_eq!(saved["results"].as_array().unwrap().len(), 2);
    let before = files(&repo);
    scope::lost_receipt(&a, &repo, &saved, || a.run(&apply, 0));
    let retry = a.run(&apply, 0);
    assert_eq!(retry["data"]["changed"], false);
    assert_eq!(
        text(&retry["data"]["batchId"]),
        text(&saved["data"]["batchId"])
    );
    let (b, server, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(server);
    b.configure(&repo);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let map = format!("default={}", b.root.display());
    let args = ["restore", "--project", "default", "--map", &map];
    let q = b.run(&args, 1);
    let permit = answer(&q, 0, "restore");
    let apply = [&args[..], &["--confirm", &permit]].concat();
    assert!(b.host_threads().is_empty());
    let restored = b.run(&apply, 0);
    assert_eq!(restored["results"][0]["threadId"], free);
    assert_eq!(restored["results"][0]["association"], "verified");
    let id = &restored["results"][0]["targetThreadId"];
    let read = rpc(
        &mut b.start(),
        6,
        "thread/read",
        json!({"threadId":id,"includeTurns":false}),
    );
    assert_eq!(read["thread"]["projectId"], target);
    let prior = files_for_intent(&b.home);
    let again = answer(&b.run(&args, 1), 0, "restore");
    let retry = b.run(&[&args[..], &["--confirm", &again]].concat(), 0);
    assert_eq!(retry["results"][0]["targetThreadId"], *id);
    assert_eq!(retry["results"][0]["reused"], true);
    assert!(prior == files_for_intent(&b.home));
    assert!(files(&repo) == before);
    assert!(saved["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["projectId"] == sync));
}

#[test]
#[ignore = "set LA03_CODEX to Codex 0.180.0"]
fn project_plan_replay() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut host, project, sync) = Machine::new(&tmp.0.join("publisher"));
    let repo = a.store.clone();
    let endpoint = responder();
    let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut host, 3, &id, "PROJECT_RST");
    drop(host);
    let backup = ["backup", "--project", &sync];
    let yes = answer(&a.run(&backup, 1), 0, "mask");
    let saved = a.run(&[&backup[..], &["--confirm", &yes]].concat(), 0);
    let (b, server, target, _) = Machine::new(&tmp.0.join("destination"));
    drop(server);
    b.configure(&repo);
    b.confirm(
        &["project", "bind", text(&target), b.root.to_str().unwrap()],
        "bind",
    );
    let before = files(&repo);
    let args = [
        "restore",
        "--map",
        &sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    let q = b.run(&args, 1);
    assert_eq!(q["data"]["snapshotId"], saved["data"]["snapshotId"]);
    assert_eq!(q["results"][0]["decision"], "prepare");
    let permit = answer(&q, 0, "restore");
    let confirm = ["--confirm", &permit];
    let apply = [&args[..], &confirm].concat();
    assert!(files_for_intent(&b.home).is_empty());
    assert!(b.host_threads().is_empty());
    assert!(before == files(&repo));
    let done = b.run(&apply, 0);
    let item = &done["results"][0];
    assert_eq!(item["threadId"], id);
    assert_eq!(item["association"], "verified");
    assert_eq!(item["prepared"], true);
    let verify = || {
        b.verify_handoff(&json!({"data":{"operationId":item["preview"]["operationId"],"targetThreadId":item["targetThreadId"]}}))
    };
    verify();
    let after = files_for_intent(&b.home);
    let again = answer(&b.run(&args, 1), 0, "restore");
    assert!(files_for_intent(&b.home) == after);
    let retry = b.run(&[&args[..], &["--confirm", &again]].concat(), 0);
    assert_eq!(retry["results"][0]["reused"], true);
    assert_eq!(
        retry["results"][0]["targetThreadId"],
        item["targetThreadId"]
    );
    verify();
    let check = rpc(
        &mut b.start(),
        6,
        "thread/read",
        json!({"threadId":item["targetThreadId"],"includeTurns":false}),
    );
    assert_eq!(check["thread"]["projectId"], target);
    assert!(before == files(&repo));
}
