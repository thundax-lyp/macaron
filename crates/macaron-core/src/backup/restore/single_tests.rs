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
