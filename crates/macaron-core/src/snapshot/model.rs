//! A publication carries a caller-owned proof. Membership never grants access.
use crate::{
    identity::Source as Origin,
    objects::ObjectRef,
    session::{ThreadInfo, TurnInfo},
};
use serde::{Deserialize, Serialize};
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
    pub fn business(&self) -> (Option<&str>, Option<&str>, Option<bool>) {
        (self.name.as_deref(), self.title.as_deref(), self.archived)
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Publication {
    Mask,
    Original,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "P: Deserialize<'de>"))]
pub struct Snapshot<P> {
    // Independent of restoration eligibility. A clean default-mask capture
    // and a deliberate original publication can contain identical records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publication: Option<Publication>,
    pub created_at_ms: Option<i64>,
    pub dataset: String,
    pub origin: Origin,
    pub sync_id: String,
    pub native_project: String,
    pub snapshot: String,
    pub project: ProjectInfo,
    #[serde(deserialize_with = "read_members")]
    members: Vec<Member<P>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sides: Vec<Side<P>>,
    pub skipped: usize,
}

/// A side is never a native candidate. Its receipt remains bound to the source revision.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "P: Deserialize<'de>"))]
pub struct Side<P> {
    pub main: String,
    pub logical: String,
    pub version: crate::objects::VersionRef,
    pub project: ProjectInfo,
    pub member: Member<P>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "P: Deserialize<'de>"))]
pub struct Member<P> {
    // Source time is descriptive only. Keep it outside both comparison inputs.
    pub updated_at: Option<i64>,
    pub thread: String,
    pub business: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<P>,
    pub info: ThreadInfo,
    pub receipt: ObjectRef,
    pub content: ObjectRef,
    // Comparison count only. The receipt also counts masked roots.
    pub masked: usize,
}

impl<P> Member<P> {
    pub(crate) fn matches_business(&self, thread: &str, digest: &[u8; 32]) -> bool {
        self.thread == thread && &self.business == digest
    }
    pub fn reusable_as(&self, other: &Self) -> bool
    where
        P: PartialEq,
    {
        self.matches_business(&other.thread, &other.business)
            && self.original == other.original
            && self.info == other.info
            && self.content == other.content
            && self.masked == other.masked
    }
}
fn ordered<P>(members: &[Member<P>]) -> bool {
    members.first().is_none_or(|m| !m.thread.is_empty())
        && members.is_sorted_by(|a, b| a.thread < b.thread)
}
fn read_members<'de, P: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<Member<P>>, D::Error> {
    let members = Vec::deserialize(d)?;
    ordered(&members)
        .then_some(members)
        .ok_or_else(|| serde::de::Error::custom("invalid snapshot member order"))
}
impl<P> Snapshot<P> {
    pub fn publish(
        (dataset, origin): (&str, Origin),
        (sync_id, native_project, project): (&str, &str, ProjectInfo),
        snapshot: String,
        created_at_ms: Option<i64>,
        publication: Publication,
        mut members: Vec<Member<P>>,
        skipped: usize,
    ) -> Option<Self> {
        members.sort_by(|a, b| a.thread.cmp(&b.thread));
        let s = Self {
            publication: Some(publication),
            created_at_ms,
            dataset: dataset.into(),
            origin,
            sync_id: sync_id.into(),
            native_project: native_project.into(),
            snapshot,
            project,
            members,
            sides: vec![],
            skipped,
        };
        ordered(&s.members).then_some(s)
    }
    pub fn matches(
        &self,
        v: &crate::objects::VersionRef,
        dataset: &str,
        device: uuid::Uuid,
        sync: &str,
        native: &str,
    ) -> bool {
        let mut seen = std::collections::HashSet::new();
        v.belongs_to(dataset, device)
            && self.sides.iter().all(|side| {
                seen.insert((
                    &side.version.device,
                    &side.version.snapshot,
                    &side.member.thread,
                )) && self.publication == Some(Publication::Original)
                    && self.member(&side.main).is_some()
                    && !side.logical.is_empty()
                    && side.version.dataset == self.dataset
                    && side.version.device != v.device
                    && side.member.original.is_some()
            })
            && self.dataset == dataset
            && self.origin.id() == device
            && self.snapshot == v.snapshot
            && self.sync_id == sync
            && self.native_project == native
            && (!self.members.is_empty() || self.publication.is_some())
    }
    pub fn members(&self) -> &[Member<P>] {
        &self.members
    }
    pub fn into_members(self) -> Vec<Member<P>> {
        self.members
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.members
            .binary_search_by(|m| m.thread.as_str().cmp(id))
            .ok()
    }
    pub fn focused(&self, id: Option<&str>) -> &[Member<P>] {
        match id {
            None => self.members(),
            Some(id) => self.member(id).map_or(&[], std::slice::from_ref),
        }
    }
    pub fn select(&mut self, id: &str) -> Option<()> {
        let index = self.position(id)?;
        self.members.swap(0, index);
        self.members.truncate(1);
        Some(())
    }
    pub fn member(&self, id: &str) -> Option<&Member<P>> {
        self.members.get(self.position(id)?)
    }
    pub fn turns(&self, id: &str) -> Option<&[TurnInfo]> {
        self.member(id)?.info.turns.as_deref()
    }
    // An unobserved member must be carried. A known change of owner is a move.
    pub fn departures(
        &self,
        owners: &std::collections::BTreeMap<String, String>,
    ) -> (Vec<Member<P>>, bool)
    where
        P: Clone,
    {
        let mut carry = Vec::new();
        let mut moved = false;
        for m in &self.members {
            match owners.get(&m.thread) {
                None => carry.push(m.clone()),
                Some(id) => moved |= id != &self.sync_id,
            }
        }
        (carry, moved)
    }
    pub fn missing(
        &self,
        present: impl Fn(&str) -> bool,
    ) -> Option<std::collections::BTreeSet<String>> {
        self.syncable_project().then(|| {
            self.members
                .iter()
                .filter(|m| !present(&m.thread))
                .map(|m| m.thread.clone())
                .collect()
        })
    }
    pub fn syncable_project(&self) -> bool {
        self.skipped == 0 && self.project.archived != Some(true)
    }
    pub fn companion<E>(
        &self,
        want: Publication,
        load: impl FnOnce() -> Result<Self, E>,
    ) -> Result<Option<Self>, E> {
        if self.skipped != 0 || self.publication.is_none() || self.publication == Some(want) {
            return Ok(None);
        }
        let other = load()?;
        Ok((other.publication == Some(want)
            && other.skipped == 0
            && other.project.archived == self.project.archived
            && other.project.roots == self.project.roots
            && other.members.len() == self.members.len()
            && other
                .members
                .iter()
                .zip(&self.members)
                .all(|(a, b)| a.matches_business(&b.thread, &b.business)))
        .then_some(other))
    }
}
