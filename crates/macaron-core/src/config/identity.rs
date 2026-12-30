//! Private host configuration. Never use a backup repository or restored
//! directory as the identity store. As with Local, require stable storage and
//! cooperative writers. After loss discard all handles before reinitializing.
use crate::{
    local::Local,
    objects::{decode, encode, ObjectRef},
    storage::{Error, ObjectStore, Reference},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const CURRENT: &str = "local-device";

#[derive(Debug, PartialEq, Eq)]
pub enum IdentityError {
    Storage(Error),
    Corrupt,
    HostnameUnavailable,
    InvalidName,
    InvalidDataset,
    Stale,
}

impl From<Error> for IdentityError {
    fn from(e: Error) -> Self {
        Self::Storage(e)
    }
}
type Result<T> = std::result::Result<T, IdentityError>;

/// Embedded in a snapshot or tombstone. None on a legacy record means
/// unknown. A deserialized source never becomes a local Device.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    device_id: Uuid,
    device_name: String,
}

impl Source {
    pub fn id(&self) -> Uuid {
        self.device_id
    }

    pub fn name(&self) -> &str {
        &self.device_name
    }
}

fn valid(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains(char::is_control)
}

fn load(store: &Local, reference: &Reference) -> Result<Source> {
    let data = store.get(&reference.object).map_err(|e| match e {
        Error::Missing => IdentityError::Corrupt,
        other => other.into(),
    })?;
    if ObjectRef::seal(&data).key() != reference.object {
        return Err(IdentityError::Corrupt);
    }
    let source: Source = decode(&data).map_err(|_| IdentityError::Corrupt)?;
    if !valid(source.name()) || source.id().is_nil() {
        return Err(IdentityError::Corrupt);
    }
    Ok(source)
}

fn save(store: &mut Local, expected: Option<u64>, source: &Source) -> Result<()> {
    if !valid(source.name()) {
        return Err(IdentityError::InvalidName);
    }
    let bytes = encode(source).map_err(|_| IdentityError::Corrupt)?;
    let key = ObjectRef::seal(&bytes).key();
    store.put(&key, &bytes)?;
    store.compare_exchange(CURRENT, expected, &key)?;
    Ok(())
}

pub struct Device {
    store: Local,
    current: Reference,
    source: Source,
}

impl Device {
    pub fn initialize(store: Local) -> Result<Self> {
        Self::initialize_with(store, || hostname::get().ok()?.into_string().ok())
    }

    /// Inject only the default display name. Existing installations never
    /// consult the host provider. Only a missing pointer permits creation.
    pub fn initialize_with(
        mut store: Local,
        hostname: impl FnOnce() -> Option<String>,
    ) -> Result<Self> {
        match store.read_ref(CURRENT) {
            Ok(r) => Self::from_ref(store, r),
            Err(Error::Missing) => {
                let first = Source {
                    device_id: Uuid::new_v4(),
                    device_name: hostname().ok_or(IdentityError::HostnameUnavailable)?,
                };
                // Losing candidates remain unreachable. Never scan objects
                // for a previous identity or replay an ambiguous write.
                match save(&mut store, None, &first) {
                    Ok(()) | Err(IdentityError::Storage(Error::Conflict)) => Self::open(store),
                    Err(e) => Err(e),
                }
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Read only, including when the installation is missing or damaged.
    pub fn open(store: Local) -> Result<Self> {
        let r = store.read_ref(CURRENT)?;
        Self::from_ref(store, r)
    }

    fn from_ref(store: Local, current: Reference) -> Result<Self> {
        let source = load(&store, &current)?;
        Ok(Self {
            store,
            current,
            source,
        })
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    fn check_current(&self) -> Result<()> {
        let r = self.store.read_ref(CURRENT)?;
        if r != self.current || load(&self.store, &r)? != self.source {
            return Err(IdentityError::Stale);
        }
        Ok(())
    }

    /// Consume the handle. On failure reopen to reconcile before planning
    /// any further mutation.
    pub fn rename(mut self, name: String) -> Result<Self> {
        self.check_current()?;
        if name == self.source.name() {
            return Ok(self);
        }
        let next = Source {
            device_id: self.source.id(),
            device_name: name,
        };
        save(&mut self.store, Some(self.current.version), &next)?;
        let verified = Self::open(self.store)?;
        if verified.source != next {
            return Err(IdentityError::Stale);
        }
        Ok(verified)
    }

    /// Compare only caller-supplied business versions. None means do not
    /// create a record. Replication copies the original Option<Source> as-is.
    pub fn freeze_change<T: Eq>(&self, previous: Option<&T>, next: &T) -> Result<Option<Source>> {
        if previous == Some(next) {
            return Ok(None);
        }
        self.check_current()?;
        Ok(Some(self.source.clone()))
    }

    pub fn namespace(&self, dataset_id: &str) -> Result<Namespace> {
        if !valid(dataset_id) {
            return Err(IdentityError::InvalidDataset);
        }
        self.check_current()?;
        Ok(Namespace(format!(
            "{}:{:x}",
            self.source.id(),
            Sha256::digest(dataset_id)
        )))
    }
}

/// Opaque names for ObjectStore. Only the device reference belongs in
/// repository storage. State and baseline are local to this installation.
pub struct Namespace(String);

impl Namespace {
    pub fn device_ref(&self) -> String {
        format!("device:{}", self.0)
    }
    pub fn baseline(&self) -> String {
        format!("baseline:{}", self.0)
    }
    pub fn state(&self) -> String {
        format!("state:{}", self.0)
    }
}
