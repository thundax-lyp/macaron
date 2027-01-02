//! Synthetic full snapshots, format 1. The caller supplies a trusted external
//! reference. Integrity alone grants neither source trust nor native eligibility.
use crate::storage::{Error, Key, ObjectStore};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

pub fn encode(value: &impl Serialize) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(value)
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    serde_json::from_slice(bytes)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectRef {
    pub length: u64,
    pub sha256: [u8; 32],
}

impl ObjectRef {
    pub fn seal(bytes: &[u8]) -> Self {
        Self {
            length: bytes.len() as u64,
            sha256: Sha256::digest(bytes).into(),
        }
    }

    pub fn verify(&self, bytes: &[u8]) -> Result<(), Problem> {
        if bytes.len() as u64 != self.length {
            return Err(Problem::Length);
        }
        if Self::seal(bytes).sha256 != self.sha256 {
            return Err(Problem::Digest);
        }
        Ok(())
    }

    pub fn key(&self) -> Key {
        Key::Named(format!(
            "sha256:{}",
            self.sha256.map(|b| format!("{b:02x}")).concat()
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionRef {
    pub dataset: String,
    pub device: String,
    pub snapshot: String,
    pub manifest: ObjectRef,
}
impl VersionRef {
    pub fn belongs_to(&self, dataset: &str, device: uuid::Uuid) -> bool {
        self.dataset == dataset && self.device == device.to_string() && !device.is_nil()
    }
    pub fn same_branch(&self, other: &Self) -> bool {
        self.device == other.device && self.dataset == other.dataset
    }
    pub fn suffix<'a>(&self, versions: &'a [Self]) -> Option<&'a [Self]> {
        Some(&versions[self.position(versions)?..])
    }
    /// Inclusive, ordered endpoints in one publication branch.
    pub fn span<'a>(&self, end: &Self, versions: &'a [Self]) -> Option<&'a [Self]> {
        self.same_branch(end).then_some(())?;
        let suffix = self.suffix(versions)?;
        Some(&suffix[..=end.position(suffix)?])
    }
    /// From a confirmed member, permit a single exit and no re-entry.
    /// An empty suffix means the member stayed. Missing evidence fails closed.
    pub fn after_departure<'a>(
        &self,
        versions: &'a [Self],
        mut present: impl FnMut(&Self) -> Option<bool>,
    ) -> Option<&'a [Self]> {
        let history = self.suffix(versions)?;
        let mut exit = history.len();
        for (i, v) in history.iter().enumerate() {
            if !present(v)? {
                exit = exit.min(i)
            } else if i >= exit {
                return None;
            }
        }
        (exit != 0).then_some(&history[exit..])
    }
    /// A snapshot name alone cannot establish order across devices or manifests.
    pub fn position(&self, versions: &[Self]) -> Option<usize> {
        versions.iter().position(|v| v == self)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: u32,
    pub dataset: String,
    pub device: String,
    pub snapshot: String,
    pub projects: Vec<ProjectRef>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectRef {
    pub sync_id: String,
    pub manifest: ObjectRef,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectManifest {
    pub sync_id: String,
    pub name: String,
    pub roots: Vec<String>,
    pub updated_at: String,
    pub archived: bool,
    pub members: Vec<ThreadVersion>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadVersion {
    pub thread: String,
    pub revision: String,
    pub history: ObjectRef,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryIndex {
    pub thread: String,
    pub revision: String,
    pub source_snapshot: String,
    pub records: u64,
    pub segments: Vec<SegmentRef>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentRef {
    pub segment: ObjectRef,
    pub messages: ObjectRef,
}

/// Contiguous zero-based records. Assets belong to the containing record.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub thread: String,
    pub first: u64,
    pub records: Vec<Record>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub event: serde_json::Value,
    pub assets: Vec<AssetRef>,
}
impl Record {
    pub fn has_assets(records: &[Self]) -> bool {
        records.iter().any(|r| !r.assets.is_empty())
    }
    /// Bind one grant per asset in record order, including records with no assets.
    pub fn with_grants<'a, G>(
        records: &'a [Self],
        grants: &'a [G],
    ) -> Option<impl Iterator<Item = (&'a Self, &'a [G])>> {
        if grants.len() != records.iter().map(|r| r.assets.len()).sum::<usize>() {
            return None;
        }
        Some(records.iter().scan(grants, |rest, record| {
            Some((record, rest.split_off(..record.assets.len())?))
        }))
    }

    /// Only the caller's verified native thread may be projected onto another identity.
    pub fn retarget(event: &mut serde_json::Value, from: &str, to: Option<&str>) -> Option<()> {
        if let Some(id) = event.get_mut("threadId") {
            if *id != from {
                return None;
            }
            *id = to.into();
        }
        Some(())
    }
    pub fn business_item(&self) -> Option<serde_json::Value> {
        let mut item = self.event.get("item")?.clone();
        item.as_object_mut()?.remove("id");
        Some(item)
    }
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetRef {
    pub location: String,
    pub blob: ObjectRef,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    IncompleteProjection,
    Storage(Error),
    Length,
    Digest,
    Encoding,
    Structure,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Object {
    Manifest,
    Project,
    Receipt,
    History,
    Segment(usize),
    Asset { record: u64, slot: usize },
    Messages(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Issue {
    pub project: Option<String>,
    pub thread: Option<String>,
    pub revision: Option<String>,
    pub object: Object,
    pub expected: ObjectRef,
    pub problem: Problem,
}

#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub struct Report {
    pub version: VersionRef,
    pub issues: Vec<Issue>,
}

impl Report {
    pub fn references_intact(&self) -> bool {
        self.issues
            .iter()
            .all(|i| matches!(i.object, Object::Messages(_)))
    }
}

pub fn read(store: &dyn ObjectStore, expected: &ObjectRef) -> Result<Vec<u8>, Problem> {
    let bytes = store.get(&expected.key()).map_err(Problem::Storage)?;
    expected.verify(&bytes)?;
    Ok(bytes)
}

struct Scope<'a> {
    store: &'a dyn ObjectStore,
    project: Option<&'a str>,
    member: Option<&'a ThreadVersion>,
}

impl Scope<'_> {
    fn issue(&self, object: Object, expected: &ObjectRef, problem: Problem) -> Issue {
        Issue {
            project: self.project.map(str::to_owned),
            thread: self.member.map(|m| m.thread.clone()),
            revision: self.member.map(|m| m.revision.clone()),
            object,
            expected: expected.clone(),
            problem,
        }
    }

    fn load<T: DeserializeOwned>(
        &self,
        issues: &mut Vec<Issue>,
        object: Object,
        expected: &ObjectRef,
        valid: impl FnOnce(&T) -> bool,
    ) -> Option<T> {
        let result = read(self.store, expected)
            .and_then(|bytes| decode(&bytes).map_err(|_| Problem::Encoding))
            .and_then(|value| valid(&value).then_some(value).ok_or(Problem::Structure));
        match result {
            Ok(value) => Some(value),
            Err(problem) => {
                issues.push(self.issue(object, expected, problem));
                None
            }
        }
    }

    fn check_bytes(&self, issues: &mut Vec<Issue>, object: Object, expected: &ObjectRef) {
        if let Err(problem) = read(self.store, expected) {
            issues.push(self.issue(object, expected, problem));
        }
    }

    fn segments(&self, issues: &mut Vec<Issue>, history: HistoryIndex, index: &ObjectRef) {
        let mut cursor = Some(0);
        for (i, entry) in history.segments.iter().enumerate() {
            self.check_bytes(issues, Object::Messages(i), &entry.messages);
            let Some(segment) =
                self.load(issues, Object::Segment(i), &entry.segment, |s: &Segment| {
                    s.thread == history.thread
                        && !s.records.is_empty()
                        && s.first
                            .checked_add(s.records.len() as u64)
                            .is_some_and(|end| end <= history.records)
                })
            else {
                cursor = None;
                continue;
            };
            if cursor.is_some_and(|next| next != segment.first) {
                issues.push(self.issue(Object::Segment(i), &entry.segment, Problem::Structure));
            }
            cursor = Some(segment.first + segment.records.len() as u64);
            for (offset, item) in segment.records.iter().enumerate() {
                let record = segment.first + offset as u64;
                for (slot, asset) in item.assets.iter().enumerate() {
                    let object = Object::Asset { record, slot };
                    if asset.location.trim().is_empty() {
                        issues.push(self.issue(object, &asset.blob, Problem::Structure));
                    } else {
                        self.check_bytes(issues, object, &asset.blob);
                    }
                }
            }
        }
        if cursor.is_some_and(|end| end != history.records) {
            issues.push(self.issue(Object::History, index, Problem::Structure));
        }
    }
}

/// Walk verified parents only. A missing branch never hides independent issues.
pub fn validate(store: &dyn ObjectStore, version: &VersionRef) -> Report {
    let mut report = Report {
        version: version.clone(),
        issues: vec![],
    };
    let issues = &mut report.issues;
    let root = Scope {
        store,
        project: None,
        member: None,
    };
    let Some(manifest) = root.load(
        issues,
        Object::Manifest,
        &version.manifest,
        |m: &Manifest| {
            m.format == 1
                && !m.projects.is_empty()
                && !m.dataset.trim().is_empty()
                && m.dataset == version.dataset
                && !m.device.trim().is_empty()
                && m.device == version.device
                && !m.snapshot.trim().is_empty()
                && m.snapshot == version.snapshot
        },
    ) else {
        return report;
    };
    let mut projects = HashSet::new();
    let mut threads = HashSet::new();
    for entry in &manifest.projects {
        let project = Scope {
            project: Some(&entry.sync_id),
            ..root
        };
        let Some(data) = project.load(
            issues,
            Object::Project,
            &entry.manifest,
            |p: &ProjectManifest| {
                !p.sync_id.trim().is_empty()
                    && p.sync_id == entry.sync_id
                    && projects.insert(&entry.sync_id)
            },
        ) else {
            continue;
        };
        for member in &data.members {
            let scope = Scope {
                member: Some(member),
                ..project
            };
            if member.thread.trim().is_empty()
                || member.revision.trim().is_empty()
                || !threads.insert(member.thread.clone())
            {
                issues.push(scope.issue(Object::Project, &entry.manifest, Problem::Structure));
                continue;
            }
            if let Some(history) = scope.load(
                issues,
                Object::History,
                &member.history,
                |h: &HistoryIndex| {
                    h.thread == member.thread
                        && h.revision == member.revision
                        && !h.source_snapshot.trim().is_empty()
                },
            ) {
                scope.segments(issues, history, &member.history);
            }
        }
    }
    report
}
