use super::*;

// Only the checked name may differ from the handoff. Preserve every other
// field and compare both original and inline renditions as before.
pub(super) fn compare_handoff(
    platform: Platform,
    store: &Local,
    (scope, parent): (Scope<'_>, &VersionRef),
    peer: &Member,
    confirmed: Option<&str>,
    latest: &VerifiedHistory,
) -> Option<(bool, crate::project::ProjectInfo)> {
    let snap = load(store, &scope, parent).ok()?;
    let member = snap.member(&peer.thread)?;
    let info = VerifiedHistory::handoff_info(member.info.clone(), confirmed);
    let (previous, _) = verified_history(platform, store, &snap, member, Some(info))?;
    Some((previous.same(latest), snap.project))
}
// A peer may have republished our exact original alongside its own sessions.
pub(in crate::sync) fn returned_digest(
    platform: Platform,
    store: &Local,
    catalog: &Catalog,
    (remote, peer): (&Snapshot, &Member),
    (prior, original): (&Snapshot, &Member),
    confirmed: Option<&str>,
) -> Option<(VerifiedHistory, crate::redaction::Opened)> {
    let thread = &peer.thread;
    (original.thread == *thread).then_some(())?;
    let (version, info) =
        VerifiedHistory::echo_origin(thread, peer.info.clone(), &catalog.versions)?;

    let (echoed, _) = verified_history(platform, store, remote, peer, Some(info))?;
    let (local, copy) = verified_history(platform, store, prior, original, None)?;
    if !local.matches_echo(&echoed) {
        return None;
    }
    let scope = Scope::project(catalog, &version.dataset, version.device.parse().ok()?);
    let (same, _) = compare_handoff(platform, store, (scope, version), peer, confirmed, &local)?;
    same.then_some((local, copy))
}

use crate::lineage::VerifiedHistory;
pub(super) use formal::ReusedImages;

// Compare the same rendition that restore prepends. A local locator is only
// an occurrence identifier. It must never be opened as a new upload.
pub(super) fn verified_history(
    platform: Platform,
    store: &Local,
    snap: &Snapshot,
    member: &Member,
    info: Option<ThreadInfo>,
) -> Option<(VerifiedHistory, crate::redaction::Opened)> {
    let (copy, media) = verification::original(store, &snap.snapshot, member)?;
    let records = copy.query();
    let info = info.unwrap_or_else(|| member.info.clone());
    let proof = VerifiedHistory::from_records(info, records, || {
        rendition(platform, store, &member.thread, records, media)
    })?;
    Some((proof, copy))
}
// Readback uses the same occurrence, grant and embedded-byte checks as planning.
pub(super) fn rendition(
    platform: Platform,
    store: &Local,
    thread: &str,
    records: &[crate::objects::Record],
    media: &MediaIndex,
) -> Option<(Vec<Value>, ReusedImages)> {
    let mut images = ReusedImages::new();
    let mut events = Vec::new();
    for (record, group) in crate::objects::Record::with_grants(records, media.grants())? {
        let mut event = record.event.clone();
        for (slot, crate::media::ArchivedGrant(grant)) in group.iter().enumerate() {
            let expected = grant.expected();
            let pos = &expected.position;
            if expected.missing || pos.thread != thread {
                return None;
            }
            let bytes = crate::media::read(platform, store, record, slot, grant).ok()?;
            let url = crate::media_restore::convert(platform, &bytes, false).ok()?;
            match pos.kind {
                crate::assets::Kind::LocalImage => {
                    let name = record.event["item"].pointer(&pos.pointer)?.as_str()?;
                    if images
                        .insert(pos.clone(), (name.into(), expected.blob.clone()))
                        .is_some()
                    {
                        return None;
                    }
                    *event["item"].pointer_mut(pos.pointer.strip_suffix("/path")?)? =
                        json!({"type":"image","url":url});
                }
                crate::assets::Kind::Inline
                    if event["item"].pointer(&pos.pointer)?.as_str()? == url => {}
                _ => return None,
            }
        }
        events.push(event);
    }
    Some((events, images))
}

// Backup includes project coverage in the business tag. A sibling addition
// can change that tag without changing this thread. Verify the entire span.
pub(super) fn verify_span(
    platform: Platform,
    store: &Local,
    c: &Catalog,
    row: &Baseline,
    (v, s, member): (&VersionRef, &Snapshot, &Member),
) -> Option<()> {
    let id = row.thread();
    let span = row.publication().span(v, &c.versions)?;
    let (_, prior) = span.split_last()?;
    let scope = Scope::project(c, &v.dataset, v.device.parse().ok()?);
    let (latest, _) = verified_history(platform, store, s, member, None)?;
    // A field-only save pins the last local publication checked before the
    // native write. Its prefix was verified on that write. Every later backup
    // must carry the confirmed value, including all intermediate versions.
    let checked = if let Some(state) = row.archive().filter(|a| a.checked.is_some()) {
        let at = state.checked.as_ref()?.position(span)?;
        if state.pending.is_some() || (at < prior.len() && member.info.archived? != state.common) {
            return None;
        }
        Some(at)
    } else {
        None
    };
    for (index, previous) in prior.iter().enumerate() {
        let snap = scope.syncable(store, previous)?;
        let old = snap.member(id)?;
        if checked.is_none_or(|at| index > at) && old.info.archived != member.info.archived {
            return None;
        }
        let (history, _) = verified_history(platform, store, &snap, old, None)?;
        if (row.publication() == previous && !row.matches_member(old))
            || !history.same(&latest)
            || old.original.as_ref()?.cwd != member.original.as_ref()?.cwd
        {
            return None;
        }
    }
    Some(())
}
