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
    fs::remove_file(h.0.join("codex")).unwrap();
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
    h.run(&next, 1);
    h.configure(&ids, &["b"]);
    let mixed = h.run(&threads, 1);
    assert_eq!(one(&mixed)["threadId"], "b");
    assert_eq!(mixed["data"]["gaps"], partial["data"]["gaps"]);
    h.run(&format!("thread read a --snapshot {pinned}"), 1);
    h.configure(&["a"], &["a"]);
    h.run(&next, 1);
    assert_eq!(one(&h.run(snaps, 0))["threadCount"], 1);
}
