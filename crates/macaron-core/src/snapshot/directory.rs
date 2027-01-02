//! Version order and coverage of a single device branch.
use super::model::Publication;
use crate::objects::VersionRef;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub format: u32,
    pub sync_id: String,
    pub native_project: String,
    pub versions: Vec<VersionRef>,
}

pub type PendingMoves = std::collections::BTreeMap<String, std::collections::BTreeSet<String>>;
pub const DEFAULT: &str = "default";

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Directory {
    #[serde(skip)]
    pub owners: std::collections::BTreeMap<String, String>,
    #[serde(skip)]
    pub unknown_owner: bool,
    pub projects: Vec<Catalog>,
    pub source_tag: Option<[u8; 32]>,
    // Failed first attempts are never published versions. Retain only keyed
    // thread identifiers and the source projects still needed for move checks.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub pending_moves: PendingMoves,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_snapshot: Option<Uuid>,
    // Journal representatives. A legacy generation changed one project.
    pub receipts: Vec<VersionRef>,
    pub batches: Vec<Batch>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    pub id: String,
    pub selection: Vec<String>,
    pub dynamic: bool,
    pub action: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub move_sync: bool,
    pub changed: Vec<VersionRef>,
    pub covered: std::collections::BTreeMap<String, String>,
    pub partial: bool,
    // Preserve legacy receipt digests. Old partial batches lack an exact count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<usize>,
}

impl Batch {
    // Coverage may reuse an earlier publication. A move needs an actual change.
    pub fn published(&self, project: &str) -> Option<&VersionRef> {
        let id = self.covered.get(project)?;
        self.changed.iter().find(|v| &v.snapshot == id)
    }
}
impl Directory {
    /// Preview can isolate a project. Writes require a settled device branch.
    pub fn pending_move_for(&self, project: &str) -> bool {
        self.pending_moves.values().any(|old| old.contains(project))
    }
    pub fn moves_settled(&self) -> bool {
        self.pending_moves.is_empty()
    }

    pub fn project(&self, id: &str) -> Option<&Catalog> {
        self.projects.iter().find(|c| c.sync_id == id)
    }
    // Resolve a device-local batch once, before consuming its project catalogs.
    pub fn select(
        self,
        requested: Option<&str>,
    ) -> impl Iterator<Item = (Catalog, usize, bool)> + '_ {
        let batch = requested.and_then(|id| self.batches.into_iter().find(|b| b.id == id));
        self.projects.into_iter().filter_map(move |c| {
            let index = match requested {
                None => c.versions.len().checked_sub(1)?,
                Some(id) => {
                    let name = match &batch {
                        Some(b) => b.covered.get(&c.sync_id)?,
                        None => id,
                    };
                    c.versions.iter().position(|v| v.snapshot == name)?
                }
            };
            Some((c, index, batch.as_ref().is_some_and(|b| b.partial)))
        })
    }
    pub fn publishing(&self, v: &VersionRef) -> Option<&Batch> {
        self.batches.iter().find(|b| b.changed.contains(v))
    }
    pub fn arrival(
        &self,
        exit: &VersionRef,
        project: &str,
    ) -> Option<(&Batch, &Catalog, &[VersionRef])> {
        let to = self.project(project)?;
        let batch = self.publishing(exit)?;
        let entry = batch.published(&to.sync_id)?;
        (entry != exit && entry.same_branch(exit)).then_some(())?;
        Some((batch, to, entry.suffix(&to.versions)?))
    }
    // Return only the adjacent representations that require content verification.
    pub fn history(
        &self,
        dataset: &str,
        device: Uuid,
        generation: u64,
    ) -> Option<Vec<(&Catalog, Publication, &VersionRef, &VersionRef)>> {
        let first = self.projects.first()?;
        if generation == 0
            || self.receipts.len() as u64 != generation
            || self.source_tag.is_some() == self.batches.is_empty()
            || (self.batches.is_empty() && self.projects.len() != 1)
            || self.retry_snapshot.is_some_and(|id| {
                self.batches.is_empty()
                    || first
                        .versions
                        .first()
                        .is_none_or(|v| v.snapshot != id.to_string())
            })
        {
            return None;
        }
        let (legacy, receipts) = self
            .receipts
            .split_at(self.receipts.len().checked_sub(self.batches.len())?);
        first.versions.starts_with(legacy).then_some(())?;
        let mut heads = HashMap::new();
        let mut natives = HashSet::new();
        let mut ids = HashMap::new();
        for c in &self.projects {
            if c.versions.is_empty()
                || !natives.insert(&c.native_project)
                || heads.insert(&c.sync_id, (c, 0usize)).is_some()
            {
                return None;
            }
            for (i, v) in c.versions.iter().enumerate() {
                if !v.belongs_to(dataset, device)
                    || Uuid::parse_str(&v.snapshot).is_err()
                    || ids.insert(&v.snapshot, (c, i)).is_some()
                {
                    return None;
                }
            }
        }
        // A fixed selector names either one batch or one project snapshot.
        // Legacy receipts already name their project snapshot.
        let mut batch_ids = HashSet::new();
        for b in &self.batches {
            if ids.contains_key(&b.id) || !batch_ids.insert(&b.id) {
                return None;
            }
        }
        heads.get_mut(&first.sync_id)?.1 = legacy.len();
        for v in legacy {
            ids.remove(&v.snapshot)?;
        }
        let mut pairs = Vec::new();
        for (b, receipt) in self.batches.iter().zip(receipts) {
            if b.skipped.is_some_and(|n| !b.partial || n == 0)
                || b.id != receipt.snapshot
                || !receipt.belongs_to(dataset, device)
                || b.changed.is_empty()
            {
                return None;
            }
            for v in &b.changed {
                let (c, i) = ids.remove(&v.snapshot)?;
                let (_, next) = heads.get_mut(&c.sync_id)?;
                // Unique IDs and a single covered ID per project exclude a second advance.
                if *next != i
                    || c.versions[i] != *v
                    || b.covered.get(&c.sync_id) != Some(&v.snapshot)
                {
                    return None;
                }
                *next += 1;
            }
            for (id, snapshot) in &b.covered {
                b.selection.contains(id).then_some(())?;
                let &(c, n) = heads.get(id)?;
                let (tip, prior) = c.versions[..n].split_last()?;
                if tip.snapshot != *snapshot {
                    let other = prior.last()?;
                    (other.snapshot == *snapshot).then_some(())?;
                    let want = match b.action.as_str() {
                        "original" => Publication::Original,
                        "mask" => Publication::Mask,
                        _ => return None,
                    };
                    pairs.push((c, want, tip, other));
                }
            }
        }
        ids.is_empty().then_some(pairs)
    }
}
