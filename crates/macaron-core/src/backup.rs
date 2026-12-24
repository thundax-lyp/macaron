//! Single-project Local catalog. Bind the trusted store and Scope to the
//! current principal outside the archive. Never infer authorization from a
//! catalog, query, captured metadata or the presence of a blob.
use crate::{
    assets::{Gap, Uploads},
    capture::{History, Project},
    identity::{Device, Source as Origin},
    media_a,
    media_restore::Expected,
    objects::{decode, encode, ObjectRef, VersionRef},
    reader::{Grant, Pin},
    redaction::{Copy, Defaults, Operation},
    review_a::{self, Content, Decision, Item, Mode, Notice, Plan, Protection, Representation},
    risk,
    segments::{self, Source},
    storage::{Error as Storage, Memory, ObjectStore},
    versions_a::FORMAT,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use uuid::Uuid;

/// Trusted local binding. Threads are authorized for full history including
/// inline content. Uploads must independently authorize every external read.
pub struct Scope<'a> {
    pub dataset: &'a str,
    pub device: Uuid,
    pub sync_id: &'a str,
    pub native_project: &'a str,
    pub threads: &'a [&'a str],
}

pub struct Request<'a> {
    pub scope: Scope<'a>,
    pub device: &'a Device,
    /// Canonical authorized target, including account. Never persisted.
    pub destination: &'a str,
    /// Fresh operation ID. Reconcile an unknown outcome by exact VersionRef.
    pub snapshot: Uuid,
    /// None authorizes first publication only into an empty store.
    pub expected: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Denied,
    Invalid,
    Cancelled,
    Paused,
    Storage(Storage),
    /// CAS acknowledgement lost. Inspect versions, never replay.
    Unknown(VersionRef),
}

impl From<Storage> for Error {
    fn from(e: Storage) -> Self {
        Self::Storage(e)
    }
}
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq)]
pub enum Skip {
    Media(Gap),
    Mask,
    Review(review_a::Skip),
}

#[derive(Debug)]
pub struct Outcome {
    pub version: Option<VersionRef>,
    pub changed: bool,
    pub skipped: Vec<(String, Skip)>,
}
impl Outcome {
    pub fn exit_code(&self) -> i32 {
        i32::from(self.version.is_none() || !self.skipped.is_empty())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    format: u32,
    sync_id: String,
    native_project: String,
    versions: Vec<VersionRef>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    dataset: String,
    origin: Origin,
    sync_id: String,
    native_project: String,
    snapshot: String,
    members: Vec<Member>,
    skipped: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    thread: String,
    receipt: ObjectRef,
    content: ObjectRef,
    masked: usize,
}

fn clean(id: &str) -> bool {
    let mut safe = !id.trim().is_empty() && !id.contains(char::is_control);
    risk::locate("", id, |_, _| safe = false);
    safe
}

impl Scope<'_> {
    fn name(&self) -> Result<String> {
        if self.device.is_nil()
            || ![self.dataset, self.sync_id, self.native_project]
                .into_iter()
                .all(clean)
            || self.threads.is_empty()
            || !self.threads.iter().all(|s| clean(s))
        {
            return Err(Error::Denied);
        }
        Ok(format!(
            "device:{}:{:x}",
            self.device,
            Sha256::digest(self.dataset)
        ))
    }
}

fn catalog(store: &dyn ObjectStore, scope: &Scope) -> Result<Catalog> {
    let head = store.read_ref(&scope.name()?)?;
    let data = store.get(&head.object)?;
    if ObjectRef::seal(&data).key() != head.object {
        return Err(Error::Invalid);
    }
    let c: Catalog = decode(&data).map_err(|_| Error::Invalid)?;
    let mut ids = HashSet::new();
    if c.format != FORMAT
        || c.sync_id != scope.sync_id
        || c.native_project != scope.native_project
        || c.versions.len() as u64 != head.version
        || head.version == 0
        || c.versions.iter().any(|v| {
            v.dataset != scope.dataset
                || v.device != scope.device.to_string()
                || !ids.insert(&v.snapshot)
                || Uuid::parse_str(&v.snapshot).is_err()
        })
    {
        return Err(Error::Invalid);
    }
    Ok(c)
}

/// Oldest first. The count is the observed CAS generation.
pub fn versions(store: &dyn ObjectStore, scope: &Scope) -> Result<Vec<VersionRef>> {
    Ok(catalog(store, scope)?.versions)
}

fn load(store: &dyn ObjectStore, scope: &Scope, v: &VersionRef) -> Result<Snapshot> {
    let data = store.get(&v.manifest.key())?;
    let s: Snapshot = decode(&data).map_err(|_| Error::Invalid)?;
    let mut seen = HashSet::new();
    if ObjectRef::seal(&data) != v.manifest
        || s.snapshot != v.snapshot
        || s.origin.id() != scope.device
        || s.dataset != scope.dataset
        || s.sync_id != scope.sync_id
        || s.native_project != scope.native_project
        || s.members.is_empty()
        || s.members.iter().any(|m| !seen.insert(&m.thread))
    {
        return Err(Error::Invalid);
    }
    Ok(s)
}

fn source(thread: &str, snapshot: &str) -> Source {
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

/// Resolve only a published pin. Call with fresh authorization from the
/// reader resolver. Revision equals snapshot for these full histories.
pub fn locate(
    store: &dyn ObjectStore,
    scope: &Scope,
    version: &VersionRef,
    thread: &str,
) -> Result<Grant> {
    if !scope.threads.contains(&thread) || !versions(store, scope)?.contains(version) {
        return Err(Error::Denied);
    }
    let s = load(store, scope, version)?;
    let member = s
        .members
        .into_iter()
        .find(|m| m.thread == thread)
        .ok_or(Error::Denied)?;
    Ok(Grant {
        source: source(thread, &s.snapshot),
        pin: Pin::Receipt(member.receipt),
        gaps: vec![],
    })
}

fn put(store: &mut dyn ObjectStore, bytes: &[u8]) -> Result<ObjectRef> {
    let pin = ObjectRef::seal(bytes);
    store.put(&pin.key(), bytes)?;
    if store.get(&pin.key())? != bytes {
        return Err(Error::Invalid);
    }
    Ok(pin)
}

fn input(h: &History) -> risk::Input<'_> {
    risk::Input::Authorized {
        display: false,
        source: risk::Source::History(h),
    }
}

fn stage(
    history: &History,
    source: Source,
    uploads: &mut dyn Uploads,
    allow: &impl Fn(&Expected) -> bool,
) -> std::result::Result<Copy, Skip> {
    let mut scratch = Memory::default();
    let report = media_a::collect(history, uploads, &mut scratch).map_err(Skip::Media)?;
    if let Some((_, gap)) = report.gaps.first() {
        return Err(Skip::Media(*gap));
    }
    // Only the exact image slots independently verified below may account
    // for non-text gaps. Keep the full structured notice for the operator.
    let mut risks = risk::scan(&[input(history)]);
    let images = report
        .grants
        .iter()
        .filter(|g| {
            matches!(
                g.expected().position.kind,
                crate::assets::Kind::Inline | crate::assets::Kind::LocalImage
            )
        })
        .count();
    if risks.unchecked.remove(&risk::Gap::NonText).unwrap_or(0) != images
        || !risks.unchecked.is_empty()
    {
        return Err(Skip::Review(review_a::Skip::Unchecked));
    }
    for grant in report.grants {
        if grant.expected().missing {
            return Err(Skip::Media(Gap::Eligible404));
        }
        if !allow(grant.expected()) {
            return Err(Skip::Media(Gap::Denied));
        }
    }
    let permit = report.permit.ok_or(Skip::Mask)?;
    let archive =
        segments::encode(source.clone(), &report.records, 1024 * 1024).map_err(|_| Skip::Mask)?;
    for bytes in archive.segments.iter().chain(&archive.messages) {
        put(&mut scratch, bytes).map_err(|_| Skip::Mask)?;
    }
    let index = archive.index.bytes().map_err(|_| Skip::Mask)?;
    let root = put(&mut scratch, &index).map_err(|_| Skip::Mask)?;
    Defaults {
        operation: Operation::Backup,
        interactive: true,
        encrypted: false,
    }
    .prepare_media(&scratch, &root, &source, &permit)
    .map_err(|_| Skip::Mask)
}

fn bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    encode(value).map_err(|_| Error::Invalid)
}

/// All errors are non-success. Never retry Storage(Unknown) or Unknown.
/// Confirm covers the frozen selection and target. The caller must recheck
/// authorization in the decision callback and hold it through publication.
/// Only complete threads are included. Skips never imply deletion.
pub fn publish(
    store: &mut dyn ObjectStore,
    request: Request,
    project: &Project,
    uploads: &mut dyn Uploads,
    allow_image: impl Fn(&Expected) -> bool,
    decide: impl FnOnce(&Notice) -> Decision,
) -> Result<Outcome> {
    let scope = &request.scope;
    let name = scope.name()?;
    let check = || {
        let ns = request
            .device
            .namespace(scope.dataset)
            .map_err(|_| Error::Denied)?;
        if ns.device_ref() != name || !clean(request.device.source().name()) {
            return Err(Error::Denied);
        }
        Ok(())
    };
    check()?;
    let caps = store.capabilities();
    if !caps.conditional || !caps.write || !caps.read {
        return Err(Storage::Unsupported.into());
    }
    let mut seen = HashSet::new();
    if project.metadata["id"] != scope.native_project
        || request.snapshot.is_nil()
        || project.threads.len() != scope.threads.len()
        || project.threads.iter().any(|h| {
            h.metadata["projectId"] != scope.native_project
                || h.metadata["id"]
                    .as_str()
                    .is_none_or(|id| !scope.threads.contains(&id) || !seen.insert(id))
        })
    {
        return Err(Error::Denied);
    }
    let snapshot = request.snapshot.to_string();
    let mut c = match request.expected {
        None if store.is_empty()? => Catalog {
            format: FORMAT,
            sync_id: scope.sync_id.into(),
            native_project: scope.native_project.into(),
            versions: vec![],
        },
        None => return Err(Storage::Conflict.into()),
        Some(n) => {
            let c = catalog(store, scope)?;
            if c.versions.len() as u64 != n || c.versions.iter().any(|v| v.snapshot == snapshot) {
                return Err(Storage::Conflict.into());
            }
            c
        }
    };
    let mut outcome = Outcome {
        version: None,
        changed: false,
        skipped: vec![],
    };
    let mut staged = vec![];
    for history in &project.threads {
        let id = history.metadata["id"].as_str().ok_or(Error::Denied)?;
        match stage(history, source(id, &snapshot), uploads, &allow_image) {
            Ok(copy) => {
                let text = copy.archive.segments.concat();
                staged.push((id, history, copy, text, bytes(&history.entries)?));
            }
            Err(reason) => outcome.skipped.push((id.into(), reason)),
        }
    }
    if staged.is_empty() {
        return Ok(outcome);
    }
    let items: Vec<_> = staged
        .iter()
        .map(|(id, _, _, text, original)| Item {
            identity: id,
            content: Content::Text(original),
            display: false,
            representation: Representation::VerifiedMask(text),
            requires: &[],
        })
        .collect();
    let plan = || Plan {
        destination: request.destination,
        protection: Protection::Plain,
        mode: Mode::Interactive,
        items: &items,
    };
    let pending = review_a::review(plan()).map_err(|_| Error::Invalid)?;
    let inputs: Vec<_> = staged.iter().map(|s| input(s.1)).collect();
    let decision = decide(&Notice {
        risks: risk::scan(&inputs),
        mode: pending.notice().mode,
        protection: pending.notice().protection,
    });
    match decision {
        Decision::Cancel => return Err(Error::Cancelled),
        Decision::Defer => return Err(Error::Paused),
        Decision::Confirm => {}
    }
    let approved = pending
        .decide(decision, plan())
        .map_err(|_| Error::Invalid)?;
    for &(i, reason) in approved.skipped() {
        outcome
            .skipped
            .push((staged[i].0.into(), Skip::Review(reason)));
    }
    if approved.writes().is_empty() {
        return Ok(outcome);
    }
    check()?;
    let mut members = vec![];
    for &(i, _) in approved.writes() {
        let (id, _, copy, text, _) = &staged[i];
        members.push(Member {
            thread: id.to_string(),
            receipt: ObjectRef::seal(&copy.receipt),
            content: ObjectRef::seal(text),
            masked: copy.masked,
        });
    }
    members.sort_by(|a, b| a.thread.cmp(&b.thread));
    if let Some(last) = c.versions.last() {
        let previous = load(store, scope, last)?;
        if previous.skipped == outcome.skipped.len()
            && previous.members.len() == members.len()
            && previous.members.iter().zip(&members).all(|(a, b)| {
                a.thread == b.thread && a.content == b.content && a.masked == b.masked
            })
        {
            for member in previous.members {
                let src = source(&member.thread, &last.snapshot);
                crate::redaction::reopen(store, &member.receipt, &src)
                    .map_err(|_| Error::Invalid)?;
            }
            if versions(store, scope)? != c.versions {
                return Err(Storage::Conflict.into());
            }
            outcome.version = Some(last.clone());
            return Ok(outcome);
        }
    }
    for &(i, _) in approved.writes() {
        let copy = &staged[i].2;
        let archive = &copy.archive;
        for data in copy
            .images
            .iter()
            .chain(&archive.segments)
            .chain(&archive.messages)
        {
            put(store, data)?;
        }
        put(store, &archive.index.bytes().map_err(|_| Error::Invalid)?)?;
        put(store, &copy.receipt)?;
    }
    let manifest = Snapshot {
        dataset: scope.dataset.into(),
        origin: request.device.source().clone(),
        sync_id: scope.sync_id.into(),
        native_project: scope.native_project.into(),
        snapshot: snapshot.clone(),
        skipped: outcome.skipped.len(),
        members,
    };
    let v = VersionRef {
        dataset: scope.dataset.into(),
        device: scope.device.to_string(),
        snapshot,
        manifest: put(store, &bytes(&manifest)?)?,
    };
    c.versions.push(v.clone());
    let root = put(store, &bytes(&c)?)?;
    check()?;
    match store.compare_exchange(&name, request.expected, &root.key()) {
        Err(Storage::Unknown) => return Err(Error::Unknown(v)),
        result => result?,
    }
    outcome.version = Some(v);
    outcome.changed = true;
    Ok(outcome)
}
