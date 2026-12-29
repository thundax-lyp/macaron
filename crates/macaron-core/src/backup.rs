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
#[derive(Clone, Serialize, Deserialize)]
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
    // Independent of restoration eligibility. A clean default-mask capture
    // and a deliberate original publication can contain identical records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    publication: Option<Publication>,
    created_at_ms: Option<i64>,
    dataset: String,
    origin: Origin,
    sync_id: String,
    native_project: String,
    snapshot: String,
    project: ProjectInfo,
    members: Vec<Member>,
    skipped: usize,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    // Source time is descriptive only. Keep it outside both comparison inputs.
    updated_at: Option<i64>,
    thread: String,
    business: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original: Option<Original>,
    info: ThreadInfo,
    receipt: ObjectRef,
    content: ObjectRef,
    // Comparison count only. The receipt also counts masked roots.
    masked: usize,
}

// Set only after the staged representation independently reopens with
// exactly the same records, turn metadata, roots and native cwd.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Original {
    #[serde(default, skip_serializing_if = "MediaIndex::absent")]
    media: MediaIndex,
    cwd: String,
    records: ObjectRef,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
enum MediaIndex {
    #[default]
    #[serde(skip)]
    Absent,
    V1(Vec<media_a::ArchivedGrant>),
}
impl Original {
    fn verified_media(&self, records: &[crate::objects::Record]) -> Option<&MediaIndex> {
        (self.records == self.media.seal(records).ok()?).then_some(&self.media)
    }
}
impl MediaIndex {
    fn absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
    // Bind the index to the proof. Removing it cannot turn a V1 proof into
    // an unindexed pre-upgrade record even if the outer catalog is rebuilt.
    fn seal(&self, records: &[crate::objects::Record]) -> Result<ObjectRef> {
        Ok(ObjectRef::seal(&match self {
            Self::Absent => bytes(&records)?,
            Self::V1(grants) => {
                if grants.is_empty()
                    || grants.len() != records.iter().map(|r| r.assets.len()).sum::<usize>()
                {
                    return Err(Error::Invalid);
                }
                bytes(&("media-v1", records, self))?
            }
        }))
    }
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProjectInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub roots: Option<Vec<String>>,
    pub archived: Option<bool>,
}

impl ProjectInfo {
    // Roots describe the captured binding, not the project version.
    fn business(&self) -> (Option<&str>, Option<&str>, Option<bool>) {
        (self.name.as_deref(), self.title.as_deref(), self.archived)
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ThreadInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub archived: Option<bool>,
    /// Native order, including empty pages. Older snapshots lack this information.
    pub turns: Option<Vec<TurnInfo>>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TurnInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited: Option<OriginTurn>,
    pub id: String,
    pub status: String,
    pub started_at: Option<TurnTime>,
    pub completed_at: Option<TurnTime>,
    pub duration_ms: Option<i64>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(untagged)]
pub enum TurnTime {
    Integer(i64),
    Text(String),
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginTurn {
    dataset: String,
    device: String,
    snapshot: String,
    thread: String,
    turn: String,
}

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
    let s: Snapshot = decode(&data).map_err(|_| Error::Invalid)?;
    let mut seen = HashSet::new();
    if ObjectRef::seal(&data) != v.manifest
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

fn thread_info(h: &History) -> std::result::Result<ThreadInfo, Skip> {
    Ok(ThreadInfo {
        name: field(&h.metadata, "name").map_err(|_| Skip::InvalidMetadata)?,
        title: field(&h.metadata, "title").map_err(|_| Skip::InvalidMetadata)?,
        archived: h.archived,
        turns: Some(turns(h).map_err(|_| Skip::InvalidTurns)?),
    })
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

fn prepare(
    store: &dyn ObjectStore,
    request: &Request,
    project: &Project,
    uploads: &mut dyn Uploads,
    allow_image: impl Fn(&Expected) -> bool,
    (closed, preserve, protection): (&str, bool, Protection),
    batch: Option<(Catalog, &[Member])>,
) -> Result<Prepared> {
    let scope = &request.scope;
    let name = if batch.is_some() && project.threads.is_empty() {
        scope.project_name()?
    } else {
        scope.name()?
    };
    check_device(request, &name)?;
    if request.destination.trim().is_empty() {
        return Err(Error::Invalid);
    }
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
    let intent = tag(
        request.comparison_key,
        &bytes(&(
            INTENT,
            &name,
            scope.sync_id,
            scope.native_project,
            request.destination,
        ))?,
    );
    if batch.is_none() && request.expected.is_none() {
        bootstrap(store, &name, &intent, closed)?;
    }
    let mut coverage = scope.threads.to_vec();
    let c = if let Some((c, carry)) = batch {
        if project.threads.is_empty() {
            coverage.clear()
        }
        coverage.extend(carry.iter().map(|m| m.thread.as_str()));
        c
    } else {
        match request.expected {
            None => Catalog {
                format: FORMAT,
                sync_id: scope.sync_id.into(),
                native_project: scope.native_project.into(),
                versions: vec![],
            },
            Some(n) => {
                if store.get(&Key::Named(INTENT.into()))? != intent {
                    return Err(Error::Denied);
                }
                // Legacy writers must never flatten a multi-project head,
                // even when a project's length happens to equal the CAS counter.
                let head = store.read_ref(&name)?;
                decode::<Catalog>(&store.get(&head.object)?).map_err(|_| Error::Invalid)?;
                let c = catalog_at(store, scope, &head)?;
                if c.versions.len() as u64 != n || c.versions.iter().any(|v| v.snapshot == snapshot)
                {
                    return Err(Storage::Conflict.into());
                }
                c
            }
        }
    };
    let mut outcome = Outcome {
        version: None,
        changed: false,
        skipped: vec![],
    };
    let previous = c
        .versions
        .last()
        .map(|v| load(store, scope, v))
        .transpose()?;
    let prior: std::collections::HashMap<_, _> = previous
        .iter()
        .flat_map(|s| &s.members)
        .map(|m| (m.thread.as_str(), m.business))
        .collect();
    coverage.sort_unstable();
    let m = &project.metadata;
    let mut info = ProjectInfo {
        name: field(m, "name")?,
        title: field(m, "title")?,
        roots: match m["roots"].as_array() {
            Some(rows) if rows.iter().all(|r| r.is_object()) => Some(
                rows.iter()
                    .map(|r| r["path"].as_str().map(str::to_owned).ok_or(Error::Invalid))
                    .collect::<Result<_>>()?,
            ),
            _ => field(m, "roots")?,
        },
        archived: field(m, "archived")?,
    };
    let context = tag(
        request.comparison_key,
        &bytes(&("backup:business", &intent, &coverage, info.business()))?,
    );
    let pristine_info = bytes(&info)?;
    let mut project_risks = risk::Summary::default();
    let project_hits: usize = info
        .name
        .iter_mut()
        .chain(&mut info.title)
        .map(|s| mask(s, &mut project_risks))
        .sum();
    let root_hits: usize = info
        .roots
        .iter_mut()
        .flatten()
        .map(|s| mask(s, &mut project_risks))
        .sum();
    if preserve {
        info = decode(&pristine_info).map_err(|_| Error::Invalid)?;
    }
    let mut staged = vec![];
    for history in &project.threads {
        let id = history.metadata["id"].as_str().ok_or(Error::Denied)?;
        let mut thread = match thread_info(history) {
            Ok(t) => t,
            Err(reason) => {
                outcome.skipped.push((id.into(), reason));
                continue;
            }
        };
        let (scratch, report) = match collect(history, uploads, &allow_image, preserve) {
            Ok(collected) => collected,
            Err(reason) => {
                outcome.skipped.push((id.into(), reason));
                continue;
            }
        };
        // Compare the authorized input and verified media before transforming
        // it. Even a match must pass review and representation integrity checks.
        let cwd = history.metadata["cwd"].as_str();
        let media = if report.grants.is_empty() {
            MediaIndex::Absent
        } else {
            MediaIndex::V1(
                report
                    .grants
                    .iter()
                    .cloned()
                    .map(media_a::ArchivedGrant)
                    .collect(),
            )
        };
        let records = media.seal(&report.records)?;
        let pristine_thread = thread.clone();
        let original = match &history.raw_entries {
            Some(raw) => bytes(&(&context, id, &thread, &report.records, cwd, &raw.0))?,
            None => bytes(&(&context, id, &thread, &report.records, cwd))?,
        };
        let business = tag(request.comparison_key, &original);
        let same_business = prior.get(id) == Some(&business);
        let mut hits = project_hits
            + thread
                .name
                .iter_mut()
                .chain(&mut thread.title)
                .map(|s| mask(s, &mut risk::Summary::default()))
                .sum::<usize>();
        for turn in thread.turns.iter_mut().flatten() {
            for time in turn.started_at.iter_mut().chain(&mut turn.completed_at) {
                if let TurnTime::Text(text) = time {
                    hits += mask(text, &mut risk::Summary::default());
                }
            }
        }
        if preserve {
            thread = pristine_thread;
            hits = 0;
        }
        match stage(
            source(id, &snapshot),
            scratch,
            report,
            preserve,
            history.raw_entries.as_ref(),
        ) {
            Ok(mut copy) => {
                let business_masked = copy.masked + hits;
                if !preserve {
                    hits += root_hits;
                }
                if hits > 0 {
                    // The query reader derives the whole version's native
                    // eligibility from this receipt, even for clean messages.
                    let mut receipt: serde_json::Value =
                        decode(&copy.receipt).map_err(|_| Error::Invalid)?;
                    copy.masked += hits;
                    receipt["masked"] = copy.masked.into();
                    copy.receipt = bytes(&receipt)?;
                }
                let mut text = copy.archive.segments.concat();
                text.extend(bytes(&(info.business(), &thread))?);
                let content = ObjectRef::seal(&text);
                // Review the full representation, including masked source paths.
                text.extend(bytes(&info.roots)?);
                let provenance = cwd
                    .filter(|path| {
                        copy.masked == 0
                            && (preserve
                                || mask(&mut path.to_string(), &mut risk::Summary::default()) == 0)
                    })
                    .map(|path| Original {
                        media,
                        cwd: path.into(),
                        records,
                    });
                let member = Member {
                    original: provenance,
                    updated_at: history.metadata["updatedAt"].as_i64(),
                    thread: id.into(),
                    business,
                    info: thread,
                    receipt: ObjectRef::seal(&copy.receipt),
                    content,
                    masked: business_masked,
                };
                staged.push(Staged {
                    copy,
                    text,
                    original,
                    member,
                    same_business,
                });
            }
            Err(reason) => outcome.skipped.push((id.into(), reason)),
        }
    }
    let inputs: Vec<_> = project.threads.iter().map(input).collect();
    let mut risks = risk::scan(&inputs);
    for (category, count) in project_risks.counts {
        *risks.counts.entry(category).or_default() += count;
    }
    let selected = select(
        staged,
        request.destination,
        &mut outcome,
        preserve,
        protection,
    )?;
    Ok(Prepared {
        local_pair: false,
        publication: if preserve {
            Publication::Original
        } else {
            Publication::Mask
        },
        notice: Notice {
            risks,
            mode: Mode::Interactive,
            protection,
        },
        selected,
        outcome,
        info,
        catalog: c,
        previous,
        intent,
        closed: closed.into(),
    })
}

// Resolve representation safety before asking the user. This step alone
// grants no permission to publish, even for a fully verified copy.
fn select(
    staged: Vec<Staged>,
    destination: &str,
    outcome: &mut Outcome,
    preserve: bool,
    protection: Protection,
) -> Result<Vec<Selected>> {
    if staged.is_empty() {
        return Ok(vec![]);
    }
    let items: Vec<_> = staged
        .iter()
        .map(|s| Item {
            identity: &s.member.thread,
            content: Content::Text(&s.original),
            display: false,
            representation: if preserve {
                Representation::Original
            } else {
                Representation::VerifiedMask(&s.text)
            },
            requires: &[],
        })
        .collect();
    let plan = || Plan {
        destination,
        protection,
        mode: Mode::Interactive,
        items: &items,
    };
    let pending = review_a::review(plan()).map_err(|_| Error::Invalid)?;

    let approved = pending
        .decide(Decision::Confirm, plan())
        .map_err(|_| Error::Invalid)?;
    for &(i, reason) in approved.skipped() {
        outcome
            .skipped
            .push((staged[i].member.thread.clone(), Skip::Review(reason)));
    }
    let mut keep = vec![false; staged.len()];
    for &(i, _) in approved.writes() {
        keep[i] = true;
    }
    Ok(staged
        .into_iter()
        .zip(keep)
        .filter(|(_, ok)| *ok)
        .map(|(s, _)| Selected {
            member: s.member,
            copy: s.copy,
            same_business: s.same_business,
        })
        .collect())
}

struct Reuse {
    version: VersionRef,
    query_only: HashSet<String>,
}

// Only the adjacent complementary publication is eligible. The keyed business
// digest covers the native input including unmasked records and membership.
// A partial capture or intervening change ends the pair.
fn companion(
    store: &dyn ObjectStore,
    scope: &Scope,
    c: &Catalog,
    tip: &Snapshot,
    want: Publication,
) -> Result<Option<Snapshot>> {
    if tip.publication.is_none()
        || tip.publication == Some(want)
        || tip.skipped != 0
        || c.versions.len() < 2
    {
        return Ok(None);
    }
    let other = load(store, scope, &c.versions[c.versions.len() - 2])?;
    Ok(pair_matches(tip, &other, want).then_some(other))
}
fn pair_matches(tip: &Snapshot, other: &Snapshot, want: Publication) -> bool {
    tip.skipped == 0
        && other.publication == Some(want)
        && other.skipped == 0
        && other.project.archived == tip.project.archived
        && other.project.roots == tip.project.roots
        && other.members.len() == tip.members.len()
        && other
            .members
            .iter()
            .zip(&tip.members)
            .all(|(a, b)| a.thread == b.thread && a.business == b.business)
}

impl Prepared {
    // Roots affect the receipt, but do not create a new business version.
    fn reuse(&self, store: &dyn ObjectStore, scope: &Scope) -> Result<Option<Reuse>> {
        let (Some(last), Some(previous)) = (self.catalog.versions.last(), &self.previous) else {
            return Ok(None);
        };
        let paired = if self.local_pair && self.selected.iter().all(|s| s.same_business) {
            companion(store, scope, &self.catalog, previous, self.publication)?
        } else {
            None
        };
        let (last, previous) = match paired.as_ref() {
            Some(s) => (&self.catalog.versions[self.catalog.versions.len() - 2], s),
            None => (last, previous),
        };
        if previous.publication != Some(self.publication)
            || !self.selected.iter().all(|s| s.same_business)
            || previous.project.business() != self.info.business()
            || previous.skipped != self.outcome.skipped.len()
            || previous.members.len() != self.selected.len()
        {
            return Ok(None);
        }
        let mut members: Vec<_> = self.selected.iter().map(|s| &s.member).collect();
        members.sort_by(|a, b| a.thread.cmp(&b.thread));
        if !previous.members.iter().zip(members).all(|(a, b)| {
            a.thread == b.thread
                && a.business == b.business
                && a.original == b.original
                && a.info == b.info
                && a.content == b.content
                && a.masked == b.masked
        }) {
            return Ok(None);
        }
        let mut query_only = HashSet::new();
        for member in &previous.members {
            let src = source(&member.thread, &last.snapshot);
            let opened = crate::redaction::reopen(store, &member.receipt, &src)
                .map_err(|_| Error::Invalid)?;
            if opened.masked_count() > 0 {
                query_only.insert(member.thread.clone());
            }
        }
        let current = if self.local_pair && scope.threads.is_empty() {
            catalog_at(store, scope, &store.read_ref(&scope.project_name()?)?)?.versions
        } else {
            versions(store, scope)?
        };
        if current != self.catalog.versions {
            return Err(Storage::Conflict.into());
        }
        Ok(Some(Reuse {
            version: last.clone(),
            query_only,
        }))
    }
}

fn commit(store: &mut dyn ObjectStore, request: Request, prepared: Prepared) -> Result<Outcome> {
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

fn stage_project(
    store: &mut dyn ObjectStore,
    request: &Request,
    prepared: Prepared,
    bootstrap_first: bool,
    carried: Vec<Member>,
) -> Result<(Outcome, VersionRef, Catalog, ObjectRef)> {
    let scope = &request.scope;
    let Prepared {
        selected,
        outcome,
        info,
        catalog: mut c,
        intent,
        closed,
        ..
    } = prepared;
    let snapshot = request.snapshot.to_string();
    let mut members: Vec<_> = selected.iter().map(|s| s.member.clone()).collect();
    members.extend(carried);
    members.sort_by(|a, b| a.thread.cmp(&b.thread));
    if bootstrap_first && request.expected.is_none() {
        let name = scope.name()?;
        bootstrap(store, &name, &intent, &closed)?;
        put_checked(store, Key::Named(INTENT.into()), &intent)?;
    }
    for item in &selected {
        let copy = &item.copy;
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
        publication: Some(prepared.publication),
        created_at_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|d| d.as_millis().try_into().ok()),
        dataset: scope.dataset.into(),
        origin: request.device.source().clone(),
        sync_id: scope.sync_id.into(),
        native_project: scope.native_project.into(),
        snapshot: snapshot.clone(),
        skipped: outcome.skipped.len(),
        project: info,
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
    Ok((outcome, v, c, root))
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod sources;
