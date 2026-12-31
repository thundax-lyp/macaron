use super::*;
pub(crate) fn verify_restore(
    (a, sync, id): (&Machine, &str, &Value),
    (b, dest): (&Machine, &Value),
    snap: &str,
    i: usize,
    run: impl Fn(&[&str], i32) -> Value,
    confirm: impl Fn(&[&str], &str) -> Value,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let service = observed_fixture(false, Some(tx));
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {service:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
    let args = [
        "restore",
        "--snapshot",
        snap,
        "--thread",
        text(id),
        "--map",
        sync,
        a.root.to_str().unwrap(),
        b.root.to_str().unwrap(),
    ];
    run(&args[..5], 1);
    let q = run(&args, 1);
    assert_eq!(q["data"]["messages"], (i + 1) * 2);
    let ticket = answer(&q, 0, "restore");
    b.budget_gate(|| run(&[&args[..], &["--confirm", &ticket]].concat(), 1));
    let done = confirm(&args, "restore");
    let retry = b.without_budget(|| confirm(&args, "restore"));
    assert_eq!(
        retry["data"]["targetThreadId"],
        done["data"]["targetThreadId"]
    );
    assert_eq!(retry["data"]["reused"], true);
    let target = &done["data"]["targetThreadId"];
    assert!(target.is_string() && target != id);
    let mut host = b.start();
    let nested = b.root.join("nested");
    let r = rpc(
        &mut host,
        10,
        "thread/read",
        json!({"threadId":target,"includeTurns":true}),
    );
    assert_eq!(r["thread"]["projectId"], *dest);
    assert_eq!(r["thread"]["turns"], json!([]));
    rpc(
        &mut host,
        11,
        "thread/resume",
        json!({"threadId":target,"projectId":dest,"cwd":nested,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":service,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
    );
    turn(&mut host, 12, target, "NEW_RST");
    let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    let texts: Vec<_> = request["input"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["content"][0]["text"].as_str())
        .filter(|t| matches!(*t, "FIRST_RST" | "SECOND_RST" | "NEW_RST" | "LA05_CANARY"))
        .collect();
    let mut expected = vec!["FIRST_RST", "LA05_CANARY"];
    if i == 1 {
        expected.extend(["SECOND_RST", "LA05_CANARY"])
    }
    expected.push("NEW_RST");
    assert_eq!(texts, expected);
}
