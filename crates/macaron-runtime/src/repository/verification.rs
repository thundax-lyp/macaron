//! Reopen published receipts without granting permission to read their contents.
use super::{load, source, Scope};
use crate::{objects::VersionRef, snapshot::model::Member, storage::ObjectStore};
pub(crate) fn verify(
    store: &dyn ObjectStore,
    scope: &Scope,
    v: &VersionRef,
) -> Option<(usize, usize)> {
    verify_members(store, v, &load(store, scope, v).ok()?.members, |_, _| {})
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
        let copy = reopen_member(store, v, member)?;
        let query_only = copy.masked_count() > 0;
        visit(member, copy.masked_count());
        restricted += usize::from(query_only);
        total = total.checked_add(copy.masked_count())?;
    }
    Some((total, restricted))
}

pub(super) fn reopen_member(
    store: &dyn ObjectStore,
    v: &VersionRef,
    member: &Member,
) -> Option<crate::redaction::Opened> {
    crate::redaction::reopen(store, &member.receipt, &source(&member.thread, &v.snapshot)).ok()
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

pub(super) fn impact(report: Report, partial: bool) -> Value {
    let mut unknown = partial;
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
    json!({"issues":issues,"unknown":unknown})
}
