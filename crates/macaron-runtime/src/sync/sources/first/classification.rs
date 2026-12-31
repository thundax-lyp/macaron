use super::*;
use crate::config::recent::Counts;

enum State {
    Query,
    Synced,
    Changed { local: bool, remote: bool },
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
            Some(State::Changed { local, remote }) => {
                counts.local_changed = counts.local_changed.map(|n| n + usize::from(local));
                counts.remote_changed = counts.remote_changed.map(|n| n + usize::from(remote));
            }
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
        if row[2] != json!(v) {
            same_member(platform, store, catalog, &row, v, prior)?;
        } else if row[3] != json!(member.business) {
            return None;
        }
        verified_history(platform, store, prior, id, None)?;
        let confirmed = confirmed_title(&row, prior, peer, version);
        if row[4].is_null() {
            // The peer must actually echo our original, including turn lineage.
            if linked {
                return None;
            }
            returned_digest(platform, store, catalog, peer, remote, prior, confirmed)?;
            let h = data.threads.iter().find(|h| h.metadata["id"] == id)?;
            // A verified field-only write advances the archive checkpoint
            // without replacing the common history publication.
            let mut base = member.info.clone();
            if !row[5].is_null() {
                if row[5][0] != version.device || !row[5][2].is_null() {
                    return None;
                }
                base.archived = Some(row[5][1].as_bool()?);
            }
            let local = live.get(id)?
                != &signature(
                    &base,
                    increment::original(store, prior, id)?.iter().collect(),
                )?
                || h.metadata["cwd"] != member.original.as_ref()?.cwd;
            let remote = peer.info.archived? != base.archived?;
            if local || remote {
                return Some(State::Changed { local, remote });
            }
        } else {
            // A physical target UUID is not a second logical session. Reopen
            // the exact handed source and validate its native attachment.
            let active = row[4][1].as_str()?;
            if !linked || !deps.check(&v.dataset, active)? {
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
            let continued = live.contains_key(active) || !row[6].as_object()?.is_empty();
            let plan = if continued {
                let plan = Increment::plan(
                    platform,
                    client,
                    dir,
                    store,
                    (v, prior),
                    (version, remote),
                    (id, data),
                )?;
                if plan.receive
                    || plan.recovery
                    || plan.row != row
                    || member.info.name != peer.info.name
                    || member.info.title != peer.info.title
                    || member.info.turns.as_ref()?.len() != peer.info.turns.as_ref()?.len()
                {
                    return None;
                }
                for h in &data.threads {
                    let key = h.metadata["id"].as_str()?;
                    if key == active || row[6].get(key).is_some() {
                        let copy = client
                            .history(
                                &prior.native_project,
                                key,
                                false,
                                Some((h.archived?, &h.metadata)),
                                None,
                            )
                            .ok()?;
                        if increment::stamp(&copy)? != increment::stamp(h)? {
                            return None;
                        }
                        projected.threads.push(copy);
                    } else if key == id {
                        return None;
                    }
                }
                plan.prune(client, &mut projected)?;
                Some(plan)
            } else {
                if live.contains_key(id) {
                    return None;
                }
                None
            };
            let name = if confirmed {
                Some((active, peer.info.name.as_deref()?))
            } else {
                None
            };
            let target = restore::chain::project_sync(
                platform,
                &item,
                client,
                &parent,
                &mut projected,
                None,
                (continued, name),
            )?;
            if row[4][1] != target || peer.info.archived != member.info.archived {
                return None;
            }
            let h = projected.threads.last_mut()?;
            if let Some(plan) = &plan {
                plan.normalize(h, peer.info.turns.as_ref()?.len())?;
            }
            if thread_info(h).ok()? != member.info
                || !increment::original(store, prior, id)?
                    .iter()
                    .eq(h.entries.iter().flatten())
            {
                return None;
            }
            if parent != *version && !continued {
                let scope = Scope {
                    dataset: &version.dataset,
                    device: version.device.parse().ok()?,
                    sync_id: &remote.sync_id,
                    native_project: &remote.native_project,
                    threads: &[id],
                };
                let old = load(store, &scope, &parent).ok()?;
                let previous = handoff_history(platform, store, &old, peer, confirmed)?;
                let latest = verified_history(platform, store, remote, id, None)?;
                if previous.native != latest.native || previous.inline != latest.inline {
                    return Some(State::Changed {
                        local: false,
                        remote: true,
                    });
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
