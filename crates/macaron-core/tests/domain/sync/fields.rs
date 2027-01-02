#[test]
fn archive_requires_a_baseline_only_when_values_differ() {
    use macaron_core::{
        objects::{ObjectRef, VersionRef},
        sync::baseline::{ArchiveUpdate, Baseline},
    };
    let version = VersionRef {
        device: "peer".into(),
        dataset: "d".into(),
        snapshot: "s".into(),
        manifest: ObjectRef::seal(b"v"),
    };
    let plan = |prior, local, remote| {
        ArchiveUpdate::plan(
            prior,
            &version,
            (local, remote),
            (None, false, false),
            |_, _| panic!(),
        )
    };
    for local in [false, true] {
        assert!(plan(None, local, !local).is_none());
        let mut row = Baseline::published("p", "t", version.clone(), [0; 32], &None);
        let equal = plan(None, local, local).unwrap().unwrap();
        assert!(!equal.apply());
        equal.confirm(&mut row, local, None).unwrap();
        let incoming = plan(Some(row.clone()), local, !local).unwrap().unwrap();
        assert!(incoming.apply());
        assert_eq!(incoming.evidence().0.common, !local);
        let keep = plan(Some(row.clone()), !local, local).unwrap().unwrap();
        assert!(!keep.apply());
        let before = row.clone();
        assert!(keep.confirm(&mut row, local, None).is_none());
        assert!(keep
            .confirm(&mut row, !local, Some((&version, ObjectRef::seal(b"old"))))
            .is_none());
        assert_eq!(row, before);
        keep.confirm(&mut row, !local, None).unwrap();
        let state = row.archive().unwrap();
        assert_eq!(state.common, local);
        assert_eq!(state.pending.as_ref(), Some(&version));
        assert!(row.valid());
        assert_eq!(row.observed_archive(&version, Some(local)), None);
        let adopted = ArchiveUpdate::plan(
            Some(row.clone()),
            &version,
            (!local, local),
            (None, false, false),
            |sent, pending| {
                assert_eq!(sent, !local);
                assert_eq!(pending, &version);
                Some(true)
            },
        )
        .unwrap()
        .unwrap();
        assert!(adopted.apply());
        let mut other = version.clone();
        other.dataset = "foreign".into();
        let mut foreign = Baseline::published("p", "t", other, [0; 32], &None);
        assert!(keep.confirm(&mut foreign, !local, None).is_none());
        assert!(foreign.archive().is_none());
    }
}
