//! Snapshot membership, representation and publication invariants.
use crate::{
    assets::Gap,
    media,
    objects::{encode, ObjectRef, VersionRef},
    review, risk,
    storage::Error as Storage,
};
use serde::{Deserialize, Serialize};
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Denied,
    Invalid,
    Cancelled,
    Paused,
    Storage(Storage),
    /// CAS acknowledgement lost. Inspect versions, never replay.
    Unknown(VersionRef),
}

impl From<Storage> for Error {
    fn from(e: Storage) -> Self {
        Self::Storage(e)
    }
}
pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq)]
pub enum Skip {
    InvalidMetadata,
    InvalidTurns,
    Media(Gap),
    Mask,
    Review(review::Skip),
}
pub(crate) fn clean(id: &str) -> bool {
    let mut safe = macaron_core::identity::valid(id);
    risk::locate("", id, |_, _| safe = false);
    safe
}

pub(crate) fn field<T: serde::de::DeserializeOwned>(
    m: &serde_json::Value,
    key: &str,
) -> Result<Option<T>> {
    serde_json::from_value(m[key].clone()).map_err(|_| Error::Invalid)
}

pub(crate) fn bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    encode(value).map_err(|_| Error::Invalid)
}

pub(crate) use macaron_core::snapshot::model::Publication;
pub(crate) type Snapshot = macaron_core::snapshot::model::Snapshot<Original>;
pub(crate) type Side = macaron_core::snapshot::model::Side<Original>;
pub(crate) type Member = macaron_core::snapshot::model::Member<Original>;
pub(crate) use macaron_core::snapshot::directory::Catalog;

// Set only after the staged representation independently reopens with
// exactly the same records, turn metadata, roots and native cwd.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Original {
    #[serde(default, skip_serializing_if = "MediaIndex::absent")]
    pub(crate) media: MediaIndex,
    pub(crate) cwd: String,
    pub(crate) records: ObjectRef,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub(crate) enum MediaIndex {
    #[default]
    #[serde(skip)]
    Absent,
    V1(Vec<media::ArchivedGrant>),
}
impl Original {
    pub(crate) fn verified_media(&self, records: &[crate::objects::Record]) -> Option<&MediaIndex> {
        (self.records == self.media.seal(records).ok()?).then_some(&self.media)
    }
}
impl MediaIndex {
    pub(crate) fn grants(&self) -> &[media::ArchivedGrant] {
        match self {
            Self::Absent => &[],
            Self::V1(grants) => grants,
        }
    }
    pub(crate) fn absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
    // Bind the index to the proof. Removing it cannot turn a V1 proof into
    // an unindexed pre-upgrade record even if the outer catalog is rebuilt.
    pub(crate) fn seal(&self, records: &[crate::objects::Record]) -> Result<ObjectRef> {
        Ok(ObjectRef::seal(&match self {
            Self::Absent => bytes(&records)?,
            Self::V1(grants) => {
                if grants.is_empty()
                    || crate::objects::Record::with_grants(records, grants).is_none()
                {
                    return Err(Error::Invalid);
                }
                bytes(&("media-v1", records, self))?
            }
        }))
    }
}
