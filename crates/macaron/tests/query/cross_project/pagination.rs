use super::*;

fn check_search_pages(m: &Machine, w: &mut Wire, names: &[String]) {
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
}

pub(super) fn verify_page_limits() {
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
    check_search_pages(&m, &mut w, &names);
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
