use super::*;

#[test]
fn offline_versions() {
    let h = Home::new();
    let mut versions = vec![];
    for (title, answer) in [("history-blue", "first"), ("history-gold", "second")] {
        h.host_sample(title, answer, &["a"], true);
        let v = h.run(BACKUP, 0);
        assert_eq!(v["data"]["maskedCount"], 1);
        assert_eq!(v["results"][0]["queryOnly"], true);
        let id = v["data"]["snapshotId"].as_str().unwrap().to_owned();
        let before = files(&h.0);
        assert_eq!(h.run(BACKUP, 0)["data"]["changed"], false);
        assert_eq!(files(&h.0), before);
        versions.push((title, answer, id));
    }
    assert_ne!(versions[0].2, versions[1].2);
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    fs::remove_file(h.0.join(".macaron/comparison")).unwrap();
    let before = files(&h.0);
    h.run("thread read a --snapshot", 2);
    for (title, answer, id) in &versions {
        let v = h.run(&format!("thread read a --snapshot {id}"), 0);
        let version = &v["data"]["versions"][0];
        assert_eq!(v["data"]["title"], *title);
        assert_eq!(version["snapshotId"], *id);
        let revision = format!("thread read a --snapshot {id} --revision");
        assert_eq!(h.run(&format!("{revision} {id}"), 0), v);
        h.run(&format!("{revision} wrong"), 1);
        assert_eq!(version["redacted"], true);
        let r = &version["records"];
        let text = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .args(["thread", "read", "a", "--snapshot", id])
            .output()
            .unwrap();
        assert!(text.status.success());
        let body = String::from_utf8(text.stdout).unwrap();
        let labeled = |prefix: &str| {
            body.lines()
                .filter_map(|line| line.strip_prefix(prefix))
                .map(|raw| serde_json::from_str::<Value>(raw).unwrap())
                .collect::<Value>()
        };
        assert_eq!(labeled("标题 "), json!([title]));
        assert_eq!(labeled("记录 "), json!([0, 1, 2]));
        assert!(body.contains(&format!("数据集 \"{}\" 项目 \"sync\"", h.dataset())));
        assert!(body.contains("保存设备 ") && body.contains("原始来源未知"));
        let events: Vec<Value> = body
            .lines()
            .filter(|line| line.starts_with('{'))
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let check = |turns: &Value, tools: &Value, assets: &Value| {
            assert_eq!(turns.as_array().unwrap().len(), 1);
            assert_eq!(turns[0]["id"], "t");
            assert_eq!(turns[0]["status"], "completed");
            assert_eq!(tools, &json!([{"pair":[1,1]}]));
            // SHA-256 of the decoded PNG fixture.
            let expected = json!([{
                "location": r#"{"thread":"a","turn":"t","item":"u","pointer":"/content/1/url","source_key":null,"kind":"Inline"}"#,
                "blob":{"length":68,"sha256":[67,28,237,105,22,162,162,26,21,110,56,112,26,254,85,187,
                    215,248,137,105,251,191,197,109,127,224,153,212,127,38,84,96]}
            }]);
            assert_eq!(assets, &expected);
        };
        check(&version["turns"], &version["tools"], &r[0]["assets"]);
        let tools = labeled("工具配对 ");
        check(&labeled("轮次 "), &tools, &labeled("附件引用 "));
        let records = r.as_array().unwrap();
        let archived = records.iter().map(|row| row["event"].clone()).collect();
        for events in [events, archived] {
            assert_eq!(events.len(), 3);
            assert_eq!(events[0]["item"]["type"], "userMessage");
            let question = &events[0]["item"]["content"][0]["text"];
            assert_eq!(question, "password=*********");
            assert_eq!(events[1]["item"]["type"], "commandExecution");
            assert_eq!(events[1]["item"]["aggregatedOutput"], "sample");
            assert_eq!(events[2]["item"]["type"], "agentMessage");
            assert_eq!(events[2]["item"]["text"], *answer);
        }
        h.run(&format!("thread read b --snapshot {id}"), 1);
    }
    h.run("thread read a --snapshot bad", 1);
    assert_eq!(files(&h.0), before);
}

#[test]
fn offline_denials_are_indistinguishable() {
    let h = Home::new();
    h.host_sample("history-default", "first", &["a", "b"], false);
    h.configure(&["a", "b"], &[]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    fixture::install(&h.0, "trap\n");
    let before = files(&h.0);
    let ok = h.run(&read, 0);
    let records = ok["data"]["versions"][0]["records"].as_array().unwrap();
    assert_eq!(records[2]["event"]["item"]["text"], "first");
    assert!(records.iter().all(|r| r["assets"] == json!([])));
    let denied = h.run("thread read a --snapshot unknown", 1);
    assert!(denied.get("data").is_none());
    assert_eq!(files(&h.0), before);
    let reject = || {
        let before = files(&h.0);
        assert_eq!(h.run(&read, 1), denied);
        assert_eq!(files(&h.0), before);
    };
    let setup = h.0.join(".macaron/setup.json");
    fs::write(&setup, br#"{"bound":false,"version":2}"#).unwrap();
    mode(&setup, 0o600);
    reject();
    fs::remove_file(setup).unwrap();
    h.configure(&["b"], &[]);
    reject();
    let before = files(&h.0);
    h.run(&format!("thread read b --snapshot {id}"), 0);
    assert_eq!(files(&h.0), before);
    h.configure(&["a", "b"], &[]);
    let empty = h.0.join(".macaron/identity");
    fs::rename(&empty, h.0.join("saved")).unwrap();
    fs::create_dir(&empty).unwrap();
    mode(&empty, 0o700);
    reject();
    assert!(!h.0.join("started").exists() && !h.0.join("source").exists());
}

#[test]
fn offline_pages() {
    let h = Home::new();
    let answer = format!("\u{9b}\u{202e}{}", "历史回答🙂".repeat(600));
    h.host(&answer, &["a"]);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let turns = format!("thread turns a --snapshot {id}");
    let items = format!("thread items a t --snapshot {id}");
    let read = format!("thread read a --snapshot {id}");
    let terminal = |line: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .args(line.split_whitespace())
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let body = String::from_utf8(out.stdout).unwrap();
        assert!(
            !body.contains(['\u{9b}', '\u{202e}'])
                && !body.contains(PNG)
                && !body.contains("SYNTHETIC")
        );
        body
    };
    for (cmd, hint) in [
        (&read, "thread turns"),
        (&turns, "thread items"),
        (&items, "附件引用"),
    ] {
        let body = terminal(cmd);
        assert!(body.contains(hint) && body.contains(id));
        assert!(!h.run(cmd, 0).to_string().contains(PNG));
        assert!(!h
            .run(&format!("{cmd} --revision wrong"), 1)
            .to_string()
            .contains("sample"));
    }
    let filtered = format!("{turns} --since 2020-01-01T00:00:00Z");
    assert!(terminal(&filtered).contains("覆盖不完整"));
    assert_eq!(h.run(&filtered, 0)["data"]["items"], json!([]));
    assert!(!h
        .run(&format!("{items} --asset x"), 1)
        .to_string()
        .contains(PNG));
    let text = terminal(&items);
    assert!(text.contains("echo sample") && text.contains("已截断") && text.contains("--cursor"));
    let page = h.run(&items, 0);
    let rows = &page["data"]["items"];
    assert_eq!(page["data"]["versionId"], id);
    assert_eq!(
        page["data"]["sources"],
        h.run(&read, 0)["data"]["versions"][0]["sources"]
    );
    assert_eq!(rows[0]["assets"].as_array().unwrap().len(), 1);
    assert_eq!(rows[1]["itemId"], "x");
    let command: Value = serde_json::from_str(rows[1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        command,
        h.run(&read, 0)["data"]["versions"][0]["records"][1]["event"]["item"]
    );
    assert_eq!(
        command["commandActions"],
        json!([
            {"type":"read","command":"cat a","name":"a"},
            {"type":"listFiles","command":"ls"},
            {"type":"search","command":"rg x","query":"x"},
            {"type":"unknown","command":"echo sample"}
        ])
    );
    assert_eq!(command["pluginId"], "sample");
    assert!(!command.to_string().contains("private"));
    assert!(!text.contains("private") && !terminal(&read).contains("private"));
    let next = page["data"]["nextCursor"].as_str().unwrap();
    let resume = format!("{items} --cursor {next}");
    let more = h.run(&resume, 0);
    assert_eq!(more["data"]["items"][0]["byteStart"], rows[2]["byteEnd"]);
    for invalid in [
        "thread turns a --limit 0",
        "thread items a t --limit 101",
        "thread items a",
    ] {
        h.run(invalid, 2);
    }
    assert_eq!(files(&h.0), before);
    h.configure(&["a"], &[]);
    let before = files(&h.0);
    let denied = h.run(&read, 1);
    assert_eq!(h.run(&resume, 1), denied);
    assert_eq!(h.run(&turns, 1), denied);
    assert_eq!(files(&h.0), before);
}

#[test]
fn navigate_offline_by_lists_only() {
    let h = Home::new();
    let mut expected = Vec::new();
    for answer in ["first", "second"] {
        h.host_sample(answer, answer, &["a"], true);
        let id = h.run(BACKUP, 0)["data"]["snapshotId"].clone();
        let before = files(&h.0);
        let retry = h.run(BACKUP, 0);
        assert_eq!(retry["data"]["snapshotId"], id);
        assert_eq!(files(&h.0), before);
        expected.push((id, answer));
    }
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let page = h.run("snapshot list --project sync --project sync", 0);
    let rows = page["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, (want, answer)) in rows.iter().zip(expected.iter().rev()) {
        assert_eq!(row["id"], *want);
        let id = row["id"].as_str().unwrap();
        let cmd = format!("thread list --snapshot {id}");
        assert_eq!(row["originalSource"], "unknown");
        let device = row["device"].as_str().unwrap();
        assert_eq!(row.get("complete"), Some(&Value::Null));
        assert_eq!(row["redacted"], true);
        assert!(human(&h, "snapshot list").contains(&format!(
            "保存设备 {device} 原始来源未知  已遮盖  完整性未知  {cmd}"
        )));
        let list = h.run(&format!("{cmd} --title {} --project sync", &answer[1..]), 0);
        let t = &list["data"]["items"][0];
        assert_eq!(t["title"], *answer);
        let version = &t["versions"][0];
        assert_eq!(version["snapshotId"], id);
        assert_eq!(version["sources"], json!([device]));
        assert_eq!(version["originalSource"], "unknown");
        assert_eq!(version["redacted"], true);
        let read = format!(
            "thread read {} --snapshot {} --revision {}",
            t["threadId"].as_str().unwrap(),
            version["snapshotId"].as_str().unwrap(),
            version["versionId"].as_str().unwrap()
        );
        assert!(human(&h, &cmd).contains(&read));
        let opened = h.run(&read, 0);
        assert_eq!(opened["data"]["title"], *answer);
        assert_eq!(
            opened["data"]["versions"][0]["records"][2]["event"]["item"]["text"],
            *answer
        );
    }
    assert_eq!(files(&h.0), before);
}

#[test]
fn offline_media_boundaries() {
    for (answer, code) in [
        ("data:image/png;name=\"a\\\t\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\t\";base64,", 0),
        ("data:image/png;name=\"a\\\r\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\r\";base64,", 0),
        ("data:image/png;name=\"a\\\n\";base64,QUJD", 1),
        ("data:image/png;name=\"a\\\n\";base64,", 0),
        (r#"data:image/png;name="a;b.png";base64,QUJD"#, 1),
        ("metadata: use image/png and ;base64,QUJD", 0),
        ("data:image/png;name=a\u{3000}b;base64,QUJD", 1),
        ("data:image/png;name=a\u{3000}b;base64,", 0),
        ("data: opaque;base64,QUJD", 1),
        ("data:  op aque  ; name=x ; b ase64 , QUJD", 1),
        ("data:image/png AND ;base64,QUJD", 0),
        ("data:image/png followed by ;base64,QUJD", 0),
        ("data:image/p ng ;base64,QUJD", 1),
        ("data: im age / p n g  ; flag ; base64 , QUJD", 1),
    ] {
        let h = Home::new();
        h.host(answer, &["a"]);
        let saved = h.run(BACKUP, 0);
        let id = saved["data"]["snapshotId"].as_str().unwrap();
        remove_host(&h.0);
        fs::remove_dir(h.0.join("source")).unwrap();
        let before = files(&h.0);
        for cmd in ["read a", "turns a", "items a t"] {
            let result = h.run(&format!("thread {cmd} --snapshot {id}"), code);
            if code == 0 {
                assert!(human(&h, &format!("thread {cmd} --snapshot {id}"))
                    .contains(&json!(answer).to_string()));
            }
            assert_eq!(
                result.to_string().contains("QUJD"),
                code == 0 && answer.contains("QUJD")
            );
        }
        assert_eq!(files(&h.0), before);
    }
}

#[test]
fn list_time_boundaries_and_empty_results() {
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    let page = h.run("snapshot list", 0);
    let row = &page["data"]["items"][0];
    let threads = format!("thread list --snapshot {}", row["id"].as_str().unwrap());
    let instant = "1970-01-01T00:00:07Z";
    assert_eq!(h.run(&threads, 0)["data"]["items"][0]["updatedAt"], instant);
    for (cmd, t) in [
        ("snapshot list", row["createdAt"].as_str().unwrap()),
        (threads.as_str(), instant),
    ] {
        let first = h.run(&format!("{cmd} --since {t}"), 0);
        assert_eq!(first["data"]["items"].as_array().unwrap().len(), 1);
        for suffix in [format!("--until {t}"), "--project other".into()] {
            let empty = h.run(&format!("{cmd} {suffix}"), 0);
            assert_eq!(empty["data"]["items"], json!([]));
            assert_eq!(empty["data"]["nextCursor"], Value::Null);
        }
        let invalid = h.run(&format!("{cmd} --cursor bogus"), 1);
        assert!(invalid.get("data").is_none());
        h.run(&format!("{cmd} --since {t} --until {t}"), 2);
    }
    assert_eq!(
        h.run(&format!("{threads} --title absent"), 0)["data"]["items"],
        json!([])
    );
    h.run("thread list", 1);
    h.run("thread list --snapshot unknown", 1);
}

// Re-seal disposable catalogs with missing or out-of-range times.
#[test]
fn legacy_list_and_unchanged_retry() {
    for ms in [None, Some(-62_167_219_200_001), Some(253_402_300_800_000)] {
        unknown_creation_time(ms);
    }
}

#[test]
fn empty_lists_preserve_count_and_prior_version() {
    for seeded in [false, true] {
        let home = Home::new();
        let previous = seeded.then(|| {
            home.host("first", &["a"]);
            home.run(BACKUP, 0)["data"]["snapshotId"]
                .as_str()
                .unwrap()
                .to_owned()
        });
        let state = || {
            (
                files(&home.0.join("local")),
                files(&home.0.join(".macaron")),
            )
        };
        let before = state();
        for (response, reason) in [
            (
                json!({"id":4,"result":{"thread":{"id":"a","projectId":"p","updatedAt":7,"turns":[],"status":{"type":"idle"},"source":"cli","historyMode":"paginated"}}}),
                "元数据可读",
            ),
            (
                json!({"id":4,"error":{"code":-32602,"message":"denied"}}),
                "无法核实",
            ),
        ] {
            let mut input = String::from("probe\n");
            for (method, reply) in [
                (
                    "initialize",
                    json!({"id":0,"result":{"userAgent":"sample/0.180.0"}}),
                ),
                ("initialized", Value::Null),
                (
                    "project/list",
                    json!({"id":1,"result":{"data":[{"id":"p","updatedAt":1}],"nextCursor":null}}),
                ),
                (
                    "thread/list",
                    json!({"id":2,"result":{"data":[],"nextCursor":null}}),
                ),
                (
                    "thread/list",
                    json!({"id":3,"result":{"data":[],"nextCursor":null}}),
                ),
                ("thread/read", response),
            ] {
                input.push_str(&format!("{method}\t{reply}\n"));
            }
            fixture::install(&home.0, &input);
            for machine in [true, false] {
                let message = if machine {
                    let v = home.run(BACKUP, 1);
                    assert_eq!(
                        v["data"],
                        json!({"projectId":"sync","threads":0,"published":false,"enumeration":"unknown","complete":false})
                    );
                    v["error"].as_str().unwrap().to_owned()
                } else {
                    home.mark("cli");
                    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
                        .env_clear()
                        .env("HOME", &home.0)
                        .env("PATH", &home.0)
                        .env("CODEX_HOME", home.0.join("source"))
                        .args(BACKUP.split_whitespace())
                        .output()
                        .unwrap();
                    assert_eq!(out.status.code(), Some(1));
                    String::from_utf8(out.stderr).unwrap()
                };
                assert!(
                    message.contains("观察到 0 条，覆盖未知，未发布") && message.contains(reason)
                );
                assert_eq!(fs::read_to_string(home.0.join("source/requests")).unwrap(),"initialize\ninitialized\nproject/list\nthread/list\nthread/list\nthread/read\n");
                assert_eq!(state(), before);
            }
        }
        if let Some(id) = previous {
            let read = home.run(&format!("thread read a --snapshot {id}"), 0);
            assert!(read.to_string().contains("first"));
            assert_eq!(state(), before);
        }
    }
}

#[test]
fn record_locator() {
    for (project, dataset) in [("alpha", "set"), ("beta", "-set")] {
        let h = Home::new();
        let config = h.0.join(".macaron/local.json");
        let configure = |thread: &str| {
            h.configure(&[thread], &[]);
            let mut c: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
            c["syncId"] = json!(project);
            c["dataset"] = json!(dataset);
            fs::write(&config, c.to_string()).unwrap();
        };
        configure("a");
        let mut saved = vec![];
        for n in 1..=2 {
            let answer = format!("{project}-{n}");
            h.host_sample("same", &answer, &["a"], false);
            let result = h.run(&format!("backup --project {project}"), 0);
            saved.push((
                answer,
                result["data"]["snapshotId"].as_str().unwrap().to_owned(),
            ));
        }
        remove_host(&h.0);
        for (answer, id) in &saved {
            let page = h.run(&format!("thread turns a --snapshot {id}"), 0);
            let d = &page["data"];
            assert_eq!(d["datasetId"], dataset);
            assert_eq!(d["projectId"], project);
            assert_eq!(d["threadId"], "a");
            assert_eq!(d["versionId"], id.as_str());
            assert_eq!(d["snapshotId"], id.as_str());
            let turn = &d["items"][0];
            assert_eq!(turn["turnId"], "t");
            let device = d["sources"][0].as_str().unwrap();
            let locator = format!(
                "--dataset={dataset} --project={project} --from {device} --snapshot {id} --revision {id}"
            );
            let commands = ["thread read a", "thread turns a", "thread items a t"];
            let [read, turns, items] = commands.map(|cmd| h.run(&format!("{cmd} {locator}"), 0));
            let upper = locator.replace(device, &device.to_ascii_uppercase());
            let same = commands.map(|cmd| h.run(&format!("{cmd} {upper}"), 0));
            assert_eq!(same.each_ref(), [&read, &turns, &items]);
            assert_eq!(turns, page);
            for v in [&read, &items] {
                for key in ["datasetId", "projectId", "threadId"] {
                    assert_eq!(v["data"][key], d[key]);
                }
            }
            let version = &read["data"]["versions"][0];
            assert_eq!(read["data"]["title"], "same");
            for key in ["sources", "snapshotId", "versionId"] {
                assert_eq!(version[key], d[key]);
                assert_eq!(items["data"][key], d[key]);
            }
            let records = version["records"].as_array().unwrap();
            assert_eq!(records[2]["event"]["item"]["text"], answer.as_str());
            assert_eq!(turn["messages"][1]["recordIndex"], 2);
            let rows = items["data"]["items"].as_array().unwrap();
            assert_eq!(rows.len(), records.len());
            for (i, row) in rows.iter().enumerate() {
                assert_eq!(row["recordIndex"], i);
                let event = &records[i]["event"];
                assert_eq!(event["turnId"], turn["turnId"]);
                assert_eq!(
                    serde_json::from_str::<Value>(row["content"].as_str().unwrap()).unwrap(),
                    event["item"]
                );
            }
            let other = &saved.iter().find(|(_, s)| s != id).unwrap().1;
            let denied = |loc: &str| {
                for cmd in commands {
                    assert!(h.run(&format!("{cmd} {loc}"), 1).get("data").is_none());
                }
            };
            denied(&locator.replace(&format!("--dataset={dataset}"), "--dataset=wrong"));
            denied(&locator.replace(project, if project == "alpha" { "beta" } else { "alpha" }));
            denied(&locator.replace(device, &Uuid::new_v4().to_string().to_ascii_uppercase()));
            denied(&locator.replace(&format!("--revision {id}"), &format!("--revision {other}")));
            configure("b");
            denied(&locator);
            configure("a");
        }
    }
}

#[test]
fn common_history() {
    let h = Home::new();
    h.configure(&["a"], &["a"]);
    let save = |title: &str, answer: &str| {
        h.host_sample(title, answer, &["a"], false);
        h.run(BACKUP, 0)["data"]["snapshotId"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let a = save("shared-M1", "M3");
    let b = save("shared-M1", "M4");
    let c = save("shared-X1", "M4");
    let missing = save("unproven-M1", "M4");
    let masked = save("shared-password=abcdefgh", "M3");
    let other = save("shared-password=ijklmnop", "M4");
    h.host_sample("shared-M1", "M5", &["a"], true);
    let image = h.run(BACKUP, 0)["data"]["snapshotId"]
        .as_str()
        .unwrap()
        .to_owned();
    remove_host(&h.0);
    let before = files(&h.0);
    let compare = |id: &str, next: &str| format!("thread read a --snapshot {id} --compare {next}");
    let cmd = compare(&a, &b);
    let v = h.run(&cmd, 0);
    let versions = |report: &Value, expected: &[(&str, &str)]| {
        let rows = report["data"]["versions"].as_array().unwrap();
        assert_eq!(rows.len(), expected.len());
        for (row, &(id, tail)) in rows.iter().zip(expected) {
            assert_eq!(row["snapshotId"], id);
            assert_eq!(row["versionId"], id);
            assert_eq!(row["records"].as_array().unwrap().len(), 3);
            assert_eq!(row["records"][1]["event"]["item"]["command"], "echo sample");
            assert_eq!(row["records"][2]["event"]["item"]["text"], tail);
        }
    };
    versions(&v, &[(&a, "M3"), (&b, "M4")]);
    let shared = &v["data"]["commonHistory"];
    assert_eq!(shared["status"], "verified", "{shared}");
    assert_eq!(shared["count"], 2);
    let positions = shared["positions"].as_array().unwrap();
    assert_eq!(positions.len(), 2);
    for (p, (id, tail)) in positions.iter().zip([(&a, "M3"), (&b, "M4")]) {
        assert_eq!(p["snapshotId"], id.as_str());
        assert_eq!(p["versionId"], id.as_str());
        assert_eq!(p["startRecordIndex"], 0);
        assert_eq!(p["endRecordIndexExclusive"], 2);
        let device = p["sources"][0].as_str().unwrap();
        let loc = format!(
            "--dataset {} --project sync --from {device} --snapshot {id} --revision {id}",
            h.dataset()
        );
        let read = h.run(&format!("thread read a {loc}"), 0);
        let turns = h.run(&format!("thread turns a {loc}"), 0);
        let items = h.run(&format!("thread items a t {loc}"), 0);
        assert_eq!(turns["data"]["items"][0]["turnId"], "t");
        let records = &read["data"]["versions"][0]["records"];
        assert_eq!(
            v["data"]["versions"][usize::from(id == &b)]["records"],
            *records
        );
        assert_eq!(records[0]["event"]["item"]["content"][0]["text"], "M1");
        assert_eq!(records[1]["event"]["item"]["command"], "echo sample");
        assert_eq!(records[2]["event"]["item"]["text"], tail);
        for i in 0..3 {
            let row = &items["data"]["items"][i];
            assert_eq!(row["recordIndex"], i);
            assert_eq!(
                serde_json::from_str::<Value>(row["content"].as_str().unwrap()).unwrap(),
                records[i]["event"]["item"]
            );
        }
    }
    assert_eq!(
        h.run(&format!("{cmd} --compare {c}"), 0)["data"]["commonHistory"]["count"],
        0
    );
    let first = |id: &str| {
        h.run(&format!("thread read a --snapshot {id}"), 0)["data"]["versions"][0]["records"][0]
            .clone()
    };
    assert_eq!(first(&masked), first(&other));
    assert_eq!(first(&missing), first(&a));
    let terminal = |line: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env("PATH", &h.0)
            .args(line.split_whitespace())
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let check_terminal = |shown: &str, expected: &[(&str, &str)]| {
        let blocks = shown.split("会话 ").skip(1).collect::<Vec<_>>();
        assert_eq!(blocks.len(), expected.len());
        for (block, &(id, tail)) in blocks.iter().zip(expected) {
            assert!(block.lines().next().unwrap().contains(id));
            assert!(block.contains("echo sample"));
            assert!(block.split_once("记录 2").unwrap().1.contains(tail));
            assert_eq!(block.matches("记录 2").count(), 1);
        }
    };
    let shown = terminal(&cmd);
    check_terminal(&shown, &[(&a, "M3"), (&b, "M4")]);
    let triple = format!("{} --compare {a}", compare(&c, &b));
    let sequence = [(c.as_str(), "M4"), (b.as_str(), "M4"), (a.as_str(), "M3")];
    versions(&h.run(&triple, 0), &sequence);
    check_terminal(&terminal(&triple), &sequence);
    for (left, right) in [(&masked, &other), (&a, &missing)] {
        let line = compare(left, right);
        let result = h.run(&line, 0);
        let expected = [(left.as_str(), "M3"), (right.as_str(), "M4")];
        versions(&result, &expected);
        let text = terminal(&line);
        assert!(text.contains("共同历史未知"));
        check_terminal(&text, &expected);
        for secret in ["abcdefgh", "ijklmnop"] {
            assert!(!text.contains(secret) && !result.to_string().contains(secret));
        }
    }
    assert!(shown.contains(&a) && shown.contains(&b));
    assert_eq!(shown.matches("[0, 2)").count(), 2);
    assert!(terminal(&compare(&masked, &other)).contains("共同历史未知"));
    for line in [
        compare(&masked, &other),
        compare(&a, &missing),
        format!("{cmd} --compare {masked}"),
    ] {
        assert_eq!(
            h.run(&line, 0)["data"]["commonHistory"],
            json!({"status":"unknown"})
        );
    }
    for line in [
        compare(&a, &a),
        compare(&a, "absent"),
        format!("{cmd} --project wrong"),
    ] {
        assert!(h.run(&line, 1).get("data").is_none());
    }
    assert_eq!(files(&h.0), before);
    let mixed = format!("{cmd} --compare {image}");
    versions(&h.run(&mixed, 0), &[(&a, "M3"), (&b, "M4"), (&image, "M5")]);
    h.configure(&["a"], &[]);
    versions(&h.run(&cmd, 0), &[(&a, "M3"), (&b, "M4")]);
    for denied in [mixed, compare(&image, &a), compare(&b, &image)] {
        assert!(h.run(&denied, 1).get("data").is_none());
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env("PATH", &h.0)
            .args(denied.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let notice = String::from_utf8(out.stderr).unwrap();
        assert!(!notice.contains("M3") && !notice.contains("M4") && !notice.contains("M5"));
    }
    h.configure(&["b"], &[]);
    assert!(h.run(&cmd, 1).get("data").is_none());
}

#[test]
fn verify_pinned_snapshot_without_restore() {
    use macaron_runtime::objects::{ObjectRef, Record};
    let h = Home::new();
    let save = |answer| {
        h.host(answer, &["a"]);
        h.run(BACKUP, 0)["data"]["snapshotId"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let old = save("blue-first");
    let (path, good) = files(&h.0.join("local"))
        .into_iter()
        .find(|(_, b)| {
            b.starts_with(b"{\"ordinal\":0,") && String::from_utf8_lossy(b).contains("blue-first")
        })
        .unwrap();
    let new = save("gold-second");
    assert_ne!(old, new);
    h.host_sample("no-image", "third", &["a"], false);
    let third = h.run(BACKUP, 0)["data"]["snapshotId"]
        .as_str()
        .unwrap()
        .to_owned();
    remove_host(&h.0);
    let check = |args: &str, code| {
        let before = files(&h.0);
        let v = h.run(&format!("verify --snapshot {args}"), code);
        assert_eq!(before, files(&h.0));
        assert_eq!(v["data"]["complete"] == true, code == 0);
        if code == 0 {
            assert_eq!(
                v["data"]["snapshotId"],
                args.split_whitespace().next().unwrap()
            );
        }
        v
    };
    let mut lines = good.split_inclusive(|b| *b == b'\n').collect::<Vec<_>>();
    let records = lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let row: Value = serde_json::from_slice(line).unwrap();
            assert_eq!(row["ordinal"], i);
            serde_json::from_value::<Record>(row["record"].clone()).unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 3);
    assert_eq!(records[2].event["item"]["text"], "blue-first");
    let bytes = serde_json::to_vec(&records).unwrap();
    let digest = ObjectRef::seal(&bytes)
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat();
    let read = h.run(&format!("thread read a --snapshot {old}"), 0);
    // The CLI removes private path fields. Compare ordering on that view,
    // and use the original segment for the full archive byte comparison.
    let visible = read["data"]["versions"][0]["records"].as_array().unwrap();
    assert_eq!(visible.len(), records.len());
    for (row, expected) in visible.iter().zip(&records) {
        assert_eq!(row["event"]["item"]["id"], expected.event["item"]["id"]);
    }
    assert_eq!(fs::read(&path).unwrap(), good);
    let report = check(&old, 0);
    let item = &report["results"][0];
    assert_eq!(item["records"], 3);
    assert_eq!(item["bytes"], bytes.len());
    assert_eq!(item["sha256"], digest);
    assert_eq!(check(&format!("{old} --thread a"), 0)["results"][0], *item);
    check(&format!("{old} --project sync"), 0);
    check(&format!("{old} --project wrong"), 1);
    check(&format!("{old} --thread b"), 1);
    check("unknown", 1);
    let failed = |id: &str| {
        let r = check(id, 1);
        assert_eq!(r["data"]["complete"], false);
        assert_eq!(r["data"]["snapshotId"], id);
        assert_eq!(r["results"][0]["success"], false);
    };
    let mut changed = good.clone();
    let at = changed
        .windows(10)
        .position(|p| p == b"blue-first")
        .unwrap();
    changed[at] = b'B';
    lines.swap(0, 2);
    for bad in [changed, good[..good.len() - 1].to_vec(), lines.concat()] {
        fs::write(&path, bad).unwrap();
        failed(&old);
        assert_ne!(check(&new, 0)["results"][0]["sha256"], digest);
    }
    fs::remove_file(&path).unwrap();
    failed(&old);
    check(&new, 0);
    fs::write(&path, &good).unwrap();
    mode(&path, 0o600);
    assert_eq!(check(&old, 0), report);

    let all = files(&h.0.join("local"));
    let (blob, image) = all
        .iter()
        .find(|(_, b)| ObjectRef::seal(b) == records[0].assets[0].blob)
        .unwrap();
    fs::write(blob, b"broken").unwrap();
    failed(&old);
    failed(&new);
    check(&third, 0);
    fs::write(blob, image).unwrap();
    assert_eq!(check(&old, 0), report);
    check(&new, 0);
    let (manifest, raw) = all
        .iter()
        .find(|(_, b)| {
            serde_json::from_slice::<Value>(b)
                .is_ok_and(|m| m["snapshot"] == old && m["members"].is_array())
        })
        .unwrap();
    fs::write(manifest, b"broken").unwrap();
    // Without the manifest, membership cannot be authorized.
    assert!(check(&old, 1).get("data").is_none());
    check(&new, 0);
    fs::write(manifest, raw).unwrap();
    assert_eq!(check(&old, 0), report);
}
