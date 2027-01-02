use super::*;

fn check_third_device_access(a: &Machine, x: &str, cid: &str, third: &str, peer: &str, fork: &str) {
    a.confirm(&["setup", "--authorize-device", cid], "save");
    let read = ["thread", "read", "a", "--snapshot", third];
    assert!(a.run(&read, 1).get("data").is_none());
    consent(a, &a.store, x, cid);
    a.confirm(&["setup", "--authorize-device", peer], "save");
    assert!(a
        .run(&["thread", "read", "a", "--snapshot", fork], 1)
        .get("data")
        .is_none());
    consent(a, &a.store, x, peer);
    assert_eq!(
        a.run(&["thread", "read", "a", "--snapshot", fork], 0)["data"]["threadId"],
        "a"
    );
    a.confirm(&["setup", "--revoke-device", peer], "save");
    assert_eq!(a.run(&read, 0)["data"]["threadId"], "a");
    a.confirm(&["setup", "--authorize-device", peer], "save");
    assert_eq!(a.run(&read, 0)["data"]["threadId"], "a");
    let mut rpc = wire(a, &a.store, &[x.to_owned()], false);
    assert_eq!(rpc.call("Threads", json!({"snapshot":fork})), false);
    assert_eq!(
        rpc.call("Threads", json!({"snapshot":third}))["data"]["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    rpc.finish()
}

pub(super) fn verify_device_isolation() {
    exercise(false, false)
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn verify_device_batch() {
    exercise(true, false)
}

fn exercise(batch: bool, images: bool) {
    let tmp = Temp(rpc_temp());
    let (a, mut s, p, x) = Machine::new(&tmp.0.join("a"));
    let saved = batch.then(|| {
        scope::add(&mut s, 10, &a.root, &p);
        scope::add(&mut s, 12, &a.root, &Value::Null);
        a.confirm(&["backup"], "mask")
    });
    drop(s);
    let (b, s, q, _) = Machine::new(&tmp.0.join("b"));
    drop(s);
    let device = |m: &Machine| {
        Device::open(
            macaron_adapters::PLATFORM
                .open(m.home.join(".macaron/identity"))
                .unwrap(),
        )
        .unwrap()
    };
    let da = device(&a);
    let db = device(&b);
    let own = da.source().id().to_string();
    let peer = db.source().id().to_string();
    let policy = macaron_runtime::sync::sources::Policy::load(
        macaron_adapters::PLATFORM,
        &a.home.join(".macaron"),
    )
    .unwrap();
    let one="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let two="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGP49R8AAvYB+iHKH5cAAAAASUVORK5CYII=";
    let publish = |d: &Device,
                   native: &Value,
                   root: &Path,
                   prior,
                   word: &str,
                   png: &str,
                   snapshot: Uuid| {
        let branch = tmp.0.join(d.source().id().to_string());
        if !branch.exists() {
            private_dir(&branch)
        }
        let ids = ["a", "b"];
        let sample=Project{metadata:json!({"id":native,"roots":[root]}), requested_sources:SOURCES,threads:ids.iter().map(|id|{
 let item=json!({"type":"userMessage","id":"u","content":[{"type":"text","text":word},{"type":"image","url":format!("data:image/png;base64,{png}")}]});
 History{raw_entries:None,verification:Verification::BidirectionalPages,archived:Some(false),metadata:json!({"id":id,"projectId":native,"cwd":root}),turns:vec![json!({"id":"t","status":"completed","items":[item]})],entries:vec![vec![json!({"turnId":"t","item":item})]]}
 }).collect()};
        let req = backup::Request {
            scope: backup::Scope {
                dataset: policy.dataset(),
                device: d.source().id(),
                sync_id: &x,
                native_project: text(native),
                threads: &ids,
            },
            device: d,
            destination: "synthetic",
            comparison_key: &[if native == &p { 17 } else { 19 }; 32],
            snapshot,
            expected: prior,
        };
        let snap = backup::publish(
            macaron_adapters::PLATFORM,
            &mut macaron_adapters::PLATFORM.open(&branch).unwrap(),
            req,
            &sample,
            &mut Empty,
            |_| true,
            |_| Decision::Confirm,
        )
        .unwrap()
        .version
        .unwrap()
        .snapshot;
        for (file, data) in files(&branch) {
            let path = a.store.join(file.file_name().unwrap());
            if !path.exists()
                || path
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with("ref-")
            {
                fs::write(&path, data).unwrap();
                mode(&path, 0o600)
            }
        }
        snap
    };
    let remote = publish(&db, &q, &b.root, None, "duo same", one, Uuid::new_v4());
    let fork = publish(&db, &q, &b.root, Some(1), "duo fork", two, Uuid::new_v4());
    a.confirm(&["setup", "--authorize-device", &peer], "save");
    a.confirm(
        &["backup", "--project", &x, "--offline-read", "grant"],
        "grant",
    );
    consent(&a, &a.store, &x, &peer);
    if images {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let mut big = STANDARD.decode(one).unwrap();
        big.resize(49001, 0);
        let large = publish(
            &db,
            &q,
            &b.root,
            Some(2),
            "big",
            &STANDARD.encode(&big),
            Uuid::new_v4(),
        );
        return model_images(
            &a,
            policy.dataset(),
            &x,
            &peer,
            [&remote, &fork, &large],
            [one, two],
        );
    }
    if let Some(saved) = saved {
        let local = &saved["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["projectId"] == x)
            .unwrap()["snapshotId"];
        let verify = |id: &str, code| a.run(&["verify", "--snapshot", id], code);
        let expected = verify(&remote, 0);
        assert_eq!(expected["data"]["snapshotId"], remote);
        assert_eq!(expected["data"]["complete"], true);
        let own = verify(text(local), 0);
        let before = files(&a.store);
        let (path, raw) = before
            .iter()
            .find(|(_, v)| {
                serde_json::from_slice::<Value>(v)
                    .is_ok_and(|r| r["id"] == saved["data"]["batchId"] && r["changed"].is_array())
            })
            .unwrap();
        fs::write(path, b"broken").unwrap();
        let bad = files(&a.store);
        assert!(verify(text(local), 1).get("data").is_none());
        assert_eq!(verify(&remote, 0), expected);
        assert_eq!(bad, files(&a.store));
        fs::write(path, raw).unwrap();
        assert_eq!(verify(text(local), 0), own);
        assert_eq!(before, files(&a.store));
        return;
    }
    let mut w = wire(&a, &a.store, std::slice::from_ref(&x), true);
    let all = ["thread", "search", "duo", "--limit", "1"];
    let params = json!({"searchTerm":"duo","limit":1});
    let incomplete = |w: &mut Wire| {
        for explicit in [false, true] {
            let mut cmd = all.to_vec();
            let mut args = params.clone();
            if explicit {
                cmd.extend(["--from", &own, "--from", &peer]);
                args["sourceDeviceIds"] = json!([own, peer]);
            }
            let plain = a.command(binary()).args(&cmd).output().unwrap();
            assert_eq!(plain.status.code(), Some(1));
            assert!(
                plain.stdout.is_empty()
                    && String::from_utf8(plain.stderr).unwrap().contains("不完整")
            );
            let cli = a.run(&cmd, 1);
            let rpc = w.call("thread/search", args);
            assert!(text(&cli["error"]).contains("不完整"));
            assert_eq!(rpc, json!({"success":false,"error":cli["error"]}));
            assert!(cli.get("data").is_none());
        }
        let only = a.run(&[&all[..], &["--from", &peer]].concat(), 0);
        let r = w.call(
            "thread/search",
            json!({"searchTerm":"duo","limit":1,"sourceDeviceIds":[peer]}),
        );
        assert_eq!(only["data"]["items"], r["data"]["items"]);
        assert_eq!(
            r["data"]["items"][0]["versions"].as_array().unwrap().len(),
            2
        );
        assert_eq!(
            a.run(&["thread", "read", "a", "--snapshot", &remote], 0)["data"]["threadId"],
            "a"
        );
    };
    incomplete(&mut w);
    let local = publish(&da, &p, &a.root, None, "duo same", one, Uuid::new_v4());
    let verify = ["verify", "--snapshot", &local];
    let other_verify = ["verify", "--snapshot", &fork];
    let good = a.run(&verify, 0);
    assert_eq!(good["data"]["snapshotId"], local);
    assert_eq!(good["data"]["complete"], true);
    assert_eq!(text(&good["results"][0]["sha256"]).len(), 64);
    let peer_good = a.run(&other_verify, 0);
    let original = files(&a.store);
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let head = macaron_runtime::storage::ObjectStore::read_ref(
        &store,
        &db.namespace(policy.dataset()).unwrap().device_ref(),
    )
    .unwrap();
    let (dir, raw) = original
        .iter()
        .find(|(_, v)| ObjectRef::seal(v).key() == head.object)
        .unwrap();
    fs::write(dir, b"broken").unwrap();
    let broken = files(&a.store);
    assert!(a.run(&other_verify, 1).get("data").is_none());
    assert_eq!(a.run(&verify, 0), good);
    assert_eq!(
        a.run(&["thread", "read", "a", "--snapshot", &local], 0)["data"]["threadId"],
        "a"
    );
    assert!(a.run(&all, 1).get("data").is_none());
    assert_eq!(files(&a.store), broken);
    fs::write(dir, raw).unwrap();
    assert_eq!(a.run(&other_verify, 0), peer_good);
    assert_eq!(files(&a.store), original);
    let page = a.run(&all, 0);
    let other = w.call("thread/search", params.clone());
    assert_eq!(page["data"]["items"], other["data"]["items"]);
    let versions = page["data"]["items"][0]["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    let digest = |png: &str| {
        json!(ObjectRef::seal(
            &base64::Engine::decode(&base64::engine::general_purpose::STANDARD, png).unwrap()
        ))
        .to_string()
    };
    for (snap, source, word, png, wrong, count) in [
        (&local, &own, "duo same", one, two, 2),
        (&remote, &peer, "duo same", one, two, 2),
        (&fork, &peer, "duo fork", two, one, 1),
    ] {
        let v = versions
            .iter()
            .find(|v| text(&v["snippet"]).contains(word))
            .unwrap();
        let locations = v["locations"].as_array().unwrap();
        assert_eq!(locations.len(), count);
        assert!(locations.contains(&json!({"snapshotId":snap,"source":source,"projectId":x})));
        let r = a.run(&["thread", "items", "a", "t", "--snapshot", snap], 0);
        let item = &r["data"]["items"][0];
        assert!(text(&item["content"]).contains(word));
        let assets = item["assets"].to_string();
        assert!(assets.contains(&digest(png)) && !assets.contains(&digest(wrong)));
    }
    let reference = files(&a.store)
        .into_iter()
        .find(|(path, data)| {
            path.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("ref-")
                && String::from_utf8_lossy(data).contains(&own)
        })
        .unwrap()
        .0;
    let moved = tmp.0.join("unavailable");
    fs::rename(&reference, &moved).unwrap();
    incomplete(&mut w);
    fs::rename(&moved, &reference).unwrap();
    assert_eq!(a.run(&all, 0), page);
    a.confirm(&["setup", "--revoke-device", &peer], "save");
    assert!(a
        .run(
            &[&all[..], &["--cursor", text(&page["data"]["nextCursor"])]].concat(),
            1
        )
        .get("data")
        .is_none());
    assert_eq!(
        w.call(
            "thread/search",
            json!({"searchTerm":"duo","limit":1,"cursor":other["data"]["nextCursor"]})
        ),
        false
    );
    assert!(a.run(&other_verify, 1).get("data").is_none());
    assert_eq!(a.run(&verify, 0), good);
    let now = a.run(&all, 0);
    let r = w.call("thread/search", params);
    assert_eq!(now["data"]["items"], r["data"]["items"]);
    for result in [now, r] {
        let rows = result["data"]["items"][0]["versions"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0]["locations"],
            json!([{"snapshotId":local,"source":own,"projectId":x}])
        );
        assert_eq!(result["data"]["coverage"].as_array().unwrap().len(), 1);
        for denied in [&peer, &remote, &fork, "duo fork"] {
            assert!(!result.to_string().contains(denied))
        }
    }
    assert!(a
        .run(&["thread", "items", "a", "t", "--snapshot", &fork], 1)
        .get("data")
        .is_none());
    w.finish();
    let (c, host, _, _) = Machine::new(&tmp.0.join("c"));
    drop(host);
    let dc = device(&c);
    assert_eq!(dc.source().name(), db.source().name());
    let cid = dc.source().id().to_string();
    assert_ne!(cid, peer);
    let third = publish(&dc, &q, &b.root, None, "duo third", one, Uuid::new_v4());
    check_third_device_access(&a, &x, &cid, &third, &peer, &fork);
    publish(
        &dc,
        &q,
        &b.root,
        Some(1),
        "different owner",
        two,
        Uuid::parse_str(&local).unwrap(),
    );
    let conflict = files(&a.store);
    assert!(a.run(&verify, 1).get("data").is_none());
    assert_eq!(files(&a.store), conflict);
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn fixed_images() {
    exercise(false, true)
}

fn model_images(
    a: &Machine,
    dataset: &str,
    project: &str,
    peer: &str,
    snapshots: [&str; 3],
    png: [&str; 2],
) {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use macaron_app_server::local::model::{Material, Purpose, Reading};
    use std::cell::RefCell;
    let local = Host {
        host: crate::bootstrap::host(),
        home: a.home.clone(),
        source: a.host.clone(),
        program: a.program.clone(),
        target: a.store.clone(),
    };
    let items = snapshots.map(|snapshot| Material {
        dataset: dataset.into(),
        project: project.into(),
        source: peer.parse().unwrap(),
        thread: "a".into(),
        snapshot: snapshot.into(),
    });
    let received = RefCell::new(Vec::new());
    let before = files(&a.store);
    let entries = || {
        fs::read_dir(a.home.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let dirs = entries();
    let purpose = Purpose::Answer;
    let request = |material: usize, reference: Uuid| {
        serde_json::to_vec(&json!({"purpose":"answer","material":material,"reference":reference}))
            .unwrap()
    };
    let run = |old: Option<macaron_app_server::local::model::ImagePermit>| {
        let result = local.with_model(
            Reading::Data(Parent::default()),
            purpose,
            items.to_vec(),
            |_, _| true,
            |bytes| {
                received
                    .borrow_mut()
                    .push(serde_json::from_slice::<Value>(bytes).unwrap());
                true
            },
            |tool, permit| {
                if let Some(previous) = old {
                    assert!(tool
                        .submit_image(&permit, &previous, &request(0, previous.reference()))
                        .is_none());
                    assert!(received.borrow().is_empty());
                    return None;
                }
                tool.submit(&permit, br#"{"purpose":"answer","material":0,"page":0}"#)
                    .unwrap();
                let text = received.borrow_mut().pop().unwrap();
                assert_eq!(text["text"], "duo same");
                assert!(!text.to_string().contains(png[0]));
                assert!(tool.submit(&permit, &request(0, Uuid::new_v4())).is_none());
                assert!(tool
                    .approve_image(&permit, 0, 0, 0, |_, _, _| false)
                    .is_none());
                assert!(tool
                    .approve_image(&permit, 0, 0, 1, |_, _, _| panic!())
                    .is_none());
                assert!(tool
                    .approve_image(&permit, 2, 0, 0, |_, _, _| panic!())
                    .is_none());
                let approve = |index: usize| {
                    tool.approve_image(&permit, index, 0, 0, |why, item, image| {
                        assert_eq!(why, purpose);
                        assert_eq!(item, &items[index]);
                        assert_eq!(
                            image.asset.blob,
                            macaron_runtime::objects::ObjectRef::seal(
                                &STANDARD.decode(png[index]).unwrap()
                            )
                        );
                        true
                    })
                    .unwrap()
                };
                let first = approve(0);
                let second = approve(1);
                let reference = first.reference();
                assert!(tool
                    .submit_image(&permit, &first, &request(1, reference))
                    .is_none());
                assert!(tool
                    .submit_image(&permit, &second, &request(1, reference))
                    .is_none());
                let mut redirect = json!({"purpose":"answer","material":0,"reference":reference});
                redirect["redirect"] = json!("https://example.invalid");
                let wrong = json!({"purpose":"summarize","material":0,"reference":reference});
                for bad in [redirect, wrong] {
                    assert!(tool
                        .submit_image(&permit, &first, &serde_json::to_vec(&bad).unwrap())
                        .is_none());
                }
                assert!(received.borrow().is_empty());
                let text_delivery = tool.delivery(&permit);
                for (i, grant) in [&first, &second].into_iter().enumerate() {
                    tool.submit_image(&permit, grant, &request(i, grant.reference()))
                        .unwrap();
                    let result = received.borrow_mut().pop().unwrap();
                    let actual = STANDARD.decode(result["base64"].as_str().unwrap()).unwrap();
                    assert_eq!(actual, STANDARD.decode(png[i]).unwrap());
                    assert_eq!(result["size"], actual.len());
                    assert_eq!(result["mediaType"], "image/png");
                    assert_eq!(tool.delivery(&permit), text_delivery);
                }
                tool.revoke();
                assert!(tool
                    .submit_image(&permit, &first, &request(0, reference))
                    .is_none());
                Some(first)
            },
        );
        result.unwrap()
    };
    let old = run(None).unwrap();
    assert!(run(Some(old)).is_none());
    assert_eq!(dirs, entries());
    assert!(before == files(&a.store));
}
