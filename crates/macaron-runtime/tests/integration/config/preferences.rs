use super::Temp;
use macaron_runtime::{binding::Failure, preferences::Preferences, storage::Error};
#[test]
fn projects_persist_each_combination_of_switches() {
    let t = Temp::new();
    let cases = [
        ("a", false, false),
        ("b", false, true),
        ("c", true, false),
        ("d", true, true),
    ];
    let mut empty = t.open(&[]);
    for (id, p, g) in cases {
        let mut s = t.open(&[]);
        assert_eq!(s.preferences(id).unwrap(), Preferences::default());
        s.configure(id, Some(p), Some(g)).unwrap();
    }
    assert_eq!(
        empty.configure("d", Some(false), None),
        Err(Failure::Storage(Error::Conflict))
    );
    for (id, pins, groups) in cases {
        let prefs = t.open(&[]).configure(id, None, None).unwrap();
        assert_eq!(prefs, Preferences { pins, groups });
    }
}

#[test]
fn disabling_and_reopening_preserves_the_other_field() {
    let t = Temp::new();
    let id = "project";
    let saved = || t.open(&[]).preferences(id).unwrap();
    t.open(&[]).configure(id, Some(true), Some(true)).unwrap();
    let mut stale = t.open(&[]);
    t.open(&[]).configure(id, Some(false), None).unwrap();
    assert_eq!(
        saved(),
        Preferences {
            pins: false,
            groups: true
        }
    );
    assert_eq!(
        stale.configure(id, None, Some(true)),
        Err(Failure::Storage(Error::Conflict))
    );
    t.open(&[]).configure(id, None, Some(false)).unwrap();
    assert_eq!(saved(), Preferences::default());
    t.open(&[]).configure(id, Some(true), None).unwrap();
    assert_eq!(
        saved(),
        Preferences {
            pins: true,
            groups: false
        }
    );
}
