use super::*;
use crate::config::recent::Counts;

enum State {
    Query,
    Synced,
    Local,
    Remote,
    Unverified,
}

// Keep totals scoped to the selected manifest. Missing evidence is not a
// negative answer. A verified absence of a common version is different.
fn summarize<'a>(rows: impl Iterator<Item = (&'a str, Option<State>)>) -> Option<Counts> {
    let mut ids = BTreeSet::new();
    let mut counts = Counts {
        synced: Some(0),
        local_changed: Some(0),
        remote_changed: Some(0),
        ..Default::default()
    };
    for (id, state) in rows {
        ids.insert(id).then_some(())?;
        match state {
            Some(State::Query) => {
                counts.query_only += 1;
                counts.local_changed = None;
                counts.remote_changed = None;
            }
            Some(State::Synced) => counts.synced = counts.synced.map(|n| n + 1),
            Some(State::Local) => counts.local_changed = counts.local_changed.map(|n| n + 1),
            Some(State::Remote) => counts.remote_changed = counts.remote_changed.map(|n| n + 1),
            unknown => {
                counts.unverified += 1;
                if unknown.is_none() {
                    counts.synced = None;
                }
                counts.local_changed = None;
                counts.remote_changed = None;
            }
        }
    }
    Some(counts)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn observe_members<T: Native>(
    platform: Platform,
    dir: &Path,
    (host, root): (&Path, &Path),
    store: &Local,
    client: &T,
    data: &Project,
    deps: &restore::dependencies::Index,
    local: Option<(&Catalog, &(VersionRef, Snapshot))>,
    (version, remote): (&VersionRef, &Snapshot),
    entries: &[(String, Seen)],
) -> Option<Counts> {
    let live = observed(data)?;
    let classify = |id: &str, seen: &Seen| -> Option<State> {
        if seen.masked {
            return Some(State::Query);
        }
        let peer = remote.members.iter().find(|m| m.thread == id)?;
        verified_history(platform, store, remote, id, None)?;
        let (catalog, (v, prior)) = local?;
        let linked = deps.check(&v.dataset, id)?;
        let key = baseline(platform, dir, &v.dataset, &catalog.sync_id, id)?;
        let identity = platform.open(dir.join("identity")).ok()?;
        if matches!(identity.read_ref(&key), Err(Storage::Missing)) {
            return Some(State::Unverified);
        }
        let row = increment::read_row(platform, dir, &v.dataset, &catalog.sync_id, id)?;
        let member = prior.members.iter().find(|m| m.thread == id)?;
        if row[2] != json!(v) || row[3] != json!(member.business) {
            return None;
        }
        verified_history(platform, store, prior, id, None)?;
        if row[4].is_null() {
            // The peer must actually echo our original, including turn lineage.
            if linked {
                return None;
            }
            returned_digest(platform, store, catalog, peer, remote, prior, false)?;
            let h = data.threads.iter().find(|h| h.metadata["id"] == id)?;
            if live.get(id)?
                != &signature(
                    &member.info,
                    increment::original(store, prior, id)?.iter().collect(),
                )?
                || h.metadata["cwd"] != member.original.as_ref()?.cwd
            {
                return Some(State::Local);
            }
            if peer.info.archived != member.info.archived {
                return Some(State::Remote);
            }
        } else {
            // A physical target UUID is not a second logical session. Reopen
            // the exact handed source and validate its native attachment.
            if !linked || live.contains_key(id) || live.contains_key(row[4][1].as_str()?) {
                return None;
            }
            let parent: VersionRef = serde_json::from_value(row[4][0].clone()).ok()?;
            if parent.device != version.device || parent.dataset != version.dataset {
                return None;
            }
            let item = restore::Restore {
                home: dir.parent()?,
                host,
                from_default: true,
                map: &[],
                replica: restore::Replica {
                    connection: None,
                    root,
                    snapshot: &parent.snapshot,
                    thread: id,
                },
            };
            let mut projected = Project {
                metadata: data.metadata.clone(),
                requested_sources: data.requested_sources,
                threads: vec![],
            };
            let target = restore::chain::project_member(
                platform,
                &item,
                client,
                &parent,
                &mut projected,
                None,
            )?;
            if row[4][1] != target || peer.info.archived != member.info.archived {
                return None;
            }
            let h = projected.threads.first()?;
            if thread_info(h).ok()? != member.info
                || !increment::original(store, prior, id)?
                    .iter()
                    .eq(h.entries.iter().flatten())
            {
                return None;
            }
            if parent != *version {
                let scope = Scope {
                    dataset: &version.dataset,
                    device: version.device.parse().ok()?,
                    sync_id: &remote.sync_id,
                    native_project: &remote.native_project,
                    threads: &[id],
                };
                let old = load(store, &scope, &parent).ok()?;
                let previous = verified_history(platform, store, &old, id, None)?;
                let latest = verified_history(platform, store, remote, id, None)?;
                if previous.native != latest.native || previous.inline != latest.inline {
                    return Some(State::Remote);
                }
            }
        }
        Some(State::Synced)
    };
    summarize(
        entries
            .iter()
            .map(|(id, seen)| (id.as_str(), classify(id, seen))),
    )
}

#[test]
fn partial_coordination_cannot_certify_zero_or_hide_duplicate_identity() {
    let counts =
        summarize([("masked", Some(State::Query)), ("missing", None)].into_iter()).unwrap();
    assert_eq!(counts.synced, None);
    assert_eq!(counts.query_only, 1);
    assert_eq!(counts.unverified, 1);
    assert!(
        summarize([("same", Some(State::Synced)), ("same", Some(State::Query))].into_iter())
            .is_none()
    );
}
