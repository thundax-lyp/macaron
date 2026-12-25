#![cfg(any(unix, windows))]
use macaron_core::{
    binding::{Failure, Settings},
    identity::Device,
    local::Local,
    preferences_a::{Comparison, Decision::*, Preferences},
    storage::Error,
};
use std::{fs, path::PathBuf};
use uuid::Uuid;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&path).unwrap();
        Device::initialize_with(Local::open(&path).unwrap(), || Some("local".into())).unwrap();
        Self(path)
    }
    fn open(&self) -> Settings<'static> {
        Settings::open(&self.0, "dataset", &[]).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn independent_switches() {
    let t = Temp::new();
    let cases = [
        ("a", false, false),
        ("b", false, true),
        ("c", true, false),
        ("d", true, true),
    ];
    let mut stale = t.open();
    for (id, p, g) in cases {
        let mut s = t.open();
        assert_eq!(s.preferences(id).unwrap(), Preferences::default());
        s.configure(id, Some(p), Some(g)).unwrap();
    }
    assert_eq!(
        stale.configure("d", Some(false), None),
        Err(Failure::Storage(Error::Conflict))
    );
    for (id, pins, groups) in cases {
        let prefs = t.open().configure(id, None, None).unwrap();
        assert_eq!(prefs, Preferences { pins, groups });
        let plan = prefs.plan(compare(1, 2, 1), compare(1, 2, 2));
        assert_eq!(plan.pins, if pins { Restore } else { Disabled });
        assert_eq!(plan.groups, if groups { Publish } else { Disabled });
    }
    t.open().configure("d", None, Some(false)).unwrap();
    assert_eq!(
        t.open().preferences("d").unwrap(),
        t.open().preferences("c").unwrap()
    );
}
fn compare(l: u8, r: u8, b: u8) -> Comparison<'static, u8> {
    static VALUES: [u8; 4] = [0, 1, 2, 3];
    let at = |i: u8| Some(&VALUES[i as usize]);
    Comparison {
        local: at(l),
        remote: at(r),
        baseline: at(b),
    }
}

#[test]
fn reopening_recompares_without_erasing() {
    let t = Temp::new();
    let id = "project";
    t.open().configure(id, Some(true), Some(true)).unwrap();
    t.open().configure(id, Some(false), Some(false)).unwrap();
    // pins, groups, read, recent
    let local = (1, 2, true, [1, 2]);
    let remote = (2, 1, false, [2, 1]);
    let baseline = (3, 3);
    let plan = || {
        t.open().preferences(id).unwrap().plan(
            Comparison {
                local: Some(&local.0),
                remote: Some(&remote.0),
                baseline: Some(&baseline.0),
            },
            Comparison {
                local: Some(&local.1),
                remote: Some(&remote.1),
                baseline: Some(&baseline.1),
            },
        )
    };
    assert_eq!((plan().pins, plan().groups), (Disabled, Disabled));
    t.open().configure(id, Some(true), Some(true)).unwrap();
    assert_eq!((plan().pins, plan().groups), (Conflict, Conflict));
    assert_eq!(local, (1, 2, true, [1, 2]));
    assert_eq!(remote, (2, 1, false, [2, 1]));
    assert_eq!(baseline, (3, 3));
    let prefs = t.open().preferences(id).unwrap();
    let missing = Comparison {
        remote: None,
        ..compare(1, 0, 1)
    };
    let result = prefs.plan(missing, compare(0, 0, 2));
    assert_eq!((result.pins, result.groups), (Incomplete, Equal));
}
