//! One device CAS, one journal entry per batch. Project catalogs remain
//! prefix-compatible with v1 completion proofs, including after migration.
use super::*;
use crate::storage::Reference;

pub(crate) use macaron_core::snapshot::directory::{Batch, Directory, PendingMoves, DEFAULT};
impl Scope<'_> {
    pub(crate) fn project<'a>(catalog: &'a Catalog, dataset: &'a str, device: Uuid) -> Scope<'a> {
        Scope {
            dataset,
            device,
            sync_id: &catalog.sync_id,
            native_project: &catalog.native_project,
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
    checked_directory(store, dataset, device, head, Check::Strict, |_| {})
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
    checked_directory(store, dataset, device, head, Check::Preview, |_| {})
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
    let d = checked_directory(store, dataset, device, head, Check::Strict, |s| {
        tips.push(s)
    })?;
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
    let directory = checked_directory(store, dataset, device, head, Check::Strict, |s| {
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
    check: Check<'_>,
    verified: impl FnMut(Snapshot),
) -> Result<Directory> {
    check_bytes(
        store,
        dataset,
        device,
        head,
        &directory_bytes(store, head)?,
        check,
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
    let mut d = if let Ok(c) = decode::<Catalog>(raw) {
        Directory {
            receipts: c.versions.clone(),
            projects: vec![c],
            ..Directory::default()
        }
    } else {
        decode::<Directory>(raw).map_err(|_| Error::Invalid)?
    };
    let mut owners = std::collections::BTreeMap::new();
    let mut unknown = false;
    let pairs = d
        .history(dataset, device, head.version)
        .ok_or(Error::Invalid)?;
    for c in &d.projects {
        if c.format != FORMAT
            || !clean(&c.sync_id)
            || !clean(&c.native_project)
            || (c.sync_id == DEFAULT) != (c.native_project == crate::capture::UNASSIGNED)
        {
            return Err(Error::Invalid);
        }
        if preview || !d.batches.is_empty() {
            let latest = c.versions.last().ok_or(Error::Invalid)?;
            let snapshot = match load(store, &Scope::project(c, dataset, device), latest) {
                Err(_) if preview => {
                    unknown = true;
                    continue;
                }
                result => result?,
            };
            if snapshot
                .members()
                .iter()
                .any(|m| owners.insert(m.thread.clone(), c.sync_id.clone()).is_some())
            {
                return Err(Error::Invalid);
            }
            verified(snapshot);
        }
    }
    // Verify checks adjacency and the actual publishing receipt without opening a reused rendition.
    if !matches!(check, Check::Verify(_)) {
        for (c, want, tip, other) in pairs {
            let scope = Scope::project(c, dataset, device);
            let tip = load(store, &scope, tip)?;
            let other = load(store, &scope, other)?;
            tip.companion(want, || Ok::<_, Error>(other))?
                .ok_or(Error::Invalid)?;
        }
    }
    for (b, v) in d.batches.iter().rev().zip(d.receipts.iter().rev()).rev() {
        let require_object = match check {
            Check::Verify(id) => b.changed.iter().any(|v| v.snapshot == id),
            _ => true,
        };
        let raw = bytes(b)?;
        if v.manifest.verify(&raw).is_err()
            || (require_object && store.get(&v.manifest.key())? != raw)
        {
            return Err(Error::Invalid);
        }
    }
    d.owners = owners;
    d.unknown_owner = unknown;
    Ok(d)
}

#[test]
fn legacy_partial_receipt_preserves_manifest_bytes() {
    let raw = br#"{"id":"old","selection":["default"],"dynamic":true,"action":"mask","changed":[],"covered":{},"partial":true}"#;
    let batch: Batch = decode(raw).unwrap();
    assert!(batch.partial && batch.skipped.is_none());
    assert_eq!(bytes(&batch).unwrap(), raw);
}
