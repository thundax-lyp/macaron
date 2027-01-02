use super::*;
pub(in crate::sync) use crate::lineage::signature;
use macaron_core::storage::local::Platform;
pub(in crate::sync) use macaron_core::sync::coordination::{Content, Seen};
pub(in crate::sync) fn archived(
    store: &Local,
    policy: &Policy,
    id: Uuid,
    c: &Catalog,
) -> Option<(VersionRef, Snapshot)> {
    let index = c.versions.len().checked_sub(1)?;
    let (head, original) = candidates::selected(store, policy, id, c.clone(), index, false)?;
    Some(original.unwrap_or(head))
}
pub(in crate::sync) fn index<'a>(
    store: &Local,
    s: &'a Snapshot,
) -> Option<Vec<(&'a Member, Content)>> {
    s.members()
        .iter()
        .map(|m| {
            clean(&m.thread).then_some(())?;
            let copy = verification::reopen_member(store, &s.snapshot, m)?;
            if let Some(original) = &m.original {
                original.verified_media(copy.query())?;
            }
            Some((m, Content::observe(m, copy.masked_count(), copy.query())?))
        })
        .collect()
}
pub(in crate::sync) fn live<T: Native + ?Sized>(
    platform: Platform,
    client: &T,
    dir: &Path,
    source: &Path,
    policy: &Policy,
    b: &Value,
) -> Option<Project> {
    observe_source(platform, client, dir, source, policy, b, false).map(|v| v.0)
}
pub(in crate::sync) fn observe_source<T: Native + ?Sized>(
    platform: Platform,
    client: &T,
    dir: &Path,
    source: &Path,
    policy: &Policy,
    b: &Value,
    saving: bool,
) -> Option<(Project, Vec<String>)> {
    let sync = b["syncId"].as_str()?;
    let native = b["nativeProject"].as_str()?;
    let p = if sync == directory::DEFAULT {
        if saving {
            client.saving_project(None, &|_| Ok(())).ok()?
        } else {
            (client.unassigned(&|_| Ok(())).ok()?, Vec::new())
        }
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
        let check = |row: &Value| {
            if crate::setup::live_roots(row).as_ref() != Some(&roots) {
                return Err(crate::capture::Gap::WrongIdentity);
            }
            Ok(())
        };
        if saving {
            client.saving_project(Some(native), &check).ok()?
        } else {
            (client.preview_project(native, &check).ok()?, Vec::new())
        }
    };

    Some(p)
}
// Never follow an imported thread back to its original replica here: it
// may be excluded, revoked, outside the frozen project set or in another
// dataset. A partial attachment list is not proof of independent history.
pub(in crate::sync) fn attachments<T: Native>(client: &T, p: &Project) -> Option<BTreeSet<String>> {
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
pub(in crate::sync) fn observed(p: &Project) -> Option<BTreeMap<String, [u8; 32]>> {
    index_threads(p, digest_history)
}
use crate::capture::History;
pub(in crate::sync) fn digest_history(h: &History) -> Option<[u8; 32]> {
    signature(&thread_info(h).ok()?, h.entries.iter().flatten().collect())
}
pub(in crate::sync) fn index_threads<'a, T>(
    p: &'a Project,
    value: impl Fn(&'a History) -> Option<T>,
) -> Option<BTreeMap<String, T>> {
    let mut local = BTreeMap::new();
    for h in &p.threads {
        let id = h.metadata["id"].as_str()?;
        if !clean(id) || local.insert(id.into(), value(h)?).is_some() {
            return None;
        }
    }
    Some(local)
}
pub(in crate::sync) fn decision(
    d: macaron_core::sync::coordination::Decision,
) -> (&'static str, &'static str) {
    use macaron_core::sync::coordination::Decision::*;
    match d {
        DependencyReview => ("pause", "dependencyReview"),
        OwnershipUnknown => ("pause", "ownershipUnknown"),
        MoveNeedsBoth => ("pause", "moveNeedsBoth"),
        MoveReview => ("pause", "moveReview"),
        Unbound => ("pause", "mappingRequired"),
        LocalOnly => ("publish", "localOnly"),
        QueryOnly => ("pause", "queryOnly"),
        MediaReview => ("pause", "mediaReview"),
        Same => ("unchanged", "sameObservedHistory"),
        Changed => ("publish", "localChanged"),
        NoCommon => ("pause", "noCommonVersion"),
        Missing => ("pause", "localMissingWithoutBaseline"),
        RemoteOnly => ("restore", "remoteOnly"),
        Divergent => ("pause", "divergentSources"),
    }
}
