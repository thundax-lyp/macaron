//! Reopen published receipts without granting permission to read their contents.
use super::{load, source, Scope};
use crate::{objects::VersionRef, snapshot::model::Member, storage::ObjectStore};
pub(crate) fn verify(
    store: &dyn ObjectStore,
    scope: &Scope,
    v: &VersionRef,
) -> Option<super::Snapshot> {
    let snapshot = load(store, scope, v).ok()?;
    verify_members(store, v, snapshot.members(), |_, _| {})?;
    Some(snapshot)
}

pub(crate) fn verify_members(
    store: &dyn ObjectStore,
    v: &VersionRef,
    members: &[Member],
    mut visit: impl FnMut(&Member, usize),
) -> Option<(usize, usize)> {
    let mut restricted = 0;
    let mut total = 0usize;
    for member in members {
        // Business comparison omits root redactions. The receipt includes them.
        let copy = reopen_member(store, &v.snapshot, member)?;
        let query_only = copy.masked_count() > 0;
        visit(member, copy.masked_count());
        restricted += usize::from(query_only);
        total = total.checked_add(copy.masked_count())?;
    }
    Some((total, restricted))
}

pub(crate) fn reopen_member(
    store: &dyn ObjectStore,
    snapshot: &str,
    member: &Member,
) -> Option<crate::redaction::Opened> {
    crate::redaction::reopen(store, &member.receipt, &source(&member.thread, snapshot)).ok()
}

/// Reopen every time. A valid original still requires the caller's current grant.
pub(crate) fn original<'a>(
    store: &dyn ObjectStore,
    snapshot: &str,
    member: &'a Member,
) -> Option<(
    crate::redaction::Opened,
    &'a crate::snapshot::model::MediaIndex,
)> {
    let copy = reopen_member(store, snapshot, member)?;
    let media = member
        .original
        .as_ref()?
        .verified_media(copy.native_candidate().ok()?)?;
    Some((copy, media))
}

use crate::{
    objects::{Issue, Object, Problem, Report},
    segments,
};
use serde_json::{json, Value};

pub(super) fn inspect(
    store: &dyn ObjectStore,
    project: &str,
    member: &Member,
    images: bool,
    report: &mut Report,
) -> super::Result<Option<Vec<crate::objects::Record>>> {
    let source = source(&member.thread, &report.version.snapshot);
    let mut issue = |object, expected: &crate::objects::ObjectRef, problem| {
        report.issues.push(Issue {
            project: Some(project.into()),
            thread: Some(member.thread.clone()),
            revision: Some(source.revision.clone()),
            object,
            expected: expected.clone(),
            problem,
        });
        true
    };
    let Ok(receipt) = crate::redaction::read_receipt(store, &member.receipt) else {
        issue(Object::Receipt, &member.receipt, Problem::Structure);
        return Ok(None);
    };
    let result = segments::read_reporting(store, &receipt.index, &source, images, &mut issue);
    Ok(match result {
        Err(segments::Fault::Asset(..)) if !images => return Err(super::Error::Denied),
        Ok(history) if !history.records.is_empty() => Some(history.records),
        Err(
            segments::Fault::Asset(..) | segments::Fault::Segment(..) | segments::Fault::Record(_),
        ) => None,
        _ => {
            issue(Object::History, &receipt.index, Problem::Structure);
            None
        }
    })
}

pub(super) fn impact(
    report: Report,
    partial: bool,
    incomplete_sides: std::collections::BTreeSet<&str>,
) -> Value {
    let mut unknown = partial || !incomplete_sides.is_empty();
    let mut issues = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for i in report.issues {
        if i.problem == Problem::IncompleteProjection {
            issues.push(json!({"threadId":i.thread,"kind":"incompleteProjection"}));
            continue;
        }
        let kind = match i.object {
            Object::Messages(_) => "messageIndex",
            Object::Asset { .. } => "dependency",
            Object::Segment(_) => {
                unknown = true;
                "body"
            }
            Object::Receipt => {
                unknown = true;
                "receipt"
            }
            _ => {
                unknown = true;
                "historyIndex"
            }
        };
        if !seen.insert((i.thread.clone(), kind, i.expected.sha256)) {
            continue;
        }
        let digest = i.expected.sha256.map(|b| format!("{b:02x}")).concat();
        issues.push(json!({"threadId":i.thread,"kind":kind,"sha256":digest}));
    }
    for main in incomplete_sides {
        issues.push(json!({"threadId":main,"kind":"sideDependency"}));
    }
    json!({"issues":issues,"unknown":unknown})
}

use crate::{
    objects::{decode, encode, ObjectRef},
    project::ProjectInfo,
    snapshot::model::Side,
};

/// Walk the exact archive closure, including message tables and attachment blobs.
/// Callers may stage immutable objects, but must not commit before this succeeds.
pub(crate) fn visit_objects(
    store: &dyn ObjectStore,
    project: &ProjectInfo,
    m: &Member,
    opened: &crate::redaction::Opened,
    mut visit: impl FnMut(&[u8]) -> Option<()>,
) -> Option<()> {
    let mut add = |r: &ObjectRef| {
        let raw = crate::objects::read(store, r).ok()?;
        visit(&raw)?;
        Some(raw)
    };
    let receipt: Value = decode(&add(&m.receipt)?).ok()?;
    let root: ObjectRef = serde_json::from_value(receipt["index"].clone()).ok()?;
    let index: segments::Index = decode(&add(&root)?).ok()?;
    let mut content = Vec::new();
    for part in index.parts {
        content.extend(add(&part.segment)?);
        add(&serde_json::from_value(part.messages["object"].clone()).ok()?)?;
    }
    content.extend(encode(&(project.business(), &m.info)).ok()?);
    m.content.verify(&content).ok()?;
    for record in opened.query() {
        for a in &record.assets {
            add(&a.blob)?;
        }
    }
    Some(())
}

pub(crate) fn visit_sides(
    store: &dyn ObjectStore,
    sides: &[Side],
    mut visit: impl FnMut(&[u8]) -> Option<()>,
) -> Option<()> {
    for side in sides {
        visit_side(store, side, true, &mut visit)?;
    }
    Some(())
}

pub(super) fn visit_side(
    store: &dyn ObjectStore,
    side: &Side,
    images: bool,
    visit: impl FnMut(&[u8]) -> Option<()>,
) -> Option<()> {
    let member = &side.member;
    let opened = crate::redaction::reopen_scoped(
        store,
        &member.receipt,
        &source(&member.thread, &side.version.snapshot),
        images,
    )
    .ok()?;
    member
        .original
        .as_ref()?
        .verified_media(opened.native_candidate().ok()?)?;
    if !opened.degraded().is_empty() {
        return None;
    }
    visit_objects(store, &side.project, member, &opened, visit)
}

pub(crate) fn verify_sides(store: &dyn ObjectStore, sides: &[Side]) -> Option<()> {
    visit_sides(store, sides, |_| Some(()))
}
