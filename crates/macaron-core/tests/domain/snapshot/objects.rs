use macaron_core::{
    objects::*,
    storage::{Error, Key, Memory, ObjectStore},
};
use serde_json::json;

fn stage(store: &mut Memory, bytes: &[u8], fault: &str) -> ObjectRef {
    let reference = ObjectRef::seal(bytes);
    let mut copy = bytes.to_vec();
    match fault {
        "missing" => return reference,
        "short" => {
            copy.pop();
        }
        "extra" => copy.push(1),
        "digest" => copy[0] ^= 1,
        _ => {}
    }
    store.put(&reference.key(), &copy).unwrap();
    reference
}

fn sample(store: &mut Memory, fault: &str) -> VersionRef {
    let blob = match fault {
        "empty" => stage(store, b"", ""),
        "absent" => stage(store, b"", "missing"),
        "extra" => stage(store, b"", "extra"),
        "media" => stage(store, b"synthetic image", "missing"),
        _ => stage(store, b"synthetic image", ""),
    };
    let mut segments = vec![];
    for first in 0..2 {
        let assets = if first == 0 {
            vec![json!({"location":"item/image","blob":blob})]
        } else {
            vec![]
        };
        let bytes = encode(&json!({"thread":"t","first":first,
            "records":[{"event":{"id":first},"assets":assets}]}))
        .unwrap();
        let segment = stage(store, &bytes, if first == 1 { fault } else { "" });
        let line = format!("{{\"id\":{first}}}\n");
        let absent = first == 1 && fault == "messages";
        let messages = stage(store, line.as_bytes(), if absent { "missing" } else { "" });
        segments.push(SegmentRef { segment, messages });
    }
    if fault == "reverse" {
        segments.reverse();
    }
    let bytes = encode(&HistoryIndex {
        thread: "t".into(),
        revision: "r".into(),
        source_snapshot: "s".into(),
        records: 2,
        segments,
    })
    .unwrap();
    let history = stage(store, &bytes, if fault == "index" { "digest" } else { "" });
    let project = json!({"sync_id":"p","name":"P","roots":["/synthetic"],"archived":false,
        "updated_at":"2026-12-24T00:00:00.000Z",
        "members":[{"thread":"t","revision":"r","history":history}]});
    let project = stage(store, &encode(&project).unwrap(), "");
    let root = json!({"format":1,"dataset":"d","device":"a","snapshot":"s",
        "projects":[{"sync_id":"p","manifest":project}]});
    let manifest = stage(store, &encode(&root).unwrap(), "");
    VersionRef {
        dataset: "d".into(),
        device: "a".into(),
        snapshot: "s".into(),
        manifest,
    }
}

#[test]
fn fixed_vector_round_trip() {
    let mut store = Memory::default();
    let version = sample(&mut store, "");
    assert_eq!(
        version.manifest.key(),
        Key::Named(
            "sha256:13c4af6c152b1cd2a3957b67b2197e21d194763ee1500755dacd86dea1665c79".into()
        )
    );
    let bytes = encode(&version).unwrap();
    let decoded: VersionRef = decode(&bytes).unwrap();
    assert_eq!(decoded, version);
    assert_eq!(encode(&decoded).unwrap(), bytes);
    let report = validate(&store, &decoded);
    assert_eq!(report, validate(&store, &version));
    assert!(report.references_intact() && report.issues.is_empty());
    let mut bad = version.clone();
    bad.manifest.sha256[31] ^= 1;
    let issue = validate(&store, &bad).issues.remove(0);
    assert_eq!(issue.object, Object::Manifest);
    assert_eq!(issue.expected, bad.manifest);
    assert_eq!(issue.problem, Problem::Storage(Error::Missing));
    let wrong = VersionRef {
        snapshot: "other".into(),
        ..version
    };
    assert!(!validate(&store, &wrong).references_intact());
}

#[test]
fn damage_blocks_progress() {
    let asset = || Object::Asset { record: 0, slot: 0 };
    for (fault, object, problem) in [
        (
            "missing",
            Object::Segment(1),
            Problem::Storage(Error::Missing),
        ),
        ("short", Object::Segment(1), Problem::Length),
        ("reverse", Object::Segment(0), Problem::Structure),
        ("media", asset(), Problem::Storage(Error::Missing)),
        ("absent", asset(), Problem::Storage(Error::Missing)),
        ("extra", asset(), Problem::Length),
        ("index", Object::History, Problem::Digest),
        ("digest", Object::Segment(1), Problem::Digest),
    ] {
        let mut store = Memory::default();
        let project = stage(
            &mut store,
            &encode(
                &json!({"sync_id":"q","name":"Q","roots":[],"archived":false,
        "updated_at":"2026-12-24T00:00:00.000Z","members":[]}),
            )
            .unwrap(),
            "",
        );
        let protected = encode(
            &json!({"format":1,"dataset":"d","device":"a","snapshot":"previous",
        "projects":[{"sync_id":"q","manifest":project}]}),
        )
        .unwrap();
        let old = stage(&mut store, &protected, "");
        for name in ["device", "baseline", "unselected"] {
            store.compare_exchange(name, None, &old.key()).unwrap();
        }
        let version = sample(&mut store, fault);
        let report = validate(&store, &version);
        assert_eq!(report, validate(&store, &version));
        if report.references_intact() {
            for name in ["device", "baseline"] {
                store
                    .compare_exchange(name, Some(1), &version.manifest.key())
                    .unwrap();
            }
        }
        for name in ["device", "baseline", "unselected"] {
            let current = store.read_ref(name).unwrap();
            assert_eq!(current.version, 1);
            assert_eq!(current.object, old.key());
            assert_eq!(store.get(&current.object).unwrap(), protected);
        }
        assert!(!report.references_intact());
        let issue = &report.issues[0];
        assert_eq!(issue.object, object);
        assert_eq!(issue.problem, problem);
        assert_eq!(issue.project.as_deref(), Some("p"));
        assert_eq!(issue.thread.as_deref(), Some("t"));
        assert_eq!(issue.revision.as_deref(), Some("r"));
    }
}

#[test]
fn query_loss_only_degrades_search() {
    let mut store = Memory::default();
    let version = sample(&mut store, "messages");
    let report = validate(&store, &version);
    assert!(report.references_intact());
    assert_eq!(report.issues.len(), 1);
    assert_eq!(report.issues[0].object, Object::Messages(1));
    assert_eq!(report.issues[0].problem, Problem::Storage(Error::Missing));
}

#[test]
fn independent_project_failure_does_not_hide_query_warning() {
    let mut store = Memory::default();
    let mut version = sample(&mut store, "messages");
    let bytes = store.get(&version.manifest.key()).unwrap();
    let mut root: Manifest = decode(&bytes).unwrap();
    let invalid = stage(&mut store, b"{", "");
    root.projects.insert(
        0,
        ProjectRef {
            sync_id: "broken".into(),
            manifest: invalid.clone(),
        },
    );
    version.manifest = stage(&mut store, &encode(&root).unwrap(), "");
    let report = validate(&store, &version);
    assert!(!report.references_intact());
    assert_eq!(report.issues.len(), 2);
    let damaged = &report.issues[0];
    assert_eq!(damaged.project.as_deref(), Some("broken"));
    assert_eq!(damaged.expected, invalid);
    assert_eq!(damaged.problem, Problem::Encoding);
    assert_eq!(report.issues[1].object, Object::Messages(1));
    assert_eq!(report.issues[1].project.as_deref(), Some("p"));
}

#[test]
fn present_empty_attachment_is_intact() {
    let mut store = Memory::default();
    let version = sample(&mut store, "empty");
    assert!(validate(&store, &version).issues.is_empty());
}

#[test]
fn grants_follow_record_boundaries_and_require_exact_coverage() {
    let records = [1, 0, 2].map(|count| Record {
        event: json!({}),
        assets: (0..count)
            .map(|slot| AssetRef {
                location: slot.to_string(),
                blob: ObjectRef::seal(b"same"),
            })
            .collect(),
    });
    let grants = [1, 2, 3, 4];
    assert!(Record::with_grants(&records, &grants[..2]).is_none());
    assert!(Record::with_grants(&records, &grants).is_none());
    let groups = Record::with_grants(&records, &grants[..3]).unwrap();
    assert_eq!(
        groups.map(|(_, g)| g).collect::<Vec<_>>(),
        [&[1][..], &[], &[2, 3]]
    );
}

#[test]
fn projection_rejects_a_foreign_thread_and_preserves_native_fields() {
    let mut event = json!({"threadId":"source","item":{"threadId":"nested"}});
    assert!(Record::retarget(&mut event, "other", Some("target")).is_none());
    Record::retarget(&mut event, "source", Some("target")).unwrap();
    assert_eq!(
        event,
        json!({"threadId":"target","item":{"threadId":"nested"}})
    );
    let mut absent = json!({"item":{}});
    Record::retarget(&mut absent, "source", Some("target")).unwrap();
    assert_eq!(absent, json!({"item":{}}));
}
