//! A joined Local device shares immutable snapshots, never another writer's
//! first-publication intent. Run under the existing repository writer lock.
use super::*;

fn slot(name: &str, key: &str) -> Key {
    Key::Named(format!("{name}:{key}"))
}

// The caller has found this device's published reference.
// Never initialize a new branch from the batch path.
pub(super) fn published(store: &mut Local, own: String) -> Option<()> {
    match store.get(&slot(&own, INTENT)) {
        Ok(_) => store.select_branch(own, &[], &[]).ok(),
        Err(Storage::Missing) => Some(()),
        _ => None,
    }
}

pub(super) fn select(
    store: &mut Local,
    dataset: &str,
    own: String,
    allow_join: bool,
) -> Option<()> {
    match store.read_ref(&own) {
        Ok(_) => return published(store, own),
        Err(Storage::Missing) => (),
        _ => return None,
    }
    if !allow_join {
        return Some(());
    }
    let refs = store.device_refs().ok()?;
    if refs.is_empty() {
        return Some(());
    }
    let mut markers = vec![];
    let mut legacy = false;
    for name in &refs {
        if crate::repository::organization_ref(name)? {
            let (_, raw) = store.read_record(name).ok()?;
            let field: macaron_core::sync::preferences::OrganizationField = decode(&raw).ok()?;
            (field.scope == *name && !field.revision.is_nil()).then_some(())?;
            continue;
        }
        let id = Uuid::parse_str(name.strip_prefix("device:")?.split_once(':')?.0).ok()?;
        let head = store.read_ref(name).ok()?;
        let history = directory::read(store, dataset, id, &head).ok()?;
        let mut first = history.projects.first()?.clone();
        first.versions.truncate(1);
        // Require the original seal to belong to the live device branch.
        // An unaccounted, interrupted or deleted branch cannot authorize a join.
        let (intent, closed) = match store.get(&slot(name, INTENT)) {
            Ok(_) => (slot(name, INTENT), slot(name, CLOSED)),
            Err(Storage::Missing) if !legacy => {
                legacy = true;
                (Key::Named(INTENT.into()), Key::Named(CLOSED.into()))
            }
            _ => return None,
        };
        let saved = store.get(&intent).ok()?;
        if saved.len() != 32 {
            return None;
        }
        let sealed = store.get(&closed).ok()?;
        if history.receipts.len() == history.batches.len() {
            let root: ObjectRef = decode(&sealed).ok()?;
            let initial = directory::read(
                store,
                dataset,
                id,
                &crate::storage::Reference {
                    version: 1,
                    object: root.key(),
                },
            )
            .ok()?;
            if root.verify(&bytes(&initial).ok()?).is_err()
                || initial.receipts.first() != history.receipts.first()
                || initial.source_tag != history.source_tag
                || initial.projects.iter().any(|p| {
                    !history.projects.iter().any(|c| {
                        c.sync_id == p.sync_id
                            && c.native_project == p.native_project
                            && c.versions.starts_with(&p.versions)
                    })
                })
            {
                return None;
            }
            markers.push(batch::first_stage(store, &initial, &saved)?);
        } else if sealed != bytes(&ObjectRef::seal(&bytes(&first).ok()?)).ok()? {
            return None;
        }
        markers.extend([intent, closed]);
        for catalog in &history.projects {
            let scope = Scope::project(catalog, dataset, id);
            if scope.project_name().ok()? != *name {
                return None;
            }
            let mut prefix = catalog.clone();
            prefix.versions.clear();
            for version in &catalog.versions {
                verify(store, &scope, version)?;
                prefix.versions.push(version.clone());
                publication::check_marker(store, &prefix, version)?;
                markers.push(publication::marker(&version.snapshot));
            }
        }
    }
    legacy.then_some(())?;
    store.select_branch(own, &refs, &markers).ok()
}
