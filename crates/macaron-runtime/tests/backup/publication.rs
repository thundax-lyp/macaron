use super::*;

#[test]
fn failure_race_and_lost_ack() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let first = save(&mut dir.open(), request(&d, None), "").unwrap();
    let old = first.version.unwrap();
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    let failed = save(&mut store, request(&d, Some(1)), "broken");
    assert_eq!(failed.unwrap_err(), Error::Storage(Fault::Denied));
    assert_eq!(store.swaps, 0);
    let visible = versions(&dir.open(), &s).unwrap();
    assert_eq!(visible, std::slice::from_ref(&old));
    verify(&dir, &s, &old, "");
    let loser = publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        request(&d, Some(1)),
        &project("loser"),
        &mut Library(true),
        |_| true,
        |_| {
            save(&mut dir.open(), request(&d, Some(1)), "winner").unwrap();
            Decision::Confirm
        },
    );
    assert!(matches!(loser, Err(Error::Storage(Fault::Conflict))));
    let list = versions(&dir.open(), &s).unwrap();
    assert_eq!(list.len(), 2);
    verify(&dir, &s, &list[1], "winner");
    let Err(Error::Unknown(pin)) = save(&mut store, request(&d, Some(2)), "lost") else {
        panic!()
    };
    assert_eq!(store.swaps, 1);
    let latest = versions(&dir.open(), &s).unwrap();
    assert_eq!(latest, [old, list[1].clone(), pin]);
    for (v, tail) in latest.iter().zip(["", "winner", "lost"]) {
        verify(&dir, &s, v, tail);
    }
}

#[test]
fn retry_first_publication() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    assert_eq!(
        save(&mut store, request(&d, None), "").unwrap_err(),
        Error::Storage(Fault::Denied)
    );
    assert_eq!((store.puts, store.swaps), (4, 0));
    drop(store);
    assert!(!dir.open().is_empty().unwrap());
    assert_eq!(
        versions(&dir.open(), &s),
        Err(Error::Storage(Fault::Missing))
    );
    let before = dir.files();
    let mut wrong = request(&d, None);
    wrong.destination = "local-B";
    assert_eq!(
        save(&mut dir.open(), wrong, "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    let mut wrong = request(&d, None);
    wrong.comparison_key = &[42; 32];
    assert_eq!(
        save(&mut dir.open(), wrong, "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(before, dir.files());
    let v = save(&mut dir.open(), request(&d, None), "")
        .unwrap()
        .version
        .unwrap();
    verify(&dir, &s, &v, "");
    for (file, _) in dir.files() {
        if file.to_str().unwrap().starts_with("ref-") {
            fs::remove_file(dir.0.join(file)).unwrap();
        }
    }
    let other = Dir::new();
    fs::write(other.0.join("foreign"), b"unrelated").unwrap();
    let forged = Dir::new();
    forged
        .open()
        .put(&Key::Named("backup:first".into()), &[0; 32])
        .unwrap();
    for target in [&dir, &other, &forged] {
        let before = target.files();
        assert_eq!(
            save(&mut target.open(), request(&d, None), "").unwrap_err(),
            Error::Storage(Fault::Conflict)
        );
        assert_eq!(before, target.files());
    }
}

#[test]
fn first_race_and_unknown() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut winner = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 4,
        swaps: 0,
        full_marker: false,
        deny_cas: false,
    };
    let loser = publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        request(&d, None),
        &project("loser"),
        &mut Library(true),
        |_| true,
        |_| {
            let Err(Error::Unknown(pin)) = save(&mut winner, request(&d, None), "winner") else {
                panic!()
            };
            assert_eq!(winner.swaps, 1);
            assert_eq!(versions(&dir.open(), &s).unwrap(), [pin]);
            Decision::Confirm
        },
    );
    assert_eq!(loser.unwrap_err(), Error::Storage(Fault::Conflict));
    let before = dir.files();
    assert_eq!(
        save(&mut dir.open(), request(&d, None), "again").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(dir.files(), before);
    verify(&dir, &s, &versions(&dir.open(), &s).unwrap()[0], "winner");
}

#[test]
fn denied_after_first_seal_preserves_unpublished_catalog() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 4,
        swaps: 0,
        full_marker: false,
        deny_cas: true,
    };
    let req = request(&d, None);
    let expected = req.snapshot.to_string();
    assert_eq!(
        save(&mut store, req, "").unwrap_err(),
        Error::Storage(Fault::Denied)
    );
    assert_eq!(store.swaps, 1);
    let pin: ObjectRef = serde_json::from_slice(
        &store
            .get(&Key::Named("backup:first:closed".into()))
            .unwrap(),
    )
    .unwrap();
    let catalog = store.get(&pin.key()).unwrap();
    assert_eq!(ObjectRef::seal(&catalog), pin);
    let saved: serde_json::Value = serde_json::from_slice(&catalog).unwrap();
    assert_eq!(saved["versions"][0]["snapshot"], expected);
    assert_eq!(
        versions(&dir.open(), &scope(d.source().id())),
        Err(Error::Storage(Fault::Missing))
    );
    // Without formal journal proof, the generic writer must remain closed.
    let before = dir.files();
    assert_eq!(
        save(&mut dir.open(), request(&d, None), "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(before, dir.files());
}

#[test]
fn quota_before_single_project_marker() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let publish = |store: &mut dyn ObjectStore, expected, tail: &str| {
        let p = project(tail);
        let id = preview(store, request(&d, expected), &p).id.unwrap();
        let Review::Ready(handle) = review_local(
            store,
            request(&d, expected),
            &p,
            (macaron_adapters::PLATFORM, &mut Library(true)),
            |_| true,
            None,
            Action::Answer(&[(&id, "mask")]),
        )
        .unwrap() else {
            panic!()
        };
        handle.commit()
    };
    let old = publish(&mut dir.open(), None, "").unwrap().version.unwrap();
    let mut full = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 4,
        swaps: 0,
        deny_cas: false,
        full_marker: true,
    };
    assert_eq!(
        publish(&mut full, Some(1), "next").unwrap_err(),
        Error::Storage(Fault::Capacity)
    );
    assert_eq!(full.swaps, 0);
    assert_eq!(
        versions(&dir.open(), &s).unwrap(),
        std::slice::from_ref(&old)
    );
    verify(&dir, &s, &old, "");
    let next = publish(&mut dir.open(), Some(1), "next")
        .unwrap()
        .version
        .unwrap();
    assert_eq!(versions(&dir.open(), &s).unwrap(), [old, next.clone()]);
    verify(&dir, &s, &next, "next");
}
