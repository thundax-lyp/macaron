use macaron_core::{
    objects,
    objects::{ObjectRef, Record},
    segments::{self, Source},
    storage::{self, Memory, ObjectStore},
};
#[path = "../src/lineage.rs"]
mod lineage;
use lineage::*;
use serde_json::json;

fn put(store: &mut Memory, bytes: &[u8]) -> ObjectRef {
    let root = ObjectRef::seal(bytes);
    store.put(&root.key(), bytes).unwrap();
    root
}
fn save(store: &mut Memory, id: &str, events: &str) -> Pin {
    let source = Source {
        thread: "thread".into(),
        snapshot: id.into(),
        revision: id.into(),
    };
    let mut records = events
        .chars()
        .map(|c| Record {
            event: json!({"nested":[{"item":c}]}),
            assets: vec![],
        })
        .collect::<Vec<_>>();
    if id == "asset" {
        records[0].assets.push(objects::AssetRef {
            location: "/image".into(),
            blob: put(store, b"resource"),
        });
    }
    let archive = segments::encode(
        source.clone(),
        &records,
        if id == "local" { 1 } else { 4096 },
    )
    .unwrap();
    for bytes in archive.segments {
        put(store, &bytes);
    }
    let root = put(store, &archive.index.bytes().unwrap());
    Pin { source, root }
}
fn sample(local: &str, remote: &str) -> (Memory, Comparison) {
    let mut s = Memory::default();
    let base = save(&mut s, "base", "ab");
    s.compare_exchange("coord", None, &base.root.key()).unwrap();
    let mut head = |id, data| Head {
        base: base.clone(),
        view: save(&mut s, id, data),
        basis: Basis::Original,
    };
    let local = head("local", local);
    let remote = head("remote", remote);
    (
        s,
        Comparison {
            base,
            local,
            remote,
        },
    )
}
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
        let (s, c) = sample(l, r);
        check(&s, &c, Ok(expected));
    }
}

fn check(s: &Memory, c: &Comparison, expected: Result<Decision, Pause>) {
    let coord = s.read_ref("coord").unwrap();
    let count = s.object_count().unwrap();
    let reopen = || {
        [&c.base, &c.local.view, &c.remote.view].map(|p| {
            let bytes = s.get(&p.root.key()).unwrap();
            assert!(ObjectRef::seal(&bytes) == p.root);
            let h = segments::read(s, &p.root, &p.source).unwrap();
            objects::encode(&h.records).unwrap()
        })
    };
    let before = reopen();
    for _ in 0..2 {
        assert_eq!(decide(s, c), expected);
        assert!(before == reopen());
        assert_eq!(s.object_count().unwrap(), count);
        assert_eq!(s.read_ref("coord").unwrap(), coord);
    }
}
#[test]
fn rewritten_or_truncated() {
    for data in ["ax", "ba", "a", "axc"] {
        let (s, c) = sample("abc", data);
        check(&s, &c, Err(Pause::ChangedPrefix(Side::Remote)));
    }
    let (mut s, mut c) = sample("ab", "ab");
    c.local.view = save(&mut s, "asset", "ab");
    check(&s, &c, Err(Pause::ChangedPrefix(Side::Local)));
}
#[test]
fn provenance() {
    let (s, mut c) = sample("ab", "abc");
    c.remote.base = c.local.view.clone();
    check(&s, &c, Err(Pause::BaseMismatch(Side::Remote)));
    c.remote.base = c.base.clone();
    c.remote.view.source.thread = "other".into();
    assert_eq!(decide(&s, &c), Err(Pause::WrongThread(Side::Remote)));
    c.remote.view.source = c.local.view.source.clone();
    assert_eq!(
        decide(&s, &c),
        Err(Pause::Unreadable(Side::Remote, segments::Fault::Index))
    );
}
#[test]
fn identical_mask_is_never_original_evidence() {
    let (mut s, mut c) = sample("abx", "aby");
    check(&s, &c, Ok(Decision::KeepLocalAndRemoteSide));
    for h in [&mut c.local, &mut c.remote] {
        h.view = save(&mut s, &h.view.source.snapshot, "ab*");
        h.basis = Basis::Masked;
    }
    check(&s, &c, Err(Pause::Masked(Side::Local)));
    c.local.basis = Basis::Missing;
    check(&s, &c, Err(Pause::MissingBasis(Side::Local)));
}
#[test]
fn receipt_binds_both_archives() {
    let (mut s, mut c) = sample("ab", "xyz");
    let view = c.remote.view.clone();
    let original = save(&mut s, "remote", "abc");
    let receipt = |view, original| Basis::Converted(Box::new(Receipt { view, original }));
    c.remote.basis = receipt(view.clone(), original.clone());
    check(&s, &c, Ok(Decision::ExtendLocal { from: 2 }));
    c.remote.basis = receipt(original.clone(), original);
    check(&s, &c, Err(Pause::InvalidReceipt(Side::Remote)));
    c.remote.basis = receipt(view.clone(), c.local.view.clone());
    check(&s, &c, Err(Pause::InvalidReceipt(Side::Remote)));
    c.remote.basis = receipt(view.clone(), save(&mut s, "remote", "ab"));
    check(&s, &c, Err(Pause::InvalidReceipt(Side::Remote)));
    let mut absent = view.clone();
    absent.root = ObjectRef::seal(b"missing");
    c.remote.basis = receipt(view, absent);
    check(
        &s,
        &c,
        Err(Pause::Unreadable(Side::Remote, segments::Fault::Index)),
    );
    c.remote.basis = Basis::Missing;
    check(&s, &c, Err(Pause::MissingBasis(Side::Remote)));
}

#[test]
fn same_revision_cannot_name_different_histories() {
    let (mut s, mut c) = sample("abc", "abd");
    c.remote.view = save(&mut s, "local", "abd");
    check(&s, &c, Err(Pause::ConflictingRevision));
    c.remote.view = save(&mut s, "base", "abc");
    check(&s, &c, Err(Pause::ConflictingRevision));
}

#[test]
fn lost_base_cannot_be_inferred_from_agreeing_heads() {
    let (s, mut c) = sample("abc", "abc");
    let coord = s.read_ref("coord").unwrap();
    let saved = c.base;
    c.base = saved.clone();
    c.base.root = ObjectRef::seal(b"absent");
    for _ in 0..2 {
        assert_eq!(
            decide(&s, &c),
            Err(Pause::Unreadable(Side::Base, segments::Fault::Index))
        );
        assert_eq!(s.read_ref("coord").unwrap(), coord);
        let h = segments::read(&s, &saved.root, &saved.source).unwrap();
        assert_eq!(h.records.len(), 2);
    }
}
