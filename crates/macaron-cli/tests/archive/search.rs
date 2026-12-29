use super::*;

#[test]
fn snapshot_search_timeline() {
    let h = Home::new();
    h.host_at("OnlyTitle", "timeline", &["a"], false, |_| 1797897600);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let before = files(&h.0);
    let range = "--since 2026-12-20T08:00:00+08:00 --until 2026-12-21T00:00:00Z";
    let query = |line: &str| h.run(&format!("thread {line} --snapshot {id}"), 0)["data"].clone();
    assert_eq!(query("list --title OnlyTitle")["items"][0]["threadId"], "a");
    assert_eq!(query(&format!("list {range}"))["items"], json!([]));
    for term in ["OnlyTitle", "sample", "beyond", "absent"] {
        assert_eq!(query(&format!("search {term} {range}"))["items"], json!([]));
    }
    assert_eq!(
        query("search beyond --since 2026-12-21T00:00:00Z")["items"][0]["threadId"],
        "a"
    );
    assert_eq!(
        query("search néedle --until 2026-12-20T00:00:00Z")["items"],
        json!([])
    );
    assert_eq!(
        query(&format!("search fallback {range}"))["items"][0]["threadId"],
        "a"
    );
    let result = query(&format!("search néedle --project sync {range}"));
    assert_eq!(result["items"].as_array().unwrap().len(), 1);
    assert_eq!(result["items"][0]["versions"][0]["versionId"], id);
    assert_eq!(result["items"][0]["snippet"], "跨日NéeDle");
    assert_eq!(result["gaps"], json!([]));
    let occ = format!("occurrences a néedle --revision {id} {range} --limit 1");
    assert!(
        human(&h, &format!("thread search néedle --snapshot {id}")).contains("thread occurrences")
    );
    assert!(human(&h, &format!("thread {occ} --snapshot {id}")).contains("thread turns"));
    let mut page = query(&occ);
    for (i, (turn, item, byte)) in [("before", "q", 6), ("after", "a", 4), ("after", "a", 12)]
        .iter()
        .enumerate()
    {
        let row = &page["items"][0];
        assert_eq!(row["turnId"], *turn);
        assert_eq!(row["itemId"], *item);
        assert_eq!(row["byteStart"], *byte);
        let jump = row["turnCursor"].as_str().unwrap();
        let turns = query(&format!("turns a --cursor {jump} --limit 1"));
        assert_eq!(turns["items"][0]["turnId"], *turn);
        if i == 0 {
            assert_eq!(turns["items"][0]["startedAt"], "2026-12-19T23:59:58+00:00");
            assert_eq!(row["timestamp"], "2026-12-20T00:00:00Z");
            assert!(query("items a before").to_string().contains("sample"));
            assert_eq!(
                query(&format!("turns a {range}"))["items"][0]["turnId"],
                "after"
            );
        }
        if i < 2 {
            let next = page["nextCursor"].as_str().unwrap();
            for wrong in [
                "occurrences a néedle --limit 1",
                "occurrences a other --limit 1",
                "search néedle",
            ] {
                assert!(h
                    .run(
                        &format!("thread {wrong} --snapshot {id} --cursor {next}"),
                        1
                    )
                    .get("data")
                    .is_none());
            }
            for wrong in [
                occ.replace("08:00:00", "08:00:01"),
                occ.replace("limit 1", "limit 2"),
                occ.replace("néedle", "other"),
            ] {
                assert!(h
                    .run(
                        &format!("thread {wrong} --snapshot {id} --cursor {next}"),
                        1
                    )
                    .get("data")
                    .is_none());
            }
            page = query(&format!("{occ} --cursor {next}"));
        } else {
            assert!(page["nextCursor"].is_null())
        }
    }
    assert_eq!(files(&h.0), before);
}

#[test]
fn snapshot_search_unknown_and_paging() {
    let h = Home::new();
    h.configure(&["a", "b"], &[]);
    h.host_sample("title", "needle --json", &["a", "b"], false);
    let v = h.run(BACKUP, 0);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    let flags = format!("thread search --snapshot {id} -- --json");
    assert_eq!(
        h.run(&flags, 0)["data"]["items"].as_array().unwrap().len(),
        2
    );
    assert!(human(&h, &flags).contains("thread occurrences"));
    let line = format!("thread search needle --snapshot {id} --limit 1");
    let first = h.run(&line, 0);
    assert_eq!(first["data"]["items"][0]["threadId"], "a");
    let next = first["data"]["nextCursor"].as_str().unwrap();
    let second = h.run(&format!("{line} --cursor {next}"), 0);
    assert_eq!(second["data"]["items"][0]["threadId"], "b");
    assert!(second["data"]["nextCursor"].is_null());
    for cmd in ["search needle", "occurrences a needle"] {
        let partial = h.run(
            &format!("thread {cmd} --snapshot {id} --since 2026-12-20"),
            1,
        );
        assert_eq!(partial["data"]["gaps"][0]["reason"], "unknownTime");
        assert_eq!(partial["data"]["items"], json!([]));
    }
    let occ = h.run(&format!("thread occurrences a needle --snapshot {id}"), 0);
    assert!(occ["data"]["items"][0]["timestamp"].is_null());
    assert_eq!(occ["data"]["items"][0]["itemId"], "v");
    h.configure(&["a"], &[]);
    for suffix in [
        format!("{line} --cursor {next}"),
        format!("thread occurrences b needle --snapshot {id}"),
    ] {
        assert!(h.run(&suffix, 1).get("data").is_none());
    }
}

#[test]
fn folded_terms_keep_original_offsets() {
    let h = Home::new();
    h.host_sample("title", "🙂ΟΣ ﬀ Straße ΟΣ", &["a"], false);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    assert_eq!(
        h.run(&format!("thread occurrences a f --snapshot {id}"), 0)["data"]["items"],
        json!([])
    );
    for (term, positions) in [
        ("ος", vec![4, 21]),
        ("οσ", vec![4, 21]),
        ("FF", vec![9]),
        ("STRASSE", vec![13]),
    ] {
        let found = h.run(&format!("thread search {term} --snapshot {id}"), 0);
        assert_eq!(found["data"]["items"][0]["snippet"], "🙂ΟΣ ﬀ Straße ΟΣ");
        let hits = h.run(&format!("thread occurrences a {term} --snapshot {id}"), 0);
        let rows = hits["data"]["items"].as_array().unwrap();
        assert_eq!(rows.len(), positions.len());
        for (row, position) in rows.iter().zip(positions) {
            assert_eq!(row["byteStart"], position);
            assert_eq!(row["itemId"], "v");
            let jump = row["turnCursor"].as_str().unwrap();
            assert_eq!(
                h.run(
                    &format!("thread turns a --snapshot {id} --cursor {jump}"),
                    0
                )["data"]["items"][0]["turnId"],
                "t"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn copy_search_navigation_preserves_control_characters() {
    let h = Home::new();
    let term = "tab\tline\n\u{202e}end\n\n";
    h.host_sample("title", &format!("前{term}后"), &["a"], false);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    fs::remove_dir(h.0.join("source")).unwrap();
    let bin = Path::new(env!("CARGO_BIN_EXE_macaron"));
    let run = |program: &Path, args: &[&str]| {
        let out = Command::new(program)
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env("PATH", bin.parent().unwrap())
            .current_dir(&h.0)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success() && out.stderr.is_empty());
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains(['\t', '\u{202e}']));
        text
    };
    for needle in [term, "tab\tline", "line\n\u{202e}end"] {
        let output = run(bin, &["thread", "search", needle, "--snapshot", id]);
        let cmd = output
            .lines()
            .find_map(|l| l.strip_prefix("逐次定位 "))
            .unwrap();
        let copied = run(Path::new("/bin/sh"), &["-c", cmd]);
        let direct = run(
            bin,
            &["thread", "occurrences", "a", needle, "--snapshot", id],
        );
        assert_eq!(copied, direct);
        assert!(copied.contains("条目 \"v\"") && copied.contains("展开轮次"));
    }
}
