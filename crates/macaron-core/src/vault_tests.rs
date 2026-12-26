// All three OSes: no system credential adapter and no live Codex required.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::json;
use std::fs;

#[test]
fn account_scope_includes_local_identity_and_repository() {
    let c = json!({"directory":[1,2],"target":"local","device":Uuid::new_v4(),"dataset":Uuid::new_v4()});
    let account =
        |home: &str, c: &serde_json::Value| target(Path::new(home), c).unwrap().id().to_owned();
    let id = account("one", &c);
    assert_ne!(id, account("two", &c));
    for field in ["device", "target", "directory", "dataset"] {
        let mut other = c.clone();
        other[field] = json!(Uuid::new_v4());
        assert_ne!(id, account("one", &other));
    }
}

#[test]
fn local_reuses_ciphertext_and_authenticates_names() {
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    fs::create_dir(&root).unwrap();
    let id = Uuid::new_v4();
    let secret = Secret::new(random().unwrap());
    let mut store = Local::open(&root).unwrap();
    store.codec = Some(Codec::new(id, &secret));
    let key = Key::Named("private-title".into());
    let value = b"private-content";
    store.put(&key, value).unwrap();
    store.compare_exchange("private-list", None, &key).unwrap();
    let files = || {
        fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| {
                let path = e.unwrap().path();
                let name = path.file_name()?.to_str()?;
                (name.starts_with("obj-") || name.starts_with("ref-"))
                    .then(|| (name.to_owned(), fs::read(&path).unwrap()))
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let first = files();
    assert_eq!(first.len(), 2);
    store.put(&key, value).unwrap();
    assert!(store.put(&key, b"changed").is_err());
    assert!(first == files());
    assert_eq!(store.read_ref("private-list").unwrap().object, key);
    assert!(store.get(&key).unwrap() == value);
    let other = Codec::new(Uuid::new_v4(), &secret);
    for (name, bytes) in first {
        assert!(!name.contains("private") && !String::from_utf8_lossy(&bytes).contains("private"));
        let codec = store.codec.as_ref().unwrap();
        assert!(other.decode(&name, &bytes).is_err());
        assert!(codec.decode("wrong-file", &bytes).is_err());
        assert!(codec.decode(&name, &bytes[..20]).is_err());
        let mut damaged = bytes;
        *damaged.last_mut().unwrap() ^= 1;
        let digest = Sha256::digest(&damaged[32..]);
        damaged[..32].copy_from_slice(&digest);
        assert!(codec.decode(&name, &damaged).is_err());
    }
    drop(store);
    fs::remove_dir_all(root).unwrap()
}

#[test]
fn header_checks_both_wrappers_and_fails_closed_on_version() {
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    fs::create_dir(&root).unwrap();
    let id = Uuid::new_v4();
    let input = Input {
        kind: "create".into(),
        secret: Uuid::new_v4().to_string(),
        new: STANDARD.encode(random::<32>().unwrap()),
        saved: true,
    };
    let data = input.enroll(id).unwrap();
    let mut local = Local::open(&root).unwrap();
    local.put(&Key::Named(id.to_string()), &data).unwrap();
    let mut h = Header::read(&local, id).unwrap();
    let recovery = Input {
        kind: "recovery".into(),
        secret: input.new.clone(),
        new: String::new(),
        saved: false,
    };
    let master = h.unlock(&recovery).unwrap();
    h.password[0] ^= 1;
    assert!(h.unlock(&recovery).is_err() && h.verify(&master[..]).is_err());
    h.password[0] ^= 1;
    h.recovery[0] ^= 1;
    assert!(h.verify(&master[..]).is_err());
    h.recovery[0] ^= 1;
    h.version = 2;
    for e in fs::read_dir(&root).unwrap() {
        let path = e.unwrap().path();
        if path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("obj-")
        {
            fs::write(path, h.bytes().unwrap()).unwrap()
        }
    }
    assert!(Header::read(&local, id).is_err());
    drop(local);
    fs::remove_dir_all(root).unwrap()
}

// SEC-01/02. Compare the exact RPC bytes after reopening both Local formats.
#[test]
fn representation_wire_offsets() {
    use crate::{
        capture::Fragments,
        objects::{ObjectRef, Record},
        redaction, segments,
    };
    let rows = [
        r#"{"turnId":"t","item":{"type":"userMessage","id":"u","content":[{"type":"text","text":"password=ABC"}]}}"#,
        r#"{"turnId":"t","item":{"type":"agentMessage","id":"a","text":"password=密码"}}"#,
        r#"{"turnId":"t","item":{"type":"commandExecution","id":"c","command":"password=ABC","aggregatedOutput":"password=密码"}}"#,
        r#"{"turnId":"t","item":{"type":"functionCallOutput","id":"o","name":"tool","output":"password=\u0041"}}"#,
    ];
    let records: Vec<_> = rows
        .iter()
        .map(|row| Record {
            event: serde_json::from_str(row).unwrap(),
            assets: vec![],
        })
        .collect();
    let src = segments::Source {
        thread: "fixture".into(),
        snapshot: "s".into(),
        revision: "s".into(),
    };
    let raw = Fragments(rows.map(str::to_owned).to_vec());
    let input = segments::encode_entries(src.clone(), &records, 1, Some(&raw)).unwrap();
    for encrypted in [false, true] {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        let secret = Secret::new(random().unwrap());
        let id = Uuid::new_v4();
        let local = || {
            let mut s = Local::open(&root).unwrap();
            if encrypted {
                s.codec = Some(Codec::new(id, &secret));
            }
            s
        };
        let put = |s: &mut Local, b: &[u8]| {
            let r = ObjectRef::seal(b);
            s.put(&r.key(), b).unwrap();
            r
        };
        let mut s = local();
        for b in input.segments.iter().chain(&input.messages) {
            put(&mut s, b);
        }
        let index = put(&mut s, &input.index.bytes().unwrap());
        for preserve in [false, true] {
            let result = redaction::stage(&s, &index, &src, None, preserve).unwrap();
            assert_eq!(result.masked, if preserve { 0 } else { 5 });
            let a = &result.archive;
            for b in a.segments.iter().chain(&a.messages) {
                put(&mut s, b);
            }
            put(&mut s, &a.index.bytes().unwrap());
            let receipt = put(&mut s, &result.receipt);
            let reader = local();
            let copy = redaction::reopen(&reader, &receipt, &src).unwrap();
            assert_eq!(copy.native_candidate().is_ok(), preserve);
            assert!(copy.degraded().is_empty());
            assert_eq!(copy.query().len(), 4);
            for (i, part) in a.index.parts.iter().enumerate() {
                let mut expected = String::from_utf8(input.segments[i].clone()).unwrap();
                if !preserve {
                    expected = expected
                        .replace("password=ABC", "password=***")
                        .replace("password=密码", "password=******")
                        .replace(r"password=\u0041", "password=******");
                }
                let actual = reader.get(&part.segment.key()).unwrap();
                assert_eq!(part.first, i as u64);
                assert_eq!(part.segment.length, input.index.parts[i].segment.length);
                assert!(actual == expected.as_bytes());
                assert_eq!(part.messages["source"], json!(ObjectRef::seal(&actual)));
            }
        }
        drop(s);
        fs::remove_dir_all(root).unwrap();
    }
}
