//! Prepare, confirm and publish authorized selections.
use crate::{
    assets::{Gap, Uploads},
    capture::{History, Project},
    identity::Device,
    media,
    media_restore::Expected,
    objects::{decode, encode, ObjectRef, VersionRef},
    reader::Pin,
    redaction::{Copy, Defaults, Operation},
    review::{self, Content, Decision, Item, Mode, Notice, Plan, Protection, Representation},
    risk,
    segments::{self, Source},
    storage::{Error as Storage, Key, Memory, ObjectStore},
    versions::FORMAT,
};
use macaron_core::storage::local::Platform;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[cfg(test)]
use crate::query as history;
use crate::{
    project::ProjectInfo,
    session::{thread_info, TurnTime},
    snapshot::model::*,
};
use crate::{protection::comparison::tag, repository::*};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use crate::{query::offline, restore, sync::sources};
pub use crate::{
    repository::Scope,
    snapshot::model::{Error, Skip},
};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod formal;
mod preparation;
use preparation::{prepare, stage_project};

mod selection;

use selection::*;
#[cfg(test)]
mod media_tests;
/// All errors are non-success. Never retry Storage(Unknown) or Unknown.
/// Confirm covers the frozen selection and target. The caller must recheck
/// authorization in the decision callback and hold it through publication.
/// Only complete threads are included. Skips never imply deletion.
pub fn publish(
    platform: Platform,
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
        (platform, uploads),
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
        Decision::Confirm => commit(store, request, prepared, false),
    }
}

mod confirmation;
pub use confirmation::{review_local, Action, Preview, Review, Reviewed};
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

struct Staged {
    copy: Copy,
    text: Vec<u8>,
    original: Vec<u8>,
    member: Member,
}

fn input(h: &History) -> risk::Input<'_> {
    risk::Input::Authorized {
        display: false,
        source: risk::Source::History(h),
    }
}

fn collect(
    platform: Platform,
    history: &History,
    uploads: &mut dyn Uploads,
    allow: &impl Fn(&Expected) -> bool,
    preserve: bool,
) -> std::result::Result<(Memory, media::Report), Skip> {
    let mut scratch = Memory::default();
    let report = media::collect(platform, history, uploads, &mut scratch).map_err(Skip::Media)?;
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
        return Err(Skip::Review(review::Skip::Unchecked));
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
    platform: Platform,
    source: Source,
    mut scratch: Memory,
    report: media::Report,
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
    crate::redaction::stage(platform, &scratch, &root, &source, Some(&permit), preserve)
        .map_err(|_| Skip::Mask)
}

struct Selected {
    member: Member,
    copy: Copy,
}

struct Prepared {
    sides: Vec<crate::snapshot::model::Side>,
    local_pair: bool,
    publication: Publication,
    notice: Notice,
    selected: Vec<Selected>,
    outcome: Outcome,
    info: ProjectInfo,
    catalog: Catalog,
    matching_tip: Option<Snapshot>,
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

fn commit(
    store: &mut dyn ObjectStore,
    request: Request,
    prepared: Prepared,
    with_marker: bool,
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
    let (mut outcome, v, catalog, root) = stage_project(store, &request, prepared, true, vec![])?;
    check_device(&request, &name)?;
    if request.expected.is_none() {
        put_checked(store, Key::Named(closed), &bytes(&root)?)?;
    }
    if with_marker {
        publication::stage_marker(store, &catalog, &v, root.clone())?;
    }
    publication::publish_root(store, request.expected, &root, &v, scope)?;
    outcome.version = Some(v);
    outcome.changed = true;
    Ok(outcome)
}
