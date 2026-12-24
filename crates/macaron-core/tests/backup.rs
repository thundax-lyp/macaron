#![cfg(unix)]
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
        snapshot: Uuid::new_v4(),
        expected,
    }
}
fn history(id: &str, tail: &str) -> History {
    let mut h = History {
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
        h.turns.push(json!({"id":turn,"items":[item]}));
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
    inner: Local,
    puts: usize,
    swaps: usize,
}
impl ObjectStore for Inject {
    fn capabilities(&self) -> Capabilities {
        self.inner.capabilities()
    }
    fn is_empty(&self) -> Result<bool, Fault> {
        self.inner.is_empty()
    }
    fn get(&self, key: &Key) -> Result<Vec<u8>, Fault> {
        self.inner.get(key)
    }
    fn read_ref(&self, name: &str) -> Result<Reference, Fault> {
        self.inner.read_ref(name)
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
        puts: 0,
        swaps: 0,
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
