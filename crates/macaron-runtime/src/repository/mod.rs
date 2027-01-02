//! Project catalogs and atomic Local device directory. Bind the trusted store and Scope to the
//! current principal outside the archive. Never infer authorization from a
//! catalog, query, captured metadata or the presence of a blob.
use crate::{
    objects::{decode, ObjectRef, VersionRef},
    project::ProjectInfo,
    reader::{Grant, Pin},
    segments::Source,
    session::ThreadInfo,
    snapshot::model::*,
    storage::{Error as Storage, Key, ObjectStore},
    versions::FORMAT,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
pub(crate) mod directory;
pub(crate) mod publication;
pub mod published;
pub(crate) mod verification;

/// Trusted local binding. Threads are authorized for full history including
/// inline content. Uploads must independently authorize every external read.
#[derive(Serialize)]
pub struct Scope<'a> {
    pub dataset: &'a str,
    pub device: Uuid,
    pub sync_id: &'a str,
    pub native_project: &'a str,
    pub threads: &'a [&'a str],
}

impl Scope<'_> {
    pub(crate) fn syncable(&self, store: &dyn ObjectStore, v: &VersionRef) -> Option<Snapshot> {
        let s = load(store, self, v).ok()?;
        s.syncable_project().then_some(s)
    }
    pub(crate) fn name(&self) -> Result<String> {
        if self.threads.is_empty() {
            return Err(Error::Denied);
        }
        self.project_name()
    }

    // Internal catalog access is independent of thread read authorization.
    pub(crate) fn project_name(&self) -> Result<String> {
        if self.device.is_nil()
            || ![self.dataset, self.sync_id, self.native_project]
                .into_iter()
                .all(clean)
            || !self.threads.iter().all(|s| clean(s))
        {
            return Err(Error::Denied);
        }
        Ok(reference(self.dataset, self.device))
    }
}

pub(crate) fn organization_ref(name: &str) -> Option<bool> {
    let Some(hash) = name.strip_prefix("organization:") else {
        return Some(false);
    };
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    // Discovery must not read unselected devices or disabled preference values.
    Some(true)
}
pub(crate) fn reference(dataset: &str, id: Uuid) -> String {
    crate::identity::Namespace::new(dataset, id).device_ref()
}
pub(crate) fn catalog(store: &dyn ObjectStore, scope: &Scope) -> Result<Catalog> {
    let head = store.read_ref(&scope.name()?)?;
    catalog_at(store, scope, &head)
}

pub(crate) fn catalog_at(
    store: &dyn ObjectStore,
    scope: &Scope,
    head: &crate::storage::Reference,
) -> Result<Catalog> {
    directory::read(store, scope.dataset, scope.device, head)?
        .projects
        .into_iter()
        .find(|c| c.sync_id == scope.sync_id && c.native_project == scope.native_project)
        .ok_or(Error::Invalid)
}

/// Oldest first. Project versions may advance less frequently than the device reference.
pub fn versions(store: &dyn ObjectStore, scope: &Scope) -> Result<Vec<VersionRef>> {
    Ok(catalog(store, scope)?.versions)
}

pub(crate) fn load(store: &dyn ObjectStore, scope: &Scope, v: &VersionRef) -> Result<Snapshot> {
    let data = store.get(&v.manifest.key())?;
    parse_snapshot(&data, scope, v)
}

pub(crate) fn parse_snapshot(data: &[u8], scope: &Scope, v: &VersionRef) -> Result<Snapshot> {
    let s: Snapshot = decode(data).map_err(|_| Error::Invalid)?;
    if v.manifest.verify(data).is_err()
        || !s.matches(
            v,
            scope.dataset,
            scope.device,
            scope.sync_id,
            scope.native_project,
        )
    {
        return Err(Error::Invalid);
    }
    Ok(s)
}

pub(crate) fn source(thread: &str, snapshot: &str) -> Source {
    Source {
        thread: thread.into(),
        revision: snapshot.into(),
        snapshot: snapshot.into(),
    }
}

/// Count omitted threads even after reopening a partial snapshot.
pub fn skipped(store: &dyn ObjectStore, scope: &Scope, v: &VersionRef) -> Result<usize> {
    if !versions(store, scope)?.contains(v) {
        return Err(Error::Denied);
    }
    Ok(load(store, scope, v)?.skipped)
}

/// Read only the authorized member and its project from a published version.
pub fn metadata(
    store: &dyn ObjectStore,
    scope: &Scope,
    version: &VersionRef,
    thread: &str,
) -> Result<(ProjectInfo, ThreadInfo)> {
    let (project, member) = resolve(store, scope, version, thread)?;
    Ok((project, member.info))
}

/// Resolve only a published pin. Call with fresh authorization from the
/// reader resolver. Revision equals snapshot for these full histories.
pub fn locate(
    store: &dyn ObjectStore,
    scope: &Scope,
    version: &VersionRef,
    thread: &str,
) -> Result<Grant> {
    let (_, member) = resolve(store, scope, version, thread)?;
    Ok(member_grant(version, member))
}

pub(crate) fn member_grant(version: &VersionRef, member: Member) -> Grant {
    Grant {
        source: source(&member.thread, &version.snapshot),
        pin: Pin::Receipt(member.receipt),
        gaps: vec![],
    }
}

pub(crate) fn resolve(
    store: &dyn ObjectStore,
    scope: &Scope,
    version: &VersionRef,
    thread: &str,
) -> Result<(ProjectInfo, Member)> {
    if !scope.threads.contains(&thread) || !versions(store, scope)?.contains(version) {
        return Err(Error::Denied);
    }
    let s = load(store, scope, version)?;
    let member = s.member(thread).ok_or(Error::Denied)?.clone();
    Ok((s.project, member))
}

pub(crate) fn put(store: &mut dyn ObjectStore, bytes: &[u8]) -> Result<ObjectRef> {
    let pin = ObjectRef::seal(bytes);
    put_checked(store, pin.key(), bytes)?;
    Ok(pin)
}

pub(crate) fn put_checked(store: &mut dyn ObjectStore, key: Key, bytes: &[u8]) -> Result<()> {
    store.put(&key, bytes)?;
    if store.get(&key)? != bytes {
        return Err(Error::Invalid);
    }
    Ok(())
}

// Reserve one immutable slot per target, before any payload. A second
// immutable slot closes retries BEFORE a CAS can possibly take effect.
// Losing the device ref therefore cannot reopen a completed bootstrap.
pub(crate) const INTENT: &str = "backup:first";
pub(crate) use macaron_core::storage::CLOSED;

pub(crate) fn bootstrap(
    store: &dyn ObjectStore,
    name: &str,
    intent: &[u8],
    closed: &str,
) -> Result<()> {
    if store.is_empty()? {
        return Ok(());
    }
    let missing = |result| match result {
        Err(Storage::Missing) => Ok(()),
        Err(e) => Err(Error::Storage(e)),
        Ok(_) => Err(Storage::Conflict.into()),
    };
    missing(store.read_ref(name).map(|_| ()))?;
    missing(store.get(&Key::Named(closed.into())).map(|_| ()))?;
    match store.get(&Key::Named(INTENT.into())) {
        Ok(data) if data == intent => Ok(()),
        Ok(_) | Err(Storage::Missing) => Err(Storage::Conflict.into()),
        Err(e) => Err(e.into()),
    }
}
