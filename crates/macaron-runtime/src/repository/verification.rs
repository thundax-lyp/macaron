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
