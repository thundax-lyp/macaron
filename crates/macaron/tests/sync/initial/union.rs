use super::*;

pub(super) fn union_sample(images: bool, masked_project: bool) {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let raw = STANDARD.decode(png).unwrap();
    let tmp = Temp(rpc_temp());
    let (a, mut ha, pa, sa) = Machine::new(&tmp.0.join("a"));
    let (b, mut hb, pb, _) = Machine::new(&tmp.0.join("b"));
    let image = a.root.join("allowed.png");
    let another = a.root.join("another.png");
    let second="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGPY8h8AAmoBtHh2bkwAAAAASUVORK5CYII=";
    let other_bytes = STANDARD.decode(second).unwrap();
    let mut expected = vec![];
    for (i, (m, h, p)) in [(&a, &mut ha, &pa), (&b, &mut hb, &pb)]
        .into_iter()
        .enumerate()
    {
        for j in [0, 2] {
            let id = scope::add(h, 10 + j * 10, &m.root, p);
            if images && i == 0 && j == 0 {
                fs::write(&image, &raw).unwrap();
                mode(&image, 0o600);
                fs::write(&another, &other_bytes).unwrap();
                mode(&another, 0o600);
                rpc(
                    h,
                    14,
                    "turn/start",
                    json!({"threadId":id,"input":[{"type":"text","text":"T1"},{"type":"localImage","path":image},{"type":"localImage","path":another}]}),
                );
                wait_turn(h, &id);
            } else {
                turn(h, 14 + j * 10, &id, &format!("T{}", i + 1 + j as usize));
            }
            let history = rpc(
                h,
                15 + j * 10,
                "thread/read",
                json!({"threadId":id,"includeTurns":true}),
            );
            expected.push((id, history["thread"]["turns"].clone()));
        }
    }
    drop(hb);
    if masked_project {
        rpc(
            &mut ha,
            60,
            "project/update",
            json!({"projectId":pa,"name":"password=RISK_TEST_VALUE"}),
        );
        a.confirm(
            &["backup", "--project", &sa, "--redaction", "original"],
            "original",
        );
        a.confirm(&["backup", "--project", &sa], "mask");
        assert!(files(&a.store)
            .values()
            .any(
                |bytes| serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["publication"]
                    == "mask"
                    && v["members"].as_array().is_some_and(
                        |rows| rows.len() == 2 && rows.iter().all(|m| m["original"].is_null())
                    ))
            ));
    } else if images {
        a.confirm(
            &[
                "backup",
                "--project",
                &sa,
                "--redaction",
                "original",
                "--allow-image",
                image.to_str().unwrap(),
                "--allow-image",
                another.to_str().unwrap(),
            ],
            "original",
        );
        fs::remove_file(&image).unwrap();
        fs::remove_file(&another).unwrap();
    } else {
        a.confirm(&["sync", "--project", &sa], "original");
    }
    let sb = join(&b, &a.store, &pb);
    let (c, _, _) = publish(&tmp.0.join("c"), Some(&a.store));
    let members = |m: &Machine| {
        let mut all = m.host_threads();
        let mut count = 0;
        for entry in fs::read_dir(config(m)).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "created") {
                count += 1;
                all.insert((
                    false,
                    serde_json::from_slice(&fs::read(path).unwrap()).unwrap(),
                ));
            }
        }
        assert_eq!(count, 2);
        all
    };
    let mut endpoints = vec![];
    for (m, other, s) in [(&b, &a, &sb), (&a, &b, &sa)] {
        m.confirm(
            &["setup", "--authorize-device", text(&list(other)["device"])],
            "save",
        );
        m.confirm(&["init", "--project", s], "initialize");
        let cmd = ["sync", "--project", s];
        if images && std::ptr::eq(m, &a) {
            let before = files(&a.store);
            let blob = before.iter().find(|(_, v)| **v == other_bytes).unwrap().0;
            let base = files(&config(m).join("identity"));
            let permit = answer(&m.run(&cmd, 1), 0, "restore");
            let attempt = [&cmd[..], &["--confirm", &permit]].concat();
            let previous = m.run(&["status", "--offline", "--limit", "1"], 0);
            for corrupt in [true, false] {
                if corrupt {
                    fs::write(blob, b"broken").unwrap();
                } else {
                    fs::remove_file(blob).unwrap();
                }
                let damaged = files(&a.store);
                let refusal = m.run(&attempt, 1);
                assert!(refusal["error"].is_string());
                assert_eq!(refusal["data"]["reason"], "mediaReview");
                let stale = m.run(&["status", "--offline", "--limit", "1"], 0);
                assert_eq!(stale["data"]["remoteStatus"], "stale");
                for field in [
                    "observationId",
                    "remoteObservedAt",
                    "remoteVersion",
                    "remoteScope",
                    "threads",
                    "members",
                ] {
                    assert!(!previous["data"][field].is_null(), "{field}");
                    assert_eq!(stale["data"][field], previous["data"][field]);
                }
                assert_eq!(refusal["data"]["paused"], json!([expected[0].0]));
                assert_eq!(
                    refusal["data"]["mediaIssues"],
                    json!([{"thread":expected[0].0,"slots":[1]}])
                );
                assert!(damaged == files(&a.store));
                fs::write(blob, &other_bytes).unwrap();
                mode(blob, 0o600);
            }
            assert!(before == files(&a.store) && base == files(&config(m).join("identity")));
            let device = list(other)["device"].clone();
            m.confirm(&["setup", "--revoke-device", text(&device)], "save");
            let base = files(&config(m).join("identity"));
            m.run(&attempt, 1);
            assert!(before == files(&a.store) && base == files(&config(m).join("identity")));
            assert!(!fs::read_dir(config(m))
                .unwrap()
                .flatten()
                .any(|e| e.path().extension().is_some_and(|s| s == "created")));
            m.confirm(&["setup", "--authorize-device", text(&device)], "save");
            m.confirm(&["init", "--project", s], "initialize");
        }
        let permit = answer(&m.run(&cmd, 1), 0, "restore");
        m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
        if images && std::ptr::eq(m, &a) {
            let permit = answer(&m.run(&cmd, 1), 0, "original");
            let stable = files(&a.store);
            let blob = stable.iter().find(|(_, v)| **v == raw).unwrap().0;
            let base = files(&config(m).join("identity"));
            fs::write(blob, b"corrupt").unwrap();
            let damaged = files(&a.store);
            let refusal = m.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
            assert_eq!(refusal["data"]["reason"], "mediaReview");
            assert_eq!(
                refusal["data"]["mediaIssues"],
                json!([{"thread":expected[0].0,"slots":[0]}])
            );
            assert!(files(&a.store) == damaged && base == files(&config(m).join("identity")));
            fs::write(blob, &raw).unwrap();
            assert!(stable == files(&a.store));
        }
        let prompt = m.run(&cmd, 1);
        assert!(
            prompt["confirmations"][0]["id"].is_string(),
            "{:?} {:?}",
            prompt["error"],
            prompt["data"]["reason"]
        );
        let result = m.run(
            &[&cmd[..], &["--confirm", &answer(&prompt, 0, "original")]].concat(),
            0,
        );
        scope_fields(
            &result["data"],
            json!([list(other)["device"]]),
            json!([]),
            json!([list(&c)["device"]]),
        );
        let mut ids = std::collections::BTreeSet::new();
        let mut h = m.start();
        for (n, (id, turns)) in expected.iter().enumerate() {
            let row = result["data"]["commonVersions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["threadId"] == *id)
                .unwrap();
            let tid = row
                .get("targetThreadId")
                .filter(|v| v.is_string())
                .unwrap_or(id);
            assert!(ids.insert((false, text(tid).to_owned())));
            let actual = rpc(
                &mut h,
                100 + n as u64,
                "thread/read",
                json!({"threadId":tid,"includeTurns":true}),
            );
            assert_eq!(
                actual["thread"]["projectId"],
                if std::ptr::eq(m, &a) {
                    pa.clone()
                } else {
                    pb.clone()
                }
            );
            if tid == id {
                assert_eq!(actual["thread"]["turns"], *turns);
            } else {
                verify_created(m, row);
            }
            let snapshot = text(&result["data"]["snapshotId"]);
            let out = tmp.0.join(format!("{snapshot}-{n}"));
            m.confirm(
                &[
                    "backup",
                    "--thread",
                    text(id),
                    "--snapshot",
                    snapshot,
                    "--output",
                    out.to_str().unwrap(),
                    "--redaction",
                    "original",
                ],
                "original",
            );
            let package = macaron_runtime::restore::single::inspect(
                macaron_adapters::PLATFORM,
                &fs::read(out).unwrap(),
            )
            .unwrap();
            let history = package.query(text(id)).unwrap();
            let records = history["records"].as_array().unwrap();
            assert_eq!(records.len(), 4);
            if images && n == 0 {
                assert_eq!(history["resources"].as_array().unwrap().len(), 2);
                assert_eq!(
                    history["resources"][1]["blob"],
                    json!(ObjectRef::seal(&other_bytes))
                );
                assert_eq!(
                    history["resources"][1]["url"],
                    format!("data:image/png;base64,{second}")
                );
                assert_eq!(
                    history["resources"][0]["blob"],
                    json!(ObjectRef::seal(&raw))
                );
                assert_eq!(
                    history["resources"][0]["url"],
                    format!("data:image/png;base64,{png}")
                );
            }
            for k in 0..4 {
                let event = &records[k]["event"];
                assert_eq!(event["turnId"], turns[k / 2]["id"]);
                let source = &turns[k / 2]["items"][k % 2];
                for key in ["id", "type", "content", "text"] {
                    if images && n == 0 && k == 2 && key == "content" {
                        assert_eq!(event["item"][key][0]["text"], source[key][0]["text"]);
                        continue;
                    }
                    assert!(event["item"][key] == source[key], "item mismatch {k} {key}");
                }
            }
        }
        assert_eq!(
            result["data"]["commonVersions"].as_array().unwrap().len(),
            4
        );
        assert_eq!(members(m), ids);
        assert_eq!(m.run(&cmd, 0)["data"]["baselineAdvanced"], false);
        assert_eq!(members(m), ids);
        endpoints.push((m, s, ids, result, files(&config(m).join("identity"))));
    }

    let stable = files(&a.store);
    for &(m, s, ref ids, ref result, ref identity) in &endpoints {
        assert_eq!(
            m.run(&["sync", "--project", s], 0)["data"]["baselineAdvanced"],
            false
        );
        assert!(stable == files(&a.store));
        assert_eq!(members(m), *ids);
        assert!(*identity == files(&config(m).join("identity")));
        let mut host = m.start();
        for row in result["data"]["commonVersions"].as_array().unwrap() {
            let id = &row["threadId"];
            let target = if row["targetThreadId"].is_string() {
                verify_created(m, row);
                &row["targetThreadId"]
            } else {
                id
            };
            let read = rpc(
                &mut host,
                110,
                "thread/read",
                json!({"threadId":target,"includeTurns":true}),
            );
            assert_eq!(read["thread"]["id"], *target);
            if target != id {
                assert_eq!(read["thread"]["turns"], json!([]));
            }
        }
    }

    let base = files(&config(&a).join("identity"));
    turn(&mut ha, 90, &expected[0].0, "LOCAL_NEW_TURN");
    drop(ha);
    if !images && !masked_project {
        let id = &expected[0].0;
        let peer = &by_thread(&endpoints[0].3["data"]["commonVersions"], id)["targetThreadId"];
        check_diff(&a, &b, &sa, id, peer, 3);
    }
    let paused = a.run(&["sync", "--project", &sa], 1);
    if images {
        assert_eq!(paused["data"]["reason"], "mediaReview");
    } else {
        // A proved text append is not a same-version echo. Require a new
        // publication decision, and retain the missing-evidence refusal.
        assert!(!answer(&paused, 0, "original").is_empty());
        let file = common_rows(&a)
            .into_iter()
            .find(|x| x.2["thread"] == expected[0].0)
            .unwrap()
            .0;
        let path = &file;
        let away = tmp.0.join("missing-baseline");
        fs::rename(path, &away).unwrap();
        let denied = a.run(&["sync", "--project", &sa], 1);
        fs::rename(away, path).unwrap();
        assert_eq!(denied["data"]["reason"], "noCommonVersion");
        assert!(denied["confirmations"].is_null());
    }
    assert!(stable == files(&a.store) && base == files(&config(&a).join("identity")));
    let read = rpc(
        &mut a.start(),
        99,
        "thread/read",
        json!({"threadId":expected[0].0,"includeTurns":true}),
    );
    assert_eq!(
        read["thread"]["turns"][2]["items"][0]["content"][0]["text"],
        "LOCAL_NEW_TURN"
    );

    // Only after the retry checks, disconnect storage and inspect each native
    // target's outgoing history. No model response is evidence of delivery.
    fs::rename(&a.store, tmp.0.join("offline")).unwrap();
    for (m, _, _, result, _) in endpoints {
        let mut count = 0;
        for row in result["data"]["commonVersions"].as_array().unwrap() {
            let target = &row["targetThreadId"];
            if target.is_null() {
                continue;
            }
            count += 1;
            let (_, turns) = expected
                .iter()
                .find(|(id, _)| *id == row["threadId"])
                .unwrap();
            let (tx, rx) = std::sync::mpsc::channel();
            let endpoint = observed_fixture(false, Some(tx));
            let mut host = m.start();
            let project = if std::ptr::eq(m, &a) { &pa } else { &pb };
            let resumed = rpc(
                &mut host,
                120,
                "thread/resume",
                json!({"threadId":target,"projectId":project,"cwd":m.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0}}}}),
            );
            assert_eq!(resumed["thread"]["id"], *target);
            assert_eq!(resumed["thread"]["projectId"], *project);
            turn(&mut host, 121, target, "UNION_PROBE");
            let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            let messages = request["input"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| matches!(v["role"].as_str(), Some("user" | "assistant")))
                .collect::<Vec<_>>();
            let first = messages
                .iter()
                .position(|v| v["content"][0]["text"] == "SCOPE_TEST")
                .unwrap();
            let inherited = &messages[first..];
            assert_eq!(inherited.len(), 5);
            for n in 0..2 {
                assert_eq!(inherited[2 * n]["role"], "user");
                assert_eq!(
                    inherited[2 * n]["content"][0]["text"],
                    turns[n]["items"][0]["content"][0]["text"]
                );
                assert_eq!(inherited[2 * n + 1]["role"], "assistant");
                assert_eq!(
                    inherited[2 * n + 1]["content"][0]["text"],
                    turns[n]["items"][1]["text"]
                );
            }
            if images && row["threadId"] == expected[0].0 {
                assert_eq!(
                    inherited[2]["content"][1]["image_url"],
                    format!("data:image/png;base64,{png}")
                );
                assert_eq!(request["input"].to_string().matches(png).count(), 1);
                assert_eq!(
                    inherited[2]["content"][2]["image_url"],
                    format!("data:image/png;base64,{second}")
                );
                assert_eq!(request["input"].to_string().matches(second).count(), 1);
            } else {
                assert!(!request["input"].to_string().contains(png));
                assert!(!request["input"].to_string().contains(second));
            }
            assert_eq!(inherited[4]["content"][0]["text"], "UNION_PROBE");
        }
        assert_eq!(count, 2);
    }
}
