use macaron_core::{
    objects::{ObjectRef, VersionRef},
    snapshot::{
        directory::{Batch, Catalog, Directory},
        model::Publication,
    },
    versions::FORMAT,
};
use uuid::Uuid;

fn device() -> Uuid {
    Uuid::from_u128(100)
}
fn version(n: u8) -> VersionRef {
    VersionRef {
        dataset: "d".into(),
        device: device().to_string(),
        snapshot: Uuid::from_u128(n.into()).to_string(),
        manifest: ObjectRef::seal(&[n]),
    }
}
fn directory() -> Directory {
    let project = |id: &str, ids: &[u8]| Catalog {
        format: FORMAT,
        sync_id: id.into(),
        native_project: id.into(),
        versions: ids.iter().copied().map(version).collect(),
    };
    // Exit 3 and entry 4 share a batch. The target already had version 2.
    let batches = [vec![1, 2], vec![4, 3], vec![5]]
        .into_iter()
        .enumerate()
        .map(|(i, ids)| {
            let changed = ids.into_iter().map(version).collect::<Vec<_>>();
            let covered = changed
                .iter()
                .map(|v| {
                    let id = if *v == version(1) || *v == version(3) {
                        "a"
                    } else {
                        "b"
                    };
                    (id.into(), v.snapshot.clone())
                })
                .collect();
            Batch {
                id: version(10 + i as u8).snapshot,
                selection: vec!["a".into(), "b".into()],
                dynamic: false,
                action: "original".into(),
                move_sync: i == 1,
                changed,
                covered,
                partial: false,
                skipped: None,
            }
        })
        .collect();
    Directory {
        projects: vec![project("a", &[1, 3]), project("b", &[2, 4, 5])],
        owners: Default::default(),
        unknown_owner: false,
        source_tag: Some([0; 32]),
        pending_moves: Default::default(),
        retry_snapshot: None,
        receipts: (10..13).map(version).collect(),
        batches,
    }
}

#[test]
fn arrival_is_device_local_and_includes_the_published_suffix() {
    let mut d = directory();
    assert!(d.history("d", device(), 3).unwrap().is_empty());
    let (batch, target, history) = d.arrival(&version(3), "b").unwrap();
    assert!(batch.move_sync && !batch.partial);
    assert_eq!(target.sync_id, "b");
    assert_eq!(history, [version(4), version(5)]);
    assert!(d.arrival(&version(3), "a").is_none());
    let mut other = version(3);
    other.device = Uuid::from_u128(101).to_string();
    assert!(d.arrival(&other, "b").is_none());
    assert!(d.history("d", Uuid::from_u128(101), 3).is_none());
    d.batches[1].partial = true;
    d.batches[1].move_sync = false;
    assert!(d.history("d", device(), 3).is_some());
    let (batch, _, _) = d.arrival(&version(3), "b").unwrap();
    assert!(batch.partial && !batch.move_sync);
    assert_eq!(
        d.select(Some(&version(11).snapshot))
            .map(|(_, index, partial)| (index, partial))
            .collect::<Vec<_>>(),
        [(1, true), (1, true)]
    );
}
#[test]
fn coverage_can_select_a_reused_version_but_cannot_prove_arrival() {
    let mut d = directory();
    d.batches[1].changed.remove(0);
    d.batches[1].covered.insert("b".into(), version(2).snapshot);
    d.projects[1].versions.remove(1);
    assert!(d.history("d", device(), 3).unwrap().is_empty());
    assert!(d.arrival(&version(3), "b").is_none());
    let selected = d
        .select(Some(&version(11).snapshot))
        .map(|(c, i, _)| c.versions[i].clone())
        .collect::<Vec<_>>();
    assert_eq!(selected, [version(3), version(2)]);
    let mut d = directory();
    d.batches[2].covered.insert("a".into(), version(1).snapshot);
    let pairs = d.history("d", device(), 3).unwrap();
    let [(_, want, tip, other)] = pairs.as_slice() else {
        panic!()
    };
    assert!(*want == Publication::Original);
    assert_eq!((*tip, *other), (&version(3), &version(1)));
}
#[test]
fn reject_two_advances_reordered_or_forged_history() {
    let mut d = directory();
    d.batches[1].changed.push(version(5));
    d.batches.pop();
    d.receipts.pop();
    assert!(d.history("d", device(), 2).is_none());
    d.batches[1].covered.insert("b".into(), version(5).snapshot);
    assert!(d.history("d", device(), 2).is_none());
    let mut d = directory();
    d.projects[1].versions.swap(1, 2);
    assert!(d.history("d", device(), 3).is_none());
    let mut d = directory();
    d.batches[1].changed[0].manifest = version(5).manifest;
    assert!(d.history("d", device(), 3).is_none());
    assert!(d.arrival(&version(3), "b").is_none());
}

#[test]
fn fixed_selection_requires_one_meaning_per_id() {
    let candidate = |id: String| {
        let mut d = directory();
        // The single-project prefix legitimately shares its receipt with version 1.
        d.batches[0].changed.remove(0);
        d.batches[0].covered.remove("a");
        d.receipts.insert(0, version(1));
        d.batches[1].id = id;
        for (b, receipt) in d.batches.iter().zip(&mut d.receipts[1..]) {
            receipt.snapshot.clone_from(&b.id);
            receipt.manifest = ObjectRef::seal(&macaron_core::objects::encode(b).unwrap());
        }
        d
    };
    let valid = candidate(version(11).snapshot);
    assert!(valid.history("d", device(), 4).is_some());
    assert_eq!(valid.select(Some(&version(11).snapshot)).count(), 2);
    for id in [10, 1, 5] {
        let d = candidate(version(id).snapshot);
        assert!(d.history("d", device(), 4).is_none(), "ambiguous ID {id}");
    }
}
