//! One device CAS, one journal entry per batch. Project catalogs remain
//! prefix-compatible with v1 completion proofs, including after migration.
use super::*;
use crate::storage::Reference;

pub(crate) type PendingMoves =
    std::collections::BTreeMap<String, std::collections::BTreeSet<String>>;
pub(crate) const DEFAULT: &str = "default";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Directory {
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
pub(crate) struct Batch {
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

impl Catalog {
    pub(crate) fn scope<'a>(&'a self, dataset: &'a str, device: Uuid) -> Scope<'a> {
        Scope {
            dataset,
            device,
            sync_id: &self.sync_id,
            native_project: &self.native_project,
            threads: &[],
        }
    }
}

pub(crate) fn read(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
) -> Result<Directory> {
    checked_directory(store, dataset, device, head, false, |_| {})
}

/// Preview only: keep validating the sealed directory, batches, IDs and
/// unique known owners. The plan will report unreadable selected snapshots
/// separately and withhold any additions that need unknown prior ownership.
pub(crate) fn preview(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
) -> Result<Directory> {
    checked_directory(store, dataset, device, head, true, |_| {})
}
pub(crate) type CheckedProject = (Catalog, Option<Snapshot>);
// Verify never grants reads or builds an ownership map for writes. Check
// every readable owner, and require a valid tip for the selected project.
// A missing tip in another project must not shift the catalog/tip pairing.
pub(crate) fn verification_project(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
    id: &str,
) -> Result<Vec<CheckedProject>> {
    let mut tips = std::collections::BTreeMap::new();
    // A missing or unsealed directory supplies no candidate. Once sealed,
    // never suppress a conflicting ID, invalid batch or missing target tip.
    let raw = match directory_bytes(store, head) {
        Ok(raw) => raw,
        Err(Error::Storage(Storage::Missing) | Error::Invalid) => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let d = check_bytes(store, dataset, device, head, &raw, Check::Verify(id), |s| {
        tips.insert(s.sync_id.clone(), s);
    })?;
    d.projects
        .into_iter()
        .filter(|c| c.versions.iter().any(|v| v.snapshot == id))
        .map(|c| {
            let tip = tips.remove(&c.sync_id).ok_or(Error::Invalid)?;
            Ok((c, Some(tip)))
        })
        .collect()
}

pub(crate) fn read_projects(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
) -> Result<Vec<CheckedProject>> {
    let mut tips = Vec::new();
    let d = checked_directory(store, dataset, device, head, false, |s| tips.push(s))?;
    let mut tips = tips.into_iter();
    Ok(d.projects.into_iter().map(|c| (c, tips.next())).collect())
}
pub(crate) struct Prior {
    pub head: Reference,
    pub directory: Directory,
    pub tips: std::collections::BTreeMap<String, Snapshot>,
}
pub(crate) fn read_prior(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
) -> Result<Prior> {
    let mut tips = std::collections::BTreeMap::new();
    let directory = checked_directory(store, dataset, device, head, false, |s| {
        tips.insert(s.snapshot.clone(), s);
    })?;
    Ok(Prior {
        head: head.clone(),
        directory,
        tips,
    })
}
fn directory_bytes(store: &dyn ObjectStore, head: &Reference) -> Result<Vec<u8>> {
    let raw = store.get(&head.object)?;
    if ObjectRef::seal(&raw).key() != head.object {
        return Err(Error::Invalid);
    }
    Ok(raw)
}

fn checked_directory(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
    preview: bool,
    verified: impl FnMut(Snapshot),
) -> Result<Directory> {
    check_bytes(
        store,
        dataset,
        device,
        head,
        &directory_bytes(store, head)?,
        if preview {
            Check::Preview
        } else {
            Check::Strict
        },
        verified,
    )
}

enum Check<'a> {
    Strict,
    Preview,
    Verify(&'a str),
}

fn check_bytes(
    store: &dyn ObjectStore,
    dataset: &str,
    device: Uuid,
    head: &Reference,
    raw: &[u8],
    check: Check<'_>,
    mut verified: impl FnMut(Snapshot),
) -> Result<Directory> {
    let preview = !matches!(check, Check::Strict);
    if head.version == 0 {
        return Err(Error::Invalid);
    }
    let mut d = if let Ok(c) = decode::<Catalog>(raw) {
        Directory {
            owners: Default::default(),
            unknown_owner: false,
            receipts: c.versions.clone(),
            source_tag: None,
            pending_moves: Default::default(),
            retry_snapshot: None,
            projects: vec![c],
            batches: vec![],
        }
    } else {
        decode::<Directory>(raw).map_err(|_| Error::Invalid)?
    };
    if d.source_tag.is_some() == d.batches.is_empty()
        || d.projects.is_empty()
        || d.retry_snapshot.is_some_and(|id| {
            d.batches.is_empty()
                || d.projects[0]
                    .versions
                    .first()
                    .is_none_or(|v| v.snapshot != id.to_string())
        })
        || (d.batches.is_empty() && d.projects.len() != 1)
    {
        return Err(Error::Invalid);
    }
    let mut projects = HashSet::new();
    let mut natives = HashSet::new();
    let mut ids = std::collections::HashMap::new();

    for c in &d.projects {
        if c.format != FORMAT
            || !clean(&c.sync_id)
            || !clean(&c.native_project)
            || (c.sync_id == DEFAULT) != (c.native_project == crate::capture::UNASSIGNED)
            || !projects.insert(&c.sync_id)
            || !natives.insert(&c.native_project)
        {
            return Err(Error::Invalid);
        }
        for v in &c.versions {
            if v.dataset != dataset
                || v.device != device.to_string()
                || Uuid::parse_str(&v.snapshot).is_err()
                || ids.insert(&v.snapshot, v).is_some()
            {
                return Err(Error::Invalid);
            }
        }
        if preview || !d.batches.is_empty() {
            let latest = c.versions.last().ok_or(Error::Invalid)?;
            let snapshot = match load(store, &c.scope(dataset, device), latest) {
                Err(_) if preview => {
                    d.unknown_owner = true;
                    continue;
                }
                result => result?,
            };
            if snapshot.members.iter().any(|m| {
                d.owners
                    .insert(m.thread.clone(), c.sync_id.clone())
                    .is_some()
            }) {
                return Err(Error::Invalid);
            }
            verified(snapshot);
        }
    }
    if d.receipts.len() as u64 != head.version || d.batches.len() > d.receipts.len() {
        return Err(Error::Invalid);
    }
    let (legacy, batches) = d.receipts.split_at(d.receipts.len() - d.batches.len());
    if !d.projects[0].versions.starts_with(legacy) {
        return Err(Error::Invalid);
    }
    let mut heads = std::collections::HashMap::new();
    if !legacy.is_empty() {
        heads.insert(d.projects[0].sync_id.as_str(), legacy.len());
    }
    for v in legacy {
        if ids.remove(&v.snapshot) != Some(v) {
            return Err(Error::Invalid);
        }
    }
    for (b, v) in d.batches.iter().zip(batches) {
        let mut advanced = HashSet::new();
        for changed in &b.changed {
            let c = d
                .projects
                .iter()
                .find(|c| {
                    c.versions.get(*heads.get(c.sync_id.as_str()).unwrap_or(&0)) == Some(changed)
                })
                .ok_or(Error::Invalid)?;
            if !advanced.insert(&c.sync_id) || b.covered.get(&c.sync_id) != Some(&changed.snapshot)
            {
                return Err(Error::Invalid);
            }
            *heads.entry(c.sync_id.as_str()).or_default() += 1;
        }
        for (id, snapshot) in &b.covered {
            let n = heads.get(id.as_str()).ok_or(Error::Invalid)?;
            let c = d
                .projects
                .iter()
                .find(|c| c.sync_id == *id)
                .ok_or(Error::Invalid)?;
            if !b.selection.contains(id) {
                return Err(Error::Invalid);
            }
            if c.versions[n - 1].snapshot != *snapshot {
                // An unchanged project may pin the adjacent representation of
                // this exact business revision, never an older revision.
                let want = match b.action.as_str() {
                    "original" => Publication::Original,
                    "mask" => Publication::Mask,
                    _ => return Err(Error::Invalid),
                };
                if *n < 2 || c.versions[n - 2].snapshot != *snapshot {
                    return Err(Error::Invalid);
                }
                // The directory must prove adjacency even when neither
                // representation supplies content for the selected snapshot.
                if matches!(check,Check::Verify(target) if target != snapshot && target != c.versions[n-1].snapshot)
                {
                    continue;
                }
                let scope = c.scope(dataset, device);
                let tip = load(store, &scope, &c.versions[n - 1])?;
                let other = load(store, &scope, &c.versions[n - 2])?;
                if tip.publication.is_none()
                    || tip.publication == Some(want)
                    || !pair_matches(&tip, &other, want)
                {
                    return Err(Error::Invalid);
                }
            }
        }
        // Every embedded receipt and its position remain mandatory. Only
        // the publishing batch supplies an external proof for this version.
        let require_object = match check {
            Check::Verify(id) => b.changed.iter().any(|v| v.snapshot == id),
            _ => true,
        };
        if b.skipped.is_some_and(|n| !b.partial || n == 0)
            || b.id != v.snapshot
            || b.changed.is_empty()
            || ObjectRef::seal(&bytes(b)?) != v.manifest
            || (require_object && store.get(&v.manifest.key())? != bytes(b)?)
            || v.dataset != dataset
            || v.device != device.to_string()
            || b.changed.iter().any(|p| ids.remove(&p.snapshot) != Some(p))
        {
            return Err(Error::Invalid);
        }
    }
    if !ids.is_empty() {
        return Err(Error::Invalid);
    }
    Ok(d)
}

#[test]
fn legacy_partial_receipt_preserves_manifest_bytes() {
    let raw = br#"{"id":"old","selection":["default"],"dynamic":true,"action":"mask","changed":[],"covered":{},"partial":true}"#;
    let batch: Batch = decode(raw).unwrap();
    assert!(batch.partial && batch.skipped.is_none());
    assert_eq!(bytes(&batch).unwrap(), raw);
}
