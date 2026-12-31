#![cfg(any(unix, windows))]
use macaron_runtime::{
    assets::{Gap, Position, ReadFailure, Uploads},
    backup::*,
    capture::{History, Project, Verification, SOURCES},
    identity::Device,
    local::Local,
    objects::{ObjectRef, VersionRef},
    query as history,
    reader::{self, Access},
    repository::{locate, metadata, published, skipped, versions},
    review::Decision,
    segments::Source,
    session::TurnTime,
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
        macaron_adapters::PLATFORM.open(&self.0).unwrap()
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
        macaron_adapters::PLATFORM,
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

struct Inject {
    gets: std::cell::RefCell<Vec<Key>>,
    heads: std::cell::RefCell<Vec<Reference>>,
    inner: Local,
    puts: usize,
    swaps: usize,
    deny_cas: bool,
    full_marker: bool,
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
        if self.full_marker && matches!(key, Key::Named(k) if k.starts_with("published-v1:")) {
            return Err(Fault::Capacity);
        }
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

fn publish_project(dir: &Dir, r: Request, p: &Project) -> Outcome {
    publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        r,
        p,
        &mut Library(true),
        |_| true,
        |_| Decision::Confirm,
    )
    .unwrap()
}

fn preview(store: &mut dyn ObjectStore, r: Request, p: &Project) -> Box<Preview> {
    let Review::Pending(view) = review_local(
        store,
        r,
        p,
        (macaron_adapters::PLATFORM, &mut Library(true)),
        |_| true,
        None,
        Action::Preview,
    )
    .unwrap() else {
        panic!("preview granted publication")
    };
    view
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

#[path = "backup/effective.rs"]
mod effective;
#[path = "fixtures/entries.rs"]
mod entries;

#[path = "query/search_groups.rs"]
mod search_groups;

#[path = "backup/versions.rs"]
mod versions;

#[path = "backup/publication.rs"]
mod publication;

#[path = "query/access.rs"]
mod access;

#[path = "backup/risk.rs"]
mod risk;
