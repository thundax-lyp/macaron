#![cfg(any(unix, windows))]
use macaron_core::{
    assets::{Gap, Position, ReadFailure, Uploads},
    backup::*,
    capture::{History, Project, Verification, SOURCES},
    identity::Device,
    local::Local,
    objects::{ObjectRef, VersionRef},
    reader::{self, Access},
    review_a::Decision,
    segments::Source,
    storage::{Capabilities, Error as Fault, Key, ObjectStore, Reference},
};
use serde_json::json;
use std::{fs, path::PathBuf};
use uuid::Uuid;

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let root = std::env::temp_dir().canonicalize().unwrap();
        let path = root.join(Uuid::new_v4().to_string());
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn open(&self) -> Local {
        Local::open(&self.0).unwrap()
    }
    fn device(&self) -> Device {
        Device::initialize_with(self.open(), || Some("pilot".into())).unwrap()
    }
    fn files(&self) -> Vec<(std::ffi::OsString, Vec<u8>)> {
        let mut files: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|f| {
                let f = f.unwrap();
                (f.file_name(), fs::read(f.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbImage::new(2, 3)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}
struct Library(bool);
impl Uploads for Library {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        p.thread == "a" && path == "photo"
    }
    fn read(&mut self, _: &Position, path: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        assert_eq!(path, "photo");
        self.0.then(png).ok_or(ReadFailure::ConfirmedAbsent)
    }
}
fn scope(device: Uuid) -> Scope<'static> {
    Scope {
        dataset: "set",
        device,
        sync_id: "sync",
        native_project: "project",
        threads: &["a"],
    }
}
fn request(device: &Device, expected: Option<u64>) -> Request<'_> {
    Request {
        scope: scope(device.source().id()),
        device,
        destination: "local-A",
        comparison_key: &[17; 32],
        snapshot: Uuid::new_v4(),
        expected,
    }
}
fn history(id: &str, tail: &str) -> History {
    let mut h = History {
        raw_entries: None,
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: json!({"id":id,"projectId":"project"}),
        turns: vec![],
        entries: vec![],
    };
    let mut items = vec![json!({"type":"userMessage","id":"u","content":[
        {"type":"text","text":"password=SYNTHETIC"},{"type":"localImage","path":"photo"}]})];
    if !tail.is_empty() {
        items.push(json!({"type":"agentMessage","id":"v","text":tail}));
    }
    for (i, item) in items.into_iter().enumerate() {
        let turn = i.to_string();
        h.turns
            .push(json!({"id":turn,"status":"completed","items":[item]}));
        h.entries.push(vec![json!({"turnId":turn,"item":item})]);
    }
    h
}
fn project(tail: &str) -> Project {
    Project {
        metadata: json!({"id":"project"}),
        requested_sources: SOURCES,
        threads: vec![history("a", tail)],
    }
}
fn save(store: &mut dyn ObjectStore, r: Request, tail: &str) -> Result<Outcome, Error> {
    publish(
        store,
        r,
        &project(tail),
        &mut Library(true),
        |g| g.blob == ObjectRef::seal(&png()),
        |notice| {
            assert!(!notice.risks.counts.is_empty());
            Decision::Confirm
        },
    )
}
fn verify(dir: &Dir, s: &Scope, v: &VersionRef, tail: &str) {
    let store = dir.open();
    assert_eq!(v.device, s.device.to_string());
    let manifest = store.get(&v.manifest.key()).unwrap();
    assert_eq!(ObjectRef::seal(&manifest), v.manifest);
    assert!(!String::from_utf8_lossy(&manifest).contains("\"items\""));
    let source = Source {
        thread: "a".into(),
        snapshot: v.snapshot.clone(),
        revision: v.snapshot.clone(),
    };
    let read = reader::read(&store, &source, |q| {
        locate(&store, s, v, &q.thread).map_err(|_| Access::Denied)
    })
    .unwrap();
    assert!(read.masked && read.gaps.is_empty() && read.degraded.is_empty());
    let mut expected = history("a", tail);
    expected.entries[0][0]["item"]["content"][0]["text"] = json!("password=*********");
    let events: Vec<_> = read.records.iter().map(|r| r.event.clone()).collect();
    let wanted: Vec<_> = expected.entries.into_iter().flatten().collect();
    assert_eq!(events, wanted);
    let digest = |v| ObjectRef::seal(&serde_json::to_vec(v).unwrap());
    assert_eq!(digest(&events), digest(&wanted));
    let image = &read.records[0].assets[0];
    assert_eq!(image.blob, ObjectRef::seal(&png()));
    assert_eq!(store.get(&image.blob.key()).unwrap(), png());
}

#[test]
fn offline_two_versions() {
    let replica = Dir::new();
    let id = {
        let (home, dir) = (Dir::new(), Dir::new());
        let device = home.device();
        let mut store = dir.open();
        let first = save(&mut store, request(&device, None), "").unwrap();
        assert_eq!(first.exit_code(), 0, "{:?}", first.skipped);
        let again = save(&mut store, request(&device, Some(1)), "").unwrap();
        assert!(!again.changed);
        assert_eq!(again.version, first.version);
        let next = save(&mut store, request(&device, Some(1)), "additional");
        assert!(next.unwrap().changed);
        for (file, data) in dir.files() {
            assert!(!String::from_utf8_lossy(&data).contains("SYNTHETIC"));
            fs::write(replica.0.join(file), data).unwrap();
        }
        device.source().id()
    };
    let s = scope(id);
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    verify(&replica, &s, &list[1], "additional");
    verify(&replica, &s, &list[0], "");
    let mut forged = list[0].clone();
    forged.manifest = list[1].manifest.clone();
    assert!(locate(&store, &s, &forged, "a").is_err());
    let mut wrong = scope(id);
    wrong.sync_id = "other";
    assert!(locate(&store, &wrong, &list[0], "a").is_err());
    assert!(locate(&store, &s, &list[0], "b").is_err());
    let grant = locate(&store, &s, &list[0], "a").unwrap();
    for (file, data) in replica.files() {
        if data == png() {
            fs::remove_file(replica.0.join(file)).unwrap();
        }
    }
    assert!(reader::read(&store, &grant.source, |_| Ok(grant.clone())).is_err());
}

#[test]
fn refusal_and_gaps() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let run = |r, available, allow, decision| {
        let mut s = dir.open();
        let mut lib = Library(available);
        publish(&mut s, r, &project(""), &mut lib, |_| allow, |_| decision)
    };
    for (choice, err) in [
        (Decision::Cancel, Error::Cancelled),
        (Decision::Defer, Error::Paused),
    ] {
        assert_eq!(run(request(&d, None), true, true, choice).unwrap_err(), err);
    }
    for (available, gap) in [(false, Gap::Eligible404), (true, Gap::Denied)] {
        let r = run(request(&d, None), available, false, Decision::Confirm).unwrap();
        assert_eq!(r.exit_code(), 1);
        assert_eq!(r.skipped[0].1, Skip::Media(gap));
        assert!(r.version.is_none());
    }
    let mut r = request(&d, None);
    r.scope.threads = &["other"];
    assert!(matches!(save(&mut store, r, ""), Err(Error::Denied)));
    assert!(store.is_empty().unwrap());
    let mut r = request(&d, None);
    r.scope.threads = &["a", "b"];
    let mut p = project("");
    p.threads.push(history("b", "excluded"));
    let mut lib = Library(true);
    let confirm = |_: &macaron_core::review_a::Notice| Decision::Confirm;
    p.threads[1].metadata["title"] = json!(false);
    p.threads[1].metadata["projectId"] = json!("other");
    let reject = |p: &Project| {
        let mut r = request(&d, None);
        r.scope.threads = &["a", "b"];
        publish(
            &mut dir.open(),
            r,
            p,
            &mut Library(true),
            |_| true,
            |_| panic!(),
        )
        .unwrap_err()
    };
    assert_eq!(reject(&p), Error::Denied);
    p.threads[1].metadata["projectId"] = json!("project");
    p.metadata["title"] = json!(false);
    assert_eq!(reject(&p), Error::Invalid);
    assert!(store.is_empty().unwrap());
    p.metadata["title"] = json!(null);
    p.threads[1].metadata["title"] = json!(null);
    let partial = publish(&mut store, r, &p, &mut lib, |_| true, confirm).unwrap();
    assert_eq!(partial.exit_code(), 1);
    assert_eq!(partial.skipped[0].0, "b");
    let v = partial.version.unwrap();
    verify(&dir, &scope(d.source().id()), &v, "");
    assert_eq!(skipped(&dir.open(), &scope(d.source().id()), &v), Ok(1));
    let before = dir.files();
    for (_, data) in &before {
        assert!(!String::from_utf8_lossy(data).contains("excluded"));
    }
    let cancelled = run(request(&d, Some(1)), true, true, Decision::Cancel);
    assert_eq!(cancelled.unwrap_err(), Error::Cancelled);
    assert_eq!(dir.files(), before);
}

struct Inject {
    gets: std::cell::RefCell<Vec<Key>>,
    heads: std::cell::RefCell<Vec<Reference>>,
    inner: Local,
    puts: usize,
    swaps: usize,
    deny_cas: bool,
}
impl ObjectStore for Inject {
    fn capabilities(&self) -> Capabilities {
        self.inner.capabilities()
    }
    fn is_empty(&self) -> Result<bool, Fault> {
        self.inner.is_empty()
    }
    fn get(&self, key: &Key) -> Result<Vec<u8>, Fault> {
        self.gets.borrow_mut().push(key.clone());
        self.inner.get(key)
    }
    fn read_ref(&self, name: &str) -> Result<Reference, Fault> {
        let head = self.inner.read_ref(name)?;
        self.heads.borrow_mut().push(head.clone());
        Ok(head)
    }
    fn put(&mut self, key: &Key, b: &[u8]) -> Result<(), Fault> {
        self.puts += 1;
        if self.puts == 4 {
            return Err(Fault::Denied);
        }
        self.inner.put(key, b)
    }
    fn compare_exchange(&mut self, name: &str, n: Option<u64>, key: &Key) -> Result<(), Fault> {
        self.swaps += 1;
        if self.deny_cas {
            return Err(Fault::Denied);
        }
        self.inner.lose_next_ack();
        self.inner.compare_exchange(name, n, key)
    }
}

#[test]
fn failure_race_and_lost_ack() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let first = save(&mut dir.open(), request(&d, None), "").unwrap();
    let old = first.version.unwrap();
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        deny_cas: false,
    };
    let failed = save(&mut store, request(&d, Some(1)), "broken");
    assert_eq!(failed.unwrap_err(), Error::Storage(Fault::Denied));
    assert_eq!(store.swaps, 0);
    let visible = versions(&dir.open(), &s).unwrap();
    assert_eq!(visible, std::slice::from_ref(&old));
    verify(&dir, &s, &old, "");
    let loser = publish(
        &mut dir.open(),
        request(&d, Some(1)),
        &project("loser"),
        &mut Library(true),
        |_| true,
        |_| {
            save(&mut dir.open(), request(&d, Some(1)), "winner").unwrap();
            Decision::Confirm
        },
    );
    assert!(matches!(loser, Err(Error::Storage(Fault::Conflict))));
    let list = versions(&dir.open(), &s).unwrap();
    assert_eq!(list.len(), 2);
    verify(&dir, &s, &list[1], "winner");
    let Err(Error::Unknown(pin)) = save(&mut store, request(&d, Some(2)), "lost") else {
        panic!()
    };
    assert_eq!(store.swaps, 1);
    let latest = versions(&dir.open(), &s).unwrap();
    assert_eq!(latest, [old, list[1].clone(), pin]);
    for (v, tail) in latest.iter().zip(["", "winner", "lost"]) {
        verify(&dir, &s, v, tail);
    }
}

fn publish_project(dir: &Dir, r: Request, p: &Project) -> Outcome {
    publish(
        &mut dir.open(),
        r,
        p,
        &mut Library(true),
        |_| true,
        |_| Decision::Confirm,
    )
    .unwrap()
}

#[test]
fn equal_masks_distinct_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut previous = None;
    let s = scope(d.source().id());
    for (i, tail) in ["password=FIRST", "password=OTHER"].iter().enumerate() {
        let saved = save(&mut dir.open(), request(&d, previous), tail).unwrap();
        assert!(saved.changed);
        previous = Some(i as u64 + 1);
        let before = dir.files();
        let retry = save(&mut dir.open(), request(&d, previous), tail).unwrap();
        assert!(!retry.changed);
        assert_eq!(retry.version, saved.version);
        assert_eq!(before, dir.files());
        let store = dir.open();
        let grant = locate(&store, &s, &saved.version.unwrap(), "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert_eq!(read.records[1].event["item"]["text"], "password=*****");
        let raw = serde_json::to_vec(&history("a", tail).entries).unwrap();
        let public_digest = serde_json::to_string(&ObjectRef::seal(&raw).sha256).unwrap();
        for (_, data) in before {
            let text = String::from_utf8_lossy(&data);
            assert!(!text.contains(&tail[9..]) && !text.contains(&public_digest));
            assert!(!data.windows(32).any(|w| w == [17; 32]));
        }
    }
    assert_eq!(
        versions(&dir.open(), &scope(d.source().id()))
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn metadata_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut p = project("");
    let mut previous = None;
    p.metadata["roots"] = json!(["/second", "/first"]);
    let cases = [
        ("one", "old", false),
        ("two", "old", false),
        ("two", "new", false),
        ("two", "new", true),
    ];
    for (i, (name, title, archived)) in cases.into_iter().enumerate() {
        p.metadata["name"] = json!(name);
        p.threads[0].metadata["title"] = json!(title);
        p.threads[0].archived = Some(archived);
        let saved = publish_project(&dir, request(&d, previous), &p);
        assert!(saved.changed);
        previous = Some(i as u64 + 1);
        p.metadata["updatedAt"] = json!(i);
        p.threads[0].metadata["status"] = json!("notLoaded");
        assert!(!publish_project(&dir, request(&d, previous), &p).changed);
    }
    let replica = Dir::new();
    for (file, data) in dir.files() {
        fs::write(replica.0.join(file), data).unwrap();
    }
    let s = scope(d.source().id());
    drop((d, home, dir, p));
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), cases.len());
    for (v, (name, title, archived)) in list.iter().zip(cases).rev() {
        let (project, thread) = metadata(&store, &s, v, "a").unwrap();
        assert_eq!(project.name.as_deref(), Some(name));
        assert_eq!(project.roots.unwrap(), ["/second", "/first"]);
        assert_eq!(thread.title.as_deref(), Some(title));
        assert_eq!(thread.archived, Some(archived));
        assert_eq!(metadata(&store, &s, v, "b"), Err(Error::Denied));
        verify(&replica, &s, v, "");
    }
}

#[test]
fn retry_first_publication() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        deny_cas: false,
    };
    assert_eq!(
        save(&mut store, request(&d, None), "").unwrap_err(),
        Error::Storage(Fault::Denied)
    );
    assert_eq!((store.puts, store.swaps), (4, 0));
    drop(store);
    assert!(!dir.open().is_empty().unwrap());
    assert_eq!(
        versions(&dir.open(), &s),
        Err(Error::Storage(Fault::Missing))
    );
    let before = dir.files();
    let mut wrong = request(&d, None);
    wrong.destination = "local-B";
    assert_eq!(
        save(&mut dir.open(), wrong, "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    let mut wrong = request(&d, None);
    wrong.comparison_key = &[42; 32];
    assert_eq!(
        save(&mut dir.open(), wrong, "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(before, dir.files());
    let v = save(&mut dir.open(), request(&d, None), "")
        .unwrap()
        .version
        .unwrap();
    verify(&dir, &s, &v, "");
    for (file, _) in dir.files() {
        if file.to_str().unwrap().starts_with("ref-") {
            fs::remove_file(dir.0.join(file)).unwrap();
        }
    }
    let other = Dir::new();
    fs::write(other.0.join("foreign"), b"unrelated").unwrap();
    let forged = Dir::new();
    forged
        .open()
        .put(&Key::Named("backup:first".into()), &[0; 32])
        .unwrap();
    for target in [&dir, &other, &forged] {
        let before = target.files();
        assert_eq!(
            save(&mut target.open(), request(&d, None), "").unwrap_err(),
            Error::Storage(Fault::Conflict)
        );
        assert_eq!(before, target.files());
    }
}

#[test]
fn sensitive_metadata_is_query_only() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    p.metadata["title"] = json!("password=FIRST");
    p.metadata["archived"] = json!(true);
    p.threads[0].metadata["name"] = json!("password=THIRD");
    p.threads[0].metadata["cwd"] = json!("EXCLUDED");
    p.threads[0].entries[0][0]["item"]["content"][0]["text"] = json!("safe");
    p.threads[0].turns[0]["items"][0]["content"][0]["text"] = json!("safe");
    let run = |p: &Project, n, decision| {
        publish(
            &mut dir.open(),
            request(&d, n),
            p,
            &mut Library(true),
            |_| true,
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), 2);
                decision
            },
        )
    };
    assert_eq!(
        run(&p, None, Decision::Cancel).unwrap_err(),
        Error::Cancelled
    );
    assert!(dir.files().is_empty());
    run(&p, None, Decision::Confirm).unwrap();
    p.metadata["title"] = json!("password=OTHER");
    assert!(run(&p, Some(1), Decision::Confirm).unwrap().changed);
    assert!(!run(&p, Some(2), Decision::Confirm).unwrap().changed);
    for (_, data) in dir.files() {
        for secret in ["FIRST", "OTHER", "THIRD", "EXCLUDED"] {
            assert!(!String::from_utf8_lossy(&data).contains(secret));
        }
    }
    let store = dir.open();
    for v in versions(&store, &s).unwrap() {
        let (project, thread) = metadata(&store, &s, &v, "a").unwrap();
        assert_eq!(project.archived, Some(true));
        assert_eq!(project.title.unwrap(), "*".repeat(14));
        assert_eq!(thread.name.unwrap(), "*".repeat(14));
        let grant = locate(&store, &s, &v, "a").unwrap();
        assert!(
            reader::read(&store, &grant.source, |_| Ok(grant.clone()))
                .unwrap()
                .masked
        );
    }
}

#[test]
fn first_race_and_unknown() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut winner = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 4,
        swaps: 0,
        deny_cas: false,
    };
    let loser = publish(
        &mut dir.open(),
        request(&d, None),
        &project("loser"),
        &mut Library(true),
        |_| true,
        |_| {
            let Err(Error::Unknown(pin)) = save(&mut winner, request(&d, None), "winner") else {
                panic!()
            };
            assert_eq!(winner.swaps, 1);
            assert_eq!(versions(&dir.open(), &s).unwrap(), [pin]);
            Decision::Confirm
        },
    );
    assert_eq!(loser.unwrap_err(), Error::Storage(Fault::Conflict));
    let before = dir.files();
    assert_eq!(
        save(&mut dir.open(), request(&d, None), "again").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(dir.files(), before);
    verify(&dir, &s, &versions(&dir.open(), &s).unwrap()[0], "winner");
}

#[test]
fn turn_versions() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut p = project("");
    let cases = [
        ("completed", 10, false),
        ("completed", 10, true),
        ("failed", 10, true),
        ("failed", 11, true),
    ];
    let mut previous = None;
    for (i, (status, start, empty)) in cases.into_iter().enumerate() {
        let h = &mut p.threads[0];
        h.turns[0]["status"] = json!(status);
        h.turns[0]["startedAt"] = json!(start);
        if empty && h.turns.len() == 1 {
            h.turns
                .push(json!({"id":"extra","status":"interrupted","items":[]}));
            h.entries.push(vec![]);
        }
        assert!(
            publish_project(&dir, request(&d, previous), &p).changed,
            "case {i}"
        );
        previous = Some(i as u64 + 1);
        assert!(!publish_project(&dir, request(&d, previous), &p).changed);
    }
    let replica = Dir::new();
    for (file, data) in dir.files() {
        fs::write(replica.0.join(file), data).unwrap();
    }
    let mut s = scope(d.source().id());
    drop((d, home, dir, p));
    let store = replica.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), cases.len());
    for (v, (status, start, empty)) in list.iter().zip(cases).rev() {
        let turns = metadata(&store, &s, v, "a").unwrap().1.turns.unwrap();
        assert_eq!(turns.len(), 1 + usize::from(empty));
        assert_eq!(turns[0].id, "0");
        assert_eq!(turns[0].status, status);
        assert_eq!(turns[0].started_at, Some(TurnTime::Integer(start)));
        if empty {
            assert_eq!(turns[1].id, "extra");
            assert_eq!(turns[1].status, "interrupted");
            assert_eq!(turns[1].started_at, None);
        }
        verify(&replica, &s, v, "");
    }
    s.threads = &["b"];
    assert_eq!(metadata(&store, &s, &list[3], "a"), Err(Error::Denied));
}

#[test]
fn turn_only_mask() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    p.threads[0].turns = vec![json!({"id":"extra","status":"interrupted","items":[],
        "durationMs":42,"completedAt":"password=FIRST","metadata":{"cwd":"EXCLUDED"}})];
    p.threads[0].entries = vec![vec![]];
    let run = |p: &Project, n, decision| {
        publish(
            &mut dir.open(),
            request(&d, n),
            p,
            &mut Library(false),
            |_| panic!(),
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), 1);
                decision
            },
        )
    };
    assert_eq!(
        run(&p, None, Decision::Cancel).unwrap_err(),
        Error::Cancelled
    );
    assert!(dir.files().is_empty());
    assert!(run(&p, None, Decision::Confirm).unwrap().changed);
    p.threads[0].turns[0]["completedAt"] = json!("password=OTHER");
    assert!(run(&p, Some(1), Decision::Confirm).unwrap().changed);
    assert!(!run(&p, Some(2), Decision::Confirm).unwrap().changed);
    let store = dir.open();
    for v in versions(&store, &s).unwrap() {
        let turns = metadata(&store, &s, &v, "a").unwrap().1.turns.unwrap();
        assert_eq!(turns[0].completed_at, Some(TurnTime::Text("*".repeat(14))));
        assert_eq!(turns[0].duration_ms, Some(42));
        let grant = locate(&store, &s, &v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert!(read.masked && read.records.is_empty());
    }
    let before = dir.files();
    for (_, data) in &before {
        for excluded in ["FIRST", "OTHER", "EXCLUDED", "\"items\""] {
            assert!(!String::from_utf8_lossy(data).contains(excluded));
        }
    }
    p.threads[0].turns[0]["startedAt"] = json!({"unverified":"EXCLUDED"});
    let skipped = run(&p, Some(2), Decision::Confirm).unwrap();
    assert_eq!(skipped.skipped, [("a".into(), Skip::InvalidTurns)]);
    assert_eq!(skipped.exit_code(), 1);
    assert!(!skipped.changed && skipped.version.is_none());
    p.threads[0].turns[0]["startedAt"] = json!(null);
    p.threads[0].turns[0]["id"] = json!("password=THIRD");
    let skipped = run(&p, Some(2), Decision::Confirm).unwrap();
    assert_eq!(skipped.skipped, [("a".into(), Skip::InvalidTurns)]);
    assert_eq!(skipped.exit_code(), 1);
    assert!(!skipped.changed && skipped.version.is_none());
    assert_eq!(before, dir.files());
}

#[test]
fn roots_are_snapshot_only() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let s = scope(d.source().id());
    let mut p = project("");
    let item = json!({"type":"agentMessage","id":"u","text":"see /first/file"});
    p.threads[0].entries[0][0]["item"] = item.clone();
    p.threads[0].turns[0]["items"][0] = item;
    p.metadata["roots"] = json!(["/first", "/second"]);
    let first = publish_project(&dir, request(&d, None), &p)
        .version
        .unwrap();
    let before = dir.files();
    let run = |p: &Project, hits| {
        publish(
            &mut dir.open(),
            request(&d, Some(1)),
            p,
            &mut Library(true),
            |_| true,
            |notice| {
                assert_eq!(notice.risks.counts.values().sum::<usize>(), hits);
                Decision::Confirm
            },
        )
        .unwrap()
    };
    for (roots, hits) in [
        (json!(["/second", "/first"]), 0),
        (json!(["/first/.", "/second/"]), 0),
        (json!(["/bound"]), 0),
        (json!(["/bound", "password=FIRST"]), 1),
    ] {
        p.metadata["roots"] = roots;
        let view = preview(&mut dir.open(), request(&d, Some(1)), &p);
        assert!(view.query_only.is_empty());
        assert_eq!(view.reused.as_ref(), Some(&first));
        assert!(view.id.is_none() && view.options.is_empty());
        assert_eq!(view.notice.risks.counts.values().sum::<usize>(), hits);
        let retry = run(&p, hits);
        assert!(!retry.changed);
        assert_eq!(retry.version.as_ref(), Some(&first));
        assert_eq!(dir.files(), before);
    }

    let next = history("a", "see /bound/file");
    p.threads[0].turns.push(next.turns[1].clone());
    p.threads[0].entries.push(next.entries[1].clone());
    let view = preview(&mut dir.open(), request(&d, Some(1)), &p);
    assert!(view.id.is_some());
    assert_eq!(view.query_only, [0]);
    assert!(run(&p, 1).changed);
    let store = dir.open();
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    let before = dir.files();
    p.metadata["roots"] = json!(["/clean"]);
    let view = preview(&mut dir.open(), request(&d, Some(2)), &p);
    assert_eq!(view.query_only, [0]);
    assert!(view.id.is_none() && view.options.is_empty());
    assert!(view.notice.risks.counts.is_empty());
    assert_eq!(view.reused.as_ref(), Some(&list[1]));
    let retry = publish_project(&dir, request(&d, Some(2)), &p);
    assert_eq!(retry.version.as_ref(), Some(&list[1]));
    assert_eq!(dir.files(), before);
    for (i, v) in list.iter().enumerate() {
        let roots = metadata(&store, &s, v, "a").unwrap().0.roots.unwrap();
        assert_eq!(
            roots,
            [["/first", "/second"], ["/bound", "**************"]][i]
        );
        let grant = locate(&store, &s, v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert_eq!(read.masked, i == 1);
        let events: Vec<_> = read.records.iter().map(|r| &r.event).collect();
        assert_eq!(
            events,
            p.threads[0].entries[..=i]
                .iter()
                .flatten()
                .collect::<Vec<_>>()
        );
    }
    for (_, data) in dir.files() {
        assert!(!String::from_utf8_lossy(&data).contains("FIRST"));
    }
}

#[test]
fn invalid_thread_is_skipped() {
    let home = Dir::new();
    let d = home.device();
    for key in ["id", "title", "name"] {
        let dir = Dir::new();
        let mut p = project("kept");
        let mut b = history("b", "EXCLUDED");
        b.turns.remove(0);
        b.entries.remove(0);
        if key == "id" {
            b.turns[0]["id"] = json!("password=THIRD");
            b.entries[0][0]["turnId"] = json!("password=THIRD");
        } else {
            b.metadata[key] = json!(["INVALID"]);
        }
        p.threads.insert(0, b);
        let run = |expected| {
            let mut r = request(&d, expected);
            r.scope.threads = &["a", "b"];
            publish_project(&dir, r, &p)
        };
        let first = run(None);
        assert!(first.changed);
        assert_eq!(first.exit_code(), 1);
        let reason = if key == "id" {
            Skip::InvalidTurns
        } else {
            Skip::InvalidMetadata
        };
        assert_eq!(first.skipped, [("b".into(), reason)]);
        let v = first.version.unwrap();
        let mut s = scope(d.source().id());
        s.threads = &["a", "b"];
        verify(&dir, &s, &v, "kept");
        assert_eq!(skipped(&dir.open(), &s, &v), Ok(1));
        assert!(matches!(
            locate(&dir.open(), &s, &v, "b"),
            Err(Error::Denied)
        ));
        let before = dir.files();
        for (_, data) in &before {
            for excluded in ["THIRD", "INVALID", "EXCLUDED"] {
                assert!(!String::from_utf8_lossy(data).contains(excluded));
            }
        }
        let retry = run(Some(1));
        assert!(!retry.changed);
        assert_eq!(retry.exit_code(), 1);
        assert_eq!(retry.skipped, first.skipped);
        assert_eq!(retry.version, Some(v));
        assert_eq!(dir.files(), before);
    }
}

#[test]
fn escaped_metadata_offline() {
    let replica = Dir::new();
    let safe = "路径\\\"\n";
    let id = {
        let (home, dir) = (Dir::new(), Dir::new());
        let d = home.device();
        let mut p = project("");
        p.metadata["name"] = json!(safe);
        p.metadata["title"] = json!("password=FIRST\\TAIL");
        p.metadata["roots"] = json!([safe, "password=FIRST\"TAIL"]);
        p.threads[0].metadata["title"] = json!("password=FIRST\nTAIL");
        p.threads[0].turns = vec![json!({"id":"extra","status":"completed","items":[],
            "startedAt":safe,"completedAt":"password=FIRST\\\"\n尾"})];
        p.threads[0].entries = vec![vec![]];
        for (n, name) in [(None, "password=FIRST"), (Some(1), "password=OTHER\u{1}")] {
            p.threads[0].metadata["name"] = json!(name);
            let out = publish(
                &mut dir.open(),
                request(&d, n),
                &p,
                &mut Library(false),
                |_| panic!(),
                |notice| {
                    assert_eq!(notice.risks.counts.values().sum::<usize>(), 5);
                    Decision::Confirm
                },
            )
            .unwrap();
            assert!(out.changed && out.exit_code() == 0);
            assert_eq!(p.threads[0].metadata["name"], name);
        }
        for (file, data) in dir.files() {
            for marker in ["FIRST", "OTHER", "TAIL", "尾"] {
                assert!(!String::from_utf8_lossy(&data).contains(marker));
            }
            fs::write(replica.0.join(file), data).unwrap();
        }
        d.source().id()
    };
    let store = replica.open();
    let s = scope(id);
    let list = versions(&store, &s).unwrap();
    assert_eq!(list.len(), 2);
    for (v, width) in list.iter().zip([14, 20]).rev() {
        let (project, thread) = metadata(&store, &s, v, "a").unwrap();
        assert_eq!(project.name.as_deref(), Some(safe));
        assert_eq!(project.title.unwrap(), "*".repeat(20));
        assert_eq!(project.roots.unwrap(), [safe, &"*".repeat(20)]);
        assert_eq!(thread.title.unwrap(), "*".repeat(20));
        assert_eq!(thread.name.unwrap(), "*".repeat(width));
        let turns = thread.turns.unwrap();
        assert_eq!(turns[0].started_at, Some(TurnTime::Text(safe.into())));
        assert_eq!(turns[0].completed_at, Some(TurnTime::Text("*".repeat(23))));
        let grant = locate(&store, &s, v, "a").unwrap();
        let read = reader::read(&store, &grant.source, |_| Ok(grant.clone())).unwrap();
        assert!(read.masked && read.records.is_empty());
    }
}

#[test]
fn published_handles_recheck_policy_and_shared_assets() {
    use published::Published;
    use std::{cell::Cell, num::NonZeroUsize};
    let (identity, dir) = (Dir::new(), Dir::new());
    let device = identity.device();
    let id = device.source().id();
    let publish = |expected, text| {
        let out = save(&mut dir.open(), request(&device, expected), text).unwrap();
        out.version.unwrap().snapshot
    };
    let (a, b) = (publish(None, "first"), publish(Some(1), "second"));
    let store = dir.open();
    let before = (dir.files(), identity.files());
    let live = Cell::new(true);
    let current = || live.get();
    let view = Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a").unwrap(), [a.clone(), b.clone()]);
    let denied = Err(Access::Denied);
    assert_eq!(view.list("b"), denied);
    assert!(view.open("b", &a).is_err());
    assert!(view.open("a", &Uuid::new_v4().to_string()).is_err());
    let (mut sync, mut project, mut dataset) = (scope(id), scope(id), scope(id));
    sync.sync_id = "other";
    project.native_project = "elsewhere";
    dataset.dataset = "other";
    for other in [sync, project, dataset, scope(Uuid::new_v4())] {
        let wrong = Published::new(&store, other, &["a"], &current);
        assert_eq!(wrong.list("a"), denied);
        assert!(wrong.open("a", &a).is_err());
    }
    let restricted = Published::new(&store, scope(id), &[], &current);
    assert_eq!(restricted.list("a"), denied);
    assert!(restricted.open("a", &a).is_err());

    let size = NonZeroUsize::new(1).unwrap();
    let (old, first) = view.open("a", &a).unwrap();
    let (_, second) = view.open("a", &b).unwrap();
    assert_eq!(first.info.turns.unwrap().len(), 2);
    assert_eq!(second.reading.records[1].event["item"]["text"], "second");
    let page = old.first(size).unwrap();
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.records[0].event["turnId"], "0");
    let end = page.next.unwrap().resume(size).unwrap();
    assert!(end.next.is_none());
    assert_eq!(end.records[0].event["item"]["text"], "first");
    assert_eq!(old.attachment(0, 0).unwrap().blob, ObjectRef::seal(&png()));
    assert!(old.attachment(1, 0).is_err());
    let cursor = old.first(size).unwrap().next.unwrap();
    live.set(false);
    assert_eq!(view.list("a"), denied);
    assert!(view.open("a", &a).is_err());
    assert!(old.read().is_err());
    assert!(old.attachment(0, 0).is_err());
    assert!(cursor.resume(size).is_err());
    assert_eq!((dir.files(), identity.files()), before);

    live.set(true);
    let checks = Cell::new(0);
    let revoke = || {
        checks.set(checks.get() + 1);
        checks.get() < 4
    };
    assert!(Published::new(&store, scope(id), &["a"], &revoke)
        .open("a", &a)
        .is_err());
    assert_eq!(checks.get(), 4);
    let cursor = old.first(size).unwrap().next.unwrap();
    let files = dir.files();
    let (name, _) = files.iter().find(|(_, bytes)| *bytes == png()).unwrap();
    fs::write(dir.0.join(name), b"damaged").unwrap();
    let before = dir.files();
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert!(old.read().is_err());
    assert!(old.attachment(0, 0).is_err());
    assert!(cursor.resume(size).is_err());
    assert_eq!(dir.files(), before);
}

#[test]
fn published_list_reads_catalog_once_and_rechecks_head() {
    let (home, dir) = (Dir::new(), Dir::new());
    let device = home.device();
    let id = device.source().id();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        deny_cas: false,
    };
    let mut ids = Vec::new();
    for n in 0..5 {
        let r = request(&device, (n > 0).then_some(n));
        let v = save(&mut dir.open(), r, &format!("reply-{n}")).unwrap();
        ids.push(v.version.unwrap().snapshot);
        store.gets.borrow_mut().clear();
        store.heads.borrow_mut().clear();
        let view = published::Published::new(&store, scope(id), &["a"], &|| true);
        assert_eq!(view.list("a").unwrap(), ids);
        let heads = store.heads.borrow();
        let reads = store.gets.borrow();
        assert_eq!(reads.iter().filter(|k| **k == heads[0].object).count(), 1);
        assert_eq!(heads.len(), 2);
        assert_eq!(heads[0], heads[1]);
    }
    store.gets.borrow_mut().clear();
    let current = || store.gets.borrow().len() < 2;
    let view = published::Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert_eq!(store.gets.borrow().len(), 2);
    store.gets.borrow_mut().clear();
    let advanced = std::cell::Cell::new(false);
    let current = || {
        if !store.gets.borrow().is_empty() && !advanced.replace(true) {
            save(&mut dir.open(), request(&device, Some(5)), "next").unwrap();
        }
        true
    };
    let view = published::Published::new(&store, scope(id), &["a"], &current);
    assert_eq!(view.list("a"), Err(Access::Denied));
    assert!(advanced.get());
    assert_eq!(versions(&dir.open(), &scope(id)).unwrap().len(), 6);
}

fn preview(store: &mut dyn ObjectStore, r: Request, p: &Project) -> Box<Preview> {
    let Review::Pending(view) = review_local(
        store,
        r,
        p,
        &mut Library(true),
        |_| true,
        None,
        Action::Preview,
    )
    .unwrap() else {
        panic!("preview granted publication")
    };
    view
}

#[test]
fn local_review_recomputes_masked_input_and_target() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let p = project("password=FIRST");
    let req = || request(&d, None);
    let view = preview(&mut store, req(), &p);
    let id = view.id.unwrap();
    let answer = [(id.as_str(), "mask")];
    for change in 0..6 {
        let mut r = req();
        let mut changed = project("password=FIRST");
        match change {
            0 => changed = project("password=OTHER"),
            1 => changed.metadata["roots"] = json!(["elsewhere"]),
            2 => r.destination = "local-B",
            3 => r.scope.dataset = "other",
            4 => r.scope.sync_id = "other",
            _ => (),
        }
        let Review::Pending(next) = review_local(
            &mut store,
            r,
            &changed,
            &mut Library(true),
            |_| true,
            (change == 5).then_some("mask"),
            Action::Answer(&answer),
        )
        .unwrap() else {
            panic!("stale decision")
        };
        assert!(next.id.is_some() && next.id.as_ref() != Some(&id));
    }
    assert!(dir.files().is_empty());
}

#[test]
fn local_review_requires_exactly_one_supported_choice() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let p = project("");
    let mut store = dir.open();
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    let mask = (id.as_str(), "mask");
    for (policy, answers, expected) in [
        (Some("original"), vec![mask], Error::Denied),
        (None, vec![], Error::Invalid),
        (None, vec![mask, mask], Error::Invalid),
        (None, vec![mask, (&id, "cancel")], Error::Invalid),
        (None, vec![(&id, "original")], Error::Invalid),
        (None, vec![(&id, "cancel")], Error::Cancelled),
        (None, vec![(&id, "defer")], Error::Paused),
    ] {
        let result = review_local(
            &mut store,
            request(&d, None),
            &p,
            &mut Library(true),
            |_| true,
            policy,
            Action::Answer(&answers),
        );
        assert_eq!(result.err(), Some(expected));
    }
    assert!(dir.files().is_empty());
}

struct Replacement(bool);
impl Uploads for Replacement {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        self.0
    }
    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        assert!(self.0, "denied image read");
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbImage::new(3, 2)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        Ok(out.into_inner())
    }
}

#[test]
fn local_review_rechecks_each_image_grant_and_digest() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let p = project("");
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    for (source, allow) in [(false, true), (true, false), (true, true)] {
        let Review::Pending(next) = review_local(
            &mut store,
            request(&d, None),
            &p,
            &mut Replacement(source),
            |_| allow,
            None,
            Action::Answer(&[(&id, "mask")]),
        )
        .unwrap() else {
            panic!("stale image")
        };
        if source && allow {
            assert!(next.id.is_some_and(|new| new != id));
            assert_eq!(next.candidates, [0]);
        } else {
            assert!(next.id.is_none() && next.options.is_empty() && next.candidates.is_empty());
            assert_eq!(next.skipped, [(0, Skip::Media(Gap::Denied))]);
        }
    }
    assert!(dir.files().is_empty());
}

fn safe(s: &str) {
    for marker in [
        "SYNTHETIC",
        "ABC",
        "密码",
        "a\\\\b",
        "CMDMARK",
        "PROJECTMARK",
        "OMITMARK",
    ] {
        assert!(!s.contains(marker), "unmasked marker");
    }
}

struct Inspected(Local);
impl ObjectStore for Inspected {
    fn capabilities(&self) -> Capabilities {
        self.0.capabilities()
    }
    fn is_empty(&self) -> Result<bool, Fault> {
        self.0.is_empty()
    }
    fn get(&self, key: &Key) -> Result<Vec<u8>, Fault> {
        self.0.get(key)
    }
    fn read_ref(&self, name: &str) -> Result<Reference, Fault> {
        self.0.read_ref(name)
    }
    fn put(&mut self, key: &Key, data: &[u8]) -> Result<(), Fault> {
        safe(&String::from_utf8_lossy(data));
        self.0.put(key, data)
    }
    fn compare_exchange(&mut self, name: &str, n: Option<u64>, key: &Key) -> Result<(), Fault> {
        self.0.compare_exchange(name, n, key)
    }
}

#[test]
fn local_review_checks_bytes_and_skips_unknown_dependency() {
    use macaron_core::risk::{Category, Gap as Unchecked};
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = Inspected(dir.open());
    let mut p = project("前 password=ABC password=密码 password='a\\b' 后");
    p.metadata["title"] = json!("password=PROJECTMARK");
    let item = json!({"type":"commandExecution","id":"x","command":"run --password CMDMARK",
        "aggregatedOutput":"token=SYNTHETIC123456","exitCode":0});
    let a = &mut p.threads[0];
    a.turns[1]["items"]
        .as_array_mut()
        .unwrap()
        .push(item.clone());
    a.entries[1].push(json!({"turnId":"1","item":item}));
    let mut b = history("b", "");
    let unknown = json!({"type":"future","id":"unresolved","text":"OMITMARK"});
    b.turns[0]["items"][0] = unknown.clone();
    b.entries[0][0]["item"] = unknown;
    p.threads.push(b);
    let req = || {
        let mut r = request(&d, None);
        r.scope.threads = &["a", "b"];
        r
    };
    let view = preview(&mut store, req(), &p);
    assert_eq!(view.candidates, [0]);
    assert_eq!(view.query_only, [0]);
    assert_eq!(view.skipped.len(), 1);
    assert_eq!(view.skipped[0].0, 1);
    assert_eq!(view.notice.risks.unchecked[&Unchecked::Unknown], 1);
    assert_eq!(view.notice.risks.counts[&Category::Password], 6);
    assert_eq!(view.notice.risks.counts[&Category::Token], 1);
    assert!(view.warning.contains("不可逆") && view.warning.contains("仅供查询"));
    safe(&format!("{view:?}"));
    let id = view.id.unwrap();
    let answer = [(id.as_str(), "mask")];
    let Review::Ready(checked) = review_local(
        &mut store,
        req(),
        &p,
        &mut Library(true),
        |_| true,
        None,
        Action::Answer(&answer),
    )
    .unwrap() else {
        panic!("expected approval")
    };
    assert!(dir.files().is_empty());
    p.metadata["title"] = json!("password=OMITMARK");
    let result = checked.commit().unwrap();
    assert_eq!(result.exit_code(), 1);
    assert_eq!(result.skipped[0].0, "b");
    safe(&format!("{result:?}"));
    let mut evidence = String::new();
    for (_, bytes) in dir.files() {
        let text = String::from_utf8_lossy(&bytes);
        safe(&text);
        evidence.push_str(&text);
    }
    let expected = "前 password=*** password=****** password='****' 后";
    assert_eq!(evidence.matches(expected).count(), 2);
    assert_eq!(evidence.matches("password=*********").count(), 2);
    assert!(evidence.contains("run --password *******"));
    assert!(evidence.contains("token=***************"));
    let v = result.version.unwrap();
    let grant = locate(&dir.open(), &req().scope, &v, "a").unwrap();
    let read = reader::read(&dir.open(), &grant.source, |_| Ok(grant.clone())).unwrap();
    assert!(read.masked && read.degraded.is_empty());
    assert_eq!(
        read.records[2].event["item"]["aggregatedOutput"],
        "token=***************"
    );
    assert_eq!(versions(&store, &req().scope).unwrap(), [v]);
}

#[test]
fn local_review_inline_and_catalog_change() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = dir.open();
    let mut p = project("");
    let image = json!({"type":"image","url":concat!("data:image/png;base64,",
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=")});
    p.threads[0].turns[0]["items"][0]["content"][1] = image.clone();
    p.threads[0].entries[0][0]["item"]["content"][1] = image;
    let id = preview(&mut store, request(&d, None), &p).id.unwrap();
    let answer = [(id.as_str(), "mask")];
    let mut check = |allow, expected| match review_local(
        &mut store,
        request(&d, expected),
        &p,
        &mut Library(false),
        |_| allow,
        None,
        Action::Answer(&answer),
    )
    .unwrap()
    {
        Review::Pending(view) => view,
        Review::Ready(_) => panic!("stale approval"),
    };
    let denied = check(false, None);
    assert!(denied.id.is_none() && denied.candidates.is_empty());
    assert!(dir.files().is_empty());
    save(&mut dir.open(), request(&d, None), "other").unwrap();
    let before = dir.files();
    assert!(check(true, Some(1)).id.is_some_and(|new| new != id));
    assert_eq!(dir.files(), before);
}

#[test]
fn excluded_snapshots_read_only_catalog_and_manifests() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        deny_cas: false,
    };
    let publish = |n, text| {
        save(&mut dir.open(), request(&d, n), text)
            .unwrap()
            .version
            .unwrap()
            .manifest
            .key()
    };
    let manifests = [publish(None, "first"), publish(Some(1), "second")];
    let view = published::Published::new(&store, scope(d.source().id()), &["a"], &|| true);
    let query = published::Query {
        snapshot: None,
        projects: None,
        title: None,
        limit: 1,
        since: Some((253370764800, 0)),
        until: None,
    };
    let page = view.page("local-A", query, None).unwrap();
    assert!(page.items.is_empty() && page.next.is_none());
    let reads = store.gets.take();
    assert_eq!(reads[0], store.heads.borrow()[0].object);
    assert_eq!(&reads[1..], manifests);
    assert_eq!(store.heads.borrow().len(), 2);
}

#[test]
fn denied_after_first_seal_preserves_unpublished_catalog() {
    let (home, dir) = (Dir::new(), Dir::new());
    let d = home.device();
    let mut store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 4,
        swaps: 0,
        deny_cas: true,
    };
    let req = request(&d, None);
    let expected = req.snapshot.to_string();
    assert_eq!(
        save(&mut store, req, "").unwrap_err(),
        Error::Storage(Fault::Denied)
    );
    assert_eq!(store.swaps, 1);
    let pin: ObjectRef = serde_json::from_slice(
        &store
            .get(&Key::Named("backup:first:closed".into()))
            .unwrap(),
    )
    .unwrap();
    let catalog = store.get(&pin.key()).unwrap();
    assert_eq!(ObjectRef::seal(&catalog), pin);
    let saved: serde_json::Value = serde_json::from_slice(&catalog).unwrap();
    assert_eq!(saved["versions"][0]["snapshot"], expected);
    assert_eq!(
        versions(&dir.open(), &scope(d.source().id())),
        Err(Error::Storage(Fault::Missing))
    );
    // Without formal journal proof, the generic writer must remain closed.
    let before = dir.files();
    assert_eq!(
        save(&mut dir.open(), request(&d, None), "").unwrap_err(),
        Error::Storage(Fault::Conflict)
    );
    assert_eq!(before, dir.files());
}

#[path = "backup/effective.rs"]
mod effective;

#[test]
fn search_crosses_100_once_per_page_and_rechecks_grant() {
    let (home, dir) = (Dir::new(), Dir::new());
    let device = home.device();
    let id = device.source().id();
    let names: Vec<_> = (0..101).map(|i| format!("t{i:03}")).collect();
    let ids: Vec<_> = names.iter().map(String::as_str).collect();
    let selected = || Scope {
        threads: &ids,
        ..scope(id)
    };
    let mut sample = project("");
    sample.threads = ids
        .iter()
        .map(|id| {
            let mut h = history(id, "--json");
            h.turns.remove(0);
            h.entries.remove(0);
            h
        })
        .collect();
    let mut r = request(&device, None);
    r.scope = selected();
    let v = publish(
        &mut dir.open(),
        r,
        &sample,
        &mut Library(false),
        |_| false,
        |_| Decision::Confirm,
    )
    .unwrap()
    .version
    .unwrap();
    let store = Inject {
        inner: dir.open(),
        gets: Default::default(),
        heads: Default::default(),
        puts: 0,
        swaps: 0,
        deny_cas: false,
    };
    let run = |cursor: Option<&str>, current: &dyn Fn() -> bool| {
        let mut opts = std::collections::BTreeMap::from([
            ("snapshot", vec![v.snapshot.as_str()]),
            ("limit", vec!["100"]),
        ]);
        if let Some(t) = cursor {
            opts.insert("cursor", vec![t]);
        }
        let view = published::Published::new(&store, selected(), &[], current);
        let req = history::Request {
            positional: &["--json"],
            options: &opts,
            since: None,
            until: None,
        };
        history::search(
            &req,
            &view,
            &json!({"syncId":"sync","target":"local-A"}),
            id,
            None,
        )
    };
    let first = run(None, &|| true).unwrap();
    let rows = first["data"]["items"].as_array().unwrap();
    assert_eq!(rows.len(), 100);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["threadId"], ids[i])
    }
    let next = first["data"]["nextCursor"].as_str().unwrap();
    let reads = store.gets.borrow().len();
    assert_eq!(store.heads.borrow().len(), 2);
    assert_eq!(
        store
            .gets
            .borrow()
            .iter()
            .filter(|k| **k == v.manifest.key())
            .count(),
        1
    );
    store.gets.borrow_mut().clear();
    store.heads.borrow_mut().clear();
    assert!(run(Some(next), &|| false).is_none());
    assert!(store.gets.borrow().is_empty() && store.heads.borrow().is_empty());
    assert!(run(Some(next), &|| store.gets.borrow().len() < reads / 2).is_none());
    assert!(store.gets.borrow().len() < reads);
    store.gets.borrow_mut().clear();
    store.heads.borrow_mut().clear();
    let last = run(Some(next), &|| true).unwrap();
    assert_eq!(last["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(last["data"]["items"][0]["threadId"], "t100");
    assert!(last["data"]["nextCursor"].is_null());
    assert_eq!(store.gets.borrow().len(), reads);
    assert_eq!(store.heads.borrow().len(), 2);
    assert!(run(Some(next), &|| store.heads.borrow().len() < 4).is_none());
}

#[path = "backup/search_groups.rs"]
mod search_groups;
