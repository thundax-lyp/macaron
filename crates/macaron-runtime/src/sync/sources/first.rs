use macaron_core::storage::local::Platform;
mod metadata;
// Local project coordination. Every write reopens the authorized Local pair.
use super::*;
mod increment;

use increment::Increment;

mod readback;
use macaron_core::sync::fields::{self, title_key};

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
    let head = match store.read_ref(&reference(p.dataset(), p.own)) {
        Err(Storage::Missing) => return Some(None),
        r => r.ok()?,
    };
    let d = directory::read(store, p.dataset(), p.own, &head).ok()?;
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
        let scope = c.scope(policy.dataset(), policy.own);
        for v in &c.versions {
            verification::verify(store, &scope, v)?;
        }
        publication::check_marker(store, c, c.versions.last()?)?;
    }
    log.reconcile(&journal, &d.receipts, None).ok()?;
    Some(())
}
impl Check<'_> {
    pub(crate) fn existing_image(
        &self,
        p: &crate::assets::Position,
        path: &str,
    ) -> Option<&ObjectRef> {
        let (name, blob) = self.images.get(p)?;
        (name == path).then_some(blob)
    }
    pub(crate) fn read_image(
        &self,
        platform: Platform,
        dir: &Path,
        blob: &ObjectRef,
        limit: usize,
    ) -> Option<Vec<u8>> {
        if blob.length > limit as u64 {
            return None;
        }
        // Selected::read has just checked the live binding and source tip.
        let bytes = platform
            .repository(self.policy.root()?, dir)?
            .get(&blob.key())
            .ok()?;
        (ObjectRef::seal(&bytes) == *blob).then_some(bytes)
    }
    pub(crate) fn current(&self, platform: Platform, dir: &Path) -> Option<()> {
        if !self.policy.current(platform, dir)
            || offline::scope(platform, dir, self.binding["project"]["syncId"].as_str()?)?
                != self.binding
        {
            return None;
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        if let Some((v, s)) = &self.peer {
            let id = v.device.parse().ok()?;
            let d = branch(&store, &self.policy, id)?;
            let c = d.projects.iter().find(|c| c.sync_id == s.sync_id)?;
            if d.projects.len() != 1
                || !d.pending_moves.is_empty()
                || c.versions.last() != self.tip.as_ref()
                || archived(&store, &self.policy, id, c)?.0 != *v
                || !self.policy.participates(id)
            {
                return None;
            }
        }
        Some(())
    }
    pub(crate) fn verify_images(&self, platform: Platform, dir: &Path) -> Option<()> {
        self.current(platform, dir)?;
        if self.images.is_empty() {
            return Some(());
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        let mut verified = BTreeSet::new();
        for (_, blob) in self.images.values() {
            if verified.insert((blob.sha256, blob.length))
                && ObjectRef::seal(&store.get(&blob.key()).ok()?) != *blob
            {
                return None;
            }
        }
        Some(())
    }
    pub(crate) fn before_receive(&self, platform: Platform, dir: &Path, id: &str) -> Option<()> {
        self.current(platform, dir)?;
        let plan = self.increments.get(id)?;
        plan.unchanged(platform, dir, self.policy.dataset())?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let d = own(platform, &store, &self.policy, dir, self.source)??;
        let c = d.projects.iter().find(|c| c.sync_id == plan.row[0])?;
        let (v, _) = archived(&store, &self.policy, self.policy.own, c)?;
        (plan.receive && plan.row[2] == json!(v)).then_some(())
    }
    pub(crate) fn project<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        p: &mut Project,
    ) -> Option<BTreeMap<String, String>> {
        self.project_with_map(platform, dir, client, p, &[])
    }
    fn project_with_map<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        p: &mut Project,
        map: &[(&str, Option<&str>, &str)],
    ) -> Option<BTreeMap<String, String>> {
        self.verify_images(platform, dir)?;
        let deps = restore::dependencies::Index::load(platform, dir)?;
        let mut linked = BTreeMap::new();
        if !self.returned.is_empty() {
            let current = observed(p)?;
            for (id, digest) in &self.returned {
                if current.get(id) != Some(digest) {
                    return None;
                }
            }
        }
        if let Some((v, s)) = &self.peer {
            for m in &s.members {
                if self.returned.contains_key(&m.thread) || self.deferred.contains(&m.thread) {
                    continue;
                }
                let inc = self.increments.get(&m.thread);
                if let Some(i) = inc {
                    i.unchanged(platform, dir, self.policy.dataset())?;
                    i.prune(client, p)?;
                    if !i.receive && i.row[4].is_null() {
                        continue;
                    }
                    if i.receive && i.consumed.is_none() && !map.is_empty() {
                        continue;
                    }
                }
                if !map.is_empty() && !deps.check(self.policy.dataset(), &m.thread)? {
                    continue;
                }
                if p.threads.iter().any(|h| h.metadata["id"] == m.thread) {
                    return None;
                }
                let v = inc
                    .and_then(|i| i.consumed.as_ref())
                    .map(|x| &x.0)
                    .or_else(|| self.prepared.get(&m.thread))
                    .unwrap_or(v);
                // A peer may echo our latest publication. Reopen the specific
                // handoff that created this native target, never the echo.
                let parent = inc.filter(|i| !i.receive).and_then(Increment::parent);
                let v = parent.as_ref().unwrap_or(v);
                let item = restore::Restore {
                    home: dir.parent()?,
                    host: self.source,
                    from_default: true,
                    map,
                    replica: restore::Replica {
                        connection: None,
                        root: self.policy.root()?,
                        snapshot: &v.snapshot,
                        thread: &m.thread,
                    },
                };
                let confirmed = if let Some(row) = self.named.get(&m.thread) {
                    if increment::read_row(
                        platform,
                        dir,
                        self.policy.dataset(),
                        row[0].as_str()?,
                        &m.thread,
                    )? != *row
                    {
                        return None;
                    }
                    Some((row[4][1].as_str()?, m.info.name.as_deref()?))
                } else {
                    None
                };
                let target = restore::chain::project_sync(
                    platform,
                    &item,
                    client,
                    v,
                    p,
                    self.field_targets.get(&m.thread).map(String::as_str),
                    (inc.is_some(), confirmed),
                )?;
                if let Some(i) = inc {
                    if !i.receive && i.row[4][1] != target {
                        return None;
                    }
                    let incoming = m.info.turns.as_ref()?.len();
                    let consumed = i.consumed.as_ref().map_or(incoming, |x| x.1);
                    let projected = p.threads.last_mut()?;
                    // A later peer append and a local append from the same
                    // handed prefix form a fork, even before local publication.
                    if !i.recovery && consumed < incoming && projected.turns.len() > consumed {
                        return None;
                    }
                    i.normalize(projected, consumed)?;
                }
                if !deps.check(self.policy.dataset(), &m.thread)?
                    || !deps.check(self.policy.dataset(), &target)?
                    || linked.values().any(|t| t == &target)
                {
                    return None;
                }
                linked.insert(m.thread.clone(), target);
            }
        }
        let mut independent = Project {
            metadata: p.metadata.clone(),
            requested_sources: p.requested_sources,
            threads: vec![],
        };
        for mut h in std::mem::take(&mut p.threads) {
            let id = h.metadata["id"].as_str()?;
            if linked.contains_key(id) {
                p.threads.push(h);
                continue;
            }
            if deps.check(self.policy.dataset(), id)? {
                return None;
            }
            for t in &mut h.turns {
                t.as_object_mut()?.remove("macaronInherited");
            }
            independent.threads.push(h)
        }
        if !attachments(client, &independent)?.is_empty() {
            return None;
        }
        p.threads.extend(independent.threads);
        Some(linked)
    }
}
fn pause(reason: &str) -> Value {
    json!({"success":false,"error":"首次同步暂停，请逐项核对来源、映射和历史。","data":{"reason":reason,"baselineAdvanced":false,"published":false}})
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
            let root = policy.root()?;
            if (platform.files.overlap)(root, self.source)
                || (platform.files.overlap)(&dir, self.source)
            {
                return None;
            }
            let repo = (platform.files.lock)(root).ok()?;
            let store = platform.repository(root, &dir)?;
            let selected = resolve(&policy, &store, self.from)?;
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
            self.run_sync(platform, answers, connect, &mut record)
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
        mut connect: impl FnMut(bool) -> Option<T>,
        record: &mut bool,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let home = (platform.files.lock)(self.home).ok()?;
        let config = (platform.files.lock)(&dir).ok()?;
        let policy = Policy::load(platform, &dir)?;
        let root = policy.root()?;
        if (platform.files.overlap)(root, self.source)
            || (platform.files.overlap)(&dir, self.source)
        {
            return None;
        }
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
        let selected = resolve(&policy, &store, self.from)?;
        let known = policy.discovered(&store)?;
        let describe =
            |r: &mut Value| describe_sources(&mut r["data"], &policy, &selected, Some(&known));
        let pause = |reason: &str| {
            let mut r = pause(reason);
            describe(&mut r);
            r
        };
        if selected.len() > 1 {
            return Some(pause("ambiguousSources"));
        }
        let prior = own(platform, &store, &policy, &dir, self.source)?;
        let old = prior
            .as_ref()
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync));
        let mut client = connect(false)?;
        let mut data = live(platform, &client, &dir, self.source, &policy, b)?;
        let mut missing = BTreeSet::new();
        let mut published = None;
        if let Some(c) = old {
            let snap = load(
                &store,
                &c.scope(policy.dataset(), policy.own),
                c.versions.last()?,
            )
            .ok()?;
            if snap.skipped != 0 || snap.project.archived == Some(true) {
                return Some(pause("incompleteOrArchived"));
            }
            for m in &snap.members {
                if !data.threads.iter().any(|h| h.metadata["id"] == m.thread) {
                    missing.insert(m.thread.clone());
                }
            }
            // Preserve the tip for missing-member checks. For a return trip,
            // resolve a same-business original only through the verified pair.
            if !selected.is_empty() {
                published = Some(archived(&store, &policy, policy.own, c)?);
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
        let mut tip = None;
        let peer = if let Some(&id) = selected.first() {
            let d = branch(&store, &policy, id)?;
            let [c] = d.projects.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            tip = c.versions.last().cloned();
            let (v, s) = archived(&store, &policy, id, c)?;
            if !d.pending_moves.is_empty() || s.skipped != 0 || s.project.archived == Some(true) {
                return Some(pause("incompleteOrArchived"));
            }
            let current = observed(&data)?;
            let Some(entries) = index(&store, &s) else {
                // Segment verification can fail on a missing blob before sync_images.
                for m in &s.members {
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
            for (thread, seen) in entries {
                if seen.masked {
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
                    let peer = s.members.iter().find(|m| m.thread == thread)?;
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
                    if let Some(m) = ls.members.iter().find(|m| m.thread == thread) {
                        let remote = s.members.iter().find(|m| m.thread == thread)?;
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
                    let peer = s.members.iter().find(|m| m.thread == thread)?;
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
                        .is_some_and(|(_, p)| p.members.iter().any(|m| m.thread == thread))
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
                                        && s.members.iter().any(|m| {
                                            m.thread == thread && m.info.archived != h.archived
                                        })
                                }) {
                                    field_targets.insert(thread.clone(), target.to_owned());
                                }
                                let incoming = s.members.iter().find(|m| m.thread == thread)?;
                                if confirmed_title(&row, local_snapshot, incoming, &v) {
                                    named.insert(thread.clone(), row.clone());
                                }
                                let prev: VersionRef =
                                    serde_json::from_value(row[4][0].clone()).ok()?;
                                if prev != v && c.versions.contains(&prev) {
                                    let snap =
                                        load(&store, &c.scope(policy.dataset(), id), &prev).ok()?;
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
            for m in &local.members {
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
                if remote.members.iter().any(|x| x.thread == *id) {
                    let incoming = increment::member_turns(remote, id)?;
                    if increment::extension(
                        turns,
                        incoming,
                        &increment::original(&store, local, id)?,
                        &increment::original(&store, remote, id)?,
                    )
                    .is_none()
                        || turns.iter().zip(incoming).any(|(t, u)| {
                            !u.inherited.as_ref().is_some_and(|o| {
                                o.dataset == tip.dataset
                                    && o.device == tip.device
                                    && o.snapshot == tip.snapshot
                                    && o.thread == *id
                                    && o.turn == t.id
                            })
                        })
                    {
                        return Some(pause("noCommonVersion"));
                    }
                }
                first_local.insert(id.clone());
            }
            if !first_local.is_empty() {
                let catalog = old?;
                let scope = catalog.scope(policy.dataset(), policy.own);
                for version in catalog.versions.iter().rev().skip(1) {
                    let prior = load(&store, &scope, version).ok()?;
                    if prior.skipped != 0
                        || prior
                            .members
                            .iter()
                            .any(|m| first_local.contains(&m.thread))
                    {
                        return Some(pause("noCommonVersion"));
                    }
                }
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
            if let (Some(&source), Some((v, s))) = (selected.first(), &check.peer) {
                let _ = crate::config::recent::observe(
                    platform,
                    &dir,
                    source,
                    &s.sync_id,
                    &v.snapshot,
                    s.members.len(),
                );
            }
        };
        // A fallback original behind a masked tip is not the latest observation.
        if answers.is_empty()
            && check
                .peer
                .as_ref()
                .is_some_and(|(v, _)| Some(v) == check.tip.as_ref())
        {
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
                s.members.iter().any(|m| {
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
                .members
                .iter()
                .map(|m| Some((m.thread.as_str(), PublishedFields::from_info(&m.info)?)))
                .collect::<Option<BTreeMap<_, _>>>()?;
            for m in &check.peer.as_ref()?.1.members {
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
            let result = selection.sync(&check, || connect(false), answers, &started);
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

// The peer may already have acknowledged our pending title before we next sync.
fn confirmed_title(row: &Value, local: &Snapshot, peer: &Member, version: &VersionRef) -> bool {
    peer.info.name.is_some()
        && (row[8] == json!([title_key(&peer.info.name), null])
            || row[8][1]["device"] == version.device)
        && local.members.iter().any(|m| {
            m.thread == peer.thread && m.info.name == peer.info.name && row[3] == json!(m.business)
        })
}
// Only the checked name may differ from the handoff. Preserve every other
// field and compare both original and inline renditions as before.
fn handoff_history(
    platform: Platform,
    store: &Local,
    snap: &Snapshot,
    peer: &Member,
    confirmed: bool,
) -> Option<VerifiedHistory> {
    let mut info = snap
        .members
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
fn returned_digest(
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
        &catalog.scope(&version.dataset, version.device.parse().ok()?),
        version,
    )
    .ok()?;
    let source = handoff_history(platform, store, &original, peer, confirmed)?;
    (source.native == local.native && source.inline == local.inline).then_some(local)
}

type ReusedImages = std::collections::HashMap<crate::assets::Position, (String, ObjectRef)>;
struct VerifiedHistory {
    native: [u8; 32],
    inline: [u8; 32],
    images: ReusedImages,
}

// Compare the same rendition that restore prepends. A local locator is only
// an occurrence identifier. It must never be opened as a new upload.
fn verified_history(
    platform: Platform,
    store: &Local,
    snap: &Snapshot,
    thread: &str,
    info: Option<&ThreadInfo>,
) -> Option<VerifiedHistory> {
    let member = snap.members.iter().find(|m| m.thread == thread)?;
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

impl Plan<'_> {
    // A preview may explain a prepared zero-turn target only after checking
    // both published versions, our own baseline, and the native handoff.
    pub(super) fn projected<T: Native>(
        &self,
        dir: &Path,
        host: &Path,
        sync: &str,
        client: &T,
        p: &mut Project,
        versions: &mut BTreeMap<String, Vec<Seen>>,
    ) -> Option<BTreeSet<String>> {
        let platform = self.platform;
        let mut mapped = BTreeSet::new();
        let Some(c) = self
            .branches
            .get(&self.policy.own)
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync))
        else {
            return Some(mapped);
        };
        let identity = platform.open(dir.join("identity")).ok()?;
        let (version, prior) = archived(self.store, self.policy, self.policy.own, c)?;
        for (id, owner) in &self.prior {
            if owner != sync
                || !self
                    .dependencies
                    .as_ref()?
                    .check(self.policy.dataset(), id)
                    .unwrap_or(false)
            {
                continue;
            }
            let name = baseline(platform, dir, self.policy.dataset(), sync, id)?;
            let head = match identity.read_ref(&name) {
                Err(Storage::Missing) => continue,
                r => r.ok()?,
            };
            let raw = identity.get(&head.object).ok()?;
            let row: Value = decode(&raw).ok()?;
            if ObjectRef::seal(&raw).key() != head.object || row[0] != sync || row[1] != *id {
                return None;
            }
            if row[2] != json!(version) || row[4].is_null() {
                continue;
            }
            let peer: VersionRef = serde_json::from_value(row[4][0].clone()).ok()?;
            let device = peer.device.parse().ok()?;
            let Some(d) = self.branches.get(&device) else {
                continue;
            };
            let Some(owner) = d.owners.get(id) else {
                continue;
            };
            if d.unknown_owner || d.pending_moves.values().any(|old| old.contains(owner)) {
                continue;
            }
            let source = d.projects.iter().find(|c| c.sync_id == *owner)?;
            if archived(self.store, self.policy, device, source)?.0 != peer {
                continue;
            }
            let item = restore::Restore {
                home: dir.parent()?,
                host,
                from_default: true,
                map: &[],
                replica: restore::Replica {
                    connection: None,
                    root: self.policy.root()?,
                    snapshot: &peer.snapshot,
                    thread: id,
                },
            };
            if p.threads.iter().any(|h| h.metadata["id"] == *id) {
                return None;
            }
            let target = restore::chain::project_member(platform, &item, client, &peer, p, None)?;
            if row[4][1] != target {
                return None;
            }
            mapped.insert(id.clone());
        }
        // The source may never have restored from the receiver. Require
        // proof of the exact local publication for each returned member.
        for (&device, d) in &self.branches {
            if device == self.policy.own {
                continue;
            }
            for source in &d.projects {
                if source.sync_id == sync
                    || d.pending_moves
                        .values()
                        .any(|old| old.contains(&source.sync_id))
                    || !versions
                        .keys()
                        .any(|id| d.owners.get(id) == Some(&source.sync_id))
                {
                    continue;
                }
                let Some((_, remote)) = archived(self.store, self.policy, device, source) else {
                    continue;
                };
                if remote.skipped != 0 || remote.project.archived == Some(true) {
                    continue;
                }
                for member in &remote.members {
                    let Some(seen) = versions.get_mut(&member.thread) else {
                        continue;
                    };
                    if returned_digest(platform, self.store, c, member, &remote, &prior, false)
                        .is_some()
                    {
                        // Preview compares the original rendition with the peer's actual archive flag.
                        let original = prior.members.iter().find(|m| m.thread == member.thread)?;
                        let mut info = original.info.clone();
                        info.archived = member.info.archived;
                        let copy = crate::redaction::reopen(
                            self.store,
                            &original.receipt,
                            &self::source(&original.thread, &prior.snapshot),
                        )
                        .ok()?;
                        let digest = signature(
                            &info,
                            copy.native_candidate()
                                .ok()?
                                .iter()
                                .map(|r| &r.event)
                                .collect(),
                        )?;
                        seen.push(Seen {
                            id: device,
                            masked: false,
                            digest: Some(digest),
                            snapshot: remote.snapshot.clone(),
                        });
                    }
                }
            }
        }
        Some(mapped)
    }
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

// Backup includes project coverage in the business tag. A sibling addition
// can change that tag without changing this thread. Verify the entire span.
fn same_member(
    platform: Platform,
    store: &Local,
    c: &Catalog,
    row: &Value,
    v: &VersionRef,
    s: &Snapshot,
) -> Option<()> {
    let id = row[1].as_str()?;
    let member = s.members.iter().find(|m| m.thread == id)?;
    let from = c.versions.iter().position(|prev| row[2] == json!(prev))?;
    let to = c.versions.iter().position(|last| last == v)?;
    let scope = c.scope(&v.dataset, v.device.parse().ok()?);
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
        let old = snap.members.iter().find(|m| m.thread == id)?;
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
        let scope = catalog.scope(self.policy.dataset(), device);
        // The verified tip may itself acknowledge the value we published,
        // even if the native user has already switched it back.
        let mut adopted = peer
            .members
            .iter()
            .find(|m| m.thread == id)?
            .info
            .archived?
            == sent;
        for v in range {
            let s = load(&store, &scope, v).ok()?;
            let entry = s.members.iter().find(|entry| entry.thread == id)?;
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
        for m in &peer.members {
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
                            != json!(s.members.iter().find(|m| m.thread == *id)?.business)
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
