use super::*;
use macaron_core::sync::coordination::{Observations, State};

// Only successful facts for this locked pair. Never carry native copies or
// observation status across to a write or to a new readback.
#[derive(Default)]
pub(super) struct Evidence {
    pub row: Option<Baseline>,
    pub plan: Option<Increment>,
    pub echo: Option<crate::lineage::VerifiedHistory>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn observe_members<'a, T: Native>(
    platform: Platform,
    dir: &Path,
    (host, root): (&Path, &Path),
    store: &Local,
    client: &T,
    (data, live): (&Project, &Live<'_>),
    deps: &restore::dependencies::Index,
    local: Option<(&Catalog, &(VersionRef, Snapshot))>,
    (version, remote): (&VersionRef, &Snapshot),
    entries: &[(&'a Member, Content)],
    mut reuse: Option<&mut BTreeMap<&'a str, Evidence>>,
) -> Option<Observations> {
    let classify = |peer: &Member,
                    content: Content,
                    saved: &mut Option<Evidence>|
     -> Option<State> {
        let id = peer.thread.as_str();
        if content == Content::QueryOnly {
            return Some(State::Query);
        }
        let latest = || verified_history(platform, store, remote, peer, None);
        let (catalog, (v, prior)) = local?;
        let linked = deps.check(&v.dataset, id)?;
        let row = increment::read_row(platform, dir, &v.dataset, &catalog.sync_id, id)?;
        let member = prior.member(id);
        if let Some(row) = &row {
            let m = member?;
            if row.needs_history(v, m)? {
                verify_span(platform, store, catalog, row, (v, prior, m))?;
            }
        }
        let facts = saved.insert(Evidence {
            row,
            ..Default::default()
        });
        let Some(row) = facts.row.as_ref() else {
            latest()?;
            return Some(State::Unverified);
        };
        let member = member?;
        let confirmed = row.confirmed_title(member, peer, version);
        if let Some((parent, active)) = row.handoff() {
            // A physical target UUID is not a second logical session. Reopen
            // the exact handed source and validate its native attachment.
            let (latest, _) = latest()?;
            let (_, copy) = verified_history(platform, store, prior, member, None)?;
            if !linked || !deps.check(&v.dataset, active)? || !parent.same_branch(version) {
                return None;
            }
            let item = restore::Restore::handoff(dir.parent()?, host, root, parent, id, &[], None);
            let mut projected = Project {
                metadata: data.metadata.clone(),
                requested_sources: data.requested_sources,
                threads: vec![],
            };
            let continued = live.contains_key(active) || !row.retired().is_empty();
            let plan = if continued {
                let plan = facts.plan.insert(increment::plan(
                    platform,
                    client,
                    dir,
                    store,
                    (v, prior, member),
                    (version, remote),
                    (Some(row), data),
                )?);
                plan.comparable(&member.info, &peer.info)?;
                if live.contains_key(id) && plan.expected_stamp(id).is_none() {
                    return None;
                }
                for (key, expected, _) in plan.targets() {
                    if let Some((h, _)) = live.get(key) {
                        crate::session::check_stamp(h, expected)?;
                        let copy = client
                            .history(
                                &prior.native_project,
                                key,
                                false,
                                Some((h.archived?, &h.metadata)),
                                None,
                            )
                            .ok()?;
                        // prune checks this fresh copy against the same planned stamp.
                        (copy.metadata["id"] == key).then_some(())?;
                        projected.threads.push(copy);
                    }
                }
                increment::prune(plan, client, &mut projected, false)?;
                Some(plan)
            } else {
                if live.contains_key(id) || peer.info.archived != member.info.archived {
                    return None;
                }
                None
            };
            let target = restore::chain::project_sync(
                platform,
                &item,
                client,
                parent,
                &mut projected,
                None,
                (continued, confirmed.map(|name| (active.as_str(), name))),
            )?;
            if active != &target {
                return None;
            }
            let h = projected.threads.last_mut()?;
            if let Some(plan) = plan {
                plan.normalize(h, peer.info.turns.as_ref()?.len(), |h| thread_info(h).ok())?;
            }
            if thread_info(h).ok()? != member.info
                || !increment::original_records(&copy, member)?
                    .iter()
                    .map(|r| &r.event)
                    .eq(h.entries.iter().flatten())
            {
                return None;
            }
            State::handoff(parent, version, continued, || {
                let ids = [id];
                let source = (scope((version, remote), &ids)?, parent);
                let (same, _) = compare_handoff(platform, store, source, peer, confirmed, &latest)?;
                Some(same)
            })
        } else {
            // The peer must actually echo our original, including turn lineage.
            if linked {
                return None;
            }
            let local = (prior, member);
            let (proof, copy) =
                returned_digest(platform, store, catalog, (remote, peer), local, confirmed)?;
            let (h, digest) = live.get(id)?;
            if confirmed == row.echo_title(v, member, peer, version) {
                facts.echo = Some(proof);
            }
            // A verified field-only write advances the archive checkpoint
            // without replacing the common history publication.
            State::direct(
                row,
                version,
                (
                    &member.info,
                    increment::original_records(&copy, member)?,
                    &member.original.as_ref()?.cwd,
                ),
                (h, digest),
                &peer.info,
            )
        }
    };
    Observations::try_from(
        entries
            .iter()
            .map(|&(peer, content)| {
                let mut saved = None;
                let state = classify(peer, content, &mut saved);
                if let (Some(rows), Some(mut facts)) = (&mut reuse, saved) {
                    // An unlisted target required another RPC. Reopen it when planning.
                    if let Some(plan) = &facts.plan {
                        if live.contains_key(plan.row.active()) {
                            facts.row = None;
                        } else {
                            facts.plan = None;
                        }
                    }
                    rows.insert(&peer.thread, facts);
                }
                (peer.thread.clone(), state)
            })
            .collect::<Vec<_>>(),
    )
    .ok()
}
