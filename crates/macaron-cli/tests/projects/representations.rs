use super::*;
impl Machine {
    pub(super) fn host_threads(&self) -> std::collections::BTreeSet<(bool, String)> {
        let mut host = self.start();
        let mut threads = std::collections::BTreeSet::new();
        for archived in [false, true] {
            let page = rpc(
                &mut host,
                1 + u64::from(archived),
                "thread/list",
                json!({"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
            );
            assert!(page["nextCursor"].is_null());
            for row in page["data"].as_array().unwrap() {
                assert!(threads.insert((archived, text(&row["id"]).to_owned())));
            }
        }
        threads
    }
    pub(super) fn verify_handoff(&self, done: &Value) {
        let target = &done["data"]["targetThreadId"];
        let operation = text(&done["data"]["operationId"]);
        let path = self
            .home
            .join(".macaron")
            .join(format!("restore-{operation}"));
        let read = |p: &Path| serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap();
        let intent = read(&path);
        assert_eq!(intent["v"], 2);
        Uuid::parse_str(text(&intent["key"])).unwrap();
        assert!(read(&path.with_extension("created")) == *target);
        let receipt = read(&path.with_extension("ready"));
        assert!(receipt == json!([intent, target]));
        let payload = ObjectRef::seal(receipt.to_string().as_bytes())
            .sha256
            .map(|b| format!("{b:02x}"))
            .concat();
        assert!(read(&path.with_extension("handed")) == payload);
        let mut server = self.start();
        let links = rpc(
            &mut server,
            1,
            "thread/attachment/list",
            json!({"threadId":target}),
        );
        assert!(links["nextCursor"].is_null());
        assert_eq!(links["data"].as_array().unwrap().len(), 1);
        let link = &links["data"][0];
        assert!(
            link["attachmentType"] == "macaron.restore.v2"
                && link["identityKey"] == intent["key"]
                && link["payload"] == payload
        );
        let owners = rpc(
            &mut server,
            2,
            "thread/attachmentOwner/list",
            json!({"attachmentType":"macaron.restore.v2","identityKey":intent["key"]}),
        );
        assert!(owners["nextCursor"].is_null());
        assert!(owners["data"] == json!([{"threadId":target,"archived":false}]));
    }
}
// Same on macOS, Linux, Windows. Only synthetic RPC threads and temporary stores.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn representation_orders() {
    for original_first in [false, true] {
        let tmp = Temp(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("source"));
        let (b, server, target, _) = Machine::new(&tmp.0.join("dest"));
        drop(server);
        let endpoint = responder();
        let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(&mut host, 3, &id, "password=RISK_TEST_VALUE");
        let mask = &["backup", "--project", &sync][..];
        let original = &[mask, &["--redaction", "original"]].concat()[..];
        let before = files(&a.store);
        let q = a.run(original, 1);
        assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        a.run(
            &[original, &["--confirm", &answer(&q, 0, "cancel")]].concat(),
            1,
        );
        a.run(
            &[original, &["--confirm", &answer(&q, 0, "original")]].concat(),
            1,
        );
        assert!(before == files(&a.store));
        let (m, o) = if original_first {
            let o = a.confirm(original, "original");
            (a.confirm(mask, "mask"), o)
        } else {
            (a.confirm(mask, "mask"), a.confirm(original, "original"))
        };
        assert_ne!(o["data"]["snapshotId"], m["data"]["snapshotId"]);
        assert_eq!(m["results"][0]["queryOnly"], true);
        assert_eq!(o["results"][0]["originalVerified"], true);
        let before = files(&a.store);
        for _ in 0..2 {
            for (args, saved) in [(original, &o), (mask, &m)] {
                let r = a.run(args, 0);
                assert_eq!(r["data"]["published"], false);
                assert_eq!(r["data"]["snapshotId"], saved["data"]["snapshotId"]);
                assert!(files(&a.store) == before);
            }
        }
        b.configure(&a.store);
        b.confirm(
            &["project", "bind", text(&target), b.root.to_str().unwrap()],
            "bind",
        );
        let preview = [
            "restore",
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
            "--dry-run",
        ];
        let read = b.run(&preview, 1);
        assert_eq!(read["data"]["snapshotId"], o["data"]["snapshotId"]);
        assert_eq!(read["results"][0]["decision"], "risk");
        let exact = b.run(
            &[
                &preview[..],
                &["--snapshot", text(&m["data"]["snapshotId"])],
            ]
            .concat(),
            1,
        );
        assert_eq!(exact["results"][0]["decision"], "queryOnly");
        turn(&mut host, 4, &id, "SECOND");
        let stale = answer(&a.run(original, 1), 0, "original");
        turn(&mut host, 5, &id, "THIRD");
        a.run(&[original, &["--confirm", &stale]].concat(), 1);
        assert!(before == files(&a.store));
        let fresh = a.confirm(mask, "mask");
        let read = b.run(&preview, 1);
        assert_eq!(read["data"]["snapshotId"], fresh["data"]["snapshotId"]);
        assert_eq!(read["results"][0]["decision"], "queryOnly");
        assert!(b.host_threads().is_empty() && files_for_intent(&b.home).is_empty());
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn syn01_risk() {
    {
        let tmp = Temp(rpc_temp());
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("a"));
        let root = a.store.clone();

        let id = scope::add(&mut host, 10, &a.root, &p);
        turn(&mut host, 14, &id, "password=RISK_TEST_VALUE");
        drop(host);
        let args = ["sync", "--project", &sync];
        let run = |extra: &[&str], code: u8| {
            let full = [&args[..], extra].concat();
            a.run(&full, code.into())
        };
        let before = files(&root);
        let q = run(&[], 1);
        assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        let cancel = answer(&q, 0, "cancel");
        let token = answer(&q, 0, "original");
        run(&["--confirm", &cancel], 1);
        run(&["--confirm", &token], 1);
        assert!(before == files(&root));
        let q = run(&[], 1);
        let r = run(&["--confirm", &answer(&q, 0, "original")], 0);
        assert_eq!(r["results"][0]["originalVerified"], true);
        assert_eq!(r["data"]["commonVersions"][0]["verified"], true);
    }
}
