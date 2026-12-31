//! BKP-02-05, BKP-02-06 and BKP-02-12 synthetic read boundary.
use macaron_runtime::capture::{Gap, Scope, SOURCES};
use serde_json::{json, Value};

const SELECTED: &[Scope] = &[
    Scope {
        project: "p",
        known: &["after-revert", "zero"],
    },
    Scope {
        project: "q",
        known: &["fork"],
    },
];

fn thread(project: &str, key: &str, source: &str) -> Value {
    json!({"id":key,"projectId":project,"source":source,"updatedAt":7,"status":{"type":"idle"},"turns":[],
        "historyMode":if key=="fork" {"paginated"}else{"legacy"}})
}
fn page(rows: Value, next: Option<&str>) -> Value {
    json!({"data":rows,"nextCursor":next})
}
fn last(rows: Value) -> Value {
    page(rows, None)
}
fn turn(id: &str) -> Value {
    json!({"id":id,"status":"completed","itemsView":"full","future":{"v":42},
        "items":[{"id":"z","type":"userMessage","content":[{"type":"localImage","path":"synthetic.png"}]},
        {"id":"a","type":"agentMessage","text":"synthetic","futureItem":true}]})
}
fn history(mut row: Value, keys: &[&str]) -> Vec<Value> {
    let mut out = vec![json!({"thread":row})];
    let turns: Vec<_> = keys.iter().map(|k| turn(k)).collect();
    if turns.is_empty() {
        out.push(last(json!([])))
    }
    for (i, t) in turns.iter().enumerate() {
        out.push(page(
            json!([t]),
            (i + 1 < turns.len()).then_some("next-turn"),
        ));
    }
    for t in &turns {
        for i in 0..2 {
            out.push(page(
                json!([{"item":t["items"][i],"turnId":t["id"],"extra":i}]),
                (i == 0).then_some("next-item"),
            ));
        }
    }
    if row["historyMode"] == "legacy" {
        row["turns"] = json!(turns)
    }
    out.push(json!({"thread":row}));
    out
}

/// Reusable fixture of the effective sequence after reverting the last turn
/// and a fork retaining its inherited prefix. No raw rollback log is consulted.
pub fn sample() -> Vec<Value> {
    let active = thread("p", "after-revert", "cli");
    let second = thread("p", "second", "vscode");
    let mut fork = thread("q", "fork", "appServer");
    fork["forkedFromId"] = json!("after-revert");
    let mut rows = vec![
        page(
            json!([{"id":"protected"},{"id":"p","updatedAt":1}]),
            Some("next-project"),
        ),
        last(json!([{"id":"q","updatedAt":2}])),
        page(json!([active]), Some("next-thread")),
        last(json!([second])),
    ];
    rows.extend(history(active, &["kept"]));
    rows.extend(history(second, &[]));
    rows.push(last(json!([])));
    rows.extend(history(thread("p", "zero", "exec"), &[]));
    rows.push(last(json!([])));
    rows.push(last(json!([fork])));
    rows.extend(history(fork, &["kept", "branch"]));
    rows
}
fn rpc(rows: Vec<Value>) -> Scripted {
    let mut server = Scripted::default();
    server
        .responses
        .push_back(json!({"id":0,"result":{"userAgent":"macaron/0.180.0-alpha.5.1"}}));
    server.responses.extend(
        rows.into_iter()
            .enumerate()
            .map(|(i, r)| json!({"id":i+1,"result":r})),
    );
    server
}
fn twice() -> Vec<Value> {
    let mut back = sample();
    let branch = back[20]["data"].take();
    back[20]["data"] = back[19]["data"].take();
    back[19]["data"] = branch;
    [sample(), back].concat()
}

#[test]
fn effective_history_and_wire_scope() {
    for _ in 0..2 {
        let rows = sample();
        let mut replies = twice();
        for reply in &mut replies {
            if let Some(thread) = reply.get_mut("thread") {
                thread["name"] = json!("same name");
            }
            if let Some(list) = reply["data"].as_array_mut() {
                for row in list.iter_mut().filter(|r| r.get("projectId").is_some()) {
                    row["name"] = json!("same name");
                }
            }
        }
        let server = rpc(replies);
        let sent = server.sent.clone();
        let client = Client::connect_capture(server).unwrap();
        assert!(!client.capabilities().inject);
        let result = client.capture(SELECTED).unwrap();
        assert_eq!(result.len(), 2);
        let p = &result[0].threads;
        assert_eq!(p.len(), 3);
        assert_eq!(p[0].archived, Some(false));
        assert_eq!(p[0].turns, [turn("kept")]);
        assert_eq!(p[1].metadata["id"], "second");
        assert_eq!(p[2].metadata["id"], "zero");
        assert_eq!(p[2].archived, None);
        assert!(p[2].turns.is_empty());
        assert_eq!(result[1].threads.len(), 1);
        let fork = &result[1].threads[0];
        assert_eq!(fork.archived, Some(true));
        for (item, project, id) in [
            (&p[0], "p", "after-revert"),
            (&p[1], "p", "second"),
            (fork, "q", "fork"),
        ] {
            assert_eq!(item.metadata["name"], "same name");
            assert_eq!(item.metadata["projectId"], project);
            assert_eq!(item.metadata["id"], id);
        }
        assert_eq!(fork.metadata["forkedFromId"], "after-revert");
        assert_eq!(fork.turns, [turn("kept"), turn("branch")]);
        assert_eq!(fork.entries[1][1]["extra"], 1);
        assert_eq!(
            fork.turns[1]["items"][0]["content"][0]["path"],
            "synthetic.png"
        );
        let frames = sent.borrow();
        assert_eq!(frames[0]["params"]["capabilities"]["experimentalApi"], true);
        assert_eq!(frames.len(), 2 + rows.len() * 2);
        for (pass, batch) in frames[2..].chunks(rows.len()).enumerate() {
            let mut lists = vec![];
            for (i, frame) in batch.iter().enumerate() {
                let args = &frame["params"];
                let method = frame["method"].as_str().unwrap();
                if i > 0 {
                    assert_eq!(args["cursor"], rows[i - 1]["nextCursor"])
                }
                match method {
                    "project/list" => (),
                    "thread/list" => {
                        assert_eq!(args["sourceKinds"], json!(SOURCES));
                        assert_eq!(SOURCES.len(), 10);
                        assert_eq!(args["modelProviders"], json!([]));
                        lists.push((
                            args["projectId"].as_str().unwrap(),
                            args["archived"].as_bool().unwrap(),
                        ))
                    }
                    "thread/read" => assert_eq!(args["threadId"], rows[i]["thread"]["id"]),
                    "thread/turns/list" | "thread/items/list" => {
                        let desc = pass == 1
                            && method == "thread/turns/list"
                            && args["threadId"] == "fork";
                        assert_eq!(args["sortDirection"], if desc { "desc" } else { "asc" });
                        if method == "thread/items/list" {
                            assert_eq!(args["turnId"], rows[i]["data"][0]["turnId"])
                        } else {
                            assert_eq!(args["itemsView"], "full")
                        }
                    }
                    _ => panic!("unexpected method"),
                }
                assert_ne!(args["threadId"], "protected");
            }
            assert_eq!(
                lists,
                [
                    ("p", false),
                    ("p", false),
                    ("p", true),
                    ("q", false),
                    ("q", true)
                ]
            );
        }
    }
}

fn rejected(rows: Vec<Value>, gap: Gap) {
    use macaron_runtime::storage::{Key, Memory, ObjectStore};
    let mut store = Memory::default();
    let baseline = Key::Named("baseline".into());
    store.put(&baseline, b"previous").unwrap();
    let server = rpc(rows);
    let sent = server.sent.clone();
    let client = Client::connect_capture(server).unwrap();
    assert_eq!(client.capture(SELECTED), Err(gap));
    assert_eq!(store.get(&baseline).unwrap(), b"previous");
    for f in &sent.borrow()[2..] {
        assert!(matches!(
            f["method"].as_str(),
            Some(
                "project/list"
                    | "thread/read"
                    | "thread/list"
                    | "thread/turns/list"
                    | "thread/items/list"
            )
        ));
        assert_ne!(f["params"]["threadId"], "protected");
    }
}
#[test]
fn no_stitching_or_partial_success() {
    let mut rows = twice();
    rows[7]["nextCursor"] = json!("next-item");
    rejected(rows, Gap::Cursor("thread/items/list"));
    let mut rows = twice();
    rows[6]["nextCursor"] = Value::Null;
    rejected(rows, Gap::MissingHistory);
    let mut rows = twice();
    rows[5] = last(json!([]));
    rows.drain(6..8);
    rejected(rows, Gap::MissingHistory);
    let mut rows = twice();
    rows[8]["thread"]["updatedAt"] = json!(8);
    rejected(rows, Gap::Changed);
    let mut rows = twice();
    rows[sample().len()]["data"][1]["updatedAt"] = json!(2);
    rejected(rows, Gap::Changed);
    let mut rows = twice();
    rows[6]["data"][0]["outputDeferred"] = json!(true);
    rejected(rows, Gap::PartialView);
    let mut rows = twice();
    rows[7]["data"][0]["turnId"] = json!("other");
    rejected(rows, Gap::MissingHistory);
    let mut rows = twice();
    rows[3]["data"][0]["id"] = json!("after-revert");
    rejected(rows, Gap::Duplicate("thread/list"));
    let mut rows = twice();
    rows[2]["data"][0] = thread("other", "protected", "cli");
    rejected(rows, Gap::WrongIdentity);
    let mut rows = twice();
    rows[13]["thread"]["projectId"] = json!("other");
    rejected(rows, Gap::WrongIdentity);
    let mut rows = twice();
    rows[19]["nextCursor"] = Value::Null;
    rows.remove(20);
    rows.drain(22..24);
    rejected(rows, Gap::Changed);
    let mut rows = twice();
    rows[8]["thread"]["turns"][0]["items"][1]["text"] = json!("changed");
    rejected(rows, Gap::MissingHistory);
    let mut rows = twice();
    rows[4]["thread"]["source"] = json!("unsupported");
    rejected(rows, Gap::UnsupportedSource);
    let mut rows = twice();
    rows[4]["thread"]["status"]["type"] = json!("active");
    rejected(rows, Gap::PartialView);
    let mut rows = twice();
    rows[1]["data"] = json!([]);
    rejected(rows, Gap::MissingProject);
    let mut rows = twice();
    rows.truncate(7);
    rejected(rows, Gap::Unavailable("thread/items/list"));
}

#[test]
fn handshake_does_not_grant_enumeration() {
    let client = Client::connect(
        rpc(twice()),
        Capabilities {
            read: true,
            inject: false,
        },
    )
    .unwrap();
    assert_eq!(
        client.capture(SELECTED),
        Err(Gap::Unavailable("project/list"))
    );
    for (i, method) in [
        (1, "project/list"),
        (3, "thread/list"),
        (5, "thread/read"),
        (6, "thread/turns/list"),
        (7, "thread/items/list"),
    ] {
        let mut server = rpc(twice());
        server.responses[i] = json!({"id":i,"error":{"code":-32601,"message":"unsupported"}});
        let client = Client::connect_capture(server).unwrap();
        assert_eq!(client.capture(SELECTED), Err(Gap::Unavailable(method)));
    }
}

#[test]
fn candidate_pages_only_request_projects() {
    let root = if cfg!(windows) {
        r"C:\a\same"
    } else {
        "/a/same"
    };
    let row = |i| json!({"id":i,"name":"same","roots":[{"path":root,"private":"CANARY"}],"createdAt":1,"updatedAt":2,"metadata":{"secret":"CANARY"}});
    let pages = [
        page(json!([row("a")]), Some("continue")),
        last(json!([row("b")])),
    ];
    let server = rpc(pages.iter().cycle().take(12).cloned().collect());
    let sent = server.sent.clone();
    let client = Client::connect_capture(server).unwrap();
    let first = client.projects("local", 1, None).unwrap();
    assert_eq!(
        json!(first.items),
        json!([{"id":"a","name":"same","roots":[root]}])
    );
    assert_eq!(
        client
            .projects("local", 1, first.next.as_deref())
            .unwrap()
            .items[0]
            .id,
        "b"
    );
    assert!(matches!(
        client.projects("other", 1, first.next.as_deref()),
        Err(Gap::Changed)
    ));
    let frames = sent.borrow();
    assert_eq!(frames[0]["params"]["capabilities"]["experimentalApi"], true);
    assert_eq!(frames[1]["method"], "initialized");
    assert_eq!(frames.len(), 14);
    for pair in frames[2..].as_chunks::<2>().0 {
        assert!(pair.iter().all(|r| r["method"] == "project/list"));
        assert_eq!(pair[0]["params"], json!({"limit":50}));
        assert_eq!(pair[1]["params"], json!({"limit":50,"cursor":"continue"}));
    }
}

#[test]
fn candidates_fail_closed() {
    let valid = json!({"name":"a","id":"1","roots":[],"createdAt":0,"updatedAt":1});
    for replies in [
        vec![],
        vec![json!({"future":[]})],
        vec![last(json!([{"id":"1"}]))],
        vec![last(json!([valid, valid]))],
        vec![last(json!([valid])), last(json!([]))],
        vec![page(json!([]), Some("loop"))],
    ] {
        assert!(Client::connect_capture(rpc(replies))
            .unwrap()
            .projects("local", 20, None)
            .is_err());
    }
    let server = rpc(vec![]);
    let sent = server.sent.clone();
    let client = Client::connect(
        server,
        Capabilities {
            read: true,
            inject: false,
        },
    )
    .unwrap();
    assert!(matches!(
        client.projects("local", 20, None),
        Err(Gap::Unavailable("project/list"))
    ));
    assert_eq!(sent.borrow().len(), 2);
}

fn preview_rows() -> Vec<Value> {
    let project = last(json!([{"id":"p","updatedAt":1}]));
    let row = thread("p", "selected", "cli");
    let list = || {
        vec![
            project.clone(),
            last(json!([row])),
            project.clone(),
            last(json!([])),
        ]
    };
    let read = json!({"thread":row});
    let mut t = turn("question");
    t["items"][1]["type"] = json!("commandExecution");
    let pass = || {
        vec![
            project.clone(),
            read.clone(),
            project.clone(),
            read.clone(),
            last(json!([t])),
            project.clone(),
            read.clone(),
            page(
                json!([{"turnId":"question","item":t["items"][0]}]),
                Some("more"),
            ),
            project.clone(),
            read.clone(),
            last(json!([{"turnId":"question","item":t["items"][1],"future":42}])),
            project.clone(),
            read.clone(),
            json!({"thread":{"id":"selected","projectId":"p","source":"cli","updatedAt":7,"status":{"type":"idle"},"historyMode":"legacy","turns":[t]}}),
        ]
    };
    [
        vec![project.clone()],
        list(),
        pass(),
        list(),
        pass(),
        list(),
        vec![project],
    ]
    .concat()
}

#[test]
fn bounded_preview_keeps_future_fields_and_checks_each_body() {
    let server = rpc(preview_rows());
    let sent = server.sent.clone();
    let client = Client::connect_capture(server).unwrap();
    let result = client.preview_project("p", |_| Ok(())).unwrap();
    let h = &result.threads[0];
    assert_eq!(h.turns[0]["future"]["v"], 42);
    assert_eq!(h.entries[0][1]["future"], 42);
    assert_eq!(h.entries[0][1]["item"]["type"], "commandExecution");
    let calls = sent.borrow();
    for (i, r) in calls.iter().enumerate() {
        if r["method"] == "thread/list" {
            assert_eq!(r["params"]["projectId"], "p");
        }
        if r["method"] == "thread/turns/list"
            || r["method"] == "thread/items/list"
            || r["params"]["includeTurns"] == true
        {
            assert_eq!(calls[i - 1]["method"], "thread/read");
            assert_eq!(calls[i - 1]["params"]["includeTurns"], false);
            assert_eq!(calls[i - 1]["params"]["threadId"], "selected");
        }
    }
}
#[test]
fn moved_thread_or_revoked_grant_stops_before_next_body() {
    for index in [6, 8, 11, 14, 17] {
        let mut rows = preview_rows();
        rows[index]["thread"]["projectId"] = json!("other");
        let server = rpc(rows);
        let sent = server.sent.clone();
        let client = Client::connect_capture(server).unwrap();
        assert_eq!(
            client.preview_project("p", |_| Ok(())),
            Err(Gap::WrongIdentity)
        );
        assert_eq!(sent.borrow().len(), index + 3);
    }
    let server = rpc(preview_rows());
    let sent = server.sent.clone();
    let client = Client::connect_capture(server).unwrap();
    let count = std::cell::Cell::new(0);
    assert_eq!(
        client.preview_project("p", |_| {
            count.set(count.get() + 1);
            if count.get() == 5 {
                Err(Gap::InvalidScope)
            } else {
                Ok(())
            }
        }),
        Err(Gap::InvalidScope)
    );
    assert!(!sent
        .borrow()
        .iter()
        .any(|r| r["method"] == "thread/turns/list"));
}
#[test]
fn preview_rejects_lost_pages_and_scope_drift() {
    for index in [2, 4, 9, 12, 15] {
        let mut rows = preview_rows();
        rows[index].as_object_mut().unwrap().remove("nextCursor");
        let client = Client::connect_capture(rpc(rows)).unwrap();
        assert!(matches!(
            client.preview_project("p", |_| Ok(())),
            Err(Gap::Cursor(_))
        ));
    }
    let mut rows = preview_rows();
    rows[12]["nextCursor"] = Value::Null;
    let client = Client::connect_capture(rpc(rows)).unwrap();
    assert_eq!(
        client.preview_project("p", |_| Ok(())),
        Err(Gap::MissingHistory)
    );
    let mut rows = preview_rows();
    rows[20] = last(json!([]));
    let client = Client::connect_capture(rpc(rows)).unwrap();
    assert_eq!(client.preview_project("p", |_| Ok(())), Err(Gap::Changed));
}

#[test]
fn invalid_first_page_is_the_last_request() {
    let mut excess = Vec::new();
    for (i, field, value) in [
        (2, "projectId", json!("other")),
        (9, "itemsView", json!("summary")),
        (12, "turnId", json!("other")),
        (12, "item", json!({"id":"wrong","type":"userMessage"})),
        (12, "outputDeferred", json!(true)),
    ] {
        let mut rows = preview_rows();
        rows[i]["data"][0][field] = value;
        rows[i]["nextCursor"] = json!("more");
        let server = rpc(rows);
        let sent = server.sent.clone();
        let client = Client::connect_capture(server).unwrap();
        assert!(client.preview_project("p", |_| Ok(())).is_err());
        let calls = sent.borrow();
        let method = match i {
            2 => "thread/list",
            9 => "thread/turns/list",
            _ => "thread/items/list",
        };
        assert_eq!(calls[i + 2]["method"], method);
        if calls.len() != i + 3 {
            excess.push((field, calls.len(), i + 3));
        }
    }
    assert!(excess.is_empty(), "{excess:?}");
}

#[test]
fn local_scope_before_body() {
    let project = last(json!([{"id":"p","updatedAt":1}]));
    let empty = last(json!([]));
    let scope = [Scope {
        project: "p",
        known: &["known"],
    }];
    for (field, value, gap) in [
        ("projectId", Value::Null, Gap::WrongIdentity),
        ("projectId", json!("other"), Gap::WrongIdentity),
        ("attachedToThreadId", json!("parent"), Gap::Attached),
    ] {
        let mut row = thread("p", "known", "cli");
        row["cwd"] = json!("/same");
        row[field] = value;
        for mode in 0..4 {
            let listed = last(json!([row]));
            let read = json!({"thread":row});
            let replies = match mode {
                0 => vec![project.clone(), empty.clone(), empty.clone(), read],
                1 => vec![project.clone(), listed],
                2 => vec![project.clone(), project.clone(), listed],
                _ => vec![
                    project.clone(),
                    last(json!([thread("p", "known", "cli")])),
                    read,
                ],
            };
            let server = rpc(replies);
            let sent = server.sent.clone();
            let client = Client::connect_capture(server).unwrap();
            let error = if mode == 2 {
                client.preview_project("p", |_| Ok(())).unwrap_err()
            } else {
                client.capture(&scope).unwrap_err()
            };
            if mode == 0 {
                assert_eq!(error, Gap::EmptyProject(Some(Box::new(gap.clone()))));
            } else {
                assert_eq!(error, gap);
            }
            let frames = sent.borrow();
            assert_eq!(frames[2]["method"], "project/list");
            assert!(frames[3..].iter().all(|r| match r["method"].as_str() {
                Some("project/list") => true,
                Some("thread/list") =>
                    r["params"].get("includeAttachedThreads").is_none()
                        && r["params"]["projectId"] == "p",
                Some("thread/read") => r["params"]["includeTurns"] == false,
                _ => false,
            }));
        }
    }
    let server = rpc(vec![project.clone()]);
    let sent = server.sent.clone();
    let client = Client::connect_capture(server).unwrap();
    assert_eq!(
        client.preview_project("p", |_| Err(Gap::InvalidScope)),
        Err(Gap::InvalidScope)
    );
    assert_eq!(sent.borrow().len(), 3);
    let mut server = rpc(vec![project]);
    server.responses.push_back(json!({"id":2,"error":{"code":-32600,"message":"includeAttachedThreads requires a non-empty searchTerm"}}));
    let sent = server.sent.clone();
    assert_eq!(
        Client::connect_capture(server).unwrap().capture(&scope),
        Err(Gap::Unavailable("thread/list"))
    );
    assert_eq!(sent.borrow().len(), 4);
    assert!(sent.borrow()[3]["params"]
        .get("includeAttachedThreads")
        .is_none());
}

#[test]
fn untrusted_transport_never_handshakes() {
    use macaron_adapters::provider::Transport;
    struct Remote;
    impl Transport for Remote {
        fn send(&mut self, _: Value) -> std::io::Result<()> {
            panic!("remote request")
        }
        fn receive(&mut self) -> std::io::Result<Value> {
            panic!("remote read")
        }
    }
    assert!(Client::connect_capture(Remote).is_err());
}

// 0.180.0 paginated thread/list omits a fork parent reported by thread/read.
#[test]
fn paginated_fork_requires_stable_read_lineage() {
    let mut rows = twice();
    for scan in rows.chunks_mut(sample().len()) {
        scan[17]["data"][0]["forkedFromId"] = Value::Null;
    }
    let projects = Client::connect_capture(rpc(rows.clone()))
        .unwrap()
        .capture(SELECTED)
        .unwrap();
    assert_eq!(
        projects[1].threads[0].metadata["forkedFromId"],
        "after-revert"
    );
    rows[17]["data"][0]["forkedFromId"] = json!("different");
    rejected(rows, Gap::Changed);
}

use macaron_adapters::provider::{Capabilities, Client, Scripted};
