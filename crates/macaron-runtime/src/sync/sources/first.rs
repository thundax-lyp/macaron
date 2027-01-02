//! Local project coordination. Every write reopens the authorized Local pair.
use super::*;
use macaron_core::storage::local::Platform;
use macaron_core::sync::fields::{self, title_key};

mod classification;
mod handoff;
mod increment;
mod metadata;
mod movement;
mod projection;
mod readback;
mod revalidation;

use handoff::{
    confirmed_title, handoff_history, returned_digest, same_member, verified_history, ReusedImages,
};
use increment::Increment;

pub struct Sync<'a> {
    pub log: crate::journal::Journal,
    pub connection: Option<crate::remote::Connection>,
    pub home: &'a Path,
    pub source: &'a Path,
    pub project: Option<&'a str>,
    pub from: Option<&'a [&'a str]>,
    pub recover_thread: Option<&'a str>,
    pub channel: &'a str,
    pub binding: Option<&'a offline::Binding>,
}

pub(crate) struct Check<'a> {
    pub(crate) moved_from: Option<Value>,
    pub(crate) group: Option<candidates::Group>,
    deferred: BTreeSet<String>,
    increments: BTreeMap<String, Increment>,
    policy: Policy,
    pub(crate) binding: Value,
    source: &'a Path,
    peer: Option<(VersionRef, Snapshot)>,
    pub(crate) returned: BTreeMap<String, [u8; 32]>,
    pub(crate) recover: Option<String>,
    images: ReusedImages,
    prepared: BTreeMap<String, VersionRef>,
    field_targets: BTreeMap<String, String>,
    named: BTreeMap<String, Value>,
    tip: Option<VersionRef>,
    pub(crate) pin: Value,
}
fn own(
    platform: Platform,
    store: &Local,
    p: &Policy,
    dir: &Path,
    host: &Path,
) -> Option<Option<directory::Directory>> {
    let head = match store.read_ref(&reference(p.dataset(), p.device())) {
        Err(Storage::Missing) => return Some(None),
        r => r.ok()?,
    };
    let d = directory::read(store, p.dataset(), p.device(), &head).ok()?;
    if let Some(tag) = d.source_tag {
        p.source_matches(platform, dir, host, tag)?.then_some(())?;
    }
    if !d.pending_moves.is_empty() {
        return None;
    }
    Some(Some(d))
}
fn settled(
    platform: Platform,
    log: crate::journal::Journal,
    dir: &Path,
    policy: &Policy,
    store: &Local,
    prior: Option<&directory::Directory>,
) -> Option<()> {
    let journal = crate::setup::state_path(dir, &policy.scope["setup"], "publication.journal")?;
    let Some(d) = prior else {
        return (platform.files.absent)(&journal).ok()?.then_some(());
    };
    (platform.files.ensure_file)(&journal).ok()?;
    for c in &d.projects {
        let scope = crate::repository::Scope::project(c, policy.dataset(), policy.device());
        for v in &c.versions {
            verification::verify(store, &scope, v)?;
        }
        publication::check_marker(store, c, c.versions.last()?)?;
    }
    log.reconcile(&journal, &d.receipts, None).ok()?;
    Some(())
}

fn matches_inherited_prefix(
    tip: &VersionRef,
    id: &str,
    turns: &[crate::session::TurnInfo],
    incoming: &[crate::session::TurnInfo],
    local: &[Value],
    remote: &[Value],
) -> bool {
    // An unchanged prefix is valid here. Only an indeterminate extension fails.
    increment::extension(turns, incoming, local, remote).is_some()
        && turns.iter().zip(incoming).all(|(t, u)| {
            u.inherited.as_ref().is_some_and(|o| {
                o.dataset == tip.dataset
                    && o.device == tip.device
                    && o.snapshot == tip.snapshot
                    && o.thread == id
                    && o.turn == t.id
            })
        })
}

fn absent_from_prior_versions(
    store: &Local,
    catalog: &Catalog,
    policy: &Policy,
    first_local: &BTreeSet<String>,
) -> Option<bool> {
    let scope = crate::repository::Scope::project(catalog, policy.dataset(), policy.device());
    for version in catalog.versions.iter().rev().skip(1) {
        let prior = load(store, &scope, version).ok()?;
        if prior.skipped != 0
            || prior
                .members()
                .iter()
                .any(|m| first_local.contains(&m.thread))
        {
            return Some(false);
        }
    }
    Some(true)
}

fn pause(reason: &str) -> Value {
    json!({"success":false,"error":"首次同步暂停，请逐项核对来源、映射和历史。","data":{"reason":reason,"baselineAdvanced":false,"published":false}})
}
impl Policy {
    fn checked_sync_root(&self, platform: Platform, dir: &Path, source: &Path) -> Option<&Path> {
        let root = self.root()?;
        if (platform.files.overlap)(root, source) || (platform.files.overlap)(dir, source) {
            return None;
        }
        Some(root)
    }
}

impl Sync<'_> {
    pub fn execute<T: Native>(
        &self,
        platform: Platform,
        answers: &[(&str, &str)],
        connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        self.execute_selected(platform, None, answers, connect)
    }
    pub fn execute_selected<T: Native>(
        &self,
        platform: Platform,
        second: Option<&str>,
        answers: &[(&str, &str)],
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let setup = dir.join("setup.json");
        let initial = (platform.files.read_setup)(&setup).ok()?;
        let mut record = false;
        let report = if let Some(other) = second {
            let sync = self.project?;
            if sync == other
                || self.binding.is_some()
                || self.channel != "cli"
                || self.recover_thread.is_some()
            {
                return None;
            }
            let guard = (platform.files.lock)(&dir).ok()?;
            let policy = Policy::load(platform, &dir)?;
            let root = policy.checked_sync_root(platform, &dir, self.source)?;
            let repo = (platform.files.lock)(root).ok()?;
            let store = platform.repository(root, &dir)?;
            let selected = resolve(&policy, &store, self.from, false)?;
            let known = policy.discovered(&store)?;
            drop((guard, store, repo));
            let mut r = if selected.is_empty() {
                let selection = formal::Selection {
                    platform,
                    log: self.log,
                    connection: self.connection.clone(),
                    home: self.home,
                    source: self.source,
                    key: crate::setup::comparison_key,
                    sync,
                };
                let started = std::cell::Cell::new(false);
                let result =
                    selection.sync_move(&policy, other, || connect(false), answers, &started);
                record = result.is_some() || started.get();
                result?
            } else {
                if selected.len() != 1 {
                    return Some(pause("ambiguousSources"));
                }
                if let Some(mut result) = self.receive_move(
                    platform,
                    &policy,
                    [sync, other],
                    *selected.first()?,
                    answers,
                    &mut connect,
                )? {
                    describe_sources(&mut result["data"], &policy, &selected, Some(&known));
                    return Some(result);
                }
                let device = selected.first()?.to_string();
                let plan = restore::ProjectRestore {
                    platform,
                    connection: self.connection.clone(),
                    source_scope: None,
                    home: self.home,
                    host: self.source,
                    from_default: true,
                    root,
                    map: &[],
                    snapshot: None,
                    project: None,
                    device: Some(&device),
                };
                plan.verify_move(platform, &policy, &[sync, other], answers, || {
                    connect(false)
                })?
            };
            describe_sources(&mut r["data"], &policy, &selected, Some(&known));
            r["data"]["baselineAdvanced"] = json!(false);
            Some(r)
        } else {
            self.run_sync(platform, answers, &mut connect, &mut record, None)
        };
        if !record
            || answers
                .iter()
                .any(|(_, v)| matches!(*v, "cancel" | "defer"))
        {
            return report;
        }
        let Ok(_guard) = (platform.files.lock)(&dir) else {
            return crate::config::recent::warn(report);
        };
        if (platform.files.read_setup)(&setup).ok().as_ref() != Some(&initial) {
            return crate::config::recent::warn(report);
        }
        crate::config::recent::finish(
            platform,
            &dir,
            crate::config::recent::Operation::Sync,
            report,
            || None,
        )
    }
    fn run_sync<T: Native>(
        &self,
        platform: Platform,
        answers: &[(&str, &str)],
        mut connect: &mut impl FnMut(bool) -> Option<T>,
        record: &mut bool,
        part: Option<candidates::Group>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let home = (platform.files.lock)(self.home).ok()?;
        let config = (platform.files.lock)(&dir).ok()?;
        let policy = Policy::load(platform, &dir)?;
        let root = policy.checked_sync_root(platform, &dir, self.source)?;
        let repo = (platform.files.lock)(root).ok()?;
        let store = platform.repository(root, &dir)?;
        let bindings = Settings::open(platform, &dir.join("identity"), policy.dataset(), &[])
            .ok()?
            .bindings();
        let b = match self.project {
            Some(id) => bindings.iter().find(|b| b["syncId"] == id).or_else(|| {
                *record = answers.is_empty();
                None
            })?,
            None => {
                let [b] = bindings.as_slice() else {
                    return Some(pause("selectProject"));
                };
                b
            }
        };
        let sync = b["syncId"].as_str()?;
        if let Some(bound) = self.binding {
            bound.check(platform, &dir, sync)?;
        }
        let binding = offline::scope(platform, &dir, sync)?;
        let selected = resolve(&policy, &store, self.from, false)?;
        let known = policy.discovered(&store)?;
        let describe =
            |r: &mut Value| describe_sources(&mut r["data"], &policy, &selected, Some(&known));
        let pause = |reason: &str| {
            let mut r = pause(reason);
            describe(&mut r);
            r
        };
        let group = if let Some(g) = part {
            if !g.matches_sources(&selected) {
                return None;
            }
            g.current(platform, &dir)?;
            Some(g.select(platform, &dir, answers)?)
        } else if selected.len() > 1 {
            match candidates::Group::observe(&store, &policy, &selected, None) {
                Some(Ok(g)) if !g.parts.is_empty() => {
                    if self.channel != "cli" || self.recover_thread.is_some() {
                        return Some(pause("ambiguousSources"));
                    }
                    drop((store, repo, config, home));
                    return g.dispatch(answers, |part, replies| {
                        let mut started = false;
                        let planning = part.planning;
                        let r = self.run_sync(platform, replies, connect, &mut started, Some(part));
                        *record |= started && !planning;
                        r
                    });
                }
                Some(Ok(g)) => Some(g.select(platform, &dir, answers)?),
                Some(Err(mut r)) => {
                    describe(&mut r);
                    return Some(r);
                }
                None => return Some(pause("ambiguousSources")),
            }
        } else {
            None
        };
        if group.as_ref().is_some_and(|g| g.choice.is_some()) && self.channel != "cli" {
            return Some(pause("ambiguousSources"));
        }
        let prior = own(platform, &store, &policy, &dir, self.source)?;
        let old = prior
            .as_ref()
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync));
        let mut client = connect(false)?;
        let mut data = live(platform, &client, &dir, self.source, &policy, b)?;
        if group.is_some()
            && (old.is_some() || !data.threads.is_empty() || self.recover_thread.is_some())
        {
            return Some(pause("ambiguousSources"));
        }
        let mut missing = BTreeSet::new();
        let mut published = None;
        if let Some(c) = old {
            let snap = load(
                &store,
                &crate::repository::Scope::project(c, policy.dataset(), policy.device()),
                c.versions.last()?,
            )
            .ok()?;
            if snap.skipped != 0 || snap.project.archived == Some(true) {
                return Some(pause("incompleteOrArchived"));
            }
            for m in snap.members() {
                if !data.threads.iter().any(|h| h.metadata["id"] == m.thread) {
                    missing.insert(m.thread.clone());
                }
            }
            // Preserve the tip for missing-member checks. For a return trip,
            // resolve a same-business original only through the verified pair.
            if !selected.is_empty() {
                published = Some(archived(&store, &policy, policy.device(), c)?);
            }
        }
        let mut images = ReusedImages::new();
        let deps = restore::dependencies::Index::load(platform, &dir)?;
        let mut returned = BTreeMap::new();
        let mut prepared = BTreeMap::new();
        let mut named = BTreeMap::new();
        let mut field_targets = BTreeMap::new();
        let mut increments = BTreeMap::new();
        let mut unverified = BTreeSet::new();
        let mut receive = vec![];
        let mut recover = None;
        let mut member_count = 0;
        let mut counts = None;
        let mut tip = None;
        let representative = match &group {
            Some(g) => Some(g.version.device.parse::<Uuid>().ok()?),
            None => selected.first().copied(),
        };
        let peer = if let Some(id) = representative {
            let d = branch(&store, &policy, id)?;
            let [c] = d.projects.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            tip = c.versions.last().cloned();
            let (v, mut s) = archived(&store, &policy, id, c)?;
            if let Some(g) = &group {
                if let Some(choice) = &g.choice {
                    if let Some(prev) = &choice.original {
                        c.versions.contains(prev).then_some(())?;
                        prepared.insert(g.thread.clone()?, prev.clone());
                    }
                }
                if g.version != v {
                    return None;
                }
                g.current(platform, &dir)?;
            }
            if !d.pending_moves.is_empty() || s.skipped != 0 || s.project.archived == Some(true) {
                return Some(pause("incompleteOrArchived"));
            }
            let current = observed(&data)?;
            let Some(mut entries) = index(&store, &s) else {
                // Segment verification can fail on a missing blob before sync_images.
                for m in s.members() {
                    if let Some(MediaIndex::V1(grants)) = m.original.as_ref().map(|o| &o.media) {
                        if !grants.is_empty()
                            && crate::redaction::reopen(
                                &store,
                                &m.receipt,
                                &source(&m.thread, &s.snapshot),
                            )
                            .is_err()
                        {
                            let mut r = pause("mediaReview");
                            r["error"] =
                                json!("来源会话记录或图片对象缺失或校验失败，已暂停同步。");
                            r["data"]["paused"] = json!([m.thread]);
                            *record = answers.is_empty();
                            // Only expose ordinal positions from the selected sealed manifest.
                            let failed = grants
                                .iter()
                                .enumerate()
                                .filter_map(|(slot, g)| {
                                    let blob = &g.0.expected().blob;
                                    (!store
                                        .get(&blob.key())
                                        .is_ok_and(|b| ObjectRef::seal(&b) == *blob))
                                    .then_some(slot)
                                })
                                .collect::<Vec<_>>();
                            if !failed.is_empty() {
                                r["error"]=json!(format!("来源会话 {} 的图片缺失或损坏，按出现顺序从 0 计数，位置 {:?}。",m.thread,failed));
                                r["data"]["mediaIssues"] =
                                    json!([{"thread":m.thread,"slots":failed}]);
                            }
                            return Some(r);
                        }
                    }
                }
                return Some(pause("sourceUnavailable"));
            };
            counts = classification::observe_members(
                platform,
                &dir,
                (self.source, root),
                &store,
                &client,
                &data,
                &deps,
                old.zip(published.as_ref()),
                (&v, &s),
                &entries,
            );
            member_count = s.members().len();
            if let Some(thread) = group.as_ref().and_then(|g| g.thread.as_ref()) {
                s.select(thread)?;
                entries.retain(|(id, _)| id == thread);
                if s.members().len() != 1 || entries.len() != 1 {
                    return None;
                }
            }
            for (thread, seen) in entries {
                if seen.masked {
                    if answers.is_empty() && !group.as_ref().is_some_and(|g| g.planning) {
                        let _ = crate::config::recent::observe(
                            platform,
                            &dir,
                            id,
                            &s.sync_id,
                            &v.snapshot,
                            s.members().len(),
                            counts,
                        );
                    }
                    return Some(pause("queryOnly"));
                }
                if seen.digest.is_none()
                    && restore::chain::sync_images(
                        platform,
                        &restore::Replica {
                            connection: self.connection.clone(),
                            root,
                            snapshot: &v.snapshot,
                            thread: &thread,
                        },
                        &dir,
                        &v,
                    )
                    .is_none()
                {
                    return Some(pause("mediaReview"));
                }
                let echo = || {
                    let (lv, prior) = published.as_ref()?;
                    let peer = s.members().iter().find(|m| m.thread == thread)?;
                    let confirmed =
                        increment::read_row(platform, &dir, policy.dataset(), sync, &thread)
                            .is_some_and(|row| {
                                row[2] == json!(lv)
                                    && row[4].is_null()
                                    && confirmed_title(&row, prior, peer, &v)
                            });
                    returned_digest(platform, &store, old?, peer, &s, prior, confirmed)
                };

                if let Some((lv, ls)) = &published {
                    if let Some(m) = ls.members().iter().find(|m| m.thread == thread) {
                        let remote = s.members().iter().find(|m| m.thread == thread)?;
                        let native = data.threads.iter().find(|h| h.metadata["id"] == thread);
                        // A missing handed marker makes the dependency index uncertain.
                        // Only the native route can validate a ready receipt for that exact operation.
                        if seen.digest.is_some()
                            && m.info.archived == Some(false)
                            && remote.info.archived == Some(false)
                            && native.is_none_or(|h| h.archived == Some(false))
                        {
                            if let Some(i) = Increment::plan(
                                platform,
                                &client,
                                &dir,
                                &store,
                                (lv, ls),
                                (&v, &s),
                                (&thread, &data),
                            ) {
                                missing.remove(&thread);
                                if i.receive
                                    && i.consumed.is_none()
                                    && !restore::chain::prepared(platform, &dir, &v, &thread)?
                                {
                                    if i.recovery {
                                        return Some(pause("dependencyReview"));
                                    }
                                    receive.push(thread.clone());
                                }
                                increments.insert(thread, i);
                                continue;
                            } else if m.info.turns.as_ref()?.len()
                                != remote.info.turns.as_ref()?.len()
                            {
                                // A first publication can already have a longer echo.
                                unverified.insert(thread.clone());
                                continue;
                            }
                        }
                    }
                }
                if let Some(h) = data.threads.iter().find(|h| h.metadata["id"] == thread) {
                    let peer = s.members().iter().find(|m| m.thread == thread)?;
                    let n = peer.info.turns.as_ref()?.len();
                    let appended = h.turns.len() > n;
                    if let Some(proof) = echo().filter(|p| {
                        (!appended || h.archived != peer.info.archived)
                            && archive_prefix(&data, &thread, n) == Some(p.native)
                    }) {
                        if appended {
                            field_targets.insert(thread.clone(), thread.clone());
                        }
                        images.extend(proof.images);
                        returned.insert(thread.clone(), *current.get(&thread)?);
                    } else if seen.digest.is_none() {
                        return Some(pause("mediaReview"));
                    }
                    continue;
                }
                if deps.check(policy.dataset(), &thread)? {
                    // A newer project publication can still carry the exact member
                    // we prepared. Keep the native handoff bound to its original version.
                    if published
                        .as_ref()
                        .is_some_and(|(_, p)| p.members().iter().any(|m| m.thread == thread))
                    {
                        let identity = platform.open(dir.join("identity")).ok()?;
                        let name = baseline(platform, &dir, policy.dataset(), sync, &thread)?;
                        if let Ok(head) = identity.read_ref(&name) {
                            let raw = identity.get(&head.object).ok()?;
                            let row: Value = decode(&raw).ok()?;
                            if ObjectRef::seal(&raw).key() != head.object
                                || row[0] != sync
                                || row[1] != thread
                            {
                                return None;
                            }
                            if !row[4].is_null() {
                                let (local_version, local_snapshot) = published.as_ref()?;
                                if row[2] != json!(local_version) {
                                    same_member(
                                        platform,
                                        &store,
                                        old?,
                                        &row,
                                        local_version,
                                        local_snapshot,
                                    )?;
                                }
                                let target = row[4][1].as_str()?;
                                if data.threads.iter().any(|h| {
                                    h.metadata["id"] == target
                                        && !h.turns.is_empty()
                                        && s.members().iter().any(|m| {
                                            m.thread == thread && m.info.archived != h.archived
                                        })
                                }) {
                                    field_targets.insert(thread.clone(), target.to_owned());
                                }
                                let incoming = s.members().iter().find(|m| m.thread == thread)?;
                                if confirmed_title(&row, local_snapshot, incoming, &v) {
                                    named.insert(thread.clone(), row.clone());
                                }
                                let prev: VersionRef =
                                    serde_json::from_value(row[4][0].clone()).ok()?;
                                if prev != v && c.versions.contains(&prev) {
                                    let snap = load(
                                        &store,
                                        &crate::repository::Scope::project(c, policy.dataset(), id),
                                        &prev,
                                    )
                                    .ok()?;
                                    let previous = handoff_history(
                                        platform,
                                        &store,
                                        &snap,
                                        incoming,
                                        named.contains_key(&thread),
                                    )?;
                                    let latest =
                                        verified_history(platform, &store, &s, &thread, None)?;
                                    if previous.native == latest.native
                                        && previous.inline == latest.inline
                                        && snap.project.roots == s.project.roots
                                    {
                                        prepared.insert(thread.clone(), prev);
                                    }
                                }
                            }
                        }
                    }
                    missing.remove(&thread);
                } else if !missing.contains(&thread) {
                    receive.push(thread);
                } else if recover.is_none()
                    && self.recover_thread.is_none_or(|id| id == thread)
                    && echo().is_some()
                {
                    let identity = platform.open(dir.join("identity")).ok()?;
                    let name = baseline(platform, &dir, policy.dataset(), sync, &thread)?;
                    if matches!(identity.read_ref(&name), Err(Storage::Missing)) {
                        recover = Some(thread);
                    }
                }
            }
            if !missing.is_empty() {
                prepared.clear();
            }
            Some((v, s))
        } else {
            None
        };
        let mut first_local = BTreeSet::new();
        if !increments.is_empty() && recover.is_none() && old?.versions.len() > 1 {
            let (tip, local) = published.as_ref()?;
            let remote = &peer.as_ref()?.1;
            let identity = platform.open(dir.join("identity")).ok()?;
            for m in local.members() {
                let id = &m.thread;
                if increments.contains_key(id)
                    || !data.threads.iter().any(|h| h.metadata["id"] == *id)
                {
                    continue;
                }
                let name = baseline(platform, &dir, policy.dataset(), sync, id)?;
                match identity.read_ref(&name) {
                    Ok(_) => continue,
                    Err(Storage::Missing) => (),
                    _ => return Some(pause("noCommonVersion")),
                }
                let turns = m.info.turns.as_ref()?;
                if turns.is_empty() || turns.iter().any(|t| t.inherited.is_some()) {
                    return Some(pause("noCommonVersion"));
                }
                if remote.members().iter().any(|x| x.thread == *id) {
                    let incoming = increment::member_turns(remote, id)?;
                    if !matches_inherited_prefix(
                        tip,
                        id,
                        turns,
                        incoming,
                        &increment::original(&store, local, id)?,
                        &increment::original(&store, remote, id)?,
                    ) {
                        return Some(pause("noCommonVersion"));
                    }
                }
                first_local.insert(id.clone());
            }
            if !first_local.is_empty()
                && !absent_from_prior_versions(&store, old?, &policy, &first_local)?
            {
                return Some(pause("noCommonVersion"));
            }
        }
        if !unverified.is_subset(&first_local) {
            return Some(pause("dependencyReview"));
        }
        // Leave same-version consent and its pinned source intact. A prepared
        // replacement is projected by the handoff path on the next sync.
        let recovering = recover.is_none()
            && (!first_local.is_empty() || increments.values().any(|i| i.recovery));
        let mut deferred = BTreeSet::new();
        if recovering {
            for i in increments.values_mut().filter(|i| !i.recovery) {
                i.receive = false;
                i.consumed = None;
            }
            deferred.extend(receive.drain(..).filter(|id| !increments.contains_key(id)));
            deferred.extend(first_local.iter().cloned());
            deferred.extend(missing.iter().cloned());
        }
        if self.recover_thread.is_some() && (recover.is_none() || !receive.is_empty()) {
            let mut r = pause("recheckMissing");
            r["data"]["paused"] = json!(missing);
            r["data"]["snapshotId"] = json!(peer.as_ref().map(|(v, _)| &v.snapshot));
            return Some(r);
        }
        // Never include a missing local member in ordinary import consent.
        if receive.is_empty() {
            receive.extend(recover.iter().cloned());
        } else {
            recover = None;
        }
        let pin = json!([
            "sync-v1",
            group.as_ref().map(|g| &g.pin),
            increments,
            self.channel,
            recover
                .as_ref()
                .map(|id| (id, old.and_then(|c| c.versions.last()))),
            policy.version,
            b,
            peer.as_ref().map(|p| &p.0),
            tip,
            (platform.files.fingerprint)(self.source).ok()?
        ]);
        let mut check = Check {
            moved_from: None,
            group,
            deferred,
            increments,
            policy: policy.clone(),
            binding,
            source: self.source,
            tip,
            images,
            recover,
            prepared,
            field_targets,
            named,
            returned,
            peer,
            pin,
        };
        if (!receive.is_empty() || data.threads.is_empty())
            && settled(platform, self.log, &dir, &policy, &store, prior.as_ref()).is_none()
        {
            return Some(pause("verifyCurrentBatch"));
        }
        // Rejected confirmations and unverified handoffs must leave local state intact.
        let observe = || {
            if check.group.as_ref().is_some_and(|g| g.planning) {
                return;
            }
            if let (Some(source), Some((_, s)), Some(v)) = (representative, &check.peer, &check.tip)
            {
                let _ = crate::config::recent::observe(
                    platform,
                    &dir,
                    source,
                    &s.sync_id,
                    &v.snapshot,
                    member_count,
                    counts.clone(),
                );
            }
        };
        // A pending choice must not record its preview representative.
        if answers.is_empty() && check.group.as_ref().is_none_or(|g| g.thread.is_none()) {
            observe();
        }
        let mut map = vec![];
        let mapping;
        if !receive.is_empty() {
            let (_, s) = check.peer.as_ref()?;
            let [target] = b["roots"].as_array()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            let [source] = s.project.roots.as_ref()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            mapping = (s.sync_id.clone(), source.clone());
            map.push((
                mapping.0.as_str(),
                Some(mapping.1.as_str()),
                target.as_str()?,
            ));
        }
        if !recovering && receive.is_empty() && !missing.is_empty() {
            *record = answers.is_empty();
            let mut r = pause("localMissingWithoutBaseline");
            r["data"]["snapshotId"] = json!(check.peer.as_ref().map(|(v, _)| &v.snapshot));
            r["data"]["paused"] = json!(missing);
            return Some(r);
        }
        if receive.is_empty()
            && check.peer.as_ref().is_some_and(|(_, s)| {
                s.members().iter().any(|m| {
                    !check.deferred.contains(&m.thread)
                        && !check.returned.contains_key(&m.thread)
                        && !check.increments.contains_key(&m.thread)
                        && data.threads.iter().any(|h| h.metadata["id"] == m.thread)
                })
            })
        {
            return Some(pause("noCommonVersion"));
        }
        let Some(links) = check.project_with_map(platform, &dir, &client, &mut data, &map) else {
            return Some(pause("dependencyReview"));
        };
        client.close();
        // Reopened handoffs prove receipt, not a common publication. Do not
        // publish on behalf of multiple peers or choose one as the baseline.
        if let Some(group) = &check.group {
            if receive.is_empty() {
                if !answers.is_empty() || links.len() != check.peer.as_ref()?.1.members().len() {
                    return None;
                }
                group.current(platform, &dir)?;
                if let Some(c) = &group.choice {
                    group.bound(self.source, &check.binding["project"])?;
                    let target = json!(links.values().next()?);
                    if c.saved.as_ref()?["target"] != target {
                        return None;
                    }
                    if c.pending && group.planning {
                        return Some(pause("pendingAdoption"));
                    }
                    c.save(platform, &group.version, &target)?;
                    if c.pending {
                        observe();
                    }
                }
                let mut r = pause("received");
                r["error"] = json!("已核实接收目标，多来源共同版本尚未建立。");
                r["data"]["changed"] = json!(0);
                r["results"]=Value::Array(links.iter().map(|(id,target)|json!({"threadId":id,"targetThreadId":target,"decision":"unchangedVerified"})).collect());
                describe(&mut r);
                return Some(r);
            }
        }
        let fields = if recovering || self.recover_thread.is_some() {
            BTreeMap::new()
        } else if let Some(fields) =
            check.archive_fields(platform, &dir, sync, &data, &links, published.as_ref())
        {
            fields
        } else {
            return Some(pause("archiveUnknown"));
        };
        if let Some(change) = fields.iter().find(|(_, field)| field.apply) {
            return metadata::Update {
                check: &mut check,
                dir: &dir,
                b,
                links: &links,
                data: &mut data,
                published: &published,
                pause: &pause,
                answers,
                record,
            }
            .archive(platform, change, &map, connect);
        }
        if !check.field_targets.is_empty() {
            return Some(pause("noCommonVersion"));
        }
        if matches!(answers, [(_, "archive" | "unarchive")]) {
            return Some(pause("archiveChanged"));
        }
        if !receive.is_empty() {
            let (v, s) = check.peer.as_ref()?;
            receive.extend(links.into_keys());
            let scope = Scope {
                dataset: &v.dataset,
                device: v.device.parse().ok()?,
                sync_id: &s.sync_id,
                native_project: &s.native_project,
                threads: &receive.iter().map(String::as_str).collect::<Vec<_>>(),
            };
            let request = restore::ProjectRestore {
                platform,
                connection: self.connection.clone(),
                home: self.home,
                host: self.source,
                root,
                from_default: true,
                device: Some(&v.device),
                project: Some(&s.sync_id),
                snapshot: None,
                map: &map,
                source_scope: Some(&scope),
            };
            let mut r = request.sync_locked(&check, answers, || connect(true), record)?;
            if *record {
                observe();
            }
            if check.recover.is_some() {
                r["data"]["reason"] = json!("localMissingWithoutBaseline");
            }
            r["data"]["baselineAdvanced"] = json!(false);
            r["data"]["paused"] = json!(missing);
            describe(&mut r);
            r["data"]["next"] = json!("sync");
            if r["success"] == true {
                r["success"] = json!(false);
                r["error"] = json!("已接收，请重新运行同步核对本机原文发布。");
            }
            return Some(r);
        }
        if data.threads.is_empty() {
            *record = answers.is_empty();
            let mut r = json!({"success":true,"data":{"threads":0,"published":false,"changed":0,"baselineAdvanced":false}});
            describe(&mut r);
            return answers.is_empty().then_some(r);
        }

        let titles = if !recovering && self.recover_thread.is_none() {
            let update = metadata::Update {
                check: &mut check,
                dir: &dir,
                b,
                links: &links,
                data: &mut data,
                published: &published,
                pause: &pause,
                answers,
                record,
            };
            match update.titles(platform, &store, &mut connect)? {
                Ok(t) => t,
                Err(report) => return Some(report),
            }
        } else {
            BTreeMap::new()
        };
        let selection = formal::Selection {
            platform,
            log: self.log,
            connection: self.connection.clone(),
            home: self.home,
            source: self.source,
            key: crate::setup::comparison_key,
            sync,
        };
        let mut pending = BTreeSet::new();
        let repair = if recovering {
            if !answers.is_empty()
                || settled(platform, self.log, &dir, &policy, &store, prior.as_ref()).is_none()
            {
                return Some(pause("verifyCurrentBatch"));
            }
            let (v, local) = published.as_ref()?;
            // Deferred projection also contains newly repaired members. Only
            // count work left beyond the publication we are repairing.
            pending.extend(missing.iter().cloned());
            use fields::PublishedFields;
            let published_members = local
                .members()
                .iter()
                .map(|m| Some((m.thread.as_str(), PublishedFields::from_info(&m.info)?)))
                .collect::<Option<BTreeMap<_, _>>>()?;
            for m in check.peer.as_ref()?.1.members() {
                let remote = PublishedFields::from_info(&m.info)?;
                if published_members
                    .get(m.thread.as_str())
                    .is_none_or(|p| !p.covers(&remote))
                {
                    pending.insert(m.thread.clone());
                }
            }
            for h in &data.threads {
                let id = h.metadata["id"].as_str()?;
                let info = thread_info(h).ok()?;
                if published_members.get(id) != Some(&PublishedFields::from_info(&info)?) {
                    pending.insert(id.to_owned());
                }
            }
            Some(
                json!({"success":true,"data":{"snapshotId":v.snapshot,"published":false,"changed":0,"next":"sync","paused":pending}}),
            )
        } else {
            None
        };
        drop((store, repo, config, home));
        let mut report = if let Some(r) = repair {
            r
        } else {
            let started = std::cell::Cell::new(false);
            let guard = formal::PublicationGuard {
                pin: &check.pin,
                images: &check.images,
                current: &|| check.current(platform, &dir),
                project: &|client, p| check.project(platform, &dir, client, p).map(|_| ()),
            };
            let result = selection.sync(&guard, || connect(false), answers, &started);
            *record = answers.is_empty() || started.get();
            result?
        };
        *record = true;
        describe(&mut report);
        report["data"]["baselineAdvanced"] = json!(false);
        if report["success"] != true {
            return Some(report);
        }
        readback::Readback {
            fields,
            titles,
            first_local,
            recovering,
            pending,
            missing,
            data,
        }
        .verify(platform, self, &check, b, report, connect)
    }
}

fn baseline(platform: Platform, dir: &Path, dataset: &str, sync: &str, id: &str) -> Option<String> {
    let key = crate::identity::Device::open(platform.open(dir.join("identity")).ok()?)
        .ok()?
        .namespace(dataset)
        .ok()?
        .baseline();
    Some(format!(
        "{key}:{:x}",
        Sha256::digest(bytes(&(sync, id)).ok()?)
    ))
}

fn archive_signature(data: &Project, id: &str) -> Option<[u8; 32]> {
    let h = data.threads.iter().find(|h| h.metadata["id"] == id)?;
    archive_prefix(data, id, h.turns.len())
}
fn archive_prefix(data: &Project, id: &str, n: usize) -> Option<[u8; 32]> {
    let h = data.threads.iter().find(|h| h.metadata["id"] == id)?;
    let mut info = thread_info(h).ok()?;
    info.turns.as_mut()?.truncate(n);
    info.archived?;
    info.archived = None;
    signature(&info, h.entries.get(..n)?.iter().flatten().collect())
}
fn archive_only(before: &Project, after: &Project, id: &str, value: bool) -> bool {
    let mut project = before.metadata.clone();
    project["recencyAt"] = after.metadata["recencyAt"].clone();
    project == after.metadata
        && before.threads.len() == after.threads.len()
        && before.threads.iter().all(|h| {
            after.threads.iter().any(|other| {
                if h.metadata["id"] == id {
                    other.metadata["id"] == id
                        && other.archived == Some(value)
                        && other.metadata["cwd"] == h.metadata["cwd"]
                        && archive_signature(before, id)
                            .is_some_and(|sig| archive_signature(after, id) == Some(sig))
                } else {
                    other == h
                }
            })
        })
}

struct Field {
    prior: Option<Value>,
    apply: bool,
    expected: bool,
    remote: bool,
    checkpoint: Value,
}
impl Field {
    // Advance just the verified field. Local history may still await coordination.
    fn save(
        &self,
        platform: Platform,
        dir: &Path,
        dataset: &str,
        sync: &str,
        id: &str,
        checked: &VersionRef,
    ) -> Option<()> {
        let prior = self.prior.clone()?;
        if prior[0] != sync || prior[1] != id {
            return None;
        }
        save_field(
            platform,
            dir,
            dataset,
            prior,
            5,
            self.checkpoint.clone(),
            Some(checked),
        )
    }
}
fn save_field(
    platform: Platform,
    dir: &Path,
    dataset: &str,
    mut row: Value,
    index: usize,
    mut checkpoint: Value,
    checked: Option<&VersionRef>,
) -> Option<()> {
    let mut identity = platform.open(dir.join("identity")).ok()?;
    let name = baseline(platform, dir, dataset, row[0].as_str()?, row[1].as_str()?)?;
    let head = identity.read_ref(&name).ok()?;
    let previous = ObjectRef::seal(&bytes(&row).ok()?);
    if previous.key() != head.object {
        return None;
    }
    if let Some(checked) = checked {
        checkpoint
            .as_array_mut()?
            .extend([json!(checked), json!(previous)]);
    }
    let fields = row.as_array_mut()?;
    if index == fields.len() {
        fields.push(checkpoint);
    } else {
        *fields.get_mut(index)? = checkpoint;
    }
    let raw = bytes(&row).ok()?;
    let object = ObjectRef::seal(&raw).key();
    identity.put(&object, &raw).ok()?;
    identity
        .compare_exchange(&name, Some(head.version), &object)
        .ok()?;
    (identity.read_ref(&name).ok()?.object == object && identity.get(&object).ok()? == raw)
        .then_some(())
}
impl Check<'_> {
    fn intervening_archive(
        &self,
        platform: Platform,
        dir: &Path,
        id: &str,
        sent: bool,
        pending: &Value,
    ) -> Option<bool> {
        let (version, peer) = self.peer.as_ref()?;
        let prior: VersionRef = serde_json::from_value(pending.clone()).ok()?;
        if prior == *version {
            return Some(false);
        }
        let device = version.device.parse().ok()?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let d = branch(&store, &self.policy, device)?;
        let [catalog] = d.projects.as_slice() else {
            return None;
        };
        let position = |v: &VersionRef| catalog.versions.iter().position(|item| item == v);
        let range = catalog
            .versions
            .get(position(&prior)? + 1..position(version)?)?;
        let scope = crate::repository::Scope::project(catalog, self.policy.dataset(), device);
        // The verified tip may itself acknowledge the value we published,
        // even if the native user has already switched it back.
        let mut adopted = peer
            .members()
            .iter()
            .find(|m| m.thread == id)?
            .info
            .archived?
            == sent;
        for v in range {
            let s = load(&store, &scope, v).ok()?;
            let entry = s.members().iter().find(|entry| entry.thread == id)?;
            if s.skipped != 0 || s.project.archived == Some(true) {
                return None;
            }
            if entry.original.is_some() && entry.info.archived == Some(sent) {
                let middle = verified_history(platform, &store, &s, id, None)?;
                let last = verified_history(platform, &store, peer, id, None)?;
                if middle.native != last.native || middle.inline != last.inline {
                    return None;
                }
                adopted = true;
            }
        }
        Some(adopted)
    }
    fn archive_fields(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        data: &Project,
        links: &BTreeMap<String, String>,
        published: Option<&(VersionRef, Snapshot)>,
    ) -> Option<BTreeMap<String, Field>> {
        let mut fields = BTreeMap::new();
        let Some((version, peer)) = &self.peer else {
            return Some(fields);
        };
        let identity = platform.open(dir.join("identity")).ok()?;
        for m in peer.members() {
            let id = &m.thread;
            // Pending imports have no common field. Their independent consent
            // is requested only after resolving existing archive changes.
            let direct = self.returned.contains_key(id)
                || self
                    .increments
                    .get(id)
                    .is_some_and(|i| !i.receive && i.row[4].is_null());
            if !links.contains_key(id) && !direct {
                continue;
            }
            let remote = m.info.archived?;
            let local = data
                .threads
                .iter()
                .find(|h| h.metadata["id"] == *id)?
                .archived?;
            let name = baseline(platform, dir, self.policy.dataset(), sync, id)?;
            let mut base = None;
            let mut prior = None;
            match identity.read_ref(&name) {
                Ok(head) => {
                    let raw = identity.get(&head.object).ok()?;
                    let row: Value = decode(&raw).ok()?;
                    if ObjectRef::seal(&raw).key() != head.object || row[0] != sync || row[1] != *id
                    {
                        return None;
                    }
                    if local != remote {
                        prior = Some(row.clone());
                        let (v, s) = published?;
                        if row[4][1] != json!(links.get(id)) {
                            return None;
                        }
                        if row[2] != json!(v) {
                            let store = platform.repository(self.policy.root()?, dir)?;
                            let d = own(platform, &store, &self.policy, dir, self.source)??;
                            let c = d.projects.iter().find(|c| c.sync_id == sync)?;
                            same_member(platform, &store, c, &row, v, s)?;
                        } else if row[3]
                            != json!(s.members().iter().find(|m| m.thread == *id)?.business)
                        {
                            return None;
                        }
                    }
                    if !self.advancing(id) && !row[4].is_null() && row[4][1] != json!(links.get(id))
                    {
                        return None;
                    }
                    if !row[5].is_null() {
                        if row[5][0] != version.device {
                            return None;
                        }
                        let common = row[5][1].as_bool()?;
                        base = Some(common);
                        if local != remote
                            && !row[5][2].is_null()
                            && self.intervening_archive(platform, dir, id, !common, &row[5][2])?
                        {
                            base = Some(!common);
                        }
                    } else if !row[4].is_null() {
                        if row[4][0]["device"] != version.device {
                            return None;
                        }
                        base = Some(false);
                    } else if direct {
                        // A first unchanged echo already has the active original as its
                        // baseline. Do not mutate identity merely to restate it.
                        if !local && !remote {
                            continue;
                        }
                        // Restore accepts only active threads when establishing the handoff.
                        base = Some(false);
                    }
                }
                Err(Storage::Missing) if local == remote => {}
                _ => return None,
            }
            let fields::Archive {
                apply,
                expected,
                common,
            } = fields::archive(local, remote, base)?;
            fields.insert(
                id.clone(),
                Field {
                    prior,
                    apply,
                    expected,
                    remote,
                    checkpoint: json!([
                        version.device,
                        common,
                        (expected != remote).then_some(version)
                    ]),
                },
            );
        }
        Some(fields)
    }
}
