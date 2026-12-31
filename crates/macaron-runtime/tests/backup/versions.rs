use super::*;

#[test]
fn offline_two_versions() {
    let replica = Dir::new();
    let id = {
        let (home, dir) = (Dir::new(), Dir::new());
        let device = home.device();
        let mut store = dir.open();
        let first = save(&mut store, request(&device, None), "").unwrap();
        assert_eq!(first.exit_code(), 0, "{:?}", first.skipped);
        let again = save(&mut store, request(&device, Some(1)), "").unwrap();
        assert!(!again.changed);
        assert_eq!(again.version, first.version);
        let next = save(&mut store, request(&device, Some(1)), "additional");
        assert!(next.unwrap().changed);
        for (file, data) in dir.files() {
            assert!(!String::from_utf8_lossy(&data).contains("SYNTHETIC"));
            fs::write(replica.0.join(file), data).unwrap();
        }
        device.source().id()
    };
    let s = scope(id);
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    verify(&replica, &s, &list[1], "additional");
    verify(&replica, &s, &list[0], "");
    let mut forged = list[0].clone();
    forged.manifest = list[1].manifest.clone();
    assert!(locate(&store, &s, &forged, "a").is_err());
    let mut wrong = scope(id);
    wrong.sync_id = "other";
    assert!(locate(&store, &wrong, &list[0], "a").is_err());
    assert!(locate(&store, &s, &list[0], "b").is_err());
    let grant = locate(&store, &s, &list[0], "a").unwrap();
    for (file, data) in replica.files() {
        if data == png() {
            fs::remove_file(replica.0.join(file)).unwrap();
        }
    }
    assert!(reader::read(&store, &grant.source, |_| Ok(grant.clone())).is_err());
}

#[test]
fn refusal_and_gaps() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let run = |r, available, allow, decision| {
        let mut s = dir.open();
        let mut lib = Library(available);
        publish(
            macaron_adapters::PLATFORM,
            &mut s,
            r,
            &project(""),
            &mut lib,
            |_| allow,
            |_| decision,
        )
    };
    for (choice, err) in [
        (Decision::Cancel, Error::Cancelled),
        (Decision::Defer, Error::Paused),
    ] {
        assert_eq!(run(request(&d, None), true, true, choice).unwrap_err(), err);
    }
    for (available, gap) in [(false, Gap::Eligible404), (true, Gap::Denied)] {
        let r = run(request(&d, None), available, false, Decision::Confirm).unwrap();
        assert_eq!(r.exit_code(), 1);
        assert_eq!(r.skipped[0].1, Skip::Media(gap));
        assert!(r.version.is_none());
    }
    let mut r = request(&d, None);
    r.scope.threads = &["other"];
    assert!(matches!(save(&mut store, r, ""), Err(Error::Denied)));
    assert!(store.is_empty().unwrap());
    let mut r = request(&d, None);
    r.scope.threads = &["a", "b"];
    let mut p = project("");
    p.threads.push(history("b", "excluded"));
    let mut lib = Library(true);
    let confirm = |_: &macaron_runtime::review::Notice| Decision::Confirm;
    p.threads[1].metadata["title"] = json!(false);
    p.threads[1].metadata["projectId"] = json!("other");
    let reject = |p: &Project| {
        let mut r = request(&d, None);
        r.scope.threads = &["a", "b"];
        publish(
            macaron_adapters::PLATFORM,
            &mut dir.open(),
            r,
            p,
            &mut Library(true),
            |_| true,
            |_| panic!(),
        )
        .unwrap_err()
    };
    assert_eq!(reject(&p), Error::Denied);
    p.threads[1].metadata["projectId"] = json!("project");
    p.metadata["title"] = json!(false);
    assert_eq!(reject(&p), Error::Invalid);
    assert!(store.is_empty().unwrap());
    p.metadata["title"] = json!(null);
    p.threads[1].metadata["title"] = json!(null);
    let partial = publish(
        macaron_adapters::PLATFORM,
        &mut store,
        r,
        &p,
        &mut lib,
        |_| true,
        confirm,
    )
    .unwrap();
    assert_eq!(partial.exit_code(), 1);
    assert_eq!(partial.skipped[0].0, "b");
    let v = partial.version.unwrap();
    verify(&dir, &scope(d.source().id()), &v, "");
    assert_eq!(skipped(&dir.open(), &scope(d.source().id()), &v), Ok(1));
    let before = dir.files();
    for (_, data) in &before {
        assert!(!String::from_utf8_lossy(data).contains("excluded"));
    }
    let cancelled = run(request(&d, Some(1)), true, true, Decision::Cancel);
    assert_eq!(cancelled.unwrap_err(), Error::Cancelled);
    assert_eq!(dir.files(), before);
}

#[test]
fn equal_masks_distinct_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut previous = None;
    let s = scope(d.source().id());
    for (i, tail) in ["password=FIRST", "password=OTHER"].iter().enumerate() {
        let saved = save(&mut dir.open(), request(&d, previous), tail).unwrap();
        assert!(saved.changed);
        previous = Some(i as u64 + 1);
        let before = dir.files();
        let retry = save(&mut dir.open(), request(&d, previous), tail).unwrap();
        assert!(!retry.changed);
        assert_eq!(retry.version, saved.version);
        assert_eq!(before, dir.files());
        let store = dir.open();
        let grant = locate(&store, &s, &saved.version.unwrap(), "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert_eq!(read.records[1].event["item"]["text"], "password=*****");
        let raw = serde_json::to_vec(&history("a", tail).entries).unwrap();
        let public_digest = serde_json::to_string(&ObjectRef::seal(&raw).sha256).unwrap();
        for (_, data) in before {
            let text = String::from_utf8_lossy(&data);
            assert!(!text.contains(&tail[9..]) && !text.contains(&public_digest));
            assert!(!data.windows(32).any(|w| w == [17; 32]));
        }
    }
    assert_eq!(
        versions(&dir.open(), &scope(d.source().id()))
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn metadata_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut p = project("");
    let mut previous = None;
    p.metadata["roots"] = json!(["/second", "/first"]);
    let cases = [
        ("one", "old", false),
        ("two", "old", false),
        ("two", "new", false),
        ("two", "new", true),
    ];
    for (i, (name, title, archived)) in cases.into_iter().enumerate() {
        p.metadata["name"] = json!(name);
        p.threads[0].metadata["title"] = json!(title);
        p.threads[0].archived = Some(archived);
        let saved = publish_project(&dir, request(&d, previous), &p);
        assert!(saved.changed);
        previous = Some(i as u64 + 1);
        p.metadata["updatedAt"] = json!(i);
        p.threads[0].metadata["status"] = json!("notLoaded");
        assert!(!publish_project(&dir, request(&d, previous), &p).changed);
    }
    let replica = Dir::new();
    for (file, data) in dir.files() {
        fs::write(replica.0.join(file), data).unwrap();
    }
    let s = scope(d.source().id());
    drop((d, home, dir, p));
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), cases.len());
    for (v, (name, title, archived)) in list.iter().zip(cases).rev() {
        let (project, thread) = metadata(&store, &s, v, "a").unwrap();
        assert_eq!(project.name.as_deref(), Some(name));
        assert_eq!(project.roots.unwrap(), ["/second", "/first"]);
        assert_eq!(thread.title.as_deref(), Some(title));
        assert_eq!(thread.archived, Some(archived));
        assert_eq!(metadata(&store, &s, v, "b"), Err(Error::Denied));
        verify(&replica, &s, v, "");
    }
}

#[test]
fn sensitive_metadata_is_query_only() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    p.metadata["title"] = json!("password=FIRST");
    p.metadata["archived"] = json!(true);
    p.threads[0].metadata["name"] = json!("password=THIRD");
    p.threads[0].metadata["cwd"] = json!("EXCLUDED");
    p.threads[0].entries[0][0]["item"]["content"][0]["text"] = json!("safe");
    p.threads[0].turns[0]["items"][0]["content"][0]["text"] = json!("safe");
    let run = |p: &Project, n, decision| {
        publish(
            macaron_adapters::PLATFORM,
            &mut dir.open(),
            request(&d, n),
            p,
            &mut Library(true),
            |_| true,
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), 2);
                decision
            },
        )
    };
    assert_eq!(
        run(&p, None, Decision::Cancel).unwrap_err(),
        Error::Cancelled
    );
    assert!(dir.files().is_empty());
    run(&p, None, Decision::Confirm).unwrap();
    p.metadata["title"] = json!("password=OTHER");
    assert!(run(&p, Some(1), Decision::Confirm).unwrap().changed);
    assert!(!run(&p, Some(2), Decision::Confirm).unwrap().changed);
    for (_, data) in dir.files() {
        for secret in ["FIRST", "OTHER", "THIRD", "EXCLUDED"] {
            assert!(!String::from_utf8_lossy(&data).contains(secret));
        }
    }
    let store = dir.open();
    for v in versions(&store, &s).unwrap() {
        let (project, thread) = metadata(&store, &s, &v, "a").unwrap();
        assert_eq!(project.archived, Some(true));
        assert_eq!(project.title.unwrap(), "*".repeat(14));
        assert_eq!(thread.name.unwrap(), "*".repeat(14));
        let grant = locate(&store, &s, &v, "a").unwrap();
        assert!(
            reader::read(&store, &grant.source, |_| Ok(grant.clone()))
                .unwrap()
                .masked
        );
    }
}

#[test]
fn turn_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut p = project("");
    let cases = [
        ("completed", 10, false),
        ("completed", 10, true),
        ("failed", 10, true),
        ("failed", 11, true),
    ];
    let mut previous = None;
    for (i, (status, start, empty)) in cases.into_iter().enumerate() {
        let h = &mut p.threads[0];
        h.turns[0]["status"] = json!(status);
        h.turns[0]["startedAt"] = json!(start);
        if empty && h.turns.len() == 1 {
            h.turns
                .push(json!({"id":"extra","status":"interrupted","items":[]}));
            h.entries.push(vec![]);
        }
        assert!(
            publish_project(&dir, request(&d, previous), &p).changed,
            "case {i}"
        );
        previous = Some(i as u64 + 1);
        assert!(!publish_project(&dir, request(&d, previous), &p).changed);
    }
    let replica = Dir::new();
    for (file, data) in dir.files() {
        fs::write(replica.0.join(file), data).unwrap();
    }
    let mut s = scope(d.source().id());
    drop((d, home, dir, p));
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), cases.len());
    for (v, (status, start, empty)) in list.iter().zip(cases).rev() {
        let turns = metadata(&store, &s, v, "a").unwrap().1.turns.unwrap();
        assert_eq!(turns.len(), 1 + usize::from(empty));
        assert_eq!(turns[0].id, "0");
        assert_eq!(turns[0].status, status);
        assert_eq!(turns[0].started_at, Some(TurnTime::Integer(start)));
        if empty {
            assert_eq!(turns[1].id, "extra");
            assert_eq!(turns[1].status, "interrupted");
            assert_eq!(turns[1].started_at, None);
        }
        verify(&replica, &s, v, "");
    }
    s.threads = &["b"];
    assert_eq!(metadata(&store, &s, &list[3], "a"), Err(Error::Denied));
}

#[test]
fn turn_only_mask() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    p.threads[0].turns = vec![json!({"id":"extra","status":"interrupted","items":[],
        "durationMs":42,"completedAt":"password=FIRST","metadata":{"cwd":"EXCLUDED"}})];
    p.threads[0].entries = vec![vec![]];
    let run = |p: &Project, n, decision| {
        publish(
            macaron_adapters::PLATFORM,
            &mut dir.open(),
            request(&d, n),
            p,
            &mut Library(false),
            |_| panic!(),
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), 1);
                decision
            },
        )
    };
    assert_eq!(
        run(&p, None, Decision::Cancel).unwrap_err(),
        Error::Cancelled
    );
    assert!(dir.files().is_empty());
    assert!(run(&p, None, Decision::Confirm).unwrap().changed);
    p.threads[0].turns[0]["completedAt"] = json!("password=OTHER");
    assert!(run(&p, Some(1), Decision::Confirm).unwrap().changed);
    assert!(!run(&p, Some(2), Decision::Confirm).unwrap().changed);
    let store = dir.open();
    for v in versions(&store, &s).unwrap() {
        let turns = metadata(&store, &s, &v, "a").unwrap().1.turns.unwrap();
        assert_eq!(turns[0].completed_at, Some(TurnTime::Text("*".repeat(14))));
        assert_eq!(turns[0].duration_ms, Some(42));
        let grant = locate(&store, &s, &v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert!(read.masked && read.records.is_empty());
    }
    let before = dir.files();
    for (_, data) in &before {
        for excluded in ["FIRST", "OTHER", "EXCLUDED", "\"items\""] {
            assert!(!String::from_utf8_lossy(data).contains(excluded));
        }
    }
    p.threads[0].turns[0]["startedAt"] = json!({"unverified":"EXCLUDED"});
    let skipped = run(&p, Some(2), Decision::Confirm).unwrap();
    assert_eq!(skipped.skipped, [("a".into(), Skip::InvalidTurns)]);
    assert_eq!(skipped.exit_code(), 1);
    assert!(!skipped.changed && skipped.version.is_none());
    p.threads[0].turns[0]["startedAt"] = json!(null);
    p.threads[0].turns[0]["id"] = json!("password=THIRD");
    let skipped = run(&p, Some(2), Decision::Confirm).unwrap();
    assert_eq!(skipped.skipped, [("a".into(), Skip::InvalidTurns)]);
    assert_eq!(skipped.exit_code(), 1);
    assert!(!skipped.changed && skipped.version.is_none());
    assert_eq!(before, dir.files());
}

#[test]
fn roots_are_snapshot_only() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    let item = json!({"type":"agentMessage","id":"u","text":"see /first/file"});
    p.threads[0].entries[0][0]["item"] = item.clone();
    p.threads[0].turns[0]["items"][0] = item;
    p.metadata["roots"] = json!(["/first", "/second"]);
    let first = publish_project(&dir, request(&d, None), &p)
        .version
        .unwrap();
    let before = dir.files();
    let run = |p: &Project, hits| {
        publish(
            macaron_adapters::PLATFORM,
            &mut dir.open(),
            request(&d, Some(1)),
            p,
            &mut Library(true),
            |_| true,
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), hits);
                Decision::Confirm
            },
        )
        .unwrap()
    };
    for (roots, hits) in [
        (json!(["/second", "/first"]), 0),
        (json!(["/first/.", "/second/"]), 0),
        (json!(["/bound"]), 0),
        (json!(["/bound", "password=FIRST"]), 1),
    ] {
        p.metadata["roots"] = roots;
        let view = preview(&mut dir.open(), request(&d, Some(1)), &p);
        assert!(view.query_only.is_empty());
        assert_eq!(view.reused.as_ref(), Some(&first));
        assert!(view.id.is_none() && view.options.is_empty());
        assert_eq!(view.notice.risks.counts.values().sum::<usize>(), hits);
        let retry = run(&p, hits);
        assert!(!retry.changed);
        assert_eq!(retry.version.as_ref(), Some(&first));
        assert_eq!(dir.files(), before);
    }

    let next = history("a", "see /bound/file");
    p.threads[0].turns.push(next.turns[1].clone());
    p.threads[0].entries.push(next.entries[1].clone());
    let view = preview(&mut dir.open(), request(&d, Some(1)), &p);
    assert!(view.id.is_some());
    assert_eq!(view.query_only, [0]);
    assert!(run(&p, 1).changed);
    let store = dir.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    let before = dir.files();
    p.metadata["roots"] = json!(["/clean"]);
    let view = preview(&mut dir.open(), request(&d, Some(2)), &p);
    assert_eq!(view.query_only, [0]);
    assert!(view.id.is_none() && view.options.is_empty());
    assert!(view.notice.risks.counts.is_empty());
    assert_eq!(view.reused.as_ref(), Some(&list[1]));
    let retry = publish_project(&dir, request(&d, Some(2)), &p);
    assert_eq!(retry.version.as_ref(), Some(&list[1]));
    assert_eq!(dir.files(), before);
    for (i, v) in list.iter().enumerate() {
        let roots = metadata(&store, &s, v, "a").unwrap().0.roots.unwrap();
        assert_eq!(
            roots,
            [["/first", "/second"], ["/bound", "**************"]][i]
        );
        let grant = locate(&store, &s, v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert_eq!(read.masked, i == 1);
        let events: Vec<_> = read.records.iter().map(|r| &r.event).collect();
        assert_eq!(
            events,
            p.threads[0].entries[..=i]
                .iter()
                .flatten()
                .collect::<Vec<_>>()
        );
    }
    for (_, data) in dir.files() {
        assert!(!String::from_utf8_lossy(&data).contains("FIRST"));
    }
}

#[test]
fn invalid_thread_is_skipped() {
    let home = Dir::new();
    let d = home.device();
    for key in ["id", "title", "name"] {
        let dir = Dir::new();
        let mut p = project("kept");
        let mut b = history("b", "EXCLUDED");
        b.turns.remove(0);
        b.entries.remove(0);
        if key == "id" {
            b.turns[0]["id"] = json!("password=THIRD");
            b.entries[0][0]["turnId"] = json!("password=THIRD");
        } else {
            b.metadata[key] = json!(["INVALID"]);
        }
        p.threads.insert(0, b);
        let run = |expected| {
            let mut r = request(&d, expected);
            r.scope.threads = &["a", "b"];
            publish_project(&dir, r, &p)
        };
        let first = run(None);
        assert!(first.changed);
        assert_eq!(first.exit_code(), 1);
        let reason = if key == "id" {
            Skip::InvalidTurns
        } else {
            Skip::InvalidMetadata
        };
        assert_eq!(first.skipped, [("b".into(), reason)]);
        let v = first.version.unwrap();
        let mut s = scope(d.source().id());
        s.threads = &["a", "b"];
        verify(&dir, &s, &v, "kept");
        assert_eq!(skipped(&dir.open(), &s, &v), Ok(1));
        assert!(matches!(
            locate(&dir.open(), &s, &v, "b"),
            Err(Error::Denied)
        ));
        let before = dir.files();
        for (_, data) in &before {
            for excluded in ["THIRD", "INVALID", "EXCLUDED"] {
                assert!(!String::from_utf8_lossy(data).contains(excluded));
            }
        }
        let retry = run(Some(1));
        assert!(!retry.changed);
        assert_eq!(retry.exit_code(), 1);
        assert_eq!(retry.skipped, first.skipped);
        assert_eq!(retry.version, Some(v));
        assert_eq!(dir.files(), before);
    }
}

#[test]
fn escaped_metadata_offline() {
    let replica = Dir::new();
    let safe = "路径\\\"\n";
    let id = {
        let (home, dir) = (Dir::new(), Dir::new());
        let d = home.device();
        let mut p = project("");
        p.metadata["name"] = json!(safe);
        p.metadata["title"] = json!("password=FIRST\\TAIL");
        p.metadata["roots"] = json!([safe, "password=FIRST\"TAIL"]);
        p.threads[0].metadata["title"] = json!("password=FIRST\nTAIL");
        p.threads[0].turns = vec![json!({"id":"extra","status":"completed","items":[],
            "startedAt":safe,"completedAt":"password=FIRST\\\"\n尾"})];
        p.threads[0].entries = vec![vec![]];
        for (n, name) in [(None, "password=FIRST"), (Some(1), "password=OTHER\u{1}")] {
            p.threads[0].metadata["name"] = json!(name);
            let out = publish(
                macaron_adapters::PLATFORM,
                &mut dir.open(),
                request(&d, n),
                &p,
                &mut Library(false),
                |_| panic!(),
                |notice| {
                    assert_eq!(notice.risks.counts.values().sum::<usize>(), 5);
                    Decision::Confirm
                },
            )
            .unwrap();
            assert!(out.changed && out.exit_code() == 0);
            assert_eq!(p.threads[0].metadata["name"], name);
        }
        for (file, data) in dir.files() {
            for marker in ["FIRST", "OTHER", "TAIL", "尾"] {
                assert!(!String::from_utf8_lossy(&data).contains(marker));
            }
            fs::write(replica.0.join(file), data).unwrap();
        }
        d.source().id()
    };
    let store = replica.open();
    let s = scope(id);
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    for (v, width) in list.iter().zip([14, 20]).rev() {
        let (project, thread) = metadata(&store, &s, v, "a").unwrap();
        assert_eq!(project.name.as_deref(), Some(safe));
        assert_eq!(project.title.unwrap(), "*".repeat(20));
        assert_eq!(project.roots.unwrap(), [safe, &"*".repeat(20)]);
        assert_eq!(thread.title.unwrap(), "*".repeat(20));
        assert_eq!(thread.name.unwrap(), "*".repeat(width));
        let turns = thread.turns.unwrap();
        assert_eq!(turns[0].started_at, Some(TurnTime::Text(safe.into())));
        assert_eq!(turns[0].completed_at, Some(TurnTime::Text("*".repeat(23))));
        let grant = locate(&store, &s, v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert!(read.masked && read.records.is_empty());
    }
}
