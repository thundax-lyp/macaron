use macaron_core::{
    lineage::{compare, extension, CandidateHistory, Decision, VerifiedHistory},
    objects::{AssetRef, ObjectRef, Record},
    session::{ThreadInfo, TurnInfo},
};
use serde_json::json;

#[test]
fn relations() {
    use Decision::*;
    for (l, r, expected) in [
        ("ab", "ab", AtBase),
        ("abc", "ab", KeepLocal { from: 2 }),
        ("ab", "abcd", ExtendLocal { from: 2 }),
        ("abc", "abcd", ExtendLocal { from: 3 }),
        ("abcd", "abc", KeepLocal { from: 3 }),
        ("abc", "abc", SameContinuation),
        ("abcd", "abce", KeepLocalAndRemoteSide),
    ] {
        assert_eq!(
            compare(2, l.as_bytes(), r.as_bytes(), |a, b| Some(a == b)),
            Some(expected)
        );
    }
}

fn sample() -> (ThreadInfo, Vec<Record>) {
    let turn = TurnInfo {
        id: "t".into(),
        status: "completed".into(),
        inherited: None,
        started_at: None,
        completed_at: None,
        duration_ms: None,
    };
    let info = ThreadInfo {
        archived: Some(false),
        title: None,
        name: None,
        turns: Some(vec![turn]),
    };
    let records = ["userMessage", "agentMessage"].map(|kind| Record {
        event: json!({"turnId":"t","item":{"type":kind,"text":"a"}}),
        assets: vec![],
    });
    (info, records.into())
}

#[test]
fn appending_requires_matching_turn_and_record_prefixes() {
    let (info, records) = sample();
    let old = info.turns.unwrap();
    let base: Vec<_> = records.into_iter().map(|r| r.event).collect();
    let mut next = [old[0].clone(), old[0].clone()];
    next[1].id = "new".into();
    let mut valid = base.clone();
    valid.extend(base.iter().cloned().map(|mut e| {
        e["turnId"] = json!("new");
        e
    }));
    assert_eq!(extension(&old, &next, &base, &valid), Some(true));
    assert_eq!(extension(&old, &next, &base, &base), None);
    assert_eq!(extension(&old, &old, &base, &valid), None);
    next[0].status = "interrupted".into();
    assert_eq!(extension(&old, &next, &base, &valid), None);
    next[0] = old[0].clone();
    valid[0]["item"]["text"] = json!("rewrite");
    assert_eq!(extension(&old, &next, &base, &valid), None);
}

#[test]
fn rewritten_or_truncated() {
    let (info, records) = sample();
    let turns = info.turns.unwrap();
    let base: Vec<_> = records.into_iter().map(|r| r.event).collect();
    let mut edited = base.clone();
    edited[0]["item"]["text"] = json!("b");
    for changed in [
        edited.clone(),
        base.iter().rev().cloned().collect(),
        base[..1].to_vec(),
        [edited, base.clone()].concat(),
    ] {
        assert_eq!(extension(&turns, &turns, &base, &changed), None);
        assert_eq!(
            compare(base.len(), &base, &changed, |a, b| Some(a == b)),
            None
        );
    }
}

#[test]
fn unknown_evidence_cannot_create_a_side_or_extend_a_prefix() {
    for base in [0, 1, 2] {
        assert_eq!(
            compare(base, b"abc", b"abd", |a, b| (a == b).then_some(true)),
            None
        );
    }
}

#[test]
fn equal_visible_prefix_with_changed_asset_cannot_authorize_a_choice() {
    let (mut info, mut records) = sample();
    let turns = info.turns.as_mut().unwrap();
    let mut tail = turns[0].clone();
    tail.id = "next".into();
    turns.push(tail);
    for mut record in sample().1 {
        record.event["turnId"] = json!("next");
        records.push(record);
    }
    let history = |records: &[Record]| CandidateHistory::from_original(&info, records).unwrap();
    let original = history(&records);
    records[3].event["item"]["text"] = json!("fork");
    let fork = history(&records);
    assert_eq!(
        CandidateHistory::competing(&[original, fork]),
        Some(vec![0, 1])
    );
    let fork = history(&records);
    records[3].event["item"]["text"] = json!("a");
    records[0].assets.push(AssetRef {
        location: "/image".into(),
        blob: ObjectRef::seal(b"image"),
    });
    assert!(CandidateHistory::competing(&[history(&records), fork]).is_none());
}

#[test]
fn media_requires_a_complete_rendition() {
    let (info, mut records) = sample();
    records[0].assets.push(AssetRef {
        location: "/image".into(),
        blob: ObjectRef::seal(b"image"),
    });
    assert!(VerifiedHistory::from_records(info.clone(), &records, || None).is_none());
    assert!(
        VerifiedHistory::from_records(info, &records, || Some((vec![], Default::default())))
            .is_none()
    );
}

#[test]
fn lost_base_cannot_be_inferred_from_agreeing_heads() {
    let (info, records) = sample();
    let turns = info.turns.unwrap();
    let events: Vec<_> = records.into_iter().map(|r| r.event).collect();
    assert_eq!(
        compare(0, &events, &events, |a, b| Some(a == b)),
        Some(Decision::SameContinuation)
    );
    assert_eq!(extension(&[], &turns, &[], &events), None);
    assert_eq!(extension(&turns, &turns, &[], &events), None);
}

#[test]
fn echo_requires_one_origin_for_every_turn() {
    use macaron_core::objects::VersionRef;
    let versions = [VersionRef {
        dataset: "d".into(),
        device: "a".into(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(b"s"),
    }];
    let (mut info, _) = sample();
    let turns = info.turns.as_mut().unwrap();
    let mut next = turns[0].clone();
    next.id = "next".into();
    turns.push(next);
    for t in turns {
        t.inherited = Some(t.origin(&versions[0], "thread"));
    }
    let echo = |info| VerifiedHistory::echo_origin("thread", info, &versions);
    let (_, clean) = echo(info.clone()).unwrap();
    assert!(clean.turns.unwrap().iter().all(|t| t.inherited.is_none()));
    let second = &mut info.turns.as_mut().unwrap()[1];
    second.inherited.as_mut().unwrap().snapshot = "other".into();
    assert!(echo(info).is_none());
}
