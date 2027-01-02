use macaron_core::sync::{
    baseline::*,
    coordination::*,
    sources::{Changes, Choices, SourcePolicy},
};
use uuid::Uuid;

#[test]
fn a_new_grant_never_inherits_the_previous_choice() {
    let device = Uuid::from_u128(1);
    let selected: std::collections::BTreeSet<_> = [device].into_iter().collect();
    let mut choices = Choices::default();
    let mut policy = SourcePolicy::<()>::open(Uuid::from_u128(9), "policy".into(), None).unwrap();
    let grant = Changes {
        authorize: selected.clone(),
        ..Default::default()
    };
    assert!(policy.relation("p".into(), None, &selected).is_none());
    policy.apply(&grant, &selected, Uuid::nil).unwrap();
    let open = || policy.relation("p".into(), None, &selected).unwrap();
    let relation = open();
    assert!(!relation.ready());
    assert_eq!(
        choices.offer(device, vec![("a".into(), 0), ("b".into(), 1)]),
        Some(true)
    );
    assert!(choices.choose(device, "other").is_none());
    assert!(choices.offer(device, vec![("other".into(), 0)]).is_none());
    assert!(relation.needs_review(&["missing".into()], false));
    assert!(open().bind(&choices).is_none());
    choices.choose(device, "b").unwrap();
    let saved = relation.bind(&choices).unwrap();
    assert!(!saved.ready());
    let relation = policy
        .relation("p".into(), Some((1, saved)), &selected)
        .unwrap();
    assert!(relation.ready());
    assert_eq!(relation.common_project(&selected), Some("b"));
    assert_eq!(relation.preview_project(device, "a"), "b");
    assert!(!relation.allows_projection(device, "a"));
    assert!(relation.allows_projection(device, "b"));
    let revoke = Changes {
        revoke: selected.clone(),
        ..Default::default()
    };
    policy
        .apply(&revoke, &selected, || Uuid::from_u128(2))
        .unwrap();
    policy
        .apply(&grant, &selected, || Uuid::from_u128(3))
        .unwrap();
    let relation = policy
        .relation("p".into(), Some((1, relation)), &selected)
        .unwrap();
    assert!(!relation.ready());
    assert_eq!(relation.project(device), None);
    assert_eq!(relation.preview_project(device, "a"), "a");
}

#[test]
fn matching_history_does_not_override_access_or_missing_originals() {
    use Decision::*;
    let own = Uuid::from_u128(1);
    let peer = Uuid::from_u128(2);
    let hash = [7; 32];
    let mut entries = [Seen {
        id: peer,
        snapshot: "a".into(),
        content: Content::QueryOnly,
    }];
    assert_eq!(decide(own, Some(&hash), &entries, false), Unbound);
    assert_eq!(decide(own, Some(&hash), &entries, true), QueryOnly);
    entries[0].content = Content::Digest(hash);
    assert_eq!(decide(own, Some(&hash), &entries, true), Same);
    assert_eq!(decide(own, None, &entries, true), RemoteOnly);
    entries[0].id = own;
    assert_eq!(decide(own, None, &entries, true), Missing);
    entries[0].content = Content::Media;
    assert_eq!(decide(own, Some(&hash), &entries, true), MediaReview);
    let [media] = entries;
    let mixed = [
        media,
        Seen {
            id: peer,
            snapshot: "b".into(),
            content: Content::QueryOnly,
        },
    ];
    assert_eq!(decide(own, Some(&hash), &mixed, true), QueryOnly);
}

#[test]
fn revocation_survives_offline_and_regrant_rotates_epoch() {
    let mut policy = SourcePolicy::<()>::open(Uuid::from_u128(9), "policy".into(), None).unwrap();
    let id = Uuid::from_u128(1);
    let known = [id].into();
    let grant = Changes {
        authorize: [id].into(),
        ..Default::default()
    };
    let revoke = Changes {
        revoke: [id].into(),
        ..Default::default()
    };
    policy.apply(&grant, &known, || panic!()).unwrap();
    assert_eq!(policy.peer_grant(id), Some(Uuid::nil()));
    assert_eq!(policy.peer_grant(policy.device()), None);
    assert_eq!(policy.participants(false), known);
    for changes in [
        Changes {
            exclude: known.clone(),
            ..Default::default()
        },
        Changes {
            include: known.clone(),
            ..Default::default()
        },
    ] {
        policy.apply(&changes, &known, || panic!()).unwrap();
        assert_eq!(policy.peer_grant(id), Some(Uuid::nil()));
        assert_eq!(policy.participants(false), changes.include);
        assert!(policy.participants(true).contains(&policy.device()));
    }
    assert!(policy.local_revocation(&revoke));
    assert!(policy.apply(&revoke, &known, Uuid::nil).is_none());
    assert!(policy.participates(id));
    assert!(policy
        .apply(&grant, &[id, Uuid::from_u128(9)].into(), Uuid::nil)
        .is_none());
    policy
        .apply(&revoke, &Default::default(), || Uuid::from_u128(2))
        .unwrap();
    assert!(!policy.authorized().contains(&id));
    assert!(policy
        .apply(&grant, &Default::default(), || panic!())
        .is_none());
    assert_eq!(policy.peer_grant(id), None);
    assert_eq!(policy.generation(id), Uuid::from_u128(2));
    policy.apply(&grant, &known, || Uuid::from_u128(3)).unwrap();
    assert_eq!(policy.peer_grant(id), Some(Uuid::from_u128(3)));
}

use macaron_core::objects::{ObjectRef, VersionRef};
fn version(s: &str) -> VersionRef {
    VersionRef {
        dataset: "d".into(),
        device: "a".into(),
        snapshot: s.into(),
        manifest: ObjectRef::seal(s.as_bytes()),
    }
}
#[test]
fn span_requires_ordered_pinned_endpoints_on_one_branch() {
    let versions = [version("1"), version("2")];
    let [start, end] = &versions;
    assert_eq!(start.span(end, &versions), Some(&versions[..]));
    assert_eq!(end.span(end, &versions), Some(&versions[1..]));
    assert_eq!(end.span(start, &versions), None);
    assert_eq!(start.span(&version("missing"), &versions), None);
    let mut changed = start.clone();
    changed.manifest = ObjectRef::seal(b"other");
    assert!(start.span(&changed, &versions).is_none());
    let mut changed = start.clone();
    changed.dataset = "other".into();
    assert!(start
        .span(&changed, &[start.clone(), changed.clone()])
        .is_none());
}
#[test]
fn advancement_requires_ordered_full_references_and_existing_membership() {
    let versions = [version("1"), version("2")];
    let [start, end] = &versions;
    let mut old = Baseline::published("p", "t", version("1"), [0; 32], &Some("old".into()));
    old.attach(&version("1"), "native", 0).unwrap();
    let mut history = ["0", "1", "2", "3", "4", "mask"].map(version);
    assert!(old
        .earlier(&history, &history[4])
        .unwrap()
        .eq([&history[3], &history[2]]));
    assert!(old.earlier(&history, &history[0]).unwrap().next().is_none());
    history[1].manifest = ObjectRef::seal(b"other");
    assert!(old
        .earlier(&history, &history[4])
        .unwrap()
        .eq(history[..4].iter().rev()));
    assert!(old.earlier(&history, start).is_none());
    let mut next = Baseline::published("p", "t", version("2"), [0; 32], &None);
    for row in [&old, &next] {
        let mut stored = serde_json::to_value(row).unwrap();
        stored["retired"][row.active()] = serde_json::json!("stamp");
        let invalid: Baseline = serde_json::from_value(stored).unwrap();
        assert!(!invalid.valid());
    }
    let original = next.clone();
    let advance = |old, versions: &[VersionRef]| {
        Recovery::default().advance::<()>(original.clone(), Some(old), versions, None, None, None)
    };
    let mut foreign = version("1");
    foreign.dataset = "other".into();
    assert!(start
        .span(&foreign, &[start.clone(), foreign.clone()])
        .is_none());
    for (source, target) in [(&foreign, "active"), (&versions[0], "")] {
        let receipt = serde_json::json!({"source":source, "target":target, "key":"test"});
        assert!(next.attach(source, target, 1).is_none());
        assert!(next
            .record_title(
                TitleUpdate::Handoff(source.clone(), target.into(), None),
                &Some("new".into())
            )
            .is_none());
        for (field, value) in [
            ("handoff", serde_json::json!([source, target])),
            ("receipt", serde_json::json!(receipt)),
        ] {
            let mut stored = serde_json::to_value(&old).unwrap();
            stored[field] = value;
            let invalid: Baseline = serde_json::from_value(stored).unwrap();
            assert!(!invalid.valid());
            assert!(advance(invalid, &versions).is_none());
        }
    }
    for (project, thread) in [("other", "t"), ("p", "other")] {
        let prior = Baseline::published(project, thread, version("1"), [0; 32], &None);
        assert!(advance(prior, &versions).is_none());
    }
    assert_eq!(next, original);
    let mut wrong_version = version("1");
    wrong_version.manifest = ObjectRef::seal(b"another");
    let wrong = Baseline::published("p", "t", wrong_version, [0; 32], &None);
    assert!(advance(wrong, &versions).is_none());
    assert!(advance(old.clone(), &[version("2"), version("1")]).is_none());
    assert_ne!(next.title(), old.title());
    let plan = |reception| Increment {
        row: old.clone(),
        reception,
        previous: vec![],
        name: None,
        stamp: "stamp".into(),
    };
    let batch = Recovery::movement("t", plan(Reception::Tip)).unwrap();
    let mut member = sample_member();
    member.info.turns = Some(vec![]);
    let peer = (end.clone(), sample_snapshot(vec![member]).unwrap());
    let receive = |prior, target| {
        batch.advance(
            original.clone(),
            prior,
            &versions,
            None,
            target,
            Some(&peer),
        )
    };
    assert!(receive(None, Some("new")).is_none());
    let mut changed = old.clone();
    let renamed = Some("renamed".into());
    changed
        .record_title(
            TitleUpdate::Active(TitleState::confirmed(&renamed)),
            &renamed,
        )
        .unwrap();
    assert_ne!(changed.title(), old.title());
    assert!(receive(Some(changed), Some("new")).is_none());
    assert!(receive(Some(old.clone()), None).is_none());
    assert!(receive(Some(old.clone()), Some("")).is_none());
    let prefix = Recovery::movement("t", plan(Reception::Earlier((start.clone(), 2)))).unwrap();
    let no_turns = (end.clone(), sample_snapshot(vec![sample_member()]).unwrap());
    let resumed = prefix
        .advance(
            original.clone(),
            Some(old.clone()),
            &versions,
            None,
            Some("new"),
            Some(&no_turns),
        )
        .unwrap();
    assert_eq!((resumed.parent(), resumed.offset()), (Some(start), 2));
    let other = Baseline::published("p", "other", end.clone(), [0; 32], &None);
    assert!(prefix
        .advance(
            other.clone(),
            None,
            &versions,
            None,
            Some("new"),
            Some(&peer)
        )
        .is_none());
    assert_eq!(
        prefix.advance(other.clone(), None, &versions, None, None, Some(&peer)),
        Some(other)
    );
    assert!(receive(Some(old.clone()), Some("native")).is_none());
    let next = receive(Some(old.clone()), Some("new")).unwrap();
    assert_eq!(next.title(), old.title());
    let repair = Recovery::resolve(
        None,
        [("t".into(), Some(plan(Reception::FinishLocal)))],
        Default::default(),
        &Default::default(),
        Default::default(),
        |_| panic!(),
        |_| Some(["other".into()].into()),
    )
    .unwrap();
    let retained = repair
        .advance::<()>(
            original.clone(),
            Some(old.clone()),
            &versions,
            None,
            Some("native"),
            None,
        )
        .unwrap();
    assert_eq!(retained.handoff(), old.handoff());
    assert_eq!(retained.retired(), old.retired());
    let other = Baseline::published("p", "other", start.clone(), [0; 32], &None);
    assert!(repair
        .advance::<()>(other.clone(), Some(other), &versions, None, None, None)
        .is_none());
    assert_eq!(next.retired()["native"], "stamp");
    assert!(next.valid());
    let mut other = version("1");
    other.device = "b".into();
    let prior = Baseline::published("p", "t", other.clone(), [0; 32], &None);
    assert!(advance(prior, &[other, version("2")]).is_none());
    let plan = Increment {
        row: next,
        reception: Reception::Keep,
        previous: vec![],
        name: None,
        stamp: "active".into(),
    };
    assert!(plan
        .targets()
        .eq([("native", "stamp", true), ("new", "active", false)]));
    assert_eq!(plan.expected_stamp("new"), Some("active"));
    assert_eq!(plan.expected_stamp("native"), Some("stamp"));
    assert_eq!(plan.expected_stamp("unknown"), None);
}

#[test]
fn departure_requires_one_contiguous_residence() {
    let versions = ["a", "b", "c"].map(version);
    let start = &versions[0];
    assert_eq!(
        start.after_departure(&versions, |v| Some(v == start)),
        Some(&versions[1..])
    );
    assert_eq!(
        start.after_departure(&versions, |_| Some(true)),
        Some(&versions[3..])
    );
    assert!(start
        .after_departure(&versions, |v| Some(v != &versions[1]))
        .is_none());
    assert!(start
        .after_departure(&versions, |v| (v != &versions[2]).then_some(true))
        .is_none());
    assert!(start.after_departure(&versions, |_| Some(false)).is_none());
}

#[test]
fn history_requires_complete_unambiguous_turns() {
    use macaron_core::{
        lineage::{extension, verify_local_extension, CandidateHistory},
        objects::Record,
        session::{ThreadInfo, TurnInfo},
    };
    use serde_json::json;
    let turn = |id: &str| TurnInfo {
        inherited: None,
        id: id.into(),
        status: "completed".into(),
        started_at: None,
        completed_at: None,
        duration_ms: None,
    };
    let events = |id: &str| {
        [
            json!({"turnId":id,"item":{"type":"userMessage","text":id}}),
            json!({"turnId":id,"item":{"type":"agentMessage"}}),
        ]
    };
    let base = events("a");
    let old = [turn("a")];
    for status in [
        "completed",
        "failed",
        "interrupted",
        "inProgress",
        "unknown",
    ] {
        let value = json!({"status":status});
        let terminal = macaron_core::capture::terminal_status(&value);
        assert_eq!(
            terminal.is_some(),
            matches!(status, "completed" | "failed" | "interrupted")
        );
        let mut t = turn("b");
        t.status = status.into();
        assert_eq!(
            extension(
                &old,
                &[turn("a"), t],
                &base,
                &[base.clone(), events("b")].concat()
            ),
            (status == "completed").then_some(true)
        );
    }
    let duplicate = [base.clone(), base.clone()].concat();
    assert_eq!(
        extension(&old, &[turn("a"), turn("a")], &base, &duplicate),
        None
    );
    assert!(verify_local_extension(&old, &base, &old, &duplicate, 0, false).is_none());
    assert!(extension(&old, &old, &[], &[]).is_none());
    let sample = |ids: &[&str]| {
        let info = ThreadInfo {
            name: None,
            title: None,
            archived: Some(false),
            turns: Some(ids.iter().map(|id| turn(id)).collect()),
        };
        let records: Vec<_> = ids
            .iter()
            .flat_map(|id| events(id))
            .map(|event| Record {
                event,
                assets: vec![],
            })
            .collect();
        (info, records)
    };
    let (info, mut records) = sample(&["a", "b"]);
    let mut offsets = vec![];
    info.groups(&records, |_, start, group| {
        offsets.push((start, group.len()));
        Some(())
    })
    .unwrap();
    assert_eq!(offsets, [(0, 2), (2, 2)]);
    let visit = |_: &TurnInfo, _: usize, _: &[Record]| Some(());
    assert!(info.groups(&records[..2], visit).is_none());
    assert!(info.groups(&records[2..], visit).is_none());
    records.swap(1, 3);
    assert!(info.groups(&records, visit).is_none());
    let candidate = |ids: &[&str]| {
        let (info, records) = sample(ids);
        CandidateHistory::from_original(&info, &records)
    };
    assert!(candidate(&[""]).is_none());
    assert!(candidate(&["a", "b", "a"]).is_none());
    let candidate = |ids: &[&str]| candidate(ids).unwrap();
    assert_eq!(
        CandidateHistory::competing(&[
            candidate(&["a"]),
            candidate(&["a", "b"]),
            candidate(&["a", "c"])
        ]),
        Some(vec![1, 2])
    );
    assert!(CandidateHistory::competing(&[candidate(&["a"]), candidate(&["a"])]).is_none());
}

#[test]
fn title_acknowledgement_stays_on_the_same_dataset_and_device() {
    use macaron_core::objects::{ObjectRef, VersionRef};
    let mut source = VersionRef {
        dataset: "a".into(),
        device: "peer".into(),
        snapshot: "first".into(),
        manifest: ObjectRef::seal(b"a"),
    };
    let name = Some("current".to_owned());
    let mut title = TitleState::confirmed(&None);
    title.pending = Some(source.clone());
    let mut member = sample_member();
    member.info.name = name.clone();
    let mut row = Baseline::published("p", "t", source.clone(), member.business, &None);
    row.record_title(TitleUpdate::Active(title), &name).unwrap();
    assert_eq!(
        serde_json::to_value(&row).unwrap().get("receipt"),
        Some(&serde_json::Value::Null)
    );
    source.snapshot = "later".into();
    assert_eq!(
        row.confirmed_title(&member, &member, &source),
        name.as_deref()
    );
    let mut wrong = member.clone();
    wrong.info.name = None;
    assert!(row.confirmed_title(&wrong, &wrong, &source).is_none());
    wrong.info.name = member.info.name.clone();
    wrong.business = [1; 32];
    assert!(row.confirmed_title(&wrong, &member, &source).is_none());
    wrong.thread = "other".into();
    assert!(row.confirmed_title(&member, &wrong, &source).is_none());
    source.dataset = "b".into();
    assert!(row.confirmed_title(&member, &member, &source).is_none());
    source.dataset = "a".into();
    source.device = "other".into();
    assert!(row.confirmed_title(&member, &member, &source).is_none());
}
fn sample_member() -> macaron_core::snapshot::model::Member<()> {
    use macaron_core::{objects::ObjectRef, session::ThreadInfo, snapshot::model::Member};
    Member::<()> {
        updated_at: None,
        thread: "t".into(),
        business: [0; 32],
        original: None,
        info: ThreadInfo {
            name: None,
            title: None,
            archived: Some(false),
            turns: None,
        },
        receipt: ObjectRef::seal(b"r"),
        content: ObjectRef::seal(b"c"),
        masked: 0,
    }
}
#[test]
fn preview_requires_original_evidence_before_comparing_assets() {
    use macaron_core::objects::{AssetRef, ObjectRef, Record};
    let mut m = sample_member();
    let mut records = [Record {
        event: serde_json::json!({}),
        assets: vec![],
    }];
    assert!(Content::observe(&m, 0, &records) == Some(Content::QueryOnly));
    m.original = Some(());
    let native = m.info.record_signature(&records).unwrap();
    assert!(Content::observe(&m, 0, &records) == Some(Content::Digest(native)));
    let verified = |info: &macaron_core::session::ThreadInfo| {
        macaron_core::sync::lineage::VerifiedHistory::from_records(info.clone(), &records, || {
            panic!("no assets to render")
        })
    };
    let proof = verified(&m.info).unwrap();
    assert!(!proof.matches_native(Some(native)));
    m.info.archived = Some(true);
    assert_ne!(m.info.record_signature(&records), Some(native));
    assert!(proof.same(&verified(&m.info).unwrap()));
    m.info.archived = None;
    assert!(verified(&m.info).is_none());
    m.info.archived = Some(false);
    records[0].assets.push(AssetRef {
        location: "asset".into(),
        blob: ObjectRef::seal(b"asset"),
    });
    assert!(Content::observe(&m, 0, &records) == Some(Content::Media));
    assert!(Content::observe(&m, 1, &records) == Some(Content::QueryOnly));
}

#[test]
fn publication_requires_the_same_member_or_history_evidence() {
    let mut v = local_version();
    let mut m = sample_member();
    let row = Baseline::published("p", "t", v.clone(), m.business, &None);
    assert_eq!(row.needs_history(&v, &m), Some(false));
    m.business[0] ^= 1;
    assert_eq!(row.needs_history(&v, &m), None);
    v.snapshot.push('2');
    assert_eq!(row.needs_history(&v, &m), Some(true));
    m.thread.push('2');
    assert_eq!(row.needs_history(&v, &m), None);
}
#[test]
fn reuse_compares_member_payload_independently_of_receipt() {
    let a = sample_member();
    let mut b = a.clone();
    b.receipt = macaron_core::objects::ObjectRef::seal(b"new receipt");
    b.updated_at = Some(1);
    assert!(a.reusable_as(&b));
    b.content = b.receipt.clone();
    assert!(!a.reusable_as(&b));
    b.content = a.content.clone();
    b.business[0] ^= 1;
    assert!(!a.reusable_as(&b));
    b.business = a.business;
    b.thread.push('2');
    assert!(!a.reusable_as(&b));
}
fn sample_snapshot(
    members: Vec<macaron_core::snapshot::model::Member<()>>,
) -> Option<macaron_core::snapshot::model::Snapshot<()>> {
    use macaron_core::{
        identity::Source,
        snapshot::model::{ProjectInfo, Publication, Snapshot},
    };
    let device = Uuid::from_u128(1);
    let project = ProjectInfo {
        name: None,
        title: None,
        roots: None,
        archived: Some(false),
    };

    Snapshot::publish(
        ("d", Source::new(device, "desktop".into())),
        ("p", "native", project),
        "s".into(),
        None,
        Publication::Mask,
        members,
        0,
    )
}
#[test]
fn snapshot_indexes_only_canonical_members_and_distinguishes_departures() {
    use macaron_core::snapshot::model::Snapshot;
    let members = ["z", "a", "m"].map(|id| {
        let mut m = sample_member();
        m.thread = id.into();
        m
    });
    let s = sample_snapshot(members.into()).unwrap();
    assert_eq!(s.focused(None).len(), 3);
    assert!(s.focused(Some("absent")).is_empty());
    assert_eq!(s.focused(Some("m"))[0].thread, "m");
    let (carry, moved) = s.departures(&[("a".into(), "p".into()), ("m".into(), "q".into())].into());
    assert!(moved);
    assert_eq!(carry.len(), 1);
    assert_eq!(carry[0].thread, "z");
    let mut raw = serde_json::to_value(&s).unwrap();
    let read = |value| serde_json::from_value::<Snapshot<()>>(value);
    let mut decoded = read(raw.clone()).unwrap();
    assert!(decoded.select("unknown").is_none());
    decoded.select("z").unwrap();
    assert_eq!(decoded.members().len(), 1);
    assert!(decoded.member("z").is_some());
    raw["members"].as_array_mut().unwrap().swap(0, 2);
    assert!(read(raw.clone()).is_err());
    raw["members"].as_array_mut().unwrap().swap(0, 2);
    raw["members"][1]["thread"] = serde_json::json!("a");
    assert!(read(raw).is_err());
}
#[test]
fn snapshot_rejects_duplicate_members_and_wrong_branch() {
    use macaron_core::{
        objects::{ObjectRef, VersionRef},
        snapshot::model::Publication,
    };
    let device = Uuid::from_u128(1);
    let member = sample_member();
    let build = sample_snapshot;
    assert!(build(vec![member.clone(), member.clone()]).is_none());
    let mut empty = member.clone();
    empty.thread.clear();
    assert!(build(vec![empty]).is_none());
    let id = member.thread.clone();
    let mut snapshot = build(vec![member]).unwrap();
    let original = || {
        let mut other = build(snapshot.members().to_vec()).unwrap();
        other.publication = Some(Publication::Original);
        Ok::<_, ()>(other)
    };
    assert!(snapshot
        .companion(Publication::Original, original)
        .unwrap()
        .is_some());
    assert!(snapshot
        .companion(Publication::Mask, || -> Result<_, ()> { panic!() })
        .unwrap()
        .is_none());
    assert!(snapshot
        .companion(Publication::Original, || Err(()))
        .is_err());
    snapshot.publication = None;
    assert!(snapshot
        .companion(Publication::Original, || -> Result<_, ()> { panic!() })
        .unwrap()
        .is_none());
    snapshot.publication = Some(Publication::Mask);
    assert_eq!(snapshot.missing(|_| false), Some([id].into()));
    assert!(snapshot.missing(|_| true).unwrap().is_empty());
    snapshot.skipped = 1;
    assert!(snapshot.missing(|_| false).is_none());
    snapshot.skipped = 0;
    snapshot.project.archived = Some(true);
    assert!(snapshot.missing(|_| false).is_none());
    snapshot.project.archived = Some(false);
    let mut version = VersionRef {
        dataset: "d".into(),
        device: device.to_string(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(b"snapshot"),
    };
    assert!(snapshot.matches(&version, "d", device, "p", "native"));
    version.device = Uuid::from_u128(2).to_string();
    assert!(!snapshot.matches(&version, "d", device, "p", "native"));
    assert!(snapshot.select("missing").is_none());
    assert_eq!(snapshot.members().len(), 1);
}

#[test]
fn moves_never_imply_two_independent_actions() {
    let mut ownership = Ownership::from_directory([("t".into(), "old".into())].into(), true);
    let selected = ["new".into()].into();
    ownership.observe("t", "new", false, None);
    let mut stable = Ownership::from_directory([("t".into(), "old".into())].into(), false);
    stable.observe("t", "new", false, None);
    assert_eq!(
        stable.resolve(&selected, |_, _| Some(false))["t"],
        (Some("new".into()), Decision::MoveNeedsBoth)
    );
    assert_eq!(
        ownership.decision("x", "new", true, true, false, || panic!()),
        Some(Decision::OwnershipUnknown)
    );
    assert_eq!(
        ownership.decision("t", "old", false, true, true, || panic!()),
        Some(Decision::DependencyReview)
    );
    ownership.observe("t", "old", false, None);
    let unknown = (None, Decision::OwnershipUnknown);
    assert_eq!(ownership.resolve(&selected, |_, _| panic!())["t"], unknown);
    let mut first = Ownership::default();
    first.observe("x", "old", false, None);
    first.observe("x", "new", false, None);
    assert_eq!(first.resolve(&selected, |_, _| panic!())["x"], unknown);
}

fn local_version() -> macaron_core::objects::VersionRef {
    use macaron_core::objects::{ObjectRef, VersionRef};
    VersionRef {
        dataset: "d".into(),
        device: "local".into(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(b"s"),
    }
}
fn action(id: &str, reception: Reception) -> (String, Option<Increment>) {
    let v = local_version();
    (
        id.to_owned(),
        Some(Increment {
            row: Baseline::published("p", id, v, [1; 32], &None),
            reception,
            previous: vec![],
            name: None,
            stamp: "before".into(),
        }),
    )
}

#[test]
fn repaired_publication_only_covers_shorter_peers_with_matching_metadata() {
    use macaron_core::session::ThreadInfo;
    let mut peer = ThreadInfo {
        name: None,
        title: None,
        archived: Some(false),
        turns: Some(vec![]),
    };
    let mut local = peer.clone();
    local
        .turns
        .as_mut()
        .unwrap()
        .push(serde_json::from_str(r#"{"id":"t","status":"completed"}"#).unwrap());
    let batch = Recovery::resolve(
        None,
        [action("t", Reception::FinishLocal)],
        Default::default(),
        &Default::default(),
        Default::default(),
        |_| panic!(),
        |_| Some(Default::default()),
    )
    .unwrap();
    let pending = |base: &ThreadInfo, peer: &ThreadInfo, live: &ThreadInfo| {
        let snapshot = |info: &ThreadInfo| {
            let mut m = sample_member();
            m.info = info.clone();
            sample_snapshot(vec![m]).unwrap()
        };
        batch.pending(
            &snapshot(base),
            &snapshot(peer),
            [Some(("t", live.clone()))].into_iter(),
        )
    };
    assert!(pending(&local, &peer, &local).unwrap().is_empty());
    assert!(pending(&peer, &local, &peer).unwrap().contains("t"));
    assert!(pending(&local, &peer, &peer).unwrap().contains("t"));
    assert_ne!(peer.sync_fields(), local.sync_fields());
    assert_eq!(peer.metadata(), local.metadata());
    let mut unknown = peer.clone();
    unknown.archived = None;
    assert_ne!(unknown.metadata(), peer.metadata());
    assert!(unknown.sync_fields().is_none());
    unknown = peer.clone();
    unknown.turns = None;
    assert_eq!(unknown.metadata(), peer.metadata());
    assert!(unknown.sync_fields().is_none() && peer.sync_fields().is_some());
    let mut changed = local.clone();
    changed.name = Some("renamed".into());
    assert!(pending(&local, &peer, &changed).unwrap().contains("t"));
    changed = local.clone();
    changed.archived = Some(true);
    assert!(pending(&local, &changed, &local).unwrap().contains("t"));
    changed.turns = None;
    assert!(pending(&local, &peer, &changed).is_none());
    peer.title = Some("changed".into());
    assert!(pending(&local, &peer, &local).unwrap().contains("t"));
    peer.archived = None;
    assert!(pending(&local, &peer, &local).is_none());
    assert!(pending(&peer, &local, &local).is_none());
}

fn missing() -> std::collections::BTreeSet<String> {
    ["lost".into(), "another".into()].into()
}

fn imports() -> [(String, Option<Increment>); 2] {
    [("incoming".into(), None), ("lost".into(), None)]
}

fn recover(
    request: Option<&str>,
    items: impl IntoIterator<Item = (String, Option<Increment>)>,
    echo: impl FnMut(&str) -> bool,
) -> Result<Recovery, RecoveryError> {
    Recovery::resolve(
        request,
        items,
        missing(),
        &Default::default(),
        Default::default(),
        echo,
        |_| panic!(),
    )
}

#[test]
fn recovery_probes_only_eligible_missing_candidates_in_order() {
    let both = || [("lost".into(), None), ("another".into(), None)];
    assert!(matches!(
        recover(Some("lost"), imports(), |_| true),
        Err(RecoveryError::RecheckMissing(_))
    ));
    for (request, expected) in [(None, "lost"), (Some("another"), "another")] {
        let mut probes = vec![];
        let restore = recover(request, both(), |id| {
            probes.push(id.to_owned());
            true
        })
        .unwrap();
        assert_eq!(probes, [expected]);
        assert_eq!(restore.action(), BatchAction::Receive(&[expected.into()]));
        assert_eq!(restore.missing(), Some(&expected.to_string()));
        assert!(!restore.accepts(expected));
    }
    assert_eq!(
        recover(None, both(), |id| id == "another")
            .unwrap()
            .action(),
        BatchAction::Receive(&["another".into()])
    );
    assert!(matches!(
        recover(Some("unknown"), both(), |_| true),
        Err(RecoveryError::RecheckMissing(_))
    ));
}

#[test]
fn absent_members_pause_unless_reception_can_proceed() {
    let blocked = recover(None, [], |_| panic!()).unwrap();
    assert_eq!(blocked.action(), BatchAction::Pause);
    assert!(!blocked.accepts("lost"));
    assert_eq!(Recovery::default().action(), BatchAction::Publish);
    let replay = recover(
        None,
        [
            action("prior", Reception::Replay((local_version(), 1))),
            ("lost".into(), None),
        ],
        |_| true,
    )
    .unwrap();
    assert_eq!(replay.action(), BatchAction::Receive(&["lost".into()]));
    assert!(replay.increments()["prior"].reception.repairing());
    assert!(!replay.accepts("prior"));
    let mixed = recover(None, imports(), |_| true).unwrap();
    assert_eq!(mixed.action(), BatchAction::Receive(&["incoming".into()]));
    assert!(mixed.missing().is_none() && mixed.accepts("incoming"));
}

#[test]
fn downloads_take_precedence_over_missing_candidates() {
    let v = local_version();
    let mut tip = v.clone();
    tip.snapshot = "tip".into();
    let handed = Recovery::resolve(
        None,
        [action("lost", Reception::Download)],
        missing(),
        &Default::default(),
        [("ready".into(), v.clone())].into(),
        |_| panic!(),
        |_| Some(Default::default()),
    )
    .unwrap();
    assert!(!handed.absent().contains("lost"));
    assert!(handed.missing().is_none());
    assert_eq!(handed.action(), BatchAction::Receive(&["lost".into()]));
    assert_eq!(handed.source("ready", &tip).1, (&tip, None));
    let with_candidate = recover(
        None,
        [action("z", Reception::Download), ("lost".into(), None)],
        |_| true,
    )
    .unwrap();
    assert_eq!(with_candidate.action(), BatchAction::Receive(&["z".into()]));
    assert!(with_candidate.missing().is_none());
}

#[test]
fn repair_defers_unrelated_downloads_and_pins_replay() {
    let v = local_version();
    let mut tip = v.clone();
    tip.snapshot = "tip".into();
    let repair = Recovery::resolve(
        None,
        [
            action("repair", Reception::FinishLocal),
            action("replay", Reception::Replay((v.clone(), 2))),
            action("steady", Reception::Download),
            ("incoming".into(), None),
        ],
        missing(),
        &Default::default(),
        Default::default(),
        |_| panic!(),
        |inc| {
            assert_eq!(inc.len(), 3);
            Some(["new".into()].into())
        },
    )
    .unwrap();
    assert_eq!(repair.action(), BatchAction::Repair);
    assert!(repair.increments()["steady"].direct());
    assert!(!repair.increments()["replay"].direct());
    assert_eq!(repair.source("replay", &tip).1, (&v, Some(2)));
    assert_eq!(repair.increments()["steady"].reception, Reception::Keep);
    assert!(repair.increments()["repair"].reception.repairing());
    assert_eq!(
        repair.increments()["replay"].reception.consumed(),
        Some(&(v.clone(), 2))
    );
    assert!(repair.accepts("replay") && !repair.deferred("replay"));
    assert!(!repair.accepts("incoming"));
    assert!(repair.accepts("new") && repair.accepts("repair"));
    assert!(!repair.accepts("steady") && !repair.accepts("lost"));
    assert!(repair.deferred("incoming") && repair.deferred("lost") && repair.deferred("new"));
}

#[test]
fn normal_reception_preserves_order_sources_and_local_stamps() {
    let v = local_version();
    let mut tip = v.clone();
    tip.snapshot = "tip".into();
    let mut normal = Recovery::resolve(
        None,
        [
            action("z", Reception::Download),
            action("prepared", Reception::Tip),
            ("incoming".into(), None),
            action("a", Reception::Download),
            action("steady", Reception::Keep),
            action("earlier", Reception::Earlier((v.clone(), 3))),
        ],
        Default::default(),
        &Default::default(),
        [("ready".into(), v.clone()), ("earlier".into(), tip.clone())].into(),
        |_| panic!(),
        |_| Some(Default::default()),
    )
    .unwrap();
    assert_eq!(normal.source("earlier", &tip).1, (&v, Some(3)));
    assert_eq!(normal.source("ready", &tip).1, (&v, None));
    assert_eq!(normal.source("incoming", &tip).1, (&tip, None));
    assert!(normal.restamp("z", "after".into()).is_none());
    assert!(normal.restamp("steady", String::new()).is_none());
    normal.restamp("steady", "after".into()).unwrap();
    assert_eq!(
        normal.action(),
        BatchAction::Receive(&["z".into(), "incoming".into(), "a".into()])
    );
    assert_eq!(normal.increments()["steady"].stamp, "after");
    assert_eq!(normal.increments()["z"].stamp, "before");
    assert_eq!(normal.increments()["z"].reception, Reception::Tip);
}

#[test]
fn duplicate_increments_are_rejected() {
    assert!(Recovery::resolve(
        None,
        [
            action("x", Reception::Download),
            action("x", Reception::Tip)
        ],
        missing(),
        &Default::default(),
        Default::default(),
        |_| panic!(),
        |_| panic!()
    )
    .is_err());
}

#[test]
fn title_requires_an_active_target_and_a_verified_tip_for_changes() {
    let v = local_version();
    let a = Some("a".into());
    let b = Some("b".into());
    let mut old = sample_member().info;
    old.name = a.clone();
    let mut peer = old.clone();
    peer.name = b.clone();
    let direct = action("t", Reception::Keep).1.unwrap();
    assert!(
        matches!(direct.title(&old,&peer,|_|panic!(),Some(false),&v,Some(&v)),Ok((name,_)) if *name==b)
    );
    let choose = |base, archived, latest: bool, active: bool, adopted| {
        let mut plan = action("t", Reception::Keep).1.unwrap();
        plan.row = Baseline::published("p", "t", v.clone(), [1; 32], base);
        if active {
            plan.name = a.clone();
        } else {
            plan.row.attach(&v, "native", 1).unwrap();
        }
        let mut state = TitleState::confirmed(base);
        let mut prior = v.clone();
        prior.snapshot = "prior".into();
        state.pending = Some(prior);
        plan.row
            .record_title(TitleUpdate::Active(state), &a)
            .unwrap();
        plan.title(
            &old,
            &peer,
            |_| Some(adopted),
            archived,
            &v,
            latest.then_some(&v),
        )
        .map(|(name, state)| (name.clone(), state.pending))
    };
    assert_eq!(
        choose(&a, Some(false), true, true, false).ok(),
        Some((b.clone(), None))
    );
    assert_eq!(
        choose(&b, Some(false), true, true, false).ok(),
        Some((a.clone(), Some(v.clone())))
    );
    assert_eq!(
        choose(&a, Some(false), true, false, false).ok(),
        Some((b.clone(), None))
    );
    assert_eq!(
        choose(&None, Some(false), true, true, true).ok(),
        Some((b.clone(), None))
    );
    assert!(matches!(
        choose(&None, Some(false), true, true, false),
        Err(TitleError::Conflict)
    ));
    let mut uncertain = action("t", Reception::Keep).1.unwrap();
    uncertain.name = a.clone();
    let mut pending = TitleState::confirmed(&None);
    pending.pending = Some(v.clone());
    uncertain
        .row
        .record_title(TitleUpdate::Active(pending), &a)
        .unwrap();
    let prior = uncertain.row.clone();
    assert!(matches!(
        uncertain.title(&old, &peer, |_| None, Some(false), &v, Some(&v)),
        Err(TitleError::Evidence)
    ));
    assert_eq!(prior, uncertain.row);
    for (state, tip) in [(None, true), (Some(true), true), (Some(false), false)] {
        assert!(matches!(
            choose(&a, state, tip, true, false),
            Err(TitleError::Unknown)
        ));
    }
}
#[test]
fn movement_only_accepts_one_non_repair_handoff() {
    let plan = |id, status| Recovery::movement(id, action("t", status).1.unwrap());
    let download = plan("t", Reception::Download).unwrap();
    let ready = plan("t", Reception::Tip).unwrap();
    assert_eq!(download.action(), BatchAction::Receive(&["t".into()]));
    assert_eq!(ready.action(), BatchAction::Publish);
    assert_eq!(
        download.increments()["t"].reception,
        ready.increments()["t"].reception
    );
    let earlier = local_version();
    let prepared = plan("t", Reception::Earlier((earlier.clone(), 2))).unwrap();
    assert_eq!(prepared.action(), BatchAction::Publish);
    assert_eq!(
        prepared.source("t", &local_version()).1,
        (&earlier, Some(2))
    );
    assert!(plan("other", Reception::Download).is_none());
    for status in [
        Reception::Keep,
        Reception::FinishLocal,
        Reception::Replay((earlier, 2)),
    ] {
        assert!(plan("t", status).is_none());
    }
}

#[test]
fn field_only_receipt_cannot_replace_the_common_publication() {
    use macaron_core::objects::{ObjectRef, VersionRef};
    let version = |device: &str| VersionRef {
        dataset: "d".into(),
        device: device.into(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(device.as_bytes()),
    };
    let local = version("a");
    let peer = version("b");
    let mut row = Baseline::published("p", "t", local.clone(), [1; 32], &None);
    let update = ArchiveUpdate::plan(
        Some(row.clone()),
        &peer,
        (false, true),
        (None, true, false),
        |_, _| panic!(),
    )
    .unwrap()
    .unwrap();
    assert!(update.apply());
    let previous = ObjectRef::seal(b"before");
    assert!(update
        .confirm(&mut row, false, Some((&local, previous.clone())))
        .is_none());
    assert!(update
        .confirm(&mut row, true, Some((&peer, previous.clone())))
        .is_none());
    assert!(row.archive().is_none());
    let mut stale = row.clone();
    stale.attach(&peer, "other", 1).unwrap();
    let before = stale.clone();
    assert!(update
        .confirm(&mut stale, true, Some((&local, previous.clone())))
        .is_none());
    assert_eq!(stale, before);
    update
        .confirm(&mut row, true, Some((&local, previous)))
        .unwrap();
    let stored = serde_json::to_value(&row).unwrap();
    for (field, value) in [
        ("checked", serde_json::json!(peer)),
        ("previous", serde_json::Value::Null),
        ("pending", serde_json::json!(local)),
    ] {
        let mut bad = stored.clone();
        bad["archive"][field] = value;
        assert!(!serde_json::from_value::<Baseline>(bad).unwrap().valid());
    }
    assert_eq!(row.publication(), &local);
    assert_eq!(row.observed_archive(&peer, Some(false)), Some(true));
    assert_eq!(row.observed_archive(&version("other"), Some(false)), None);
    let name = Some("renamed".into());
    let original_title = row.title().clone();
    let mut plan = action("t", Reception::Tip).1.unwrap();
    plan.row = row.clone();
    let rename = |plan: &Increment, source: &VersionRef, target: &str, current: &Option<String>| {
        plan.rename(
            source,
            target,
            || Some(current.clone()),
            &Some("next".into()),
            TitleState::confirmed(&None),
        )
    };
    assert!(rename(&plan, &peer, "", &None).is_none());
    assert!(rename(&plan, &peer, "target", &name).is_none());
    let update = plan
        .rename(
            &peer,
            "target",
            || Some(None),
            &name,
            TitleState::confirmed(&name),
        )
        .unwrap();
    assert_eq!(
        serde_json::to_value(&row).unwrap().get("receipt"),
        Some(&serde_json::Value::Null)
    );
    row.record_title(update, &name).unwrap();
    assert_eq!(row.title(), &original_title);
    let before = row.clone();
    let mut foreign = peer.clone();
    foreign.dataset = "foreign".into();
    assert!(rename(&plan, &foreign, "target", &None).is_none());
    let other = ArchiveUpdate::plan(
        Some(row.clone()),
        &foreign,
        (true, false),
        (None, true, false),
        |_, _| panic!(),
    );
    assert_eq!(
        (row.observed_archive(&foreign, Some(false)), other.is_some()),
        (None, false)
    );
    assert!(row
        .record_title(TitleUpdate::Active(TitleState::confirmed(&None)), &name)
        .is_none());
    let mut invalid = TitleState::confirmed(&name);
    invalid.pending = Some(foreign);
    assert!(row
        .record_title(TitleUpdate::Active(invalid.clone()), &name)
        .is_none());
    assert!(Recovery::default()
        .advance::<()>(
            row.clone(),
            Some(before.clone()),
            std::slice::from_ref(&local),
            Some(invalid),
            None,
            None
        )
        .is_none());
    assert_eq!(row, before);
    plan.row = row.clone();
    assert!(rename(&plan, &peer, "target", &name).is_some());
    assert!(rename(&plan, &peer, "other", &name).is_none());
    assert!(rename(&plan, &local, "target", &name).is_none());
    let mut stored = serde_json::to_value(&row).unwrap();
    stored["retired"]["target"] = serde_json::json!("stamp");
    plan.row = serde_json::from_value(stored.clone()).unwrap();
    assert!(plan.row.valid());
    assert!(rename(&plan, &peer, "target", &name).is_none());
    stored["receipt"] = serde_json::Value::Null;
    plan.row = serde_json::from_value(stored).unwrap();
    assert!(rename(&plan, &peer, "target", &None).is_none());
    plan.reception = Reception::Keep;
    assert!(rename(&plan, &peer, "other", &None).is_none());
    assert!(matches!(
        rename(&plan, &peer, "t", &None),
        Some(TitleUpdate::Active(_))
    ));
}

#[test]
fn observation_members_must_be_nonempty_and_unique() {
    assert!(Observations::try_from(vec![(String::new(), None)]).is_err());
    assert!(Observations::try_from(vec![]).is_ok());
    assert!(Observations::try_from(vec![
        (
            "same".into(),
            Some(State::Compared {
                local: false,
                remote: false
            })
        ),
        ("same".into(), Some(State::Query))
    ])
    .is_err());
    let repeated = serde_json::json!([["t", null], ["t", null]]);
    assert!(serde_json::from_value::<Observations>(repeated).is_err());
}

#[test]
fn partial_coordination_cannot_certify_zero() {
    let counts = Observations::try_from(vec![
        ("masked".into(), Some(State::Query)),
        ("missing".into(), None),
    ])
    .unwrap()
    .counts();
    assert_eq!(counts.synced, None);
    assert_eq!(counts.query_only, 1);
    assert_eq!(counts.unverified, 1);
    let unverified = State::status(Some(State::Unverified));
    assert_eq!(unverified.synced, Some(false));
    assert_eq!(State::status(None).synced, None);
    let synced = Some(State::Compared {
        local: false,
        remote: false,
    });
    let known = Observations::try_from(vec![
        ("a".into(), Some(State::Unverified)),
        ("b".into(), synced),
    ])
    .unwrap()
    .counts();
    assert_eq!(known.synced, Some(1));
    assert_eq!(known.unverified, 1);
    assert_eq!((known.local_changed, known.remote_changed), (None, None));
}

#[test]
fn cached_observations_recompute_totals_from_comparisons() {
    let invalid = serde_json::json!([["t",{"Compared":{"local":false}}]]);
    assert!(serde_json::from_value::<Observations>(invalid).is_err());
    for local in [false, true] {
        for remote in [false, true] {
            let fact = State::Compared { local, remote };
            let facts = Observations::try_from(vec![("t".into(), Some(fact))]).unwrap();
            let stored = serde_json::to_value(facts).unwrap();
            let loaded = serde_json::from_value::<Observations>(stored).unwrap();
            let detail = State::status(loaded.members()[0].1);
            let totals = loaded.counts();
            assert_eq!(detail.synced, Some(!local && !remote));
            assert_eq!(totals.synced, detail.synced.map(usize::from));
            assert_eq!(totals.local_changed, Some(usize::from(local)));
            assert_eq!(totals.remote_changed, Some(usize::from(remote)));
        }
    }
}

#[test]
fn finish_the_sealed_handoff_before_a_later_append() {
    use macaron_core::{
        objects::{ObjectRef, VersionRef},
        session::{OriginTurn, TurnInfo},
    };
    use serde_json::json;
    let version = |device: &str, snapshot: &str| VersionRef {
        device: device.into(),
        dataset: "d".into(),
        snapshot: snapshot.into(),
        manifest: ObjectRef::seal(snapshot.as_bytes()),
    };
    let own = version("own", "v1");
    let prior = version("peer", "v2");
    let tip = version("peer", "v3");
    let row = Baseline::published("p", "t", own.clone(), [1; 32], &None);
    let turn = |id: &str| TurnInfo {
        id: id.into(),
        status: "completed".into(),
        inherited: None,
        started_at: None,
        completed_at: None,
        duration_ms: None,
    };
    let local = [turn("a")];
    let mut incoming = [turn("a"), turn("b"), turn("c")];
    incoming[0].inherited = Some(OriginTurn {
        dataset: "d".into(),
        device: "own".into(),
        snapshot: "v1".into(),
        thread: "t".into(),
        turn: "a".into(),
    });
    let events: Vec<_> = ["a", "b", "c"]
        .into_iter()
        .flat_map(|id| {
            [
                json!({"turnId":id,"item":{"type":"userMessage","text":id}}),
                json!({"turnId":id,"item":{"type":"agentMessage"}}),
            ]
        })
        .collect();
    let base = (&own, &local[..], &events[..2]);
    let peer = (&tip, &incoming[..], &events[..]);
    let prepared = |turns: Vec<TurnInfo>| {
        row.reception(
            base,
            peer,
            None,
            |_| panic!(),
            || {
                Some(Prepared::Earlier(
                    prior.clone(),
                    (turns, events[..4].to_vec()),
                ))
            },
        )
    };
    assert_eq!(prepared(incoming[..1].to_vec()), Some(Reception::Download));
    let plan = prepared(incoming[..2].to_vec()).unwrap();
    assert_eq!(plan.consumed(), Some(&(prior.clone(), 2)));
    let mut changed = incoming[..2].to_vec();
    changed[0].inherited = None;
    use macaron_core::sync::lineage::{extension, strict_extension};
    assert_eq!(
        extension(&local, &incoming[..1], &events[..2], &events[..2]),
        Some(false)
    );
    assert!(!strict_extension(
        &local,
        &incoming[..1],
        &events[..2],
        &events[..2]
    ));
    assert!(strict_extension(
        &local,
        &changed,
        &events[..2],
        &events[..4]
    ));
    assert!(!strict_extension(
        &local,
        &changed,
        &events[..2],
        &events[..3]
    ));
    assert!(prepared(changed).is_none());
    let local_repair = Some(Baseline::interrupted(
        &local,
        &local,
        &events[..2],
        &events[..2],
    ));
    assert_eq!(
        row.reception(base, peer, local_repair, |_| panic!(), || panic!()),
        Some(Reception::FinishLocal)
    );
    let replay = Some(Baseline::interrupted(
        &local,
        &incoming[..2],
        &events[..2],
        &events[..4],
    ));
    let mut echoed = incoming.clone();
    echoed[0].inherited = None;
    for t in &mut echoed[1..] {
        t.inherited = Some(t.origin(&tip, "t"));
    }
    assert_eq!(
        echoed[1].origin(&own, "other"),
        echoed[1].inherited.clone().unwrap()
    );
    let valid = |published: &[TurnInfo]| {
        macaron_core::sync::lineage::matches_inherited_prefix(
            1, &tip, "t", &incoming, published, &events, &events,
        )
    };
    assert!(valid(&echoed));
    for origin in [
        turn("b").origin(&prior, "t"),
        turn("b").origin(&tip, "wrong"),
        turn("b").origin(&own, "t"),
    ] {
        let mut changed = echoed.clone();
        changed[1].inherited = Some(origin);
        assert!(!valid(&changed));
    }
    let mut earlier = incoming.clone();
    earlier[0].inherited.as_mut().unwrap().snapshot = "older".into();
    let check = |n| {
        let mut evidence = Some(n);
        row.reception(
            base,
            (&tip, &earlier, &events),
            None,
            |s| {
                assert_eq!(s, "older");
                evidence.take()
            },
            || Some(Prepared::Absent),
        )
    };
    let records = events[..2].to_vec();
    assert_eq!(
        check((local.to_vec(), records.clone())),
        Some(Reception::Download)
    );
    assert_eq!(check((vec![], records.clone())), None);
    assert_eq!(check((incoming[..1].to_vec(), records)), None);
    assert_eq!(check((local.to_vec(), vec![])), None);
    assert_eq!(check((local.to_vec(), events[2..4].to_vec())), None);
    echoed[2].inherited.as_mut().unwrap().turn = "b".into();
    assert!(!valid(&echoed));
    assert_eq!(
        row.reception(
            base,
            (&prior, &incoming[..2], &events[..4]),
            replay,
            |_| panic!(),
            || panic!()
        ),
        Some(Reception::Replay((prior.clone(), 2)))
    );
}

#[test]
fn policy_uses_the_device_verified_at_open() {
    let own = Uuid::from_u128(9);
    let policy = SourcePolicy::<()>::open(own, "policy".into(), None).unwrap();
    assert_eq!(policy.device(), own);
    let stored = serde_json::to_value(policy).unwrap();
    assert!(stored.get("own").is_none());
    let other = Uuid::from_u128(10);
    let saved = serde_json::from_value(stored).unwrap();
    let reopened = SourcePolicy::<()>::open(other, "policy".into(), Some(saved)).unwrap();
    assert_eq!(reopened.device(), other);
    assert!(reopened.allows(other));
    assert!(!reopened.allows(own));
}

#[test]
fn active_target_requires_a_matching_listing_or_empty_direct_read() {
    use macaron_core::capture::{History, Verification};
    let read = |archived, turns: Vec<serde_json::Value>| History {
        verification: Verification::BidirectionalPages,
        archived,
        metadata: serde_json::json!({"id":"t"}),
        entries: vec![vec![]; turns.len()],
        turns,
        raw_entries: None,
    };
    let empty = || read(None, vec![]);
    assert_eq!(
        empty().active_target("t", false).unwrap().archived,
        Some(false)
    );
    assert!(empty().active_target("other", false).is_none());
    assert!(empty().active_target("t", true).is_none());
    assert!(read(Some(true), vec![]).active_target("t", true).is_none());
    let turns = vec![serde_json::json!({"id":"turn"})];
    assert!(read(None, turns.clone())
        .active_target("t", false)
        .is_none());
    assert!(read(Some(false), turns).active_target("t", true).is_some());
}

#[test]
fn preview_is_project_scoped_but_writes_require_settled_moves() {
    use macaron_core::snapshot::directory::Directory;
    let mut d = Directory::default();
    assert!(d.moves_settled());
    d.pending_moves.insert("t".into(), ["a".into()].into());
    assert!(d.pending_move_for("a"));
    assert!(!d.pending_move_for("b"));
    assert!(!d.moves_settled());
    for moved in [None, Some(false), Some(true)] {
        assert_eq!(Ownership::confirmed_move(moved), moved == Some(true));
    }
}

#[test]
fn echo_cannot_borrow_a_title_from_another_publication() {
    let mut m = sample_member();
    m.info.name = Some("accepted".into());
    let v = local_version();
    let peer = version("peer");
    let row = Baseline::published("p", "t", v.clone(), m.business, &m.info.name);
    assert_eq!(row.echo_title(&v, &m, &m, &peer), Some("accepted"));
    let mut later = v.clone();
    later.manifest = ObjectRef::seal(b"changed");
    assert_eq!(row.echo_title(&later, &m, &m, &peer), None);
    assert_eq!(row.confirmed_title(&m, &m, &peer), Some("accepted"));
}

#[test]
fn direct_comparison_keeps_local_directory_and_peer_archive_independent() {
    use macaron_core::capture::{History, Verification};
    let native = History {
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: serde_json::json!({"cwd":"local"}),
        turns: vec![],
        entries: vec![],
        raw_entries: None,
    };
    let info = sample_member().info;
    let digest = info.record_signature(&[]).unwrap();
    let row = Baseline::published("p", "t", local_version(), [0; 32], &None);
    let compare = |cwd: &str, archived| {
        let mut peer = info.clone();
        peer.archived = archived;
        State::status(State::direct(
            &row,
            &version("peer"),
            (&info, &[], cwd),
            (&native, &digest),
            &peer,
        ))
    };
    assert_eq!(compare("local", Some(false)).synced, Some(true));
    let changed = compare("other", Some(true));
    assert_eq!(changed.local_changed, Some(true));
    assert_eq!(changed.remote_changed, Some(true));
    assert_eq!(compare("local", None).synced, None);
    let v = version("1");
    let next = version("2");
    assert!(State::handoff(&v, &next, false, || None).is_none());
    assert_eq!(
        State::status(State::handoff(&v, &next, false, || Some(false))).remote_changed,
        Some(true)
    );
    assert_eq!(
        State::status(State::handoff(&v, &next, true, || panic!())).synced,
        Some(true)
    );
}

#[test]
fn increment_selection_does_not_authorize_a_fork_or_a_changed_target() {
    use macaron_core::capture::{History, Verification};
    let mut h = History {
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: serde_json::json!({"cwd":"local"}),
        turns: vec![],
        entries: vec![],
        raw_entries: None,
    };
    let info = sample_member().info;
    let content = Content::Digest([0; 32]);
    assert!(Increment::eligible(content, &info, &info, Some(&h)));
    assert!(!Increment::eligible(Content::QueryOnly, &info, &info, None));
    assert!(Increment::check_target(&h, "local").is_some());
    assert!(Increment::check_target(&h, "other").is_none());
    h.metadata["forkedFromId"] = serde_json::json!("parent");
    assert!(Increment::check_target(&h, "local").is_none());
    h.archived = None;
    assert!(!Increment::eligible(content, &info, &info, Some(&h)));
    let row = Baseline::published("p", "t", local_version(), [0; 32], &None);
    let mut changed = info.clone();
    changed.name = Some("new".into());
    assert!(row
        .check_increment_metadata(false, &changed, &info)
        .is_some());
    assert!(row
        .check_increment_metadata(true, &changed, &info)
        .is_none());
    changed.title = Some("changed".into());
    assert!(row
        .check_increment_metadata(false, &changed, &info)
        .is_none());
}
