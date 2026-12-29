use super::*;
use crate::local::Local;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Completion {
    pub(super) version: VersionRef,
    pub(super) generation: usize,
    pub(super) catalog: ObjectRef,
    pub(super) sync: String,
    pub(super) native: String,
}

pub(crate) fn marker(id: &str) -> Key {
    Key::Named(format!("published-v1:{id}"))
}

pub(super) fn complete(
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

pub(super) fn completion(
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
    let generation = c.versions.iter().position(|entry| entry == v)? + 1;
    c.versions.truncate(generation);
    let catalog = ObjectRef::seal(&bytes(&c).ok()?);
    if store.get(&catalog.key()).ok()? != bytes(&c).ok()? {
        return None;
    }
    let proof = Completion {
        version: v.clone(),
        generation,
        catalog,
        sync: scope.sync_id.into(),
        native: scope.native_project.into(),
    };
    Some(Some(bytes(&proof).ok()?))
}

pub(super) fn stage_marker(
    store: &mut Local,
    c: &Catalog,
    v: &VersionRef,
    catalog: ObjectRef,
) -> Option<()> {
    let proof = Completion {
        version: v.clone(),
        generation: c.versions.len(),
        catalog,
        sync: c.sync_id.clone(),
        native: c.native_project.clone(),
    };
    put_checked(store, marker(&v.snapshot), &bytes(&proof).ok()?).ok()
}
pub(super) fn check_marker(store: &Local, c: &Catalog, v: &VersionRef) -> Option<()> {
    let p: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
    let raw = bytes(c).ok()?;
    (p.version == *v
        && p.generation == c.versions.len()
        && p.sync == c.sync_id
        && p.native == c.native_project
        && ObjectRef::seal(&raw) == p.catalog
        && store.get(&p.catalog.key()).ok()? == raw)
        .then_some(())
}

pub(super) fn commit(
    store: &mut dyn ObjectStore,
    request: Request,
    prepared: Prepared,
) -> Result<Outcome> {
    let scope = &request.scope;
    let name = scope.name()?;
    check_device(&request, &name)?;
    if let Some(reuse) = prepared.reuse(store, scope)? {
        return Ok(Outcome {
            version: Some(reuse.version),
            ..prepared.outcome
        });
    }
    let closed = prepared.closed.clone();
    let (mut outcome, v, _, root) = stage_project(store, &request, prepared, true, vec![])?;
    check_device(&request, &name)?;
    if request.expected.is_none() {
        put_checked(store, Key::Named(closed), &bytes(&root)?)?;
    }
    match store.compare_exchange(&name, request.expected, &root.key()) {
        Err(Storage::Unknown) => return Err(Error::Unknown(v)),
        result => result?,
    }
    if !versions(store, scope).is_ok_and(|list| list.contains(&v)) {
        return Err(Error::Unknown(v));
    }
    outcome.version = Some(v);
    outcome.changed = true;
    Ok(outcome)
}
