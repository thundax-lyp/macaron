use super::*;

#[test]
fn published_handles_recheck_policy_and_shared_assets() {
    use published::Published;
    use std::{cell::Cell, num::NonZeroUsize};
    let (identity, dir) = (Dir::new(), Dir::new());
    let device = identity.device();
    let id = device.source().id();
    let publish = |expected, text| {
        let out = save(&mut dir.open(), request(&device, expected), text).unwrap();
        out.version.unwrap().snapshot
    };
    let (a, b) = (publish(None, "first"), publish(Some(1), "second"));
    let store = dir.open();
    let before = (dir.files(), identity.files());
    let live = Cell::new(true);
    let current = || live.get();
    let view = Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a").unwrap(), [a.clone(), b.clone()]);
    let denied = Err(Access::Denied);
    assert_eq!(view.list("b"), denied);
    assert!(view.open("b", &a).is_err());
    assert!(view.open("a", &Uuid::new_v4().to_string()).is_err());
    let (mut sync, mut project, mut dataset) = (scope(id), scope(id), scope(id));
    sync.sync_id = "other";
    project.native_project = "elsewhere";
    dataset.dataset = "other";
    for other in [sync, project, dataset, scope(Uuid::new_v4())] {
        let wrong = Published::new(&store, other, &["a"], &current);
        assert_eq!(wrong.list("a"), denied);
        assert!(wrong.open("a", &a).is_err());
    }
    let restricted = Published::new(&store, scope(id), &[], &current);
    assert_eq!(restricted.list("a"), denied);
    assert!(restricted.open("a", &a).is_err());

    let size = NonZeroUsize::new(1).unwrap();
    let (old, first) = view.open("a", &a).unwrap();
    let (_, second) = view.open("a", &b).unwrap();
    assert_eq!(first.info.turns.unwrap().len(), 2);
    assert_eq!(second.reading.records[1].event["item"]["text"], "second");
    let page = old.first(size).unwrap();
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.records[0].event["turnId"], "0");
    let end = page.next.unwrap().resume(size).unwrap();
    assert!(end.next.is_none());
    assert_eq!(end.records[0].event["item"]["text"], "first");
    assert_eq!(old.attachment(0, 0).unwrap().blob, ObjectRef::seal(&png()));
    assert!(old.attachment(1, 0).is_err());
    let cursor = old.first(size).unwrap().next.unwrap();
    live.set(false);
    assert_eq!(view.list("a"), denied);
    assert!(view.open("a", &a).is_err());
    assert!(old.read().is_err());
    assert!(old.attachment(0, 0).is_err());
    assert!(cursor.resume(size).is_err());
    assert_eq!((dir.files(), identity.files()), before);

    live.set(true);
    let checks = Cell::new(0);
    let revoke = || {
        checks.set(checks.get() + 1);
        checks.get() < 4
    };
    assert!(Published::new(&store, scope(id), &["a"], &revoke)
        .open("a", &a)
        .is_err());
    assert_eq!(checks.get(), 4);
    let cursor = old.first(size).unwrap().next.unwrap();
    let files = dir.files();
    let (name, _) = files.iter().find(|(_, bytes)| *bytes == png()).unwrap();
    fs::write(dir.0.join(name), b"damaged").unwrap();
    let before = dir.files();
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert!(old.read().is_err());
    assert!(old.attachment(0, 0).is_err());
    assert!(cursor.resume(size).is_err());
    assert_eq!(dir.files(), before);
}

#[test]
fn published_list_reads_catalog_once_and_rechecks_head() {
    let (home, dir) = (Dir::new(), Dir::new());
    let device = home.device();
    let id = device.source().id();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    let mut ids = Vec::new();
    for n in 0..5 {
        let r = request(&device, (n > 0).then_some(n));
        let v = save(&mut dir.open(), r, &format!("reply-{n}")).unwrap();
        ids.push(v.version.unwrap().snapshot);
        store.gets.borrow_mut().clear();
        store.heads.borrow_mut().clear();
        let view = published::Published::new(&store, scope(id), &["a"], &|| true);
        assert_eq!(view.list("a").unwrap(), ids);
        let heads = store.heads.borrow();
        let reads = store.gets.borrow();
        assert_eq!(reads.iter().filter(|k| **k == heads[0].object).count(), 1);
        assert_eq!(heads.len(), 2);
        assert_eq!(heads[0], heads[1]);
    }
    store.gets.borrow_mut().clear();
    let current = || store.gets.borrow().len() < 2;
    let view = published::Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert_eq!(store.gets.borrow().len(), 2);
    store.gets.borrow_mut().clear();
    let advanced = std::cell::Cell::new(false);
    let current = || {
        if !store.gets.borrow().is_empty() && !advanced.replace(true) {
            save(&mut dir.open(), request(&device, Some(5)), "next").unwrap();
        }
        true
    };
    let view = published::Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert!(advanced.get());
    assert_eq!(versions(&dir.open(), &scope(id)).unwrap().len(), 6);
}

#[test]
fn excluded_snapshots_read_only_catalog_and_manifests() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    let publish = |n, text| {
        save(&mut dir.open(), request(&d, n), text)
            .unwrap()
            .version
            .unwrap()
            .manifest
            .key()
    };
    let manifests = [publish(None, "first"), publish(Some(1), "second")];
    let view = published::Published::new(&store, scope(d.source().id()), &["a"], &|| true);
    let query = published::Query {
        snapshot: None,
        projects: None,
        title: None,
        limit: 1,
        since: Some((253370764800, 0)),
        until: None,
    };
    let page = view.page("local-A", query, None).unwrap();
    assert!(page.items.is_empty() && page.next.is_none());
    let reads = store.gets.take();
    assert_eq!(reads[0], store.heads.borrow()[0].object);
    assert_eq!(&reads[1..], manifests);
    assert_eq!(store.heads.borrow().len(), 2);
}

#[test]
fn search_crosses_page_and_rechecks_grant() {
    search_across_pages(2);
}

#[test]
#[ignore = "pnpm test:extended access::search_crosses_100_once_per_page_and_rechecks_grant"]
fn search_crosses_100_once_per_page_and_rechecks_grant() {
    search_across_pages(100);
}

fn search_across_pages(limit: usize) {
    let page_size = limit.to_string();
    let (home, dir) = (Dir::new(), Dir::new());
    let device = home.device();
    let id = device.source().id();
    let names: Vec<_> = (0..=limit).map(|i| format!("t{i:03}")).collect();
    let ids: Vec<_> = names.iter().map(String::as_str).collect();
    let selected = || Scope {
        threads: &ids,
        ..scope(id)
    };
    let mut sample = project("");
    sample.threads = ids
        .iter()
        .map(|id| {
            let mut h = history(id, "--json");
            h.turns.remove(0);
            h.entries.remove(0);
            h
        })
        .collect();
    let mut r = request(&device, None);
    r.scope = selected();
    let v = publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        r,
        &sample,
        &mut Library(false),
        |_| false,
        |_| Decision::Confirm,
    )
    .unwrap()
    .version
    .unwrap();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    let run = |cursor: Option<&str>, current: &dyn Fn() -> bool| {
        let mut opts = std::collections::BTreeMap::from([
            ("snapshot", vec![v.snapshot.as_str()]),
            ("limit", vec![page_size.as_str()]),
        ]);
        if let Some(t) = cursor {
            opts.insert("cursor", vec![t]);
        }
        let view = published::Published::new(&store, selected(), &[], current);
        let req = history::Request {
            positional: &["--json"],
            options: &opts,
            since: None,
            until: None,
        };
        history::search(
            &req,
            &view,
            &json!({"syncId":"sync","target":"local-A"}),
            id,
            None,
        )
    };
    let first = run(None, &|| true).unwrap();
    let rows = first["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), limit);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["threadId"], ids[i])
    }
    let next = first["data"]["nextCursor"].as_str().unwrap();
    let reads = store.gets.borrow().len();
    assert_eq!(store.heads.borrow().len(), 2);
    assert_eq!(
        store
            .gets
            .borrow()
            .iter()
            .filter(|k| **k == v.manifest.key())
            .count(),
        1
    );
    store.gets.borrow_mut().clear();
    store.heads.borrow_mut().clear();
    assert!(run(Some(next), &|| false).is_none());
    assert!(store.gets.borrow().is_empty() && store.heads.borrow().is_empty());
    assert!(run(Some(next), &|| store.gets.borrow().len() < reads / 2).is_none());
    assert!(store.gets.borrow().len() < reads);
    store.gets.borrow_mut().clear();
    store.heads.borrow_mut().clear();
    let last = run(Some(next), &|| true).unwrap();
    assert_eq!(last["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(last["data"]["items"][0]["threadId"], ids[limit]);
    assert!(last["data"]["nextCursor"].is_null());
    assert_eq!(store.gets.borrow().len(), reads);
    assert_eq!(store.heads.borrow().len(), 2);
    assert!(run(Some(next), &|| store.heads.borrow().len() < 4).is_none());
}
