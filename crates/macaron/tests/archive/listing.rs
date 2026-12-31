use super::*;

#[test]
fn list_pages_keep_original_versions() {
    let h = Home::new();
    let ids = ["a", "b", "c"];
    h.configure(&ids, &ids);
    let publish = || {
        let saved = h.run(BACKUP, 0);
        saved["data"]["snapshotId"].as_str().unwrap().to_owned()
    };
    fn one(page: &Value) -> &Value {
        let rows = page["data"]["items"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        &rows[0]
    }
    h.host("one", &ids);
    let old = publish();
    h.host("by-id", &ids);
    let pinned = publish();
    let threads = format!("thread list --snapshot {pinned} --limit 1");
    let snaps = "snapshot list --limit 1";
    let first = h.run(snaps, 0);
    assert_eq!(one(&first)["id"], pinned);
    let mut page = h.run(&threads, 0);
    h.host_sample("history", "three", &ids, false);
    let latest = publish();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    assert_eq!(one(&h.run(snaps, 0))["id"], latest);
    let cursor = |p: &Value| p["data"]["nextCursor"].as_str().unwrap().to_owned();
    let next = format!("{snaps} --cursor {}", cursor(&first));
    let last = h.run(&next, 0);
    assert_eq!(one(&last)["id"], old);
    assert!(last["data"]["nextCursor"].is_null());
    h.run(&format!("{next} --since 1970-01-01"), 1);
    for (id, answer) in [("a", "reply-a"), ("b", "reply-b"), ("c", "reply-c")] {
        if id != "a" {
            let cmd = format!("{threads} --cursor {}", cursor(&page));
            h.run(&format!("{cmd} --title history"), 1);
            h.run(&cmd.replace(&pinned, &latest), 1);
            page = h.run(&cmd, 0);
        }
        let item = one(&page);
        let v = &item["versions"][0];
        let refs = [&item["threadId"], &v["snapshotId"], &v["versionId"]];
        let [t, s, r] = refs.map(|x| x.as_str().unwrap());
        assert_eq!([t, s, r], [id, &pinned, &pinned]);
        let read = h.run(&format!("thread read {t} --snapshot {s} --revision {r}"), 0);
        let record = &read["data"]["versions"][0]["records"][2];
        assert_eq!(record["event"]["item"]["text"], answer);
    }
    assert!(page["data"]["nextCursor"].is_null());
    h.configure(&ids, &[]);
    let partial = h.run(snaps, 1);
    assert_eq!(one(&partial)["id"], latest);
    assert_eq!(partial["data"]["gaps"], json!([{"reason":"unavailable"}]));
    assert!(!partial.to_string().contains(&pinned));
    let time = one(&partial)["createdAt"].as_str().unwrap();
    let recent = h.run(&format!("{snaps} --since {time}"), 0);
    assert_eq!(one(&recent)["id"], latest);
    assert_eq!(recent["data"]["gaps"], json!([]));
    let future = h.run(&format!("{snaps} --since 9999-01-01"), 0);
    assert_eq!(future["data"]["items"], json!([]));
    assert_eq!(future["data"]["gaps"], json!([]));
    let older = h.run(&format!("{snaps} --until {time}"), 1);
    assert_eq!(older["data"]["items"], json!([]));
    assert_eq!(older["data"]["gaps"], partial["data"]["gaps"]);
    h.run(&next, 1);
    h.configure(&ids, &["b"]);
    for bound in [
        "--since 1970-01-01T00:00:07.001Z",
        "--until 1970-01-01T00:00:07Z",
    ] {
        let empty = h.run(&format!("{threads} {bound}"), 0);
        assert_eq!(empty["data"]["items"], json!([]));
        assert_eq!(empty["data"]["gaps"], json!([]));
    }
    let unknown = h.run(&format!("{threads} --title absent"), 1);
    assert_eq!(unknown["data"]["items"], json!([]));
    assert_eq!(unknown["data"]["gaps"], partial["data"]["gaps"]);
    let mixed = h.run(&format!("{threads} --since 1970-01-01T00:00:07Z"), 1);
    assert_eq!(one(&mixed)["threadId"], "b");
    assert_eq!(mixed["data"]["gaps"], partial["data"]["gaps"]);
    h.run(&format!("thread read a --snapshot {pinned}"), 1);
    h.configure(&["a"], &["a"]);
    h.run(&next, 1);
    assert_eq!(one(&h.run(snaps, 0))["threadCount"], 1);
}

#[test]
fn open_dash_prefixed_ids() {
    let h = Home::new();
    let ids = ["--", "--json", "-a"];
    h.configure(&ids, &[]);
    h.host_sample("history", "by-id", &ids, false);
    let saved = h.run(BACKUP, 0);
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let cmd = format!(
        "thread list --snapshot {}",
        saved["data"]["snapshotId"].as_str().unwrap()
    );
    let list = h.run(&cmd, 0);
    let printed = human(&h, &cmd);
    let rows = list["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), ids.len());
    for (row, id) in rows.iter().zip(ids) {
        let v = &row["versions"][0];
        let [s, r, t] =
            [&v["snapshotId"], &v["versionId"], &row["threadId"]].map(|x| x.as_str().unwrap());
        assert_eq!(t, id);
        let read = format!("thread read --snapshot {s} --revision {r} -- {t}");
        assert!(printed.contains(&read));
        assert!(human(&h, &read).contains(&format!("会话 \"{id}\"")));
        for (cmd, ids) in [("turns", t.to_owned()), ("items", format!("{t} t"))] {
            let line = format!("thread {cmd} --snapshot {s} --revision {r} -- {ids}");
            assert!(human(&h, &line).contains("会话"));
            assert_eq!(h.run(&line, 0)["data"]["threadId"], id);
        }
        let opened = h.run(&read, 0);
        assert_eq!(opened["data"]["threadId"], id);
        assert_eq!(
            opened["data"]["versions"][0]["records"][2]["event"]["item"]["text"],
            format!("reply-{id}")
        );
    }
}

fn assert_empty_page(h: &Home, cmd: &str) {
    let before = files(&h.0);
    assert_eq!(
        h.run(cmd, 0)["data"],
        json!({"items":[],"nextCursor":null,"gaps":[]})
    );
    h.run(&format!("{cmd} --cursor end.20.invalid"), 1);
    assert_eq!(files(&h.0), before);
}

#[test]
fn snapshot_list_after_skipped_first_backup() {
    let h = Home::new();
    h.configure(&["a"], &[]);
    h.host("first", &["a"]);
    assert_eq!(h.run(BACKUP, 1)["data"]["skipped"], 1);
    remove_host(&h.0);
    assert_empty_page(&h, "snapshot list");
    h.run("thread list --snapshot absent", 1);
}

#[test]
fn snapshot_list_skips_unrelated_manifests_but_requires_catalog() {
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    let objects = files(&h.0.join("local"));
    let (manifest, original) = objects
        .iter()
        .find(|(_, bytes)| {
            serde_json::from_slice::<Value>(bytes).is_ok_and(|v| v["members"].is_array())
        })
        .unwrap();
    fs::write(manifest, b"broken").unwrap();
    h.run("snapshot list", 1);
    assert_empty_page(&h, "snapshot list --project other");
    fs::write(manifest, original).unwrap();
    let (head, _) = objects
        .iter()
        .find(|(p, _)| p.file_name().unwrap().to_str().unwrap().starts_with("ref-"))
        .unwrap();
    fs::remove_file(head).unwrap();
    h.run("snapshot list", 1);
    h.run("snapshot list --project other", 1);
}

#[test]
fn threads_sort_by_update_before_id_across_pages() {
    let h = Home::new();
    let ids = ["a", "b", "c", "d", "e"];
    h.configure(&ids, &[]);
    h.host_at("history", "by-id", &ids, false, |id| match id {
        "a" => 253_402_300_800,
        "b" => -62_167_219_201,
        "d" => -62_167_219_200,
        "e" => 253_402_300_799,
        _ => 8,
    });
    let saved = h.run(BACKUP, 0);
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let snapshot = saved["data"]["snapshotId"].as_str().unwrap();
    let cmd = format!("thread list --snapshot {snapshot} --limit 1");
    let mut page = h.run(&cmd, 0);
    let start = "0000-01-01T00:00:00Z";
    let end = "9999-12-31T23:59:59Z";
    for (id, time) in [
        ("e", json!(end)),
        ("c", json!("1970-01-01T00:00:08Z")),
        ("d", json!(start)),
        ("a", Value::Null),
        ("b", Value::Null),
    ] {
        let rows = page["data"]["items"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["threadId"], id);
        assert_eq!(row["updatedAt"], time);
        let t = row["threadId"].as_str().unwrap();
        let version = &row["versions"][0];
        let s = version["snapshotId"].as_str().unwrap();
        let r = version["versionId"].as_str().unwrap();
        assert_eq!([s, r], [snapshot, snapshot]);
        let read = h.run(&format!("thread read {t} --snapshot {s} --revision {r}"), 0);
        assert_eq!(
            read["data"]["versions"][0]["records"][2]["event"]["item"]["text"],
            format!("reply-{id}")
        );
        let cursor = &page["data"]["nextCursor"];
        assert_eq!(read["data"].get("updatedAt"), Some(&time));
        if id == "b" {
            assert!(cursor.is_null());
        } else {
            page = h.run(&format!("{cmd} --cursor {}", cursor.as_str().unwrap()), 0);
        }
    }
    let range = format!("thread list --snapshot {snapshot} --since {start} --until {end}");
    let partial = h.run(&range, 1);
    let items = partial["data"]["items"].as_array().unwrap();
    assert_eq!(
        items.iter().map(|t| &t["threadId"]).collect::<Vec<_>>(),
        ["c", "d"]
    );
    assert_eq!(
        partial["data"]["gaps"],
        json!([
            {"id":"a","reason":"unknownTime"},{"id":"b","reason":"unknownTime"}
        ])
    );
}

// QRY-01: macOS and Linux must retain the read grant through delivery.
// A subprocess gives this call a private HOME without changing other tests.
#[test]
fn in_process_delivery_holds_the_read_lock() {
    use macaron_adapters::storage::local::try_directory_lock;
    use macaron_runtime::local::LockMode;
    const CHILD: &str = "MACARON_TEST_DELIVERY_HOME";
    if let Some(home) = std::env::var_os(CHILD) {
        assert_eq!(std::env::var_os("HOME"), Some(home.clone()));
        let dir = PathBuf::from(home).join(".macaron");
        let exclusive = || try_directory_lock(&dir, LockMode::Exclusive);
        assert!(exclusive().is_some());
        let mut delivered = false;
        let status = macaron_cli::run(&["snapshot", "list", "--json"], |mut req| {
            req.platform = Some(macaron_adapters::PLATFORM);
            macaron_app_server::in_process::archive::run(
                &req,
                |_| panic!("read requested a decision"),
                |_| panic!("unexpected diagnostic"),
                |report| {
                    assert_eq!(report["success"], true);
                    assert_eq!(report["data"]["items"].as_array().unwrap().len(), 1);
                    assert!(exclusive().is_none());
                    delivered = true;
                },
            )
        });
        assert_eq!(status, 0);
        assert!(delivered && exclusive().is_some());
        return;
    }
    let h = Home::new();
    h.host("one", &["a"]);
    h.run(BACKUP, 0);
    remove_host(&h.0);
    let result = Command::new(std::env::current_exe().unwrap())
        .env_clear()
        .env(CHILD, &h.0)
        .env("HOME", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args([
            "--exact",
            "listing::in_process_delivery_holds_the_read_lock",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        "{result:?}"
    );
}
