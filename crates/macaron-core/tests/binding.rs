#![cfg(any(unix, windows))]
use macaron_core::{
    binding::{Candidate, Choice::*, Failure, Policy::*, Root, Settings},
    identity::Device,
    local::Local,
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
    fn open<'a>(&self, grants: &'a [Candidate]) -> Settings<'a> {
        Settings::open(&self.0, "dataset", grants).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn root(sync_id: &str) -> Root<'_> {
    Root {
        sync_id,
        source: Uuid::from_u128(1),
        path: "/source/same",
    }
}
fn candidate(id: &str) -> Candidate {
    Candidate {
        native_id: id.into(),
        name: "same".into(),
        target: target(&format!("{id}/same")),
    }
}

fn target(path: &str) -> PathBuf {
    PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }).join(path)
}

#[test]
fn recommendations_never_bind() {
    let t = Temp::new();
    let grants = [candidate("a"), candidate("b")];
    let [a, b] = &grants;
    let r = root("first");
    let s = t.open(&grants);
    assert_eq!(s.resolve(r, "same", ExplicitOnly), Ok(ExplicitRequired));
    assert_eq!(
        s.resolve(r, "same", RecommendByName),
        Ok(Ambiguous(vec![a, b]))
    );
    assert_eq!(
        t.open(&grants[..1]).resolve(r, "same", RecommendByName),
        Ok(Suggested(a))
    );
    assert_eq!(
        t.open(&grants).resolve(r, "same", ExplicitOnly),
        Ok(ExplicitRequired)
    );
    let mut s = t.open(&grants);
    s.confirm(r, Some(b)).unwrap();
    assert_eq!(s.confirm(root("second"), Some(b)), Err(Failure::Occupied));
    s.confirm(root("second"), Some(a)).unwrap();
    let read = t.open(&grants);
    assert_eq!(read.resolve(r, "renamed", ExplicitOnly), Ok(Bound(b)));
    assert_eq!(
        read.resolve(root("second"), "same", ExplicitOnly),
        Ok(Bound(a))
    );
    let other = Root {
        source: Uuid::from_u128(2),
        ..r
    };
    assert_eq!(
        read.resolve(other, "same", ExplicitOnly),
        Ok(ExplicitRequired)
    );
    let separate = Settings::open(&t.0, "other", &grants).unwrap();
    assert_eq!(
        separate.resolve(r, "same", ExplicitOnly),
        Ok(ExplicitRequired)
    );
}

#[test]
fn path_cannot_grant_or_replace() {
    let t = Temp::new();
    let grants = [
        candidate("a"),
        Candidate {
            target: target("second"),
            ..candidate("a")
        },
    ];
    let [a, b] = &grants;
    let r = root("first");
    let mut stale = t.open(&grants);
    t.open(&grants).confirm(r, Some(a)).unwrap();
    assert_eq!(
        stale.confirm(r, Some(b)),
        Err(Failure::Storage(Error::Conflict))
    );
    let mut denied = t.open(&grants[1..]);
    assert_eq!(
        denied.resolve(r, "same", RecommendByName),
        Err(Failure::Unauthorized)
    );
    denied.confirm(r, None).unwrap();
    let forged = Candidate {
        target: r.path.into(),
        ..a.clone()
    };
    assert_eq!(denied.confirm(r, Some(&forged)), Err(Failure::Unauthorized));
    assert_eq!(t.open(&[]).confirm(r, Some(a)), Err(Failure::Unauthorized));
    assert_eq!(
        t.open(&grants).resolve(r, "same", ExplicitOnly),
        Ok(Bound(a))
    );
    let other = Root {
        source: Uuid::from_u128(2),
        ..r
    };
    t.open(&grants).confirm(other, Some(b)).unwrap();
    let read = t.open(&grants);
    assert_eq!(read.resolve(other, "same", ExplicitOnly), Ok(Bound(b)));
    assert_eq!(read.resolve(r, "same", ExplicitOnly), Ok(Bound(a)));
    let next = [candidate("new")];
    let mut stale = t.open(&next);
    stale.confirm(r, None).unwrap();
    assert_eq!(t.open(&grants).resolve(r, "", ExplicitOnly), Ok(Bound(a)));
    t.open(&grants)
        .configure("first", Some(true), None)
        .unwrap();
    let conflict = stale.confirm(r, next.first());
    assert_eq!(conflict, Err(Failure::Storage(Error::Conflict)));
    t.open(&next).confirm(r, next.first()).unwrap();
    let read = t.open(&next);
    assert_eq!(read.resolve(r, "", ExplicitOnly), Ok(Bound(&next[0])));
    assert_eq!(read.resolve(other, "", ExplicitOnly), Ok(ExplicitRequired));
    assert!(read.preferences("first").unwrap().pins);
}

#[test]
fn preference_updates_preserve_confirmed_roots() {
    let t = Temp::new();
    let grants = [candidate("a")];
    let r = root("first");
    let mut s = t.open(&grants);
    s.configure(r.sync_id, Some(true), None).unwrap();
    s.confirm(r, grants.first()).unwrap();
    s.confirm(r, grants.first()).unwrap();
    t.open(&grants)
        .configure(r.sync_id, None, Some(true))
        .unwrap();
    let read = t.open(&grants);
    let preferences = read.preferences(r.sync_id).unwrap();
    assert!(preferences.pins && preferences.groups);
    assert_eq!(read.resolve(r, "same", ExplicitOnly), Ok(Bound(&grants[0])));
}
