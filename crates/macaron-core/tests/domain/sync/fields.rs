use macaron_core::sync::fields::*;

#[test]
fn archive_requires_a_baseline_only_when_values_differ() {
    for local in [false, true] {
        assert!(archive(local, !local, None).is_none());
        assert!(!archive(local, local, None).unwrap().apply);
        let incoming = archive(local, !local, Some(local)).unwrap();
        assert!(incoming.apply);
        assert_eq!((incoming.expected, incoming.common), (!local, !local));
        let keep = archive(local, !local, Some(!local)).unwrap();
        assert!(!keep.apply);
        assert_eq!((keep.expected, keep.common), (local, !local));
    }
}
#[test]
fn title_requires_an_active_target_and_a_verified_tip_for_changes() {
    let a = Some("a".to_string());
    let b = Some("b".to_string());
    let choose = |base, archived, tip| title(&a, &b, &base, true, archived, tip);
    assert_eq!(choose(title_key(&a), Some(false), true).ok(), Some(&b));
    assert_eq!(choose(title_key(&b), Some(false), true).ok(), Some(&a));
    assert!(matches!(
        choose(title_key(&None), Some(false), true),
        Err(TitleError::Conflict)
    ));
    for (state, tip) in [(None, true), (Some(true), true), (Some(false), false)] {
        assert!(matches!(
            choose(title_key(&a), state, tip),
            Err(TitleError::Unknown)
        ));
    }
}
