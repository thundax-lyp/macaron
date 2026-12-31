use super::*;

#[test]
fn degraded_index() {
    check_damage(false, false);
}

#[test]
fn corrupt_index_and_segment() {
    check_damage(true, false);
}

#[test]
fn missing_or_truncated_segment_with_intact_index() {
    check_damage(false, true);
    check_damage(true, true);
}

#[test]
fn unknown_package_is_never_imported_or_rewritten() {
    let home = Home::new();
    let path = home.0.join("unknown.pack");
    fs::write(&path, b"unknown-format\nSYNTHETIC").unwrap();
    mode(&path, 0o600);
    let before = files(&home.0);
    for command in ["verify", "restore", "thread read a"] {
        home.run(&format!("{command} --source {}", path.display()), 1);
        assert_eq!(before, files(&home.0));
    }
}

#[test]
fn verify_shared_dependency_and_unknown_impact() {
    use macaron_runtime::{
        objects::{ObjectRef, Record},
        segments::Index,
    };
    let h = Home::new();
    let ids = ["a", "b", "c"];
    h.configure(&ids, &["a", "b"]);
    h.host("shared-asset", &ids);
    let saved = h.run(BACKUP, 0);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    remove_host(&h.0);
    let verify = |suffix: &str, code| {
        let before = files(&h.0);
        let result = h.run(&format!("verify --snapshot {id} {suffix}"), code);
        assert_eq!(before, files(&h.0));
        result
    };
    let ok = verify("", 0);
    let all = files(&h.0.join("local"));
    let find = |r: &ObjectRef| all.iter().find(|(_, b)| ObjectRef::seal(b) == *r).unwrap();
    let digest = |r: &ObjectRef| r.sha256.map(|b| format!("{b:02x}")).concat();
    // Build the reference table independently before removing any objects.
    let mut refs = vec![];
    let mut plain = vec![];
    for (_, bytes) in &all {
        let Ok(index) = serde_json::from_slice::<Index>(bytes) else {
            continue;
        };
        if index.source.snapshot != id {
            continue;
        }
        for p in index.parts {
            let (_, body) = find(&p.segment);
            let line: Value =
                serde_json::from_slice(body.split(|b| *b == b'\n').next().unwrap()).unwrap();
            let r: Record = serde_json::from_value(line["record"].clone()).unwrap();
            if index.source.thread == "c" {
                assert!(r.assets.is_empty());
                plain.extend([
                    (p.segment, "body"),
                    (ObjectRef::seal(bytes), "historyIndex"),
                ]);
                continue;
            }
            refs.push((
                index.source.thread.clone(),
                r.assets[0].blob.clone(),
                p.segment,
                ObjectRef::seal(bytes),
                serde_json::from_value::<ObjectRef>(p.messages["object"].clone()).unwrap(),
            ));
        }
    }
    refs.sort_by_key(|r| r.0.clone());
    assert_eq!(
        refs.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        ["a", "b"]
    );
    assert_eq!(plain.len(), 2);
    let blob = &refs[0].1;
    assert!(refs.iter().all(|r| r.1 == *blob));
    let (path, bytes) = find(blob);
    fs::remove_file(path).unwrap();
    let failed = verify("", 1);
    let impact = &failed["data"]["impact"];
    assert_eq!(impact["unknown"], false);
    let mut actual = impact["issues"].as_array().unwrap().clone();
    actual.sort_by_key(|i| i["threadId"].to_string());
    let expected: Vec<_> = refs
        .iter()
        .map(|r| json!({"threadId":r.0,"sha256":digest(&r.1),"kind":"dependency"}))
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(
        verify("--thread b", 1)["data"]["impact"]["issues"],
        json!([expected[1]])
    );
    assert_eq!(verify("--thread c", 0)["data"]["complete"], true);
    let (c, good) = find(&plain[0].0);
    fs::write(c, b"bad").unwrap();
    let combined = verify("", 1);
    let issues = combined["data"]["impact"]["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 3);
    assert!(expected.iter().all(|issue| issues.contains(issue)));
    assert!(issues.contains(&json!({"kind":"body","threadId":"c","sha256":digest(&plain[0].0)})));
    fs::write(c, good).unwrap();
    assert_eq!(verify("", 1), failed);
    let (first, body) = find(&refs[0].2);
    fs::write(first, b"broken").unwrap();
    let mixed = verify("", 1);
    let impact = &mixed["data"]["impact"];
    assert_eq!(impact["unknown"], true);
    let issues = impact["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 2);
    assert!(issues.contains(&expected[1]));
    assert!(issues.contains(&json!({"kind":"body","threadId":"a","sha256":digest(&refs[0].2)})));
    fs::write(first, body).unwrap();
    assert_eq!(verify("", 1), failed);
    let denied = verify("--project wrong", 1);
    assert!(denied.get("data").is_none());
    assert!(denied.to_string().contains("影响范围未知"));
    h.configure(&["a"], &["a"]);
    assert_eq!(verify("", 1), denied);
    h.configure(&ids, &[]);
    assert_eq!(verify("", 1), denied);
    h.configure(&ids, &["a", "b"]);
    fs::write(path, bytes).unwrap();
    mode(path, 0o600);
    h.configure(&ids, &[]);
    assert_eq!(verify("", 1), denied);
    h.configure(&ids, &["a", "b"]);
    assert_eq!(verify("", 0), ok);
    for (object, kind) in [
        (&refs[0].2, "body"),
        (&refs[0].3, "historyIndex"),
        (&refs[0].4, "messageIndex"),
    ] {
        let (file, good) = find(object);
        fs::write(file, b"bad").unwrap();
        assert_eq!(
            verify("", 1)["data"]["impact"],
            json!({"unknown":kind!="messageIndex","issues":[{"threadId":"a","kind":kind,"sha256":digest(object)}]})
        );
        assert_eq!(verify("--thread b", 0)["data"]["complete"], true);
        fs::write(file, good).unwrap();
        assert_eq!(verify("", 0), ok);
    }
    let (manifest, raw) = all
        .iter()
        .find(|(_, b)| {
            serde_json::from_slice::<Value>(b)
                .is_ok_and(|m| m["snapshot"] == id && m["members"].is_array())
        })
        .unwrap();
    let metadata: Value = serde_json::from_slice(raw).unwrap();
    let c = metadata["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == "c")
        .unwrap();
    plain.push((
        serde_json::from_value(c["receipt"].clone()).unwrap(),
        "receipt",
    ));
    for (object, kind) in plain {
        let (file, good) = find(&object);
        fs::write(file, b"broken").unwrap();
        assert_eq!(
            verify("", 1)["data"]["impact"],
            json!({"unknown":true,"issues":[{"threadId":"c","kind":kind,"sha256":digest(&object)}]})
        );
        fs::write(file, good).unwrap();
        assert_eq!(verify("", 0), ok);
    }
    let member = metadata["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["thread"] == "a")
        .unwrap();
    let receipt: ObjectRef = serde_json::from_value(member["receipt"].clone()).unwrap();
    let (file, good) = find(&receipt);
    fs::write(file, b"bad").unwrap();
    assert_eq!(
        verify("", 1)["data"]["impact"],
        json!({"unknown":true,"issues":[{"kind":"receipt","threadId":"a","sha256":digest(&receipt)}]})
    );
    fs::write(file, good).unwrap();
    assert_eq!(verify("", 0), ok);
    fs::write(manifest, b"bad").unwrap();
    assert_eq!(verify("", 1), denied);
    assert_eq!(verify("--thread a", 1), denied);
    fs::write(manifest, raw).unwrap();
    assert_eq!(verify("", 0), ok);
}
