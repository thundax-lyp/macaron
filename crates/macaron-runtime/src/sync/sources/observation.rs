use super::*;
use macaron_core::storage::local::Platform;
pub(super) struct Seen {
    pub(super) id: Uuid,
    pub(super) snapshot: String,
    pub(super) masked: bool,
    pub(super) digest: Option<[u8; 32]>,
}
pub(super) fn signature(info: &ThreadInfo, events: Vec<&Value>) -> Option<[u8; 32]> {
    Some(Sha256::digest(bytes(&(info, events)).ok()?).into())
}
pub(super) fn archived(
    store: &Local,
    policy: &Policy,
    id: Uuid,
    c: &Catalog,
) -> Option<(VersionRef, Snapshot)> {
    let (i, s) = restore::representation(
        store,
        &crate::repository::Scope::project(c, policy.dataset(), id),
        &mut c.clone(),
        c.versions.len().checked_sub(1)?,
        true,
    )?;
    Some((c.versions[i].clone(), s))
}
pub(super) fn index(store: &Local, s: &Snapshot) -> Option<Vec<(String, Seen)>> {
    let mut out = vec![];
    for m in s.members() {
        if !clean(&m.thread) {
            return None;
        }
        let copy =
            crate::redaction::reopen(store, &m.receipt, &source(&m.thread, &s.snapshot)).ok()?;
        let masked = copy.masked_count() != 0 || m.original.is_none();
        if let Some(original) = &m.original {
            original.verified_media(copy.query())?;
        }
        let digest = if masked || copy.query().iter().any(|r| !r.assets.is_empty()) {
            None
        } else {
            Some(signature(
                &m.info,
                copy.query().iter().map(|r| &r.event).collect(),
            )?)
        };
        out.push((
            m.thread.clone(),
            Seen {
                id: s.origin.id(),
                snapshot: s.snapshot.clone(),
                masked,
                digest,
            },
        ));
    }
    Some(out)
}
pub(super) fn live<T: Native>(
    platform: Platform,
    client: &T,
    dir: &Path,
    source: &Path,
    policy: &Policy,
    b: &Value,
) -> Option<Project> {
    let sync = b["syncId"].as_str()?;
    let native = b["nativeProject"].as_str()?;
    let p = if sync == directory::DEFAULT {
        client.unassigned(&|_| Ok(())).ok()?
    } else {
        let roots: Vec<String> = serde_json::from_value(b["roots"].clone()).ok()?;
        if roots.iter().any(|p| {
            [dir, source, policy.root().unwrap_or(dir)]
                .iter()
                .any(|other| (platform.files.overlap)(other, Path::new(p)))
        }) {
            return None;
        }
        if crate::setup::project_id(
            platform,
            policy.dataset(),
            policy.device(),
            native,
            source,
            &roots,
        )
        .ok()?
            != sync
        {
            return None;
        }
        client
            .preview_project(native, &|row| {
                if crate::setup::live_roots(row).as_ref() != Some(&roots) {
                    return Err(crate::capture::Gap::WrongIdentity);
                }
                Ok(())
            })
            .ok()?
    };

    Some(p)
}
// Never follow an imported thread back to its original replica here: it
// may be excluded, revoked, outside the frozen project set or in another
// dataset. A partial attachment list is not proof of independent history.
pub(super) fn attachments<T: Native>(client: &T, p: &Project) -> Option<BTreeSet<String>> {
    let mut blocked = BTreeSet::new();
    for h in &p.threads {
        let id = h.metadata["id"].as_str()?;
        let page = client
            .inspect("thread/attachment/list", json!({"threadId":id,"limit":100}))
            .ok()?;
        if !page.get("nextCursor")?.is_null()
            || page["data"]
                .as_array()?
                .iter()
                .any(|a| a["attachmentType"] == restore::ATTACHMENT_KIND)
        {
            blocked.insert(id.to_owned());
        }
    }
    Some(blocked)
}
pub(super) fn observed(p: &Project) -> Option<BTreeMap<String, [u8; 32]>> {
    let mut local = BTreeMap::new();
    for h in &p.threads {
        let id = h.metadata["id"].as_str()?;
        let info = thread_info(h).ok()?;
        let digest = signature(&info, h.entries.iter().flatten().collect())?;
        if !clean(id) || local.insert(id.into(), digest).is_some() {
            return None;
        }
    }
    Some(local)
}
pub(super) fn decision(
    own: Uuid,
    local: Option<&[u8; 32]>,
    seen: &[Seen],
    bound: bool,
) -> (&'static str, &'static str) {
    if !bound {
        return ("pause", "mappingRequired");
    }
    if seen.is_empty() {
        return ("publish", "localOnly");
    }
    if seen.iter().any(|s| s.masked) {
        return ("pause", "queryOnly");
    }
    if seen.iter().any(|s| s.digest.is_none()) {
        return ("pause", "mediaReview");
    }
    if let Some(hash) = local {
        if seen.iter().all(|s| s.digest.as_ref() == Some(hash)) {
            return ("unchanged", "sameObservedHistory");
        }
        if seen.iter().all(|s| s.id == own) {
            return ("publish", "localChanged");
        }
        return ("pause", "noCommonVersion");
    }
    if seen.iter().any(|s| s.id == own) {
        return ("pause", "localMissingWithoutBaseline");
    }
    if seen.iter().all(|s| s.digest == seen[0].digest) {
        return ("restore", "remoteOnly");
    }
    ("pause", "divergentSources")
}
