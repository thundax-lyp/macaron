// SEL-02-03 applies the same isolation rules on macOS, Linux and Windows. Recompute the outer checksum
// deliberately so every inner violation must fail on its own.
use super::*;
use crate::objects::Record;

fn specimen() -> Package {
    let id = || Uuid::new_v4().to_string();
    let thread = id();
    let snapshot = id();
    let records = vec![
        Record {
            event: json!({"turnId":"t","item":{"id":"u","type":"userMessage","content":[{"type":"text","text":"prefix"}]}}),
            assets: vec![],
        },
        Record {
            event: json!({"turnId":"t","item":{"id":"a","type":"agentMessage","text":"selected"}}),
            assets: vec![],
        },
    ];
    let src = source(&thread, &snapshot);
    let archive = segments::encode(src.clone(), &records, 1).unwrap();
    let mut store = Memory::default();
    for b in archive.segments.iter().chain(&archive.messages) {
        put(&mut store, b).unwrap();
    }
    let index = put(&mut store, &archive.index.bytes().unwrap()).unwrap();
    let receipt = put(
        &mut store,
        &encode(&json!({"index":index,"masked":0})).unwrap(),
    )
    .unwrap();
    let project = ProjectInfo {
        name: None,
        title: None,
        roots: Some(vec!["/source".into()]),
        archived: Some(false),
    };
    let info = ThreadInfo {
        name: None,
        title: None,
        archived: Some(false),
        turns: Some(vec![crate::session::TurnInfo {
            inherited: None,
            id: "t".into(),
            status: "completed".into(),
            started_at: None,
            completed_at: None,
            duration_ms: None,
        }]),
    };
    let mut content = archive.segments.concat();
    content.extend(encode(&(project.business(), &info)).unwrap());
    let member = Member {
        thread,
        receipt,
        content: ObjectRef::seal(&content),
        info,
        original: Some(Original {
            cwd: "/source".into(),
            records: MediaIndex::Absent.seal(&records).unwrap(),
            media: MediaIndex::Absent,
        }),
        masked: 0,
        business: [0; 32],
        updated_at: None,
    };
    let data = crate::redaction::reopen(&store, &member.receipt, &src).unwrap();
    let objects = closure(&store, &project, &member, &data).unwrap();
    Package {
        format: "macaron.single.1".into(),
        proof: Completion {
            version: VersionRef {
                device: id(),
                dataset: id(),
                snapshot,
                manifest: ObjectRef::seal(b"manifest"),
            },
            generation: 1,
            catalog: ObjectRef::seal(b"catalog"),
            sync: hash(b"sync"),
            native: id(),
        },
        project,
        member,
        publication: Publication::Original,
        objects,
    }
}
#[test]
fn single_pack_exact_closure() {
    let p = specimen();
    let opened = inspect(macaron_adapters::PLATFORM, &p.encode().unwrap()).unwrap();
    assert_eq!(opened.report()["coverage"], json!([p.member.thread]));
    assert_eq!(opened.items.as_array().unwrap().len(), 2);
    for key in p.objects.keys() {
        let (_, mut broken): (String, Package) = decode(&p.encode().unwrap()).unwrap();
        broken.objects.remove(key);
        assert!(inspect(macaron_adapters::PLATFORM, &broken.encode().unwrap()).is_none());
    }
    let mut p = p;
    p.objects
        .insert(hash(b"source tail"), STANDARD.encode(b"source tail"));
    assert!(inspect(macaron_adapters::PLATFORM, &p.encode().unwrap()).is_none());
}
#[test]
fn single_pack_binding_and_eligibility() {
    let reject = |change: fn(&mut Package)| {
        let mut p = specimen();
        change(&mut p);
        assert!(inspect(macaron_adapters::PLATFORM, &p.encode().unwrap()).is_none());
    };
    reject(|p| p.proof.version.snapshot = Uuid::new_v4().to_string());
    reject(|p| p.member.thread = Uuid::new_v4().to_string());
    reject(|p| p.publication = Publication::Mask);
    reject(|p| p.member.original = None);
    reject(|p| p.member.original.as_mut().unwrap().records.sha256[0] ^= 1);
    reject(|p| p.member.masked = 1);
    reject(|p| p.member.info.title = Some("unrelated".into()));
    reject(|p| p.format = "macaron.single.2".into());
    let mut p = specimen();
    p.member.original = None;
    p.publication = Publication::Mask;
    let checked = inspect(macaron_adapters::PLATFORM, &p.encode().unwrap()).unwrap();
    assert_eq!(checked.report()["queryOnly"], true);
    assert_eq!(checked.items, json!([]));
}

#[test]
fn newer_requires_a_complete_strict_prefix_and_matching_identity() {
    let mut p = specimen();
    let dir = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    (macaron_adapters::PLATFORM.files.create_dir)(&dir).unwrap();
    persist(
        macaron_adapters::PLATFORM,
        &dir.join("setup.json"),
        &json!({"version":2,"dataset":Uuid::new_v4()}),
    )
    .unwrap();
    let thread = &p.member.thread;
    let key = digest(json!(["single-v1", p.proof.version.dataset, thread]));
    let path = dir.join(format!("single-{key}"));
    let old = json!([p.proof, {}, 1, 2, thread]);
    let intent = json!({"association":old,"turnHashes":["A","B"],"sha256":"package"});
    let id = Uuid::new_v4().to_string();
    let ready = json!({"target":id,"payload":digest(json!([intent,id]))});
    persist(macaron_adapters::PLATFORM, &path, &intent).unwrap();
    persist(
        macaron_adapters::PLATFORM,
        &path.with_extension("created"),
        &json!(id),
    )
    .unwrap();
    persist(
        macaron_adapters::PLATFORM,
        &path.with_extension("ready"),
        &ready,
    )
    .unwrap();
    persist(
        macaron_adapters::PLATFORM,
        &path.with_extension(&p.proof.version.snapshot),
        &json!([ready, "package"]),
    )
    .unwrap();
    p.proof.generation += 1;
    p.proof.version.snapshot = Uuid::new_v4().to_string();
    let restore = Restore {
        home: &dir,
        host: &dir,
        from_default: false,
        map: &[],
        replica: Replica {
            connection: None,
            root: &dir,
            snapshot: &p.proof.version.snapshot,
            thread,
        },
    };
    let a = json!([p.proof, {}, 1, 2, thread]);
    let check =
        |a: &Value, h: Value| restore.route(macaron_adapters::PLATFORM, &dir, a, &h, "new", true);
    let good = json!(["A", "B", "C"]);
    let route = check(&a, good.clone()).unwrap();
    assert_eq!(route.prior[0][0], id);
    assert_ne!(route.key, key);
    for h in [
        json!(["A"]),
        json!(["A", "B"]),
        json!(["A", "C", "D"]),
        json!(["B", "A", "C"]),
    ] {
        assert!(check(&a, h).is_none());
    }
    for field in ["device", "snapshot"] {
        let mut changed = a.clone();
        changed[0]["version"][field] = if field == "snapshot" {
            old[0]["version"]["snapshot"].clone()
        } else {
            json!(Uuid::new_v4())
        };
        assert!(check(&changed, good.clone()).is_none());
    }
    let mut changed = a.clone();
    changed[0]["generation"] = json!(1);
    assert!(check(&changed, good.clone()).is_none());
    changed = a.clone();
    changed[2] = json!(42);
    assert!(check(&changed, good.clone()).is_none());
    std::fs::remove_file(path.with_extension("ready")).unwrap();
    assert!(check(&a, good).is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

mod syn04 {
    use super::*;
    use succession::{Fork, Route};

    struct Sandbox(PathBuf);
    impl Sandbox {
        fn new() -> Self {
            let path = std::env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string());
            (macaron_adapters::PLATFORM.files.create_dir)(&path).unwrap();
            persist(
                macaron_adapters::PLATFORM,
                &path.join("setup.json"),
                &json!({"version":2,"dataset":Uuid::new_v4()}),
            )
            .unwrap();
            Self(path)
        }
    }
    impl Drop for Sandbox {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap()
        }
    }

    fn sample(
        store: &mut Local,
        base: Option<&Verified>,
        branch: &str,
        texts: &[&str],
        masked: usize,
    ) -> Verified {
        let mut p = specimen();
        let thread = if branch == "A" {
            "thread-a"
        } else {
            "thread-b"
        };
        let mut turns = vec![];
        let mut records = vec![];
        if let Some(b) = base {
            p.proof.sync = b.proof.sync.clone();
            p.proof.version.dataset = b.proof.version.dataset.clone();
        }
        p.proof.version.device = if branch == "A" {
            Uuid::from_u128(1)
        } else {
            Uuid::from_u128(2)
        }
        .to_string();
        p.proof.native = branch.to_string();
        p.proof.generation = texts.len();
        for (i, text) in texts.iter().enumerate() {
            let mut turn = p.member.info.turns.as_ref().unwrap()[0].clone();
            turn.id = format!("t{i}");
            if i == 0 && branch == "B" {
                let b = base.unwrap();
                turn.inherited = Some(OriginTurn {
                    dataset: b.proof.version.dataset.clone(),
                    device: b.proof.version.device.clone(),
                    snapshot: b.proof.version.snapshot.clone(),
                    thread: b.member.thread.clone(),
                    turn: turn.id.clone(),
                });
            }
            records.push(Record{event:json!({"threadId":thread,"turnId":turn.id,"item":{"type":"agentMessage","text":text,"id":format!("item-{i}")}}),assets:vec![]});
            turns.push(turn);
        }
        p.member.thread = thread.into();
        p.member.info.turns = Some(turns);
        let src = source(thread, &p.proof.version.snapshot);
        let archive = segments::encode(src.clone(), &records, 1).unwrap();
        for bytes in archive.segments.iter().chain(&archive.messages) {
            put(store, bytes).unwrap();
        }
        let index = put(store, &archive.index.bytes().unwrap()).unwrap();
        p.member.receipt = put(
            store,
            &encode(&json!({"index":index,"masked":masked})).unwrap(),
        )
        .unwrap();
        let mut content = archive.segments.concat();
        content.extend(encode(&(p.project.business(), &p.member.info)).unwrap());
        p.member.content = ObjectRef::seal(&content);
        p.member.original.as_mut().unwrap().records = MediaIndex::Absent.seal(&records).unwrap();
        let data = crate::redaction::reopen(store, &p.member.receipt, &src).unwrap();
        Verified {
            selection: json!([1, p.proof, p.member.thread]),
            proof: p.proof,
            member: p.member,
            project: p.project,
            data,
            head: ObjectRef::seal(b"head"),
        }
    }

    fn association(v: &Verified) -> Value {
        json!([v.proof, {}, 1, 2, v.member.thread])
    }
    fn lookup(dir: &Path, v: &Verified) -> Option<Route> {
        let restore = Restore {
            home: dir,
            host: dir,
            from_default: false,
            map: &[],
            replica: Replica {
                connection: None,
                root: dir,
                thread: &v.member.thread,
                snapshot: &v.proof.version.snapshot,
            },
        };
        restore.route(
            macaron_adapters::PLATFORM,
            dir,
            &association(v),
            &succession::history(v)?,
            "cross",
            false,
        )
    }
    fn save(
        dir: &Path,
        store: &Local,
        ancestor: &Verified,
        main: &Verified,
        incoming: &Verified,
    ) -> Option<Value> {
        lookup(dir, incoming)?.preserve(
            macaron_adapters::PLATFORM,
            dir,
            &Fork {
                ancestor,
                main,
                incoming,
            },
            &association(incoming),
            "cross",
            (store, dir),
        )
    }

    #[test]
    fn exchange_and_reopen_without_source() {
        for reverse in [false, true] {
            let source = Sandbox::new();
            let mut store = macaron_adapters::PLATFORM.open(&source.0).unwrap();
            let a = Sandbox::new();
            let b = Sandbox::new();
            let base = sample(&mut store, None, "A", &["root"], 0);
            let a1 = sample(&mut store, Some(&base), "A", &["root", "A1"], 0);
            let b1 = sample(&mut store, Some(&base), "B", &["root", "B1"], 0);
            let b2 = sample(&mut store, Some(&base), "B", &["root", "B1", "B2"], 0);
            let order = if reverse { [&b2, &b1] } else { [&b1, &b2] };
            let back = save(&b.0, &store, &base, &b1, &a1).unwrap();
            assert_eq!(back["side"]["main"], "thread-b");
            assert_eq!(back["side"]["logical"], "thread-a");
            for v in order {
                let saved = save(&a.0, &store, &base, &a1, v).unwrap();
                assert_eq!(saved["side"]["main"], "thread-a");
                assert_eq!(saved["side"]["logical"], "thread-a");
                assert_eq!(save(&a.0, &store, &base, &a1, v).unwrap(), saved);
            }
            drop(store);
            drop(source);
            for (dir, v, expected, count) in [
                (&a.0, &b1, "B1", 2),
                (&a.0, &b2, "B2", 2),
                (&b.0, &a1, "A1", 1),
            ] {
                let r = lookup(dir, v).unwrap();
                assert_eq!(r.sides.len(), count);
                let a = association(v);
                assert!(
                    succession::read_side(macaron_adapters::PLATFORM, dir, &a, || false).is_none()
                );
                let (h, _) =
                    succession::read_side(macaron_adapters::PLATFORM, dir, &a, || true).unwrap();
                assert_eq!(h.reading.records.len(), v.proof.generation);
                assert_eq!(
                    h.reading.records.last().unwrap().event["item"]["text"],
                    expected
                );
                assert_eq!(h.reading.records[0].event["item"]["text"], "root");
            }
        }
    }

    #[test]
    fn insufficient_evidence_and_failed_save() {
        let src = Sandbox::new();
        let mut store = macaron_adapters::PLATFORM.open(&src.0).unwrap();
        let a = Sandbox::new();
        let base = sample(&mut store, None, "A", &["root"], 0);
        let a1 = sample(&mut store, Some(&base), "A", &["root", "A1"], 0);
        let attempt = |v: &Verified, s: &Local| save(&a.0, s, &base, &a1, v);
        for (first, last, masked) in [
            ("edit", "B1", 0),
            ("root", "A1", 1),
            ("root", "B1", 1),
            ("root", "A1", 0),
        ] {
            let v = sample(&mut store, Some(&base), "B", &[first, last], masked);
            assert!(attempt(&v, &store).is_none());
        }
        let mut v = sample(&mut store, Some(&base), "B", &["root", "B1"], 0);
        let turn = &mut v.member.info.turns.as_mut().unwrap()[0];
        let origin = turn.inherited.take();
        assert!(attempt(&v, &store).is_none());
        v.member.info.turns.as_mut().unwrap()[0].inherited = origin;
        assert_eq!(std::fs::read_dir(&a.0).unwrap().count(), 1);
        persist(
            macaron_adapters::PLATFORM,
            &a.0.join("received"),
            &json!("blocked"),
        )
        .unwrap();
        let route = lookup(&a.0, &v);
        assert!(route.is_none());
        assert!(attempt(&v, &store).is_none());
        assert_eq!(std::fs::read_dir(&a.0).unwrap().count(), 2);
    }
    #[test]
    fn prior_side_remains_after_changed_prefix_or_store_failure() {
        let src = Sandbox::new();
        let mut store = macaron_adapters::PLATFORM.open(&src.0).unwrap();
        let target = Sandbox::new();
        let dir = &target.0;
        let base = sample(&mut store, None, "A", &["root"], 0);
        let a1 = sample(&mut store, Some(&base), "A", &["root", "A1"], 0);
        let b1 = sample(&mut store, Some(&base), "B", &["root", "B1"], 0);
        let rewrite = sample(&mut store, Some(&base), "B", &["root", "XX", "B2"], 0);
        let b2 = sample(&mut store, Some(&base), "B", &["root", "B1", "B2"], 0);
        save(dir, &store, &base, &a1, &b1).unwrap();
        assert!(save(dir, &store, &base, &a1, &rewrite).is_none());
        let before = lookup(dir, &b2).unwrap();
        let received = dir.join("received");
        let held = dir.join("held");
        std::fs::rename(&received, &held).unwrap();
        persist(macaron_adapters::PLATFORM, &received, &json!("fail")).unwrap();
        assert!(before
            .preserve(
                macaron_adapters::PLATFORM,
                dir,
                &Fork {
                    ancestor: &base,
                    main: &a1,
                    incoming: &b2
                },
                &association(&b2),
                "cross",
                (&store, dir)
            )
            .is_none());
        std::fs::remove_file(&received).unwrap();
        std::fs::rename(held, received).unwrap();
        assert!(lookup(dir, &b2).unwrap() == before);
        assert_eq!(before.sides.len(), 1);
        let (h, _) =
            succession::read_side(macaron_adapters::PLATFORM, dir, &association(&b1), || true)
                .unwrap();
        assert_eq!(h.reading.records[1].event["item"]["text"], "B1");
        assert!(
            succession::read_side(macaron_adapters::PLATFORM, dir, &association(&b2), || true)
                .is_none()
        );
        let key = Replica {
            connection: None,
            root: dir,
            thread: &b1.member.thread,
            snapshot: &b1.proof.version.snapshot,
        }
        .operation_key(&b1.proof.version);
        std::fs::remove_file(dir.join(format!("restore-{key}"))).unwrap();
        assert!(lookup(dir, &b1).is_none());
        assert!(lookup(dir, &b2).is_none());
    }
}
