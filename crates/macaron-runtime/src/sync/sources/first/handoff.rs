use super::*;

// The peer may already have acknowledged our pending title before we next sync.
pub(super) fn confirmed_title(
    row: &Value,
    local: &Snapshot,
    peer: &Member,
    version: &VersionRef,
) -> bool {
    peer.info.name.is_some()
        && (row[8] == json!([title_key(&peer.info.name), null])
            || row[8][1]["device"] == version.device)
        && local.members().iter().any(|m| {
            m.thread == peer.thread && m.info.name == peer.info.name && row[3] == json!(m.business)
        })
}
// Only the checked name may differ from the handoff. Preserve every other
// field and compare both original and inline renditions as before.
pub(super) fn handoff_history(
    platform: Platform,
    store: &Local,
    snap: &Snapshot,
    peer: &Member,
    confirmed: bool,
) -> Option<VerifiedHistory> {
    let mut info = snap
        .members()
        .iter()
        .find(|m| m.thread == peer.thread)?
        .info
        .clone();
    if confirmed {
        info.name = peer.info.name.clone();
    }
    verified_history(platform, store, snap, &peer.thread, Some(&info))
}
// A peer may have republished our exact original alongside its own sessions.
pub(super) fn returned_digest(
    platform: Platform,
    store: &Local,
    catalog: &Catalog,
    peer: &Member,
    remote: &Snapshot,
    prior: &Snapshot,
    confirmed: bool,
) -> Option<VerifiedHistory> {
    let thread = &peer.thread;
    let mut info = peer.info.clone();
    let turns = info.turns.as_mut()?;
    if turns.is_empty() {
        return None;
    }
    let snapshot = &turns.first()?.inherited.as_ref()?.snapshot;

    let version = catalog.versions.iter().find(|v| &v.snapshot == snapshot)?;
    for t in turns {
        let origin = t.inherited.take()?;
        if origin.dataset != version.dataset
            || origin.device != version.device
            || origin.snapshot != version.snapshot
            || origin.thread != *thread
            || origin.turn != t.id
        {
            return None;
        }
    }

    let echoed = verified_history(platform, store, remote, thread, Some(&info))?;
    let local = verified_history(platform, store, prior, thread, None)?;
    if !echoed.images.is_empty() || local.inline != echoed.inline {
        return None;
    }
    let original = load(
        store,
        &crate::repository::Scope::project(catalog, &version.dataset, version.device.parse().ok()?),
        version,
    )
    .ok()?;
    let source = handoff_history(platform, store, &original, peer, confirmed)?;
    (source.native == local.native && source.inline == local.inline).then_some(local)
}

pub(super) type ReusedImages =
    std::collections::HashMap<crate::assets::Position, (String, ObjectRef)>;
pub(super) struct VerifiedHistory {
    pub(super) native: [u8; 32],
    pub(super) inline: [u8; 32],
    pub(super) images: ReusedImages,
}

// Compare the same rendition that restore prepends. A local locator is only
// an occurrence identifier. It must never be opened as a new upload.
pub(super) fn verified_history(
    platform: Platform,
    store: &Local,
    snap: &Snapshot,
    thread: &str,
    info: Option<&ThreadInfo>,
) -> Option<VerifiedHistory> {
    let member = snap.members().iter().find(|m| m.thread == thread)?;
    let mut normalized = info.unwrap_or(&member.info).clone();
    normalized.archived?;
    normalized.archived = None;
    let info = &normalized;
    let copy =
        crate::redaction::reopen(store, &member.receipt, &source(thread, &snap.snapshot)).ok()?;
    let records = copy.native_candidate().ok()?;
    let native = signature(info, records.iter().map(|r| &r.event).collect())?;
    let mut grants = match member.original.as_ref()?.verified_media(records)? {
        MediaIndex::Absent => [].iter(),
        MediaIndex::V1(index) => index.iter(),
    };
    let mut images = ReusedImages::new();
    let mut events = Vec::new();
    for record in records {
        let mut event = record.event.clone();
        for slot in 0..record.assets.len() {
            let grant = &grants.next()?.0;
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
    if grants.next().is_some() {
        return None;
    }
    Some(VerifiedHistory {
        native,
        inline: signature(info, events.iter().collect())?,
        images,
    })
}

// Backup includes project coverage in the business tag. A sibling addition
// can change that tag without changing this thread. Verify the entire span.
pub(super) fn same_member(
    platform: Platform,
    store: &Local,
    c: &Catalog,
    row: &Value,
    v: &VersionRef,
    s: &Snapshot,
) -> Option<()> {
    let id = row[1].as_str()?;
    let member = s.members().iter().find(|m| m.thread == id)?;
    let from = c.versions.iter().position(|prev| row[2] == json!(prev))?;
    let to = c.versions.iter().position(|last| last == v)?;
    let scope = crate::repository::Scope::project(c, &v.dataset, v.device.parse().ok()?);
    let latest = verified_history(platform, store, s, id, None)?;
    // A field-only save pins the last local publication checked before the
    // native write. Its prefix was verified on that write. Every later backup
    // must carry the confirmed value, including all intermediate versions.
    let checked = if row[5][3].is_null() {
        None
    } else {
        let at = c
            .versions
            .iter()
            .position(|entry| json!(entry) == row[5][3])?;
        if !(from..=to).contains(&at)
            || !row[5][2].is_null()
            || (at < to && member.info.archived? != row[5][1].as_bool()?)
        {
            return None;
        }
        Some(at)
    };
    for (index, previous) in c.versions.get(from..to)?.iter().enumerate() {
        let snap = load(store, &scope, previous).ok()?;
        let old = snap.members().iter().find(|m| m.thread == id)?;
        if checked.is_none_or(|at| from + index > at) && old.info.archived != member.info.archived {
            return None;
        }
        let history = verified_history(platform, store, &snap, id, None)?;
        if snap.skipped != 0
            || snap.project.archived == Some(true)
            || (row[2] == json!(previous) && row[3] != json!(old.business))
            || history.native != latest.native
            || history.inline != latest.inline
            || old.original.as_ref()?.cwd != member.original.as_ref()?.cwd
        {
            return None;
        }
    }
    Some(())
}
