use super::*;

#[test]
fn local_review_recomputes_masked_input_and_target() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let p = project("password=FIRST");
    let req = || request(&d, None);
    let view = preview(&mut store, req(), &p);
    let id = view.id.unwrap();
    let answer = [(id.as_str(), "mask")];
    for change in 0..6 {
        let mut r = req();
        let mut changed = project("password=FIRST");
        match change {
            0 => changed = project("password=OTHER"),
            1 => changed.metadata["roots"] = json!(["elsewhere"]),
            2 => r.destination = "local-B",
            3 => r.scope.dataset = "other",
            4 => r.scope.sync_id = "other",
            _ => (),
        }
        let Review::Pending(next) = review_local(
            &mut store,
            r,
            &changed,
            (macaron_adapters::PLATFORM, &mut Library(true)),
            |_| true,
            (change == 5).then_some("mask"),
            Action::Answer(&answer),
        )
        .unwrap() else {
            panic!("stale decision")
        };
        assert!(next.id.is_some() && next.id.as_ref() != Some(&id));
    }
    assert!(dir.files().is_empty());
}

#[test]
fn local_review_requires_exactly_one_supported_choice() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let p = project("");
    let mut store = dir.open();
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    let mask = (id.as_str(), "mask");
    for (policy, answers, expected) in [
        (Some("original"), vec![mask], Error::Denied),
        (None, vec![], Error::Invalid),
        (None, vec![mask, mask], Error::Invalid),
        (None, vec![mask, (&id, "cancel")], Error::Invalid),
        (None, vec![(&id, "original")], Error::Invalid),
        (None, vec![(&id, "cancel")], Error::Cancelled),
        (None, vec![(&id, "defer")], Error::Paused),
    ] {
        let result = review_local(
            &mut store,
            request(&d, None),
            &p,
            (macaron_adapters::PLATFORM, &mut Library(true)),
            |_| true,
            policy,
            Action::Answer(&answers),
        );
        assert_eq!(result.err(), Some(expected));
    }
    assert!(dir.files().is_empty());
}

#[test]
fn local_review_rechecks_each_image_grant_and_digest() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let p = project("");
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    for (source, allow) in [(false, true), (true, false), (true, true)] {
        let Review::Pending(next) = review_local(
            &mut store,
            request(&d, None),
            &p,
            (macaron_adapters::PLATFORM, &mut Replacement(source)),
            |_| allow,
            None,
            Action::Answer(&[(&id, "mask")]),
        )
        .unwrap() else {
            panic!("stale image")
        };
        if source && allow {
            assert!(next.id.is_some_and(|new| new != id));
            assert_eq!(next.candidates, [0]);
        } else {
            assert!(next.id.is_none() && next.options.is_empty() && next.candidates.is_empty());
            assert_eq!(next.skipped, [(0, Skip::Media(Gap::Denied))]);
        }
    }
    assert!(dir.files().is_empty());
}

#[test]
fn local_review_checks_bytes_and_skips_unknown_dependency() {
    use macaron_runtime::risk::{Category, Gap as Unchecked};
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = Inspected(dir.open());
    let mut p = project("前 password=ABC password=密码 password='a\\b' 后");
    p.metadata["title"] = json!("password=PROJECTMARK");
    let item = json!({"type":"commandExecution","id":"x","command":"run --password CMDMARK",
        "aggregatedOutput":"token=SYNTHETIC123456","exitCode":0});
    let a = &mut p.threads[0];
    a.turns[1]["items"]
        .as_array_mut()
        .unwrap()
        .push(item.clone());
    a.entries[1].push(json!({"turnId":"1","item":item}));
    let mut b = history("b", "");
    let unknown = json!({"type":"future","id":"unresolved","text":"OMITMARK"});
    b.turns[0]["items"][0] = unknown.clone();
    b.entries[0][0]["item"] = unknown;
    p.threads.push(b);
    let req = || {
        let mut r = request(&d, None);
        r.scope.threads = &["a", "b"];
        r
    };
    let view = preview(&mut store, req(), &p);
    assert_eq!(view.candidates, [0]);
    assert_eq!(view.query_only, [0]);
    assert_eq!(view.skipped.len(), 1);
    assert_eq!(view.skipped[0].0, 1);
    assert_eq!(view.notice.risks.unchecked[&Unchecked::Unknown], 1);
    assert_eq!(view.notice.risks.counts[&Category::Password], 6);
    assert_eq!(view.notice.risks.counts[&Category::Token], 1);
    assert!(view.warning.contains("不可逆") && view.warning.contains("仅供查询"));
    safe(&format!("{view:?}"));
    let id = view.id.unwrap();
    let answer = [(id.as_str(), "mask")];
    let Review::Ready(checked) = review_local(
        &mut store,
        req(),
        &p,
        (macaron_adapters::PLATFORM, &mut Library(true)),
        |_| true,
        None,
        Action::Answer(&answer),
    )
    .unwrap() else {
        panic!("expected approval")
    };
    assert!(dir.files().is_empty());
    p.metadata["title"] = json!("password=OMITMARK");
    let result = checked.commit().unwrap();
    assert_eq!(result.exit_code(), 1);
    assert_eq!(result.skipped[0].0, "b");
    safe(&format!("{result:?}"));
    let mut evidence = String::new();
    for (_, bytes) in dir.files() {
        let text = String::from_utf8_lossy(&bytes);
        safe(&text);
        evidence.push_str(&text);
    }
    let expected = "前 password=*** password=****** password='****' 后";
    assert_eq!(evidence.matches(expected).count(), 2);
    assert_eq!(evidence.matches("password=*********").count(), 2);
    assert!(evidence.contains("run --password *******"));
    assert!(evidence.contains("token=***************"));
    let v = result.version.unwrap();
    let grant = locate(&dir.open(), &req().scope, &v, "a").unwrap();
    let read = reader::read(&dir.open(), &grant.source, |_| Ok(grant.clone())).unwrap();
    assert!(read.masked && read.degraded.is_empty());
    assert_eq!(
        read.records[2].event["item"]["aggregatedOutput"],
        "token=***************"
    );
    assert_eq!(versions(&store, &req().scope).unwrap(), [v]);
}

#[test]
fn local_review_inline_and_catalog_change() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let mut p = project("");
    let image = json!({"type":"image","url":concat!("data:image/png;base64,",
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=")});
    p.threads[0].turns[0]["items"][0]["content"][1] = image.clone();
    p.threads[0].entries[0][0]["item"]["content"][1] = image;
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    let answer = [(id.as_str(), "mask")];
    let mut check = |allow, expected| match review_local(
        &mut store,
        request(&d, expected),
        &p,
        (macaron_adapters::PLATFORM, &mut Library(false)),
        |_| allow,
        None,
        Action::Answer(&answer),
    )
    .unwrap()
    {
        Review::Pending(view) => view,
        Review::Ready(_) => panic!("stale approval"),
    };
    let denied = check(false, None);
    assert!(denied.id.is_none() && denied.candidates.is_empty());
    assert!(dir.files().is_empty());
    save(&mut dir.open(), request(&d, None), "other").unwrap();
    let before = dir.files();
    assert!(check(true, Some(1)).id.is_some_and(|new| new != id));
    assert_eq!(dir.files(), before);
}
