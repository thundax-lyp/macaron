use super::*;

use macaron_adapters::provider::Client;

pub(super) fn check_wide_occurrences(
    read: &mut Wire,
    env: &Sandbox,
    sync: &str,
    original_id: &str,
) {
    let Sandbox {
        home,
        source,
        program,
        ..
    } = env;
    // Inject an over-budget ID only at the synthetic capture boundary.
    let wide_id = "长".repeat(10666) + "id";
    struct Wide<'a>(StdioServer, Option<String>, &'a str, &'a str);
    impl Transport for Wide<'_> {
        fn local_capture(&self) -> bool {
            true
        }
        fn send(&mut self, mut v: Value) -> std::io::Result<()> {
            if v["params"]["threadId"] == self.3 {
                v["params"]["threadId"] = json!(self.2);
            }
            self.0.send(v)
        }
        fn receive(&mut self) -> std::io::Result<Value> {
            let mut v = self.0.receive()?;
            fn widen(v: &mut Value) {
                match v {
                    Value::Array(a) => a.iter_mut().for_each(widen),
                    Value::Object(m) => match m.get("type").and_then(Value::as_str) {
                        Some("userMessage") if m["content"][0]["text"] == "page" => {
                            m.insert("id".into(), json!("宽".repeat(17000)));
                        }
                        Some("agentMessage") => {
                            m.insert("text".into(), json!("page! page!"));
                            m.insert("id".into(), json!("项".repeat(6000)));
                        }
                        _ => m.values_mut().for_each(widen),
                    },
                    _ => (),
                }
            }
            widen(&mut v);
            let wire = v.to_string().replace(self.2, self.3);
            let result = serde_json::from_str(&wire)?;
            self.1 = Some(wire);
            Ok(result)
        }
        fn take_frame(&mut self) -> Option<String> {
            self.1.take()
        }
        fn close(&mut self) {
            self.0.close()
        }
    }
    use macaron_runtime::backup::formal::Selection;
    let backup = |answers: &[(&str, &str)]| {
        Selection {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            home,
            source,
            key: macaron_runtime::setup::comparison_key,
            sync,
        }
        .backup(
            || {
                let server = StdioServer::spawn(program, source).ok()?;
                Client::connect_capture(Wide(server, None, original_id, &wide_id)).ok()
            },
            answers,
            None,
        )
        .unwrap()
    };
    let q = backup(&[]);

    let saved = backup(&[(text(&q["confirmations"][0]["id"]), "mask")]);
    let snapshot = text(&saved["data"]["snapshotId"]);
    let thread = wide_id.as_str();
    check_occurrence_pages(read, env, snapshot, thread);
}

fn check_occurrence_pages(read: &mut Wire, env: &Sandbox, snapshot: &str, thread: &str) {
    let run = |args: &[&str], code| env.cli(args, code, true);
    for (term, code) in [("page!", 0), ("page", 1)] {
        let base = ["thread", "occurrences", thread, term];
        let args = [&base[..], &["--limit", "2", "--snapshot", snapshot]].concat();
        let mut query = json!({"snapshot":snapshot,"thread":thread,"searchTerm":term,"limit":2});
        let mut token = String::new();
        for index in 0..2 {
            if index == 1 {
                query["cursor"] = json!(token);
            }
            let mut argv = args.clone();
            if index == 1 {
                argv.extend(["--cursor", token.as_str()]);
            }
            let page = read.call("Occurrences", query.clone());
            assert_eq!(page["success"], code == 0);
            assert_eq!(page["data"]["items"].as_array().unwrap().len(), 1);
            assert_eq!(text(&page["data"]["coverage"]["threadId"]).len(), 32000);
            assert_eq!(text(&page["data"]["items"][0]["itemId"]).len(), 18000);
            assert_eq!(page["data"], run(&argv, code)["data"]);
            let gaps = if code == 0 {
                json!([])
            } else {
                json!([{"reason":"locatorTooLarge"}])
            };
            assert_eq!(page["data"]["gaps"], gaps);
            let row = &page["data"]["items"][0];
            assert_eq!(row["occurrence"], index);
            assert_eq!(row["byteStart"], index * 6);
            assert!(row["turnId"].is_string() && row["turnCursor"].is_string());
            let jumped = read.call(
                "Turns",
                json!({"snapshot":snapshot,"thread":thread,"cursor":row["turnCursor"]}),
            );
            assert_eq!(jumped["data"]["items"][0]["turnId"], row["turnId"]);
            let turns = ["thread", "turns", thread, "--snapshot", snapshot];
            let cmd = [&turns[..], &["--cursor", text(&row["turnCursor"])]].concat();
            let first = |v: &Value| v["data"]["items"][0]["turnId"].clone();
            assert_eq!(first(&run(&cmd, 0)), first(&jumped));
            if index == 0 {
                token = text(&page["data"]["nextCursor"]).into()
            } else {
                assert!(page["data"]["nextCursor"].is_null())
            }
        }
    }
}
