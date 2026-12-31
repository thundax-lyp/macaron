//! Immutable objects and independently versioned references.
//! Missing is local to a key. Only a successful is_empty probe establishes
//! emptiness at that instant. It does not reserve the target for initialization.

use crate::contracts::{Failure, Revision, Storage};
use std::collections::HashMap;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Key {
    Named(String),
    Archive(Revision),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub version: u64,
    pub object: Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Capacity,
    Missing,
    Conflict,
    Denied,
    Unsupported,
    Unknown,
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Capacity => Self::Failed("写入超限，请释放空间或缩小范围后重试。".into()),
            Error::Missing => Self::Failed("未找到存储项，请核对目标。".into()),
            Error::Conflict => Self::Rejected("版本或内容冲突，请重新读取。".into()),
            Error::Denied => Self::Rejected("访问被拒绝，请检查权限。".into()),
            Error::Unsupported => Self::Rejected("目标不支持条件发布。".into()),
            Error::Unknown => Self::Unknown("回执丢失，请核对原操作，禁止重发。".into()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Capabilities {
    pub read: bool,
    pub write: bool,
    pub conditional: bool,
}

/// Never retry Unknown. Retain the operation receipt (WriteAttempt for
/// Storage callers) and reconcile independently. On conflict, read again
/// before planning a new operation. Resolve permissions/capability gaps first.
pub trait ObjectStore {
    fn capabilities(&self) -> Capabilities;
    fn is_empty(&self) -> Result<bool, Error>;
    fn get(&self, key: &Key) -> Result<Vec<u8>, Error>;
    /// Identical content is a no-op. Different bytes never replace an object.
    fn put(&mut self, key: &Key, bytes: &[u8]) -> Result<(), Error>;
    fn read_ref(&self, name: &str) -> Result<Reference, Error>;
    /// None requires absence. The target object must already exist.
    fn compare_exchange(
        &mut self,
        name: &str,
        expected: Option<u64>,
        object: &Key,
    ) -> Result<(), Error>;
}

pub struct Memory {
    pub access: Capabilities,
    objects: HashMap<Key, Vec<u8>>,
    refs: HashMap<String, Reference>,
    lose_ack: bool,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            access: Capabilities {
                read: true,
                write: true,
                conditional: true,
            },
            objects: HashMap::new(),
            refs: HashMap::new(),
            lose_ack: false,
        }
    }
}

impl Memory {
    /// Inject after the next mutation, leaving rejected operations unaffected.
    pub fn lose_next_ack(&mut self) {
        self.lose_ack = true;
    }

    pub fn object_count(&self) -> Result<usize, Error> {
        self.check_read()?;
        Ok(self.objects.len())
    }

    fn check_read(&self) -> Result<(), Error> {
        self.access.read.then_some(()).ok_or(Error::Denied)
    }

    fn check_write(&self) -> Result<(), Error> {
        self.check_read()?;
        self.access.write.then_some(()).ok_or(Error::Denied)
    }

    fn receipt(&mut self) -> Result<(), Error> {
        if std::mem::take(&mut self.lose_ack) {
            Err(Error::Unknown)
        } else {
            Ok(())
        }
    }
}

impl ObjectStore for Memory {
    fn capabilities(&self) -> Capabilities {
        self.access
    }

    fn is_empty(&self) -> Result<bool, Error> {
        self.check_read()?;
        Ok(self.objects.is_empty() && self.refs.is_empty())
    }

    fn get(&self, key: &Key) -> Result<Vec<u8>, Error> {
        self.check_read()?;
        self.objects.get(key).cloned().ok_or(Error::Missing)
    }

    fn put(&mut self, key: &Key, bytes: &[u8]) -> Result<(), Error> {
        self.check_write()?;
        if let Some(old) = self.objects.get(key) {
            return if old == bytes {
                Ok(())
            } else {
                Err(Error::Conflict)
            };
        }
        self.objects.insert(key.clone(), bytes.to_vec());
        self.receipt()
    }

    fn read_ref(&self, name: &str) -> Result<Reference, Error> {
        self.check_read()?;
        self.refs.get(name).cloned().ok_or(Error::Missing)
    }

    fn compare_exchange(
        &mut self,
        name: &str,
        expected: Option<u64>,
        object: &Key,
    ) -> Result<(), Error> {
        self.check_write()?;
        if !self.access.conditional {
            return Err(Error::Unsupported);
        }
        if self.refs.get(name).map(|r| r.version) != expected {
            return Err(Error::Conflict);
        }
        if !self.objects.contains_key(object) {
            return Err(Error::Missing);
        }
        let version = expected
            .unwrap_or_default()
            .checked_add(1)
            .ok_or(Error::Conflict)?;
        self.refs.insert(
            name.to_owned(),
            Reference {
                version,
                object: object.clone(),
            },
        );
        self.receipt()
    }
}

/// Legacy publication stores a single immutable revision without moving a ref.
impl Storage for Memory {
    type Content = Vec<u8>;
    fn read(&self, revision: &Revision) -> Result<Self::Content, Failure> {
        Ok(self.get(&Key::Archive(revision.clone()))?)
    }
    fn publish(&mut self, revision: &Revision, content: &Self::Content) -> Result<(), Failure> {
        Ok(self.put(&Key::Archive(revision.clone()), content)?)
    }
}

/// A successful empty listing is required even when the root reference is absent.
#[derive(Debug, PartialEq, Eq)]
pub enum Repository {
    Empty,
    Plain(uuid::Uuid),
    Unknown,
}

pub fn probe(store: &impl ObjectStore) -> Result<Repository, Error> {
    let caps = store.capabilities();
    if !(caps.read && caps.write && caps.conditional) {
        return Err(Error::Unsupported);
    }
    if store.is_empty()? {
        return Ok(Repository::Empty);
    }
    let root = match store.read_ref("repository") {
        Ok(r) if r.version == 1 => r,
        Ok(_) | Err(Error::Missing) => return Ok(Repository::Unknown),
        Err(e) => return Err(e),
    };
    let Key::Named(name) = &root.object else {
        return Ok(Repository::Unknown);
    };
    let Ok(id) = uuid::Uuid::parse_str(name) else {
        return Ok(Repository::Unknown);
    };
    if id.is_nil() || id.to_string() != *name {
        return Ok(Repository::Unknown);
    }
    let bytes = store.get(&root.object)?;
    if bytes
        == serde_json::json!({"dataset":id,"version":1})
            .to_string()
            .as_bytes()
    {
        Ok(Repository::Plain(id))
    } else {
        Ok(Repository::Unknown)
    }
}

pub fn marker(id: &str) -> Key {
    Key::Named(format!("published-v1:{id}"))
}
pub const CLOSED: &str = "backup:first:closed";

pub mod local;
pub fn dataset(local: &impl ObjectStore) -> Option<uuid::Uuid> {
    match probe(local).ok()? {
        Repository::Plain(id) => Some(id),
        _ => None,
    }
}
