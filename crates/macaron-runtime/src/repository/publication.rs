use super::*;
use crate::local::Local;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Completion {
    pub(crate) version: VersionRef,
    pub(crate) generation: usize,
    pub(crate) catalog: ObjectRef,
    pub(crate) sync: String,
    pub(crate) native: String,
}

pub(crate) use macaron_core::storage::marker;

pub(crate) fn complete(
    store: &mut dyn ObjectStore,
    scope: &Scope,
    name: &str,
    v: &VersionRef,
) -> Option<()> {
    let Some(proof) = completion(store, scope, name, v)? else {
        return Some(());
    };
    put_checked(store, marker(&v.snapshot), &proof).ok()
}

pub(crate) fn completion(
    store: &dyn ObjectStore,
    scope: &Scope,
    name: &str,
    v: &VersionRef,
) -> Option<Option<Vec<u8>>> {
    // Replaying a mask-only legacy receipt must not add a new-format marker.
    if load(store, scope, v).ok()?.publication.is_none() {
        return Some(None);
    }
    let mut c = catalog_at(store, scope, &store.read_ref(name).ok()?).ok()?;
    let generation = v.position(&c.versions)? + 1;
    c.versions.truncate(generation);
    let raw = bytes(&c).ok()?;
    let catalog = ObjectRef::seal(&raw);
    if store.get(&catalog.key()).ok()? != raw {
        return None;
    }
    Some(Some(marker_bytes(&c, catalog).ok()?))
}

fn marker_bytes(c: &Catalog, catalog: ObjectRef) -> Result<Vec<u8>> {
    bytes(&Completion {
        version: c.versions.last().ok_or(Error::Invalid)?.clone(),
        generation: c.versions.len(),
        catalog,
        sync: c.sync_id.clone(),
        native: c.native_project.clone(),
    })
}

pub(crate) fn stage_marker(
    store: &mut dyn ObjectStore,
    c: &Catalog,
    v: &VersionRef,
    catalog: ObjectRef,
) -> Result<()> {
    if c.versions.last() != Some(v) {
        return Err(Error::Invalid);
    }
    put_checked(store, marker(&v.snapshot), &marker_bytes(c, catalog)?)
}
pub(crate) fn check_marker(store: &Local, c: &Catalog, v: &VersionRef) -> Option<()> {
    let p: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
    let raw = bytes(c).ok()?;
    (p.version == *v
        && p.generation == c.versions.len()
        && p.sync == c.sync_id
        && p.native == c.native_project
        && p.catalog.verify(&raw).is_ok()
        && store.get(&p.catalog.key()).ok()? == raw)
        .then_some(())
}

pub(crate) fn publish_root(
    store: &mut dyn ObjectStore,
    expected: Option<u64>,
    root: &ObjectRef,
    v: &VersionRef,
    scope: &Scope,
) -> Result<()> {
    match store.compare_exchange(&scope.name()?, expected, &root.key()) {
        Err(Storage::Unknown) => return Err(Error::Unknown(v.clone())),
        result => result?,
    }
    if !versions(store, scope).is_ok_and(|list| list.contains(v)) {
        return Err(Error::Unknown(v.clone()));
    }
    Ok(())
}
