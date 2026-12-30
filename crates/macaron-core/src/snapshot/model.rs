//! Snapshot membership, representation and publication invariants.
use crate::{
    assets::Gap,
    identity::Source as Origin,
    media,
    objects::{encode, ObjectRef, VersionRef},
    project::ProjectInfo,
    review, risk,
    session::ThreadInfo,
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
    let mut safe = !id.trim().is_empty() && !id.contains(char::is_control);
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

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Publication {
    Mask,
    Original,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Catalog {
    pub(crate) format: u32,
    pub(crate) sync_id: String,
    pub(crate) native_project: String,
    pub(crate) versions: Vec<VersionRef>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Snapshot {
    // Independent of restoration eligibility. A clean default-mask capture
    // and a deliberate original publication can contain identical records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) publication: Option<Publication>,
    pub(crate) created_at_ms: Option<i64>,
    pub(crate) dataset: String,
    pub(crate) origin: Origin,
    pub(crate) sync_id: String,
    pub(crate) native_project: String,
    pub(crate) snapshot: String,
    pub(crate) project: ProjectInfo,
    pub(crate) members: Vec<Member>,
    pub(crate) skipped: usize,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Member {
    // Source time is descriptive only. Keep it outside both comparison inputs.
    pub(crate) updated_at: Option<i64>,
    pub(crate) thread: String,
    pub(crate) business: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) original: Option<Original>,
    pub(crate) info: ThreadInfo,
    pub(crate) receipt: ObjectRef,
    pub(crate) content: ObjectRef,
    // Comparison count only. The receipt also counts masked roots.
    pub(crate) masked: usize,
}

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
                    || grants.len() != records.iter().map(|r| r.assets.len()).sum::<usize>()
                {
                    return Err(Error::Invalid);
                }
                bytes(&("media-v1", records, self))?
            }
        }))
    }
}

pub(crate) fn pair_matches(tip: &Snapshot, other: &Snapshot, want: Publication) -> bool {
    tip.skipped == 0
        && other.publication == Some(want)
        && other.skipped == 0
        && other.project.archived == tip.project.archived
        && other.project.roots == tip.project.roots
        && other.members.len() == tip.members.len()
        && other
            .members
            .iter()
            .zip(&tip.members)
            .all(|(a, b)| a.thread == b.thread && a.business == b.business)
}
