use super::*;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Catalog {
    pub(super) format: u32,
    pub(super) sync_id: String,
    pub(super) native_project: String,
    pub(super) versions: Vec<VersionRef>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    // Independent of restoration eligibility. A clean default-mask capture
    // and a deliberate original publication can contain identical records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) publication: Option<Publication>,
    pub(super) created_at_ms: Option<i64>,
    pub(super) dataset: String,
    pub(super) origin: Origin,
    pub(super) sync_id: String,
    pub(super) native_project: String,
    pub(super) snapshot: String,
    pub(super) project: ProjectInfo,
    pub(super) members: Vec<Member>,
    pub(super) skipped: usize,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Member {
    // Source time is descriptive only. Keep it outside both comparison inputs.
    pub(super) updated_at: Option<i64>,
    pub(super) thread: String,
    pub(super) business: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) original: Option<Original>,
    pub(super) info: ThreadInfo,
    pub(super) receipt: ObjectRef,
    pub(super) content: ObjectRef,
    // Comparison count only. The receipt also counts masked roots.
    pub(super) masked: usize,
}

// Set only after the staged representation independently reopens with
// exactly the same records, turn metadata, roots and native cwd.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Original {
    #[serde(default, skip_serializing_if = "MediaIndex::absent")]
    pub(super) media: MediaIndex,
    pub(super) cwd: String,
    pub(super) records: ObjectRef,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub(super) enum MediaIndex {
    #[default]
    #[serde(skip)]
    Absent,
    V1(Vec<media_a::ArchivedGrant>),
}
impl Original {
    pub(super) fn verified_media(&self, records: &[crate::objects::Record]) -> Option<&MediaIndex> {
        (self.records == self.media.seal(records).ok()?).then_some(&self.media)
    }
}
impl MediaIndex {
    pub(super) fn absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
    // Bind the index to the proof. Removing it cannot turn a V1 proof into
    // an unindexed pre-upgrade record even if the outer catalog is rebuilt.
    pub(super) fn seal(&self, records: &[crate::objects::Record]) -> Result<ObjectRef> {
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

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProjectInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub roots: Option<Vec<String>>,
    pub archived: Option<bool>,
}

impl ProjectInfo {
    // Roots describe the captured binding, not the project version.
    pub(super) fn business(&self) -> (Option<&str>, Option<&str>, Option<bool>) {
        (self.name.as_deref(), self.title.as_deref(), self.archived)
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ThreadInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub archived: Option<bool>,
    /// Native order, including empty pages. Older snapshots lack this information.
    pub turns: Option<Vec<TurnInfo>>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TurnInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited: Option<OriginTurn>,
    pub id: String,
    pub status: String,
    pub started_at: Option<TurnTime>,
    pub completed_at: Option<TurnTime>,
    pub duration_ms: Option<i64>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(untagged)]
pub enum TurnTime {
    Integer(i64),
    Text(String),
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginTurn {
    pub(super) dataset: String,
    pub(super) device: String,
    pub(super) snapshot: String,
    pub(super) thread: String,
    pub(super) turn: String,
}
