use crate::media_fixture::*;
use macaron_runtime::{
    assets::Gap,
    media::{collect, read},
    segments,
};
use serde_json::json;
#[test]
fn offline() {
    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&path).unwrap();
    let dir = Dir(path);
    for _ in 0..2 {
        let mut s = macaron_adapters::PLATFORM.open(&dir.0).unwrap();
        let a = collect(
            macaron_adapters::PLATFORM,
            &mixed(),
            &mut Library(true),
            &mut s,
        )
        .unwrap();
        assert_eq!(a.grants.len(), 5);
        let root = save(&mut s, &segments::encode(source(), &a.records, 1).unwrap());
        drop(s);
        let s = macaron_adapters::PLATFORM.open(&dir.0).unwrap();
        let mut h = segments::read(&s, &root, &source()).unwrap();
        assert!(h.degraded.is_empty());
        assert!(segments::project("A", &h.records[1..2]).bytes.is_empty());
        for (i, (r, j)) in [(0, 0), (0, 1), (1, 0), (2, 0), (3, 0)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                read(
                    macaron_adapters::PLATFORM,
                    &s,
                    &h.records[r],
                    j,
                    &a.grants[i]
                ),
                Ok(png())
            );
        }
        assert_eq!(
            read(
                macaron_adapters::PLATFORM,
                &s,
                &h.records[0],
                1,
                &a.grants[0]
            ),
            Err(Gap::Denied)
        );
        for url in ["invalid", "data:image/png;base64,AAAA"] {
            h.records[0].event["item"]["content"][2]["url"] = json!(url);
            assert_eq!(
                read(
                    macaron_adapters::PLATFORM,
                    &s,
                    &h.records[0],
                    1,
                    &a.grants[1]
                ),
                Err(Gap::DigestMismatch)
            );
        }
    }
}
