//! Project catalogs and atomic Local device directory. Bind the trusted store and Scope to the
//! current principal outside the archive. Never infer authorization from a
//! catalog, query, captured metadata or the presence of a blob.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod formal;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod offline;
pub mod published;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod restore;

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
    storage::{Error as Storage, Key, Memory, ObjectStore},
    versions_a::FORMAT,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use uuid::Uuid;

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

pub struct Request<'a> {
    pub scope: Scope<'a>,
    pub device: &'a Device,
    /// Canonical authorized target, including account. Never persisted.
    pub destination: &'a str,
    /// Fresh operation ID. Reconcile an unknown outcome by exact VersionRef.
    pub snapshot: Uuid,
    /// Stable random 256-bit secret from the trusted caller, private to this
    /// device and target. Never derive from public IDs or keep in the archive.
    pub comparison_key: &'a [u8; 32],
    /// None requires an empty target or its matching unfinished intent.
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
    InvalidMetadata,
    InvalidTurns,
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

mod directory;
mod model;
pub use model::*;
mod preparation;
use preparation::*;
mod selection;
use selection::*;
pub(crate) mod publication;
use publication::commit;
fn turns(history: &History) -> Result<Vec<TurnInfo>> {
    let mut seen = HashSet::new();
    history
        .turns
        .iter()
        .map(|turn| {
            let id = turn["id"].as_str().ok_or(Error::Invalid)?;
            // IDs join records to pages. Masking one would break that association.
            if !clean(id) || !seen.insert(id) {
                return Err(Error::Invalid);
            }
            let Some(status @ ("completed" | "failed" | "interrupted")) = turn["status"].as_str()
            else {
                return Err(Error::Invalid);
            };
            Ok(TurnInfo {
                inherited: field(turn, "macaronInherited")?,
                id: id.into(),
                status: status.into(),
                started_at: field(turn, "startedAt")?,
                completed_at: field(turn, "completedAt")?,
                duration_ms: field(turn, "durationMs")?,
            })
        })
        .collect()
}

// Only typed, portable fields cross this boundary. Discard the whole field
// on a hit, including any multiline continuation or escaped value.
fn mask(value: &mut String, summary: &mut risk::Summary) -> usize {
    let mut hits = 0;
    risk::locate("", value, |category, _| {
        *summary.counts.entry(category).or_default() += 1;
        hits += 1;
    });
    if hits > 0 {
        // Match the manifest encoding, excluding only the two JSON delimiters.
        let encoded = encode(value).expect("a String always serializes to JSON");
        *value = "*".repeat(encoded.len() - 2);
    }
    hits
}

// HMAC-SHA256 with a fixed 32-byte key. A public hash (even salted) would
// let a reader test guesses for a short masked value offline.
fn tag(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    let pad = |byte| {
        let mut block = [byte; 64];
        for (slot, k) in block.iter_mut().zip(key) {
            *slot ^= k;
        }
        Sha256::new().chain_update(block)
    };
    pad(0x5c)
        .chain_update(pad(0x36).chain_update(data).finalize())
        .finalize()
        .into()
}

fn clean(id: &str) -> bool {
    let mut safe = !id.trim().is_empty() && !id.contains(char::is_control);
    risk::locate("", id, |_, _| safe = false);
    safe
}

impl Scope<'_> {
    fn name(&self) -> Result<String> {
        if self.threads.is_empty() {
            return Err(Error::Denied);
        }
        self.project_name()
    }

    // Internal catalog access is independent of thread read authorization.
    fn project_name(&self) -> Result<String> {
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

fn reference(dataset: &str, id: Uuid) -> String {
    format!("device:{id}:{:x}", Sha256::digest(dataset))
}
fn catalog(store: &dyn ObjectStore, scope: &Scope) -> Result<Catalog> {
    let head = store.read_ref(&scope.name()?)?;
    catalog_at(store, scope, &head)
}

fn catalog_at(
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

fn load(store: &dyn ObjectStore, scope: &Scope, v: &VersionRef) -> Result<Snapshot> {
    let data = store.get(&v.manifest.key())?;
    parse_snapshot(&data, scope, v)
}

fn parse_snapshot(data: &[u8], scope: &Scope, v: &VersionRef) -> Result<Snapshot> {
    let s: Snapshot = decode(data).map_err(|_| Error::Invalid)?;
    let mut seen = HashSet::new();
    if ObjectRef::seal(data) != v.manifest
        || s.snapshot != v.snapshot
        || s.origin.id() != scope.device
        || s.dataset != scope.dataset
        || s.sync_id != scope.sync_id
        || s.native_project != scope.native_project
        || (s.members.is_empty() && s.publication.is_none())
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

fn member_grant(version: &VersionRef, member: Member) -> Grant {
    Grant {
        source: source(&member.thread, &version.snapshot),
        pin: Pin::Receipt(member.receipt),
        gaps: vec![],
    }
}

fn resolve(
    store: &dyn ObjectStore,
    scope: &Scope,
    version: &VersionRef,
    thread: &str,
) -> Result<(ProjectInfo, Member)> {
    if !scope.threads.contains(&thread) || !versions(store, scope)?.contains(version) {
        return Err(Error::Denied);
    }
    let s = load(store, scope, version)?;
    let member = s
        .members
        .into_iter()
        .find(|m| m.thread == thread)
        .ok_or(Error::Denied)?;
    Ok((s.project, member))
}

fn put(store: &mut dyn ObjectStore, bytes: &[u8]) -> Result<ObjectRef> {
    let pin = ObjectRef::seal(bytes);
    put_checked(store, pin.key(), bytes)?;
    Ok(pin)
}

fn put_checked(store: &mut dyn ObjectStore, key: Key, bytes: &[u8]) -> Result<()> {
    store.put(&key, bytes)?;
    if store.get(&key)? != bytes {
        return Err(Error::Invalid);
    }
    Ok(())
}

struct Staged {
    copy: Copy,
    text: Vec<u8>,
    original: Vec<u8>,
    member: Member,
    same_business: bool,
}

fn input(h: &History) -> risk::Input<'_> {
    risk::Input::Authorized {
        display: false,
        source: risk::Source::History(h),
    }
}

fn collect(
    history: &History,
    uploads: &mut dyn Uploads,
    allow: &impl Fn(&Expected) -> bool,
    preserve: bool,
) -> std::result::Result<(Memory, media_a::Report), Skip> {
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
            g.expected().position.pointer.ends_with("/data")
                || g.expected().position.pointer.ends_with("/imageUrl")
                || matches!(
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
    for grant in &report.grants {
        if grant.expected().missing && !preserve {
            return Err(Skip::Media(Gap::Eligible404));
        }
        if !allow(grant.expected()) {
            return Err(Skip::Media(Gap::Denied));
        }
    }
    Ok((scratch, report))
}

fn stage(
    source: Source,
    mut scratch: Memory,
    report: media_a::Report,
    preserve: bool,
    raw: Option<&crate::capture::Fragments>,
) -> std::result::Result<Copy, Skip> {
    let permit = report.permit.ok_or(Skip::Mask)?;
    let archive = segments::encode_entries(source.clone(), &report.records, 1024 * 1024, raw)
        .map_err(|_| Skip::Mask)?;
    for bytes in archive.segments.iter().chain(&archive.messages) {
        put(&mut scratch, bytes).map_err(|_| Skip::Mask)?;
    }
    let index = archive.index.bytes().map_err(|_| Skip::Mask)?;
    let root = put(&mut scratch, &index).map_err(|_| Skip::Mask)?;
    crate::redaction::stage(&scratch, &root, &source, Some(&permit), preserve)
        .map_err(|_| Skip::Mask)
}

fn field<T: serde::de::DeserializeOwned>(m: &serde_json::Value, key: &str) -> Result<Option<T>> {
    serde_json::from_value(m[key].clone()).map_err(|_| Error::Invalid)
}

fn bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    encode(value).map_err(|_| Error::Invalid)
}

// Reserve one immutable slot per target, before any payload. A second
// immutable slot closes retries BEFORE a CAS can possibly take effect.
// Losing the device ref therefore cannot reopen a completed bootstrap.
const INTENT: &str = "backup:first";
const CLOSED: &str = "backup:first:closed";

fn bootstrap(store: &dyn ObjectStore, name: &str, intent: &[u8], closed: &str) -> Result<()> {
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
    let prepared = prepare(
        store,
        &request,
        project,
        uploads,
        allow_image,
        (CLOSED, false, Protection::Plain),
        None,
    )?;
    if prepared.selected.is_empty() {
        return Ok(prepared.outcome);
    }
    match decide(&prepared.notice) {
        Decision::Cancel => Err(Error::Cancelled),
        Decision::Defer => Err(Error::Paused),
        Decision::Confirm => commit(store, request, prepared),
    }
}

mod confirmation;
pub use confirmation::{review_local, Action, Preview, Review, Reviewed};

struct Selected {
    member: Member,
    copy: Copy,
    same_business: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Publication {
    Mask,
    Original,
}

struct Prepared {
    local_pair: bool,
    publication: Publication,
    notice: Notice,
    selected: Vec<Selected>,
    outcome: Outcome,
    info: ProjectInfo,
    catalog: Catalog,
    previous: Option<Snapshot>,
    intent: [u8; 32],
    closed: String,
}

fn check_device(request: &Request, name: &str) -> Result<()> {
    let scope = &request.scope;
    let ns = request
        .device
        .namespace(scope.dataset)
        .map_err(|_| Error::Denied)?;
    if ns.device_ref() != name || !clean(request.device.source().name()) {
        return Err(Error::Denied);
    }
    Ok(())
}

#[test]
fn comparison_tag_matches_rfc4231_case_one() {
    // Zero padding a short HMAC key to 32 bytes preserves its block.
    let mut key = [0; 32];
    key[..20].fill(0x0b);
    assert_eq!(
        tag(&key, b"Hi There"),
        [
            0xb0, 0x34, 0x4c, 0x61, 0xd8, 0xdb, 0x38, 0x53, 0x5c, 0xa8, 0xaf, 0xce, 0xaf, 0x0b,
            0xf1, 0x2b, 0x88, 0x1d, 0xc2, 0x00, 0xc9, 0x83, 0x3d, 0xa7, 0x26, 0xe9, 0x37, 0x6c,
            0x2e, 0x32, 0xcf, 0xf7
        ]
    );
}

pub mod history;

#[cfg(test)]
mod media_tests;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod sources;
