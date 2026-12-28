// UT-11: same on macOS, Linux and Windows. Recompute the outer checksum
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
        turns: Some(vec![TurnInfo {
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
    let opened = inspect(&p.encode().unwrap()).unwrap();
    assert_eq!(opened.report()["coverage"], json!([p.member.thread]));
    assert_eq!(opened.items.as_array().unwrap().len(), 2);
    for key in p.objects.keys() {
        let (_, mut broken): (String, Package) = decode(&p.encode().unwrap()).unwrap();
        broken.objects.remove(key);
        assert!(inspect(&broken.encode().unwrap()).is_none());
    }
    let mut p = p;
    p.objects
        .insert(hash(b"source tail"), STANDARD.encode(b"source tail"));
    assert!(inspect(&p.encode().unwrap()).is_none());
}
#[test]
fn single_pack_binding_and_eligibility() {
    let reject = |change: fn(&mut Package)| {
        let mut p = specimen();
        change(&mut p);
        assert!(inspect(&p.encode().unwrap()).is_none());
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
    let checked = inspect(&p.encode().unwrap()).unwrap();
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
    crate::local::create_dir(&dir).unwrap();
    persist(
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
    persist(&path, &intent).unwrap();
    persist(&path.with_extension("created"), &json!(id)).unwrap();
    persist(&path.with_extension("ready"), &ready).unwrap();
    persist(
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
            root: &dir,
            snapshot: &p.proof.version.snapshot,
            thread,
        },
    };
    let a = json!([p.proof, {}, 1, 2, thread]);
    let check = |a: &Value, h: Value| restore.route(&dir, a, &h, "new", true);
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
