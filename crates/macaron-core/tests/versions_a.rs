use macaron_core::segments::vectors::OLD;
use macaron_core::{
    objects::ObjectRef,
    provider::Capabilities,
    segments::{legacy_segment, read, Fault, Source},
    storage::{Memory, ObjectStore},
    versions_a::*,
};
#[test]
fn matrix_preserves_legacy() {
    use Access::*;
    let mut s = Memory::default();
    let old = ObjectRef::seal(OLD);
    let baseline = ObjectRef::seal(b"baseline");
    s.put(&old.key(), OLD).unwrap();
    s.put(&baseline.key(), b"baseline").unwrap();
    for (format, codec, flags, methods, expected) in [
        (1, None, 3, 3, ReadOnly),
        (1, Some(1), 3, 3, Reject),
        (2, None, 3, 3, Reject),
        (9, Some(1), 3, 3, Reject),
        (2, Some(9), 3, 3, Reject),
        (2, Some(1), 3, 0, ReadOnly),
        (2, Some(1), 3, 1, ReadOnly),
        (2, Some(1), 3, 2, ReadOnly),
        (2, Some(1), 1, 3, ReadOnly),
        (2, Some(1), 2, 3, ReadOnly),
        (2, Some(1), 3, 3, Candidate),
    ] {
        let client = Capabilities {
            read: flags & 1 != 0,
            inject: flags & 2 != 0,
        };
        let verified = VerifiedMethods {
            read: methods & 1 != 0,
            inject: methods & 2 != 0,
        };
        assert_eq!(decide(format, codec, &client, &verified), expected);
        if format == 1 && codec.is_none() {
            assert_eq!(legacy_segment(&s, &old, "t", 0).unwrap(), OLD);
            assert_eq!(legacy_segment(&s, &old, "t", 1), Err(Fault::Index));
            let source = Source {
                thread: "t".into(),
                revision: "r".into(),
                snapshot: "s".into(),
            };
            assert_eq!(read(&s, &old, &source).err(), Some(Fault::Index));
        }
        assert_eq!(s.object_count().unwrap(), 2);
        assert_eq!(s.get(&old.key()).unwrap(), OLD);
        assert_eq!(s.get(&baseline.key()).unwrap(), b"baseline");
    }
}
