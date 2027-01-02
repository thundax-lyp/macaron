use macaron_core::project::{Candidate, ProjectBinding};
use uuid::Uuid;

fn root(name: &str) -> Candidate {
    Candidate {
        native_id: "native".into(),
        name: "project".into(),
        target: std::path::Path::new(if cfg!(windows) { "C:/" } else { "/" }).join(name),
    }
}

#[test]
fn extra_roots_require_explicit_aliases_and_cannot_be_borrowed() {
    let device = Uuid::from_u128(1);
    let grants = [root("a"), root("b")];
    let a = grants[0].target.to_str().unwrap();
    let b = grants[1].target.to_str().unwrap();
    let aliases = [("remote".into(), a.into())].into();
    let binding = ProjectBinding::default()
        .local(device, &grants, aliases)
        .unwrap();
    let accepts = |from: &str, to: &str, own| {
        let pairs = [(from.to_owned(), to.to_owned())].into();
        let result = ProjectBinding::matching(&pairs, own).is_some_and(|accepts| accepts(&binding));
        result
    };
    assert!(accepts("remote", a, false));
    assert!(!accepts("remote", b, false));
    assert!(!accepts("other", a, false));
    assert!(!accepts("remote", a, true));
    let full = [(a.into(), a.into()), (b.into(), b.into())].into();
    assert!(ProjectBinding::matching(&full, true).unwrap()(&binding));
    let duplicate = [("x".into(), a.into()), ("y".into(), a.into())].into();
    assert!(ProjectBinding::matching(&duplicate, false).is_none());
    assert!(binding.clone().bind(device, a, &grants[1]).is_none());
    assert!(binding
        .local(
            device,
            &[root("c")],
            [("unknown".into(), "/missing".into())].into()
        )
        .is_none());
}

#[test]
fn exact_matching_ignores_source_order_and_repeated_targets_across_devices() {
    let device = Uuid::from_u128(1);
    let (a, b) = (root("a"), root("b"));
    let pairs = [
        ("source-a".into(), b.target.to_str().unwrap().into()),
        ("source-b".into(), a.target.to_str().unwrap().into()),
    ]
    .into();
    let accepts = ProjectBinding::matching(&pairs, false).unwrap();
    let binding = ProjectBinding::default()
        .bind(device, "source-a", &b)
        .unwrap();
    assert!(!accepts(&binding));
    let binding = binding.bind(device, "source-b", &a).unwrap();
    assert!(accepts(&binding));
    let binding = binding.bind(Uuid::from_u128(2), "other", &a).unwrap();
    assert!(accepts(&binding));
    assert!(!accepts(
        &binding.bind(device, "extra", &root("c")).unwrap()
    ));
}
