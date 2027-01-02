//! Read-only, single-project Local view. Neither a snapshot ID nor a cursor
//! confers authority. Keep the trusted binding locked through response delivery.
use super::{
    catalog_at, load, locate, member_grant, resolve, source, versions, Grant, Scope, ThreadInfo,
};
use crate::{
    objects::{AssetRef, ObjectRef, Record, VersionRef},
    reader::{self, Access, Reading},
    storage::{Error as StorageError, ObjectStore},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::num::NonZeroUsize;

#[derive(Serialize)]
pub struct Query<'a> {
    pub snapshot: Option<&'a str>,
    pub projects: Option<&'a [&'a str]>,
    pub title: Option<&'a str>,
    /// UTC Unix seconds and fractional nanoseconds, inclusive lower bound.
    pub since: Option<(i64, u32)>,
    pub until: Option<(i64, u32)>,
    pub limit: usize,
}

// UTC seconds from 0000-01-01 through 9999-12-31, inclusive (RFC 3339).
fn displayable(seconds: i64) -> bool {
    (-62_167_219_200..=253_402_300_799).contains(&seconds)
}

fn created(ms: Option<i64>) -> Option<(i64, u32)> {
    ms.map(|ms| (ms.div_euclid(1000), ms.rem_euclid(1000) as u32 * 1_000_000))
}

impl Query<'_> {
    fn matches_project(&self, sync_id: &str) -> bool {
        self.projects.is_none_or(|ids| ids.contains(&sync_id))
    }

    fn excludes(&self, time: Option<(i64, u32)>) -> bool {
        time.is_some_and(|t| {
            self.since.is_some_and(|s| t < s) || self.until.is_some_and(|u| t >= u)
        })
    }
}

pub enum Item {
    Snapshot(Entry),
    Thread(String, Summary),
}
pub struct Listing {
    pub items: Vec<Item>,
    pub next: Option<String>,
    pub has_unknown_time: bool,
    pub unknown_time: Vec<String>,
    pub unavailable: bool,
}
fn boundary(pin: &ObjectRef) -> String {
    format!("{:x}", Sha256::digest(pin.sha256))
}

pub struct Published<'a> {
    receipts: Option<(macaron_core::storage::local::Platform, &'a std::path::Path)>,
    allowed: Option<&'a [(VersionRef, super::Snapshot)]>,
    store: &'a dyn ObjectStore,
    scope: Scope<'a>,
    images: &'a [&'a str],
    current: &'a dyn Fn() -> bool,
}

/// Bound to this view and the exact published manifest, never a cached grant.
pub struct Handle<'a> {
    view: &'a Published<'a>,
    thread: String,
    version: VersionRef,
    pinned: Option<&'a super::Snapshot>,
}

#[derive(Serialize)]
pub struct Entry {
    pub snapshot: String,
    pub created_at_ms: Option<i64>,
    threads: Vec<Summary>,
    manifest: ObjectRef,
    unavailable: bool,
}

impl Entry {
    pub fn count(&self) -> usize {
        self.threads.len()
    }
    pub fn origin(&self) -> Option<uuid::Uuid> {
        let first = self.threads.first()?.origin?;
        (!self.unavailable && self.threads.iter().all(|t| t.origin == Some(first))).then_some(first)
    }
    pub fn masked(&self) -> bool {
        self.threads.iter().any(|t| t.masked)
    }
}
#[derive(Serialize)]
pub struct Summary {
    pub origin: Option<uuid::Uuid>,
    pub thread: String,
    pub title: Option<String>,
    pub updated_at: Option<i64>,
    pub masked: bool,
}

pub struct History {
    pub origin: Option<uuid::Uuid>,
    pub updated_at: Option<i64>,
    pub info: ThreadInfo,
    pub reading: Reading,
}

pub struct Page<'a> {
    pub records: Vec<Record>,
    pub degraded: Vec<usize>,
    pub next: Option<Cursor<'a>>,
}

pub struct Cursor<'a> {
    handle: &'a Handle<'a>,
    offset: usize,
}

impl<'a> Published<'a> {
    /// Supply local policy independently of store contents. current must
    /// confirm this exact principal, target, device, project, thread and image
    /// selection, invalidating the view when its authorization epoch changes.
    pub fn new(
        store: &'a dyn ObjectStore,
        scope: Scope<'a>,
        images: &'a [&'a str],
        current: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            store,
            scope,
            images,
            current,
            receipts: None,
            allowed: None,
        }
    }

    pub(crate) fn with_origins(
        mut self,
        platform: macaron_core::storage::local::Platform,
        dir: &'a std::path::Path,
    ) -> Self {
        self.receipts = Some((platform, dir));
        self
    }
    fn origin(
        &self,
        v: &VersionRef,
        id: &str,
        info: &ThreadInfo,
        reading: &Reading,
    ) -> Option<uuid::Uuid> {
        let (platform, dir) = self.receipts?;
        // A later turn can be masked without changing the first-turn proof.
        crate::session::origin::resolve(platform, dir, v, id, info, &reading.records)
    }

    // A thread can occur in both authorized and restricted versions.
    // Pin the full reference, including the digest, before projecting titles,
    // assembling pagination boundaries or resolving a handle.
    pub(crate) fn restricted(mut self, versions: &'a [(VersionRef, super::Snapshot)]) -> Self {
        self.allowed = Some(versions);
        self
    }

    /// Only a restricted, single-version view can supply an approval pin.
    /// A snapshot UUID alone does not authenticate its current contents.
    pub fn member_manifest(&self, thread: &str, snapshot: &str) -> Option<ObjectRef> {
        self.check(thread).ok()?;
        let [(version, pinned)] = self.allowed? else {
            return None;
        };
        (version.snapshot == snapshot && pinned.members().iter().any(|m| m.thread == thread))
            .then(|| version.manifest.clone())
    }

    pub(crate) fn model_records(
        &self,
        thread: &str,
        snapshot: &str,
    ) -> Option<(&ThreadInfo, Vec<Record>)> {
        self.member_manifest(thread, snapshot)?;
        let [(_, pin)] = self.allowed? else {
            return None;
        };
        let member = pin.member(thread)?;
        let records =
            crate::redaction::references(self.store, &member.receipt, &source(thread, snapshot))?;
        if !self.images.contains(&thread) && Record::has_assets(&records) {
            return None;
        }
        self.check(thread).ok()?;
        Some((&member.info, records))
    }

    pub(crate) fn model_bytes(&self, thread: &str, asset: &AssetRef) -> Option<Vec<u8>> {
        self.check(thread).ok()?;
        self.images.contains(&thread).then_some(())?;
        let bytes = crate::assets::read(self.store, asset).ok()?;
        self.check(thread).ok()?;
        Some(bytes)
    }

    /// Only the requested publication may supply members. Keep the same
    /// authorization and device reference through the last object read.
    pub fn verify(
        &self,
        id: &str,
        project: Option<&str>,
        thread: Option<&str>,
    ) -> Option<serde_json::Value> {
        if !(self.current)() || project.is_some_and(|p| p != self.scope.sync_id) {
            return None;
        }
        let name = super::reference(self.scope.dataset, self.scope.device);
        let head = self.store.read_ref(&name).ok()?;
        let catalog;
        let v = if let Some(pins) = self.allowed {
            let [(v, _)] = pins else { return None };
            if v.snapshot != id {
                return None;
            }
            v
        } else {
            catalog = catalog_at(self.store, &self.scope, &head).ok()?;
            catalog.versions.iter().find(|v| v.snapshot == id)?
        };
        let report = |complete: bool, results: Vec<serde_json::Value>| {
            (self.store.read_ref(&name).ok()? == head && (self.current)()).then(|| {
                serde_json::json!({
                    "success":complete,
                    "data":{"scope":if thread.is_some(){"thread"}else{"snapshot"},
                        "snapshotId":id,"complete":complete,"checks":results.len()},
                    "results":results
                })
            })
        };
        let snapshot = load(self.store, &self.scope, v).ok()?;
        let selected = snapshot.focused(thread);
        for member in selected {
            self.check(&member.thread).ok()?;
        }
        let partial = thread.is_none() && snapshot.skipped != 0;
        let mut diagnosis = crate::objects::Report {
            version: v.clone(),
            issues: vec![],
        };
        let mut results = Vec::new();
        for member in selected {
            let images = self.images.contains(&member.thread.as_str());
            let Some(records) = super::verification::inspect(
                self.store,
                self.scope.sync_id,
                member,
                images,
                &mut diagnosis,
            )
            .ok()?
            else {
                continue;
            };
            let bytes = serde_json::to_vec(&records).ok()?;
            results.push(serde_json::json!({
                "threadId":member.thread,"records":records.len(),
                "bytes":bytes.len(),"sha256":format!("{:x}",Sha256::digest(&bytes)),
                "success":true
            }));
        }
        // A side belongs to its main for integrity reporting only. Neither the
        // manifest nor permission to verify the main grants access to the side.
        let mut incomplete_sides = std::collections::BTreeSet::new();
        for side in &snapshot.sides {
            if thread.is_some_and(|id| id != side.main) {
                continue;
            }
            let id = side.member.thread.as_str();
            if self.check(id).is_err()
                || (!self.images.contains(&id) && !side.member.original.as_ref()?.media.absent())
                || super::verification::visit_side(
                    self.store,
                    side,
                    self.images.contains(&id),
                    |_| Some(()),
                )
                .is_none()
            {
                incomplete_sides.insert(side.main.as_str());
            }
        }
        if partial || !diagnosis.issues.is_empty() || !incomplete_sides.is_empty() {
            let mut failure = report(
                false,
                vec![serde_json::json!({"snapshotId":id,"success":false})],
            )?;
            failure["data"]["impact"] =
                super::verification::impact(diagnosis, partial, incomplete_sides);
            return Some(failure);
        }
        if thread.is_some() && results.is_empty() {
            return None;
        }
        report(true, results)
    }

    fn check(&self, thread: &str) -> Result<(), Access> {
        if (self.current)() && self.scope.threads.contains(&thread) {
            Ok(())
        } else {
            Err(Access::Denied)
        }
    }

    // Restricted views already compare the pinned device head in check().
    // A standalone view must also compare its own before/after observations.
    fn finish_check(
        &self,
        thread: &str,
        observed: Option<(String, crate::storage::Reference)>,
    ) -> Result<(), Access> {
        self.check(thread)?;
        if let Some((name, head)) = observed {
            if self.store.read_ref(&name).map_err(|_| Access::Denied)? != head {
                return Err(Access::Denied);
            }
            self.check(thread)?;
        }
        Ok(())
    }
    /// Oldest first. Never expose project-wide counts or skipped members.
    /// Validate content before revealing even the existence of a version.
    pub fn list(&self, thread: &str) -> Result<Vec<String>, Access> {
        let entries = self.scan(&[thread], None, None)?;
        if entries.iter().any(|e| e.unavailable) {
            return Err(Access::Denied);
        }
        Ok(entries.into_iter().map(|e| e.snapshot).collect())
    }

    /// Bind continuations to this trusted destination, live scope and verified prefix.
    /// The opaque boundary can cover an unreadable tail without naming it.
    pub fn page(&self, destination: &str, q: Query<'_>, cursor: Option<&str>) -> Option<Listing> {
        let limit = q.limit;
        if !(1..=100).contains(&limit)
            || (q.snapshot.is_none() && q.title.is_some())
            || matches!((q.since, q.until), (Some(a), Some(b)) if a >= b)
        {
            return None;
        }
        let (through, offset) = match cursor {
            None => (None, 0),
            Some(token) => {
                let (end, rest) = token.split_once('.')?;
                let start: usize = rest.split_once('.')?.0.parse().ok()?;
                if start == 0 || !start.is_multiple_of(limit) {
                    return None;
                }
                (Some(end), start)
            }
        };
        let scope = &self.scope;
        let entries = self.scan(scope.threads, Some(&q), through).ok()?;
        let matches = q.matches_project(scope.sync_id);
        let mut unavailable =
            q.snapshot.is_some() && matches && entries.iter().any(|e| e.unavailable);
        let binding = (destination, scope, self.images, &q, &entries);
        let digest = Sha256::digest(serde_json::to_vec(&binding).ok()?);
        let end = entries
            .last()
            .map(|e| boundary(&e.manifest))
            .unwrap_or_default();
        let token = |n: usize| {
            let hash = Sha256::new()
                .chain_update(digest)
                .chain_update((n as u64).to_be_bytes())
                .finalize();
            format!("{end}.{n}.{hash:x}")
        };
        if cursor.is_some_and(|c| c != token(offset)) {
            return None;
        }
        let filtered = q.since.is_some() || q.until.is_some();
        let mut rows = Vec::new();
        let mut add = |time: Option<(i64, u32)>, item: Item| {
            if q.excludes(time) {
                return;
            }
            let id = match &item {
                Item::Snapshot(e) => {
                    unavailable |= e.unavailable;
                    if e.threads.is_empty() {
                        return;
                    }
                    &e.snapshot
                }
                Item::Thread(_, t) => &t.thread,
            };
            rows.push((std::cmp::Reverse(time), id.clone(), item));
        };
        for entry in entries.into_iter().filter(|_| matches) {
            if q.snapshot.is_none() {
                add(created(entry.created_at_ms), Item::Snapshot(entry));
            } else {
                for t in entry.threads {
                    if q.title
                        .is_none_or(|q| t.title.as_ref().is_some_and(|s| s.contains(q)))
                    {
                        add(
                            t.updated_at.map(|s| (s, 0)),
                            Item::Thread(entry.snapshot.clone(), t),
                        );
                    }
                }
            }
        }
        rows.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        if cursor.is_some() && offset >= rows.len() {
            return None;
        }
        let next = (offset + limit < rows.len()).then(|| token(offset + limit));
        // Unknown times sort last. Count them against the same cursor and
        // keep the query partial even on pages containing only known hits.
        let has_unknown_time = filtered && rows.last().is_some_and(|(time, ..)| time.0.is_none());
        let mut items = Vec::new();
        let mut unknown_time = Vec::new();
        for (time, id, item) in rows.into_iter().skip(offset).take(limit) {
            if filtered && time.0.is_none() {
                unknown_time.push(id);
            } else {
                items.push(item);
            }
        }
        (self.current)().then_some(Listing {
            items,
            next,
            has_unknown_time,
            unknown_time,
            unavailable,
        })
    }

    fn scan(
        &self,
        threads: &[&str],
        query: Option<&Query<'_>>,
        through: Option<&str>,
    ) -> Result<Vec<Entry>, Access> {
        let fixed = query.and_then(|q| q.snapshot);
        let thread = *threads.first().ok_or(Access::Denied)?;
        self.check(thread)?;
        let wanted: std::collections::BTreeSet<_> = threads.iter().copied().collect();
        let mut observed = None;
        let catalog = if self.allowed.is_none() {
            let name = self.scope.name().map_err(|_| Access::Denied)?;
            let first_page = query.is_some() && fixed.is_none() && through.is_none();
            let head = match self.store.read_ref(&name) {
                Ok(head) => head,
                // A missing reference alone cannot distinguish an unpublished store
                // from a damaged one. Only an initial snapshot query may be empty here.
                Err(StorageError::Missing) if first_page && self.store.is_empty() == Ok(true) => {
                    self.check(thread)?;
                    return Ok(Vec::new());
                }
                Err(_) => return Err(Access::Denied),
            };
            let versions = catalog_at(self.store, &self.scope, &head)
                .map_err(|_| Access::Denied)?
                .versions;
            observed = Some((name, head));
            versions
        } else {
            Vec::new()
        };
        // Validate the catalog binding, but skip unrelated history. Fixed
        // snapshots still require a readable member even with a project filter.
        let unrelated =
            fixed.is_none() && query.is_some_and(|q| !q.matches_project(self.scope.sync_id));
        let mut entries = Vec::new();
        for (version, pinned) in self
            .allowed
            .unwrap_or_default()
            .iter()
            .map(|(v, s)| (v, Some(s)))
            .chain(catalog.iter().map(|v| (v, None)))
        {
            if unrelated {
                break;
            }
            if fixed.is_some_and(|id| id != version.snapshot) {
                continue;
            }
            self.check(thread)?;
            let loaded;
            let snapshot = if let Some(s) = pinned {
                s
            } else {
                loaded = load(self.store, &self.scope, version).map_err(|_| Access::Denied)?;
                &loaded
            };
            let stop = through.is_some_and(|id| id == boundary(&version.manifest));
            let created_at_ms = snapshot
                .created_at_ms
                .filter(|ms| displayable(ms.div_euclid(1000)));
            if fixed.is_none() && query.is_some_and(|q| q.excludes(created(created_at_ms))) {
                if stop {
                    return Err(Access::Denied);
                }
                continue;
            }
            let mut visible = Vec::new();
            let mut unavailable = false;
            for mut member in wanted.iter().filter_map(|id| snapshot.member(id)).cloned() {
                let id = member.thread.clone();
                let title = member.info.title.take();
                let name = member.info.name.take();
                let updated_at = member.updated_at.filter(|&s| displayable(s));
                let grant = member_grant(version, member.clone());
                let Some(reading) = self.read_version(&id, version, || Ok(grant.clone()))? else {
                    // Only a known manifest time can rule out an unreadable thread.
                    // Never test its title.
                    unavailable |= !query.is_some_and(|q| {
                        q.snapshot.is_some() && q.excludes(updated_at.map(|s| (s, 0)))
                    });
                    continue;
                };
                let masked = reading.masked;
                visible.push(Summary {
                    origin: self.origin(version, &id, &member.info, &reading),
                    thread: id,
                    title: title.or(name),
                    updated_at,
                    masked,
                });
            }
            if unavailable || !visible.is_empty() {
                entries.push(Entry {
                    snapshot: version.snapshot.clone(),
                    created_at_ms,
                    threads: visible,
                    manifest: version.manifest.clone(),
                    unavailable,
                });
            }
            if stop {
                break;
            }
        }
        if through.is_some_and(|id| entries.last().is_none_or(|e| boundary(&e.manifest) != id))
            || (fixed.is_some() && entries.iter().all(|e| e.threads.is_empty()))
        {
            return Err(Access::Denied);
        }
        // Immutable member pins are valid only for this observed publication.
        self.finish_check(thread, observed)?;
        Ok(entries)
    }

    /// Compare original records before the display projection drops fields.
    /// An unavailable member denies the request. An unproven one makes
    /// the whole prefix unknown, even after an earlier divergence.
    pub(crate) fn common_history(
        &self,
        thread: &str,
        base: &str,
        others: &[&str],
    ) -> Option<(serde_json::Value, Vec<History>)> {
        let mut ids = vec![base];
        ids.extend_from_slice(others);
        if others.is_empty()
            || ids.iter().collect::<std::collections::BTreeSet<_>>().len() != ids.len()
        {
            return None;
        }
        let observed = if self.allowed.is_none() {
            let name = self.scope.name().ok()?;
            Some((name.clone(), self.store.read_ref(&name).ok()?))
        } else {
            None
        };
        let mut histories: Vec<History> = Vec::with_capacity(ids.len());
        let mut verified = true;
        let mut count = 0;
        for &id in &ids {
            let (handle, history) = self.open(thread, id).ok()?;
            let loaded;
            let snapshot = if let Some(s) = handle.pinned {
                s
            } else {
                loaded = load(self.store, &self.scope, &handle.version).ok()?;
                &loaded
            };
            let member = snapshot.member(thread)?;
            verified &= member_proof(snapshot, member, &history.reading).is_some();
            let records = &history.reading.records;
            if let Some(base) = histories.first() {
                let original = &base.reading.records;
                for (i, (a, b)) in records.iter().zip(original).take(count).enumerate() {
                    if crate::objects::encode(a).ok()? != crate::objects::encode(b).ok()? {
                        count = i;
                        break;
                    }
                }
                count = count.min(records.len());
            } else {
                count = records.len();
            }
            histories.push(history);
        }
        self.finish_check(thread, observed).ok()?;
        if !verified {
            return Some((serde_json::json!({"status":"unknown"}), histories));
        }
        let positions = ids
            .into_iter().zip(&histories)
            .map(|(id,h)| {
                serde_json::json!({
                    "snapshotId":id,"versionId":id,"originalSource":crate::session::source_label(h.origin),"sources":[self.scope.device],
                    "startRecordIndex":0,"endRecordIndexExclusive":count
                })
            })
            .collect::<Vec<_>>();
        Some((
            serde_json::json!({"status":"verified","count":count,"positions":positions}),
            histories,
        ))
    }

    pub(crate) fn search_source(&self) -> (&str, &str, uuid::Uuid) {
        (self.scope.dataset, self.scope.sync_id, self.scope.device)
    }

    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn restore_members(
        &self,
        mut visit: impl FnMut(&str, Result<[u8; 32], &'static str>),
    ) -> Option<()> {
        let [(version, pinned)] = self.allowed? else {
            return None;
        };
        for member in pinned.members() {
            if member.info.archived == Some(true) {
                continue;
            }
            let id = &member.thread;
            self.check(id).ok()?;
            let reading = self
                .read_version(id, version, || Ok(member_grant(version, member.clone())))
                .ok()?;
            let proof = match reading {
                None => Err("unreadable"),
                Some(r) if r.masked => Err("maskedOnly"),
                Some(r) => member_proof(pinned, member, &r).ok_or("unverifiedOriginal"),
            };
            visit(id, proof)
        }
        Some(())
    }

    // One pinned catalog and manifest per search page. The caller buffers its
    // response until the final head and permission checks have succeeded.
    pub(crate) fn search_members(
        &self,
        snapshot: &str,
        only: Option<&str>,
        compare: bool,
        mut visit: impl FnMut(&str, Option<[u8; 32]>, History) -> Option<()>,
    ) -> Option<(String, bool, bool)> {
        let thread = only.or_else(|| self.scope.threads.first().copied())?;
        self.check(thread).ok()?;
        let mut observed = None;
        // Restricted offline views borrow the verified manifest only until
        // delivery. Their current callback also checks the pinned device head.
        let loaded;
        let (version, pinned) = if let Some(entries) = self.allowed {
            let (v, s) = entries.iter().find(|(v, _)| v.snapshot == snapshot)?;
            (v, s)
        } else {
            let name = self.scope.name().ok()?;
            let head = self.store.read_ref(&name).ok()?;
            let v = catalog_at(self.store, &self.scope, &head)
                .ok()?
                .versions
                .into_iter()
                .find(|v| v.snapshot == snapshot)?;
            self.check(thread).ok()?;
            let s = load(self.store, &self.scope, &v).ok()?;
            observed = Some((name, head));
            loaded = (v, s);
            (&loaded.0, &loaded.1)
        };
        // A partial publication cannot prove a project-wide miss. Never expose
        // omitted identities or counts, and keep a single-thread lookup local.
        let incomplete = only.is_none() && pinned.skipped != 0;
        let mut unavailable = false;
        let mut members: Vec<_> = pinned
            .focused(only)
            .iter()
            .filter(|m| self.scope.threads.contains(&m.thread.as_str()))
            .collect();
        members.sort_by_key(|m| {
            (
                std::cmp::Reverse(m.updated_at.filter(|&s| displayable(s))),
                m.thread.clone(),
            )
        });
        let mut digest = Sha256::new().chain_update(version.manifest.sha256);
        let mut visible = false;
        for member in members {
            let id = member.thread.clone();
            let info = member.info.clone();
            let updated_at = member.updated_at.filter(|&s| displayable(s));
            let grant = member_grant(version, member.clone());
            self.check(&id).ok()?;
            let Some(reading) = self.read_version(&id, version, || Ok(grant.clone())).ok()? else {
                unavailable = true;
                continue;
            };
            visible = true;
            digest.update((id.len() as u64).to_be_bytes());
            digest.update(id.as_bytes());
            let proof = if compare && pinned.skipped == 0 {
                member_proof(pinned, member, &reading)
            } else {
                None
            };
            visit(
                &id,
                proof,
                History {
                    origin: self.origin(version, &id, &info, &reading),
                    info,
                    updated_at,
                    reading,
                },
            )?;
        }
        self.finish_check(thread, observed).ok()?;
        visible.then_some(())?;
        Some((format!("{:x}", digest.finalize()), unavailable, incomplete))
    }

    // Only member-local failures may be omitted from navigation. Authorization
    // errors propagate and opening a history always requires a complete read.
    fn read_version(
        &self,
        thread: &str,
        version: &VersionRef,
        resolve: impl Fn() -> Result<Grant, Access>,
    ) -> Result<Option<Reading>, Access> {
        let requested = source(thread, &version.snapshot);
        let reading = match reader::read_scoped(
            self.store,
            &requested,
            self.images.contains(&thread),
            |_| {
                self.check(thread)?;
                resolve()
            },
        ) {
            Ok(r) => r,
            Err(reader::Error::Access(e)) => return Err(e),
            Err(_) => return Ok(None),
        };
        if !reading.gaps.is_empty()
            || (!self.images.contains(&thread) && Record::has_assets(&reading.records))
        {
            return Ok(None);
        }
        self.check(thread)?;
        Ok(Some(reading))
    }

    /// Resolve and read in one operation for the CLI. The returned handle
    /// is only a locator for subsequent independent reads.
    pub fn open(&self, thread: &str, snapshot: &str) -> Result<(Handle<'_>, History), Access> {
        self.check(thread)?;
        let (version, pinned) = if let Some(entries) = self.allowed {
            entries
                .iter()
                .find(|(v, _)| v.snapshot == snapshot)
                .map(|(v, s)| (v.clone(), Some(s)))
        } else {
            versions(self.store, &self.scope)
                .map_err(|_| Access::Denied)?
                .into_iter()
                .find(|v| v.snapshot == snapshot)
                .map(|v| (v, None))
        }
        .ok_or(Access::Denied)?;
        let handle = Handle {
            view: self,
            thread: thread.into(),
            version,
            pinned,
        };
        let history = handle.read()?;
        Ok((handle, history))
    }
}

impl Handle<'_> {
    /// The caller must independently authorize this source, revision and thread.
    /// Read only objects reachable from the pinned local publication.
    pub fn read_side(
        &self,
        snapshot: &str,
        thread: &str,
        authorized: impl Fn(&VersionRef, &str) -> bool,
    ) -> Result<History, Access> {
        let view = self.view;
        self.read()?;
        let manifest = load(view.store, &view.scope, &self.version).map_err(|_| Access::Denied)?;
        let mut matches = manifest.sides.iter().filter(|s| {
            s.main == self.thread && s.version.snapshot == snapshot && s.member.thread == thread
        });
        let side = matches.next().ok_or(Access::Denied)?;
        let check = || {
            view.check(&self.thread)?;
            if authorized(&side.version, thread) {
                Ok(())
            } else {
                Err(Access::Denied)
            }
        };
        check()?;
        if matches.next().is_some() {
            return Err(Access::Denied);
        }
        let images = view.images.contains(&thread);
        super::verification::visit_side(view.store, side, images, |_| Some(()))
            .ok_or(Access::Denied)?;
        let reading = reader::read_scoped(view.store, &source(thread, snapshot), images, |_| {
            check()?;
            Ok(member_grant(&side.version, side.member.clone()))
        })
        .map_err(|_| Access::Denied)?;
        if !reading.gaps.is_empty()
            || (!view.images.contains(&thread) && Record::has_assets(&reading.records))
        {
            return Err(Access::Denied);
        }
        check()?;
        Ok(History {
            origin: view.origin(&side.version, thread, &side.member.info, &reading),
            info: side.member.info.clone(),
            updated_at: side.member.updated_at.filter(|&s| displayable(s)),
            reading,
        })
    }

    pub fn read(&self) -> Result<History, Access> {
        let view = self.view;
        let thread = self.thread.as_str();
        view.check(thread)?;
        // Restricted views recheck their pinned publication on every access.
        // Independent handles without that guarantee must resolve against live storage.
        let member = if let Some(snapshot) = self.pinned {
            snapshot.member(thread).cloned().ok_or(Access::Denied)?
        } else {
            resolve(view.store, &view.scope, &self.version, thread)
                .map_err(|_| Access::Denied)?
                .1
        };
        let reading = view
            .read_version(thread, &self.version, || {
                if self.pinned.is_some() {
                    return Ok(member_grant(&self.version, member.clone()));
                }
                locate(view.store, &view.scope, &self.version, thread).map_err(|_| Access::Denied)
            })?
            .ok_or(Access::Denied)?;
        Ok(History {
            origin: view.origin(&self.version, thread, &member.info, &reading),
            info: member.info,
            updated_at: member.updated_at.filter(|&s| displayable(s)),
            reading,
        })
    }

    /// Only by position in the pinned history, never by shared blob ID.
    pub fn attachment(&self, record: usize, slot: usize) -> Result<AssetRef, Access> {
        self.read()?
            .reading
            .records
            .into_iter()
            .nth(record)
            .and_then(|r| r.assets.into_iter().nth(slot))
            .ok_or(Access::Denied)
    }

    pub fn first(&self, size: NonZeroUsize) -> Result<Page<'_>, Access> {
        Cursor {
            handle: self,
            offset: 0,
        }
        .resume(size)
    }
}

impl<'a> Cursor<'a> {
    /// Revalidate the entire version, including dependencies outside this page.
    pub fn resume(self, size: NonZeroUsize) -> Result<Page<'a>, Access> {
        let reading = self.handle.read()?.reading;
        let end = self.offset.saturating_add(size.get());
        let next = (end < reading.records.len()).then_some(Self {
            offset: end,
            ..self
        });
        Ok(Page {
            records: reading
                .records
                .into_iter()
                .skip(self.offset)
                .take(size.get())
                .collect(),
            degraded: reading.degraded,
            next,
        })
    }
}

// The caller decides whether project-wide completeness is also required.
// A device-local business tag cannot establish cross-device equality.
fn member_proof(
    pinned: &super::Snapshot,
    member: &super::Member,
    reading: &Reading,
) -> Option<[u8; 32]> {
    let original = member.original.as_ref()?;
    if reading.masked || member.info.turns.is_none() {
        return None;
    }
    let index = original.verified_media(&reading.records)?;
    if index.absent() && Record::has_assets(&reading.records) {
        return None;
    }
    let bytes =
        serde_json::to_vec(&(pinned.project.business(), &member.info, &original.records)).ok()?;
    Some(ObjectRef::seal(&bytes).sha256)
}
