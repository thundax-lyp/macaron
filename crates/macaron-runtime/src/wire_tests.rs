use crate::{
    local::Local,
    storage::{Key, ObjectStore},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use uuid::Uuid;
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
    let raw = Fragments::from_wire(rows.map(str::to_owned).to_vec());
    let input = segments::encode_entries(src.clone(), &records, 1, Some(&raw)).unwrap();
    {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        let local = || macaron_adapters::PLATFORM.open(&root).unwrap();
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
            let result =
                redaction::stage(macaron_adapters::PLATFORM, &s, &index, &src, None, preserve)
                    .unwrap();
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

// Private child of the CLI remote evidence tests. The parent obtains the
// physical files via Git plumbing / signed GET, without either Store adapter.
// Read the published wire format independently.
#[test]
#[ignore = "private child of remote proof tests"]
fn physical_reader() {
    use crate::objects::ObjectRef;
    use serde_json::Value;
    let (files, dataset, device, versions, fault): (
        std::collections::BTreeMap<String, Vec<u8>>,
        Uuid,
        Uuid,
        Vec<Value>,
        String,
    ) = serde_json::from_reader(std::io::stdin()).unwrap();
    let obj = |key: &str| format!("obj-{:x}", Sha256::digest(json!({"Named":key}).to_string()));
    let raw = &files[&format!("repository/{}", obj(&dataset.to_string()))];
    assert_eq!(
        serde_json::from_slice::<Value>(raw).unwrap(),
        json!({"dataset":dataset,"version":1})
    );
    let device_files = files
        .iter()
        .filter_map(|(path, bytes)| {
            let name = path.strip_prefix(&format!("{device}/"))?;
            Some((name, bytes.clone()))
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let parse = |raw: &[u8]| serde_json::from_slice::<Value>(raw).unwrap();
    let name = format!("device:{device}:{:x}", Sha256::digest(dataset.to_string()));
    let address = format!("ref-{:x}", Sha256::digest(&name));
    let reference = parse(&device_files[address.as_str()]);
    assert_eq!(
        device_files
            .keys()
            .filter(|k| k.starts_with("ref-"))
            .count(),
        1
    );
    assert!(reference["name"] == name && reference["version"] == versions.len());
    let fetch = |key: &str| &device_files[obj(key).as_str()];
    let latest = reference["target"]["Named"].as_str().unwrap();
    let raw = fetch(latest);
    assert!(latest == format!("sha256:{:x}", Sha256::digest(raw)));
    let catalog = parse(raw);
    assert_eq!(
        catalog["versions"].as_array().unwrap().len(),
        versions.len()
    );
    let seals = device_files
        .values()
        .filter(|bytes| {
            serde_json::from_slice::<Value>(bytes)
                .is_ok_and(|v| v["generation"].is_number() && v["version"]["snapshot"].is_string())
        })
        .count();
    assert_eq!(seals, versions.len() - usize::from(fault == "missing"));
    let mut result = Value::Null;
    for (i, saved) in versions.iter().enumerate() {
        let version = &catalog["versions"][i];
        assert!(
            version["dataset"] == json!(dataset)
                && version["device"] == json!(device)
                && version["snapshot"] == saved["snapshotId"]
                && version["manifest"] == saved["manifest"]
        );
        let key = format!("published-v1:{}", saved["snapshotId"].as_str().unwrap());
        let physical = obj(&key);
        let last = i + 1 == versions.len();
        if last && fault == "missing" {
            assert!(!device_files.contains_key(physical.as_str()));
            continue;
        }
        let mut proof = parse(fetch(&key));
        assert!(
            proof["version"] == *version
                && proof["sync"] == catalog["sync_id"]
                && proof["native"] == catalog["native_project"]
        );
        let generation = if last && fault == "mismatch" {
            i + 2
        } else {
            i + 1
        };
        assert_eq!(proof["generation"], generation);
        let seal: ObjectRef = serde_json::from_value(proof["catalog"].clone()).unwrap();
        let Key::Named(prefix_key) = seal.key() else {
            unreachable!()
        };
        let prefix = fetch(&prefix_key);
        assert!(ObjectRef::seal(prefix) == seal);
        let mut expected = catalog.clone();
        expected["versions"].as_array_mut().unwrap().truncate(i + 1);
        assert!(parse(prefix) == expected);
        if last && fault == "valid" {
            // Authenticated fixture at the same address but with a wrong
            // generation. Authentication failure would test a different path.
            proof["generation"] = json!(i + 2);
            let raw = std::str::from_utf8(fetch(&key)).unwrap().replacen(
                &format!(r#""generation":{}"#, i + 1),
                &format!(r#""generation":{}"#, i + 2),
                1,
            );
            assert!(parse(raw.as_bytes()) == proof);
            let wrong = raw.into_bytes();
            result = json!([format!("{device}/{physical}"), wrong]);
        }
    }
    println!("READER {result}");
}
