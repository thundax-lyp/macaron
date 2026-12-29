//! Both backends stage a private Local view, including the completion marker.
use crate::{
    contracts::Failure,
    git,
    local::{checks::Result, Local},
    s3,
    storage::{self, Key, ObjectStore, Repository},
};
use serde_json::Value;
use std::{
    fs::File,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Clone, serde::Serialize)]
#[serde(untagged)]
pub enum Endpoint {
    Git(git::Endpoint),
    S3(s3::Endpoint),
}
impl Endpoint {
    pub fn anchor(&self, home: &Path) -> PathBuf {
        match self {
            Self::Git(e) => e.anchor(home),
            Self::S3(e) => e.anchor(home),
        }
    }
    pub fn separate(&self, path: &Path) -> bool {
        match self {
            Self::Git(e) => e.separate(path),
            Self::S3(_) => true,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Git(_) => "git",
            Self::S3(_) => "s3",
        }
    }
}
pub(crate) enum Store {
    Git(Box<git::GitStore>),
    S3(Box<s3::Store>),
}
macro_rules! delegate {
    ($this:expr,$s:ident,$body:expr) => {
        match $this {
            Self::Git($s) => $body,
            Self::S3($s) => $body,
        }
    };
}
impl Store {
    pub fn configured(c: &Value) -> Result<Option<Self>> {
        if c.get("s3").is_some() {
            return s3::Store::configured(c).map(|v| Some(Self::S3(Box::new(v))));
        }
        Ok(git::GitStore::configured(c)?.map(|v| Self::Git(Box::new(v))))
    }
    pub fn connect(e: &Endpoint) -> Result<Self> {
        match e {
            Endpoint::Git(e) => git::GitStore::connect(e).map(|v| Self::Git(Box::new(v))),
            Endpoint::S3(e) => s3::Store::connect(e).map(|v| Self::S3(Box::new(v))),
        }
    }
    pub fn base(&self) -> &str {
        delegate!(self, s, &s.base)
    }
    pub fn view(&self) -> &Path {
        delegate!(self, s, &s.view)
    }
    pub fn separate(&self, p: &Path) -> bool {
        match self {
            Self::Git(g) => g.separate(p),
            Self::S3(_) => true,
        }
    }
    pub fn device(&self, id: Uuid) -> Result<(Local, File)> {
        delegate!(self, s, s.device(id))
    }
    pub fn snapshot(&self, id: &str, dir: &Path, c: &Value) -> Option<Local> {
        let mut header = Local::open(self.view()).ok()?;
        header.attach(dir, c).ok()?;
        let mut local = delegate!(self, s, s.snapshot(id, header.codec.as_ref()))?;
        local.attach(dir, c).ok()?;
        Some(local)
    }
    pub fn still_current(&self) -> bool {
        delegate!(self, s, s.still_current())
    }
    pub fn publish_with(
        &self,
        scope: &str,
        before: impl FnOnce() -> std::result::Result<(), Failure>,
    ) -> std::result::Result<(), Failure> {
        delegate!(self, s, s.publish_with(scope, before))
    }
    pub fn initialize(&self) -> Result<()> {
        match self {
            Self::Git(g) => g
                .publish("repository")
                .map_err(|_| "Git 初始化未确认，请重读目标，禁止盲目重发。"),
            Self::S3(s) => s
                .publish_with("repository", || Ok(()))
                .map_err(|err| match err {
                    Failure::Rejected(msg) if msg == s3::RESIDUAL => s3::RESIDUAL,
                    Failure::Rejected(msg) if msg == s3::IO => s3::IO,
                    Failure::Rejected(_) => s3::UNSUPPORTED,
                    _ => "S3 初始化未确认，请重读目标，禁止盲目重发。",
                }),
        }
    }
}

pub(crate) fn dataset(local: &Local) -> Option<Uuid> {
    match storage::probe(local).ok()? {
        Repository::Plain(id) => Some(id),
        Repository::Locked => {
            let Key::Named(name) = local.read_ref("repository").ok()?.object else {
                return None;
            };
            let id = Uuid::parse_str(&name).ok()?;
            crate::vault::Header::read(local, id).ok()?;
            Some(id)
        }
        _ => None,
    }
}
pub(crate) fn identical(a: &Local, b: &Local) -> bool {
    let check = || {
        let id = dataset(a)?;
        let key = Key::Named(id.to_string());
        Some(dataset(b)? == id && a.get(&key).ok()? == b.get(&key).ok()?)
    };
    check() == Some(true)
}

// Equal bytes require no write. A changed device object must be a reference.
pub(crate) fn needs_update(
    scope: &str,
    name: &str,
    id: &str,
    header: Option<&String>,
    previous: Option<&String>,
) -> Option<bool> {
    if let Some(old) = header {
        if old == id {
            return Some(false);
        }
        if scope != "repository" || !name.starts_with("obj-") {
            return None;
        }
    }
    if let Some(old) = previous {
        if old == id {
            return Some(false);
        }
        if scope != "repository" && !name.starts_with("ref-") {
            return None;
        }
    }
    Some(true)
}
#[test]
fn immutable_objects_and_mutable_references() {
    let id = Uuid::new_v4().to_string();
    let old = "old".to_owned();
    assert_eq!(needs_update(&id, "obj-x", "new", None, None), Some(true));
    assert_eq!(
        needs_update("repository", "obj-x", "old", Some(&old), None),
        Some(false)
    );
    assert_eq!(
        needs_update("repository", "ref-x", "new", Some(&old), None),
        None
    );
    assert_eq!(
        needs_update(&id, "obj-x", "old", None, Some(&old)),
        Some(false)
    );
    assert_eq!(needs_update(&id, "obj-x", "new", None, Some(&old)), None);
    assert_eq!(
        needs_update(&id, "ref-x", "new", None, Some(&old)),
        Some(true)
    );
    assert_eq!(
        needs_update("repository", "obj-x", "new", Some(&old), None),
        Some(true)
    );
    assert_eq!(needs_update(&id, "obj-x", "new", Some(&old), None), None);
}
