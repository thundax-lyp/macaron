// Local project coordination. Every write reopens the authorized Local pair.
use super::*;
mod increment;
use crate::local::checks::{fingerprint, lock};
use increment::Increment;

fn title_key(name: &Option<String>) -> Value {
    json!(format!("{:x}", Sha256::digest(json!(name).to_string())))
}

pub struct Sync<'a> {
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
fn own(store: &Local, p: &Policy, dir: &Path, host: &Path) -> Option<Option<directory::Directory>> {
    let head = match store.read_ref(&reference(p.dataset(), p.own)) {
        Err(Storage::Missing) => return Some(None),
        r => r.ok()?,
    };
    let d = directory::read(store, p.dataset(), p.own, &head).ok()?;
    if let Some(tag) = d.source_tag {
        p.source_matches(dir, host, tag)?.then_some(())?;
    }
    if !d.pending_moves.is_empty() {
        return None;
    }
    Some(Some(d))
}
fn settled(
    dir: &Path,
    policy: &Policy,
    store: &Local,
    prior: Option<&directory::Directory>,
) -> Option<()> {
    let journal = crate::setup::state_path(dir, &policy.scope["setup"], "publication.journal")?;
    let Some(d) = prior else {
        return crate::local::checks::absent(&journal).ok()?.then_some(());
    };
    crate::local::checks::ensure_file(&journal).ok()?;
    for c in &d.projects {
        let scope = c.scope(policy.dataset(), policy.own);
        for v in &c.versions {
            verification::verify(store, &scope, v)?;
        }
        publication::check_marker(store, c, c.versions.last()?)?;
    }
    crate::journal::Journal::reconcile(&journal, &d.receipts, None).ok()?;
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
    pub(crate) fn read_image(&self, dir: &Path, blob: &ObjectRef, limit: usize) -> Option<Vec<u8>> {
        if blob.length > limit as u64 {
            return None;
        }
        // Selected::read has just checked the live binding and source tip.
        let bytes = Local::repository(self.policy.root()?, dir)?
            .get(&blob.key())
            .ok()?;
        (ObjectRef::seal(&bytes) == *blob).then_some(bytes)
    }
    pub(crate) fn current(&self, dir: &Path) -> Option<()> {
        if !self.policy.current(dir)
            || offline::scope(dir, self.binding["project"]["syncId"].as_str()?)? != self.binding
        {
            return None;
        }
        let store = Local::repository(self.policy.root()?, dir)?;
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
    pub(crate) fn verify_images(&self, dir: &Path) -> Option<()> {
        self.current(dir)?;
        if self.images.is_empty() {
            return Some(());
        }
        let store = Local::repository(self.policy.root()?, dir)?;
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
    pub(crate) fn before_receive(&self, dir: &Path, id: &str) -> Option<()> {
        self.current(dir)?;
        let plan = self.increments.get(id)?;
        plan.unchanged(dir, self.policy.dataset())?;
        let store = Local::repository(self.policy.root()?, dir)?;
        let d = own(&store, &self.policy, dir, self.source)??;
        let c = d.projects.iter().find(|c| c.sync_id == plan.row[0])?;
        let (v, _) = archived(&store, &self.policy, self.policy.own, c)?;
        (plan.receive && plan.row[2] == json!(v)).then_some(())
    }
    pub(crate) fn project<T: Transport>(
        &self,
        dir: &Path,
        client: &Client<T>,
        p: &mut Project,
    ) -> Option<BTreeMap<String, String>> {
        self.project_with_map(dir, client, p, &[])
    }
    fn project_with_map<T: Transport>(
        &self,
        dir: &Path,
        client: &Client<T>,
        p: &mut Project,
        map: &[(&str, Option<&str>, &str)],
    ) -> Option<BTreeMap<String, String>> {
        self.verify_images(dir)?;
        let deps = restore::dependencies::Index::load(dir)?;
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
                    i.unchanged(dir, self.policy.dataset())?;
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
                        root: self.policy.root()?,
                        snapshot: &v.snapshot,
                        thread: &m.thread,
                    },
                };
                let confirmed = if let Some(row) = self.named.get(&m.thread) {
                    if increment::read_row(dir, self.policy.dataset(), row[0].as_str()?, &m.thread)?
                        != *row
                    {
                        return None;
                    }
                    Some((row[4][1].as_str()?, m.info.name.as_deref()?))
                } else {
                    None
                };
                let target = restore::chain::project_sync(
                    &item,
                    client,
                    v,
                    p,
                    self.field_targets.get(&m.thread).map(String::as_str),
                    inc.is_some(),
                    confirmed,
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
    pub fn execute<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        connect: impl FnMut(bool) -> Option<Client<T>>,
    ) -> Option<Value> {
        self.execute_selected(None, answers, connect)
    }
    pub fn execute_selected<T: Transport>(
        &self,
        second: Option<&str>,
        answers: &[(&str, &str)],
        mut connect: impl FnMut(bool) -> Option<Client<T>>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let setup = dir.join("setup.json");
        let initial = crate::local::checks::read_setup(&setup).ok()?;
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
            let guard = lock(&dir).ok()?;
            let policy = Policy::load(&dir)?;
            let root = policy.root()?;
            if crate::local::overlap(root, self.source) || crate::local::overlap(&dir, self.source)
            {
                return None;
            }
            let repo = lock(root).ok()?;
            let store = Local::repository(root, &dir)?;
            let selected = resolve(&policy, &store, self.from)?;
            let known = policy.discovered(&store)?;
            drop((guard, store, repo));
            let mut r = if selected.is_empty() {
                let selection = formal::Selection {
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
                plan.verify_move(&policy, &[sync, other], answers, || connect(false))?
            };
            describe_sources(&mut r["data"], &policy, &selected, Some(&known));
            r["data"]["baselineAdvanced"] = json!(false);
            Some(r)
        } else {
            self.run_sync(answers, connect, &mut record)
        };
        if !record
            || answers
                .iter()
                .any(|(_, v)| matches!(*v, "cancel" | "defer"))
        {
            return report;
        }
        let Ok(_guard) = lock(&dir) else {
            return crate::config::recent::warn(report);
        };
        if crate::local::checks::read_setup(&setup).ok().as_ref() != Some(&initial) {
            return crate::config::recent::warn(report);
        }
        crate::config::recent::finish(&dir, crate::config::recent::Operation::Sync, report, || {
            None
        })
    }
    fn run_sync<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        mut connect: impl FnMut(bool) -> Option<Client<T>>,
        record: &mut bool,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let home = lock(self.home).ok()?;
        let config = lock(&dir).ok()?;
        let policy = Policy::load(&dir)?;
        let root = policy.root()?;
        if crate::local::overlap(root, self.source) || crate::local::overlap(&dir, self.source) {
            return None;
        }
        let repo = lock(root).ok()?;
        let store = Local::repository(root, &dir)?;
        let bindings = Settings::open(&dir.join("identity"), policy.dataset(), &[])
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
            bound.check(&dir, sync)?;
        }
        let binding = offline::scope(&dir, sync)?;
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
        let prior = own(&store, &policy, &dir, self.source)?;
        let old = prior
            .as_ref()
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync));
        let mut client = connect(false)?;
        let mut data = live(&client, &dir, self.source, &policy, b)?;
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
        let deps = restore::dependencies::Index::load(&dir)?;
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
                        &restore::Replica {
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
                    let confirmed = increment::read_row(&dir, policy.dataset(), sync, &thread)
                        .is_some_and(|row| {
                            row[2] == json!(lv)
                                && row[4].is_null()
                                && confirmed_title(&row, prior, peer, &v)
                        });
                    returned_digest(&store, old?, peer, &s, prior, confirmed)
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
                                &client,
                                &dir,
                                &store,
                                (lv, ls),
                                (&v, &s),
                                &thread,
                                &data,
                            ) {
                                missing.remove(&thread);
                                if i.receive
                                    && i.consumed.is_none()
                                    && !restore::chain::prepared(&dir, &v, &thread)?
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
                        let identity = Local::open(dir.join("identity")).ok()?;
                        let name = baseline(&dir, policy.dataset(), sync, &thread)?;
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
                                    same_member(&store, old?, &row, local_version, local_snapshot)?;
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
                                        &store,
                                        &snap,
                                        incoming,
                                        named.contains_key(&thread),
                                    )?;
                                    let latest = verified_history(&store, &s, &thread, None)?;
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
                    let identity = Local::open(dir.join("identity")).ok()?;
                    let name = baseline(&dir, policy.dataset(), sync, &thread)?;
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
            let identity = Local::open(dir.join("identity")).ok()?;
            for m in &local.members {
                let id = &m.thread;
                if increments.contains_key(id)
                    || !data.threads.iter().any(|h| h.metadata["id"] == *id)
                {
                    continue;
                }
                let name = baseline(&dir, policy.dataset(), sync, id)?;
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
            fingerprint(self.source).ok()?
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
            && settled(&dir, &policy, &store, prior.as_ref()).is_none()
        {
            return Some(pause("verifyCurrentBatch"));
        }
        // Rejected confirmations and unverified handoffs must leave local state intact.
        let observe = || {
            if let (Some(&source), Some((v, s))) = (selected.first(), &check.peer) {
                let _ = crate::config::recent::observe(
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
        if !receive.is_empty() {
            let (_, s) = check.peer.as_ref()?;
            let [target] = b["roots"].as_array()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            let [source] = s.project.roots.as_ref()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            map.push((s.sync_id.as_str(), Some(source.as_str()), target.as_str()?));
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
        let Some(links) = check.project_with_map(&dir, &client, &mut data, &map) else {
            return Some(pause("dependencyReview"));
        };
        client.close();
        let fields = if recovering || self.recover_thread.is_some() {
            BTreeMap::new()
        } else if let Some(fields) =
            check.archive_fields(&dir, sync, &data, &links, published.as_ref())
        {
            fields
        } else {
            return Some(pause("archiveUnknown"));
        };
        if let Some((id, field)) = fields.iter().find(|(_, field)| field.apply) {
            let target = links.get(id).unwrap_or(id);
            let (action, label) = if field.remote {
                ("archive", "归档")
            } else {
                ("unarchive", "解档")
            };
            let key = crate::setup::comparison_key(
                &dir,
                crate::local::effective_uid(),
                false,
                &policy.scope["setup"],
            )?;
            let token = crate::protection::comparison::tag(
                &key,
                &bytes(&(
                    "sync-archive",
                    &check.pin,
                    id,
                    target,
                    action,
                    observed(&data)?,
                    &data.metadata,
                    &field.checkpoint,
                    &field.prior,
                    published.as_ref().map(|p| &p.0),
                    restore::epoch(&dir, "sync-archive")?,
                ))
                .ok()?,
            )
            .map(|b| format!("{b:02x}"))
            .concat();
            if answers != [(token.as_str(), action)] {
                if matches!(answers,[(given,"cancel")] if *given==token) {
                    restore::advance(&dir, "sync-archive")?;
                    return Some(pause("archiveCancelled"));
                }
                if !answers.is_empty() {
                    return Some(pause("archiveChanged"));
                }
                let mut r = pause("archiveConfirmation");
                r["confirmations"] = json!([{"id":token,"subject":id,"question":format!("是否{label}本机原生会话 {target}？"),"options":[{"value":action,"label":label},{"value":"cancel","label":"取消"}]}]);
                return Some(r);
            }
            restore::advance(&dir, "sync-archive")?;
            let mut writer = connect(true)?;
            let mut fresh = live(&writer, &dir, self.source, &policy, b)?;
            if check.project_with_map(&dir, &writer, &mut fresh, &map)? != links || fresh != data {
                return Some(pause("archiveChanged"));
            }
            check.current(&dir)?;
            *record = true;
            let receipt = writer.set_archived(target, field.remote);
            writer.close();
            if receipt.is_none() {
                return Some(pause("archiveReceiptUnknown"));
            }
            let mut reader = connect(false)?;
            let mut after = live(&reader, &dir, self.source, &policy, b)?;
            if check.returned.contains_key(id) {
                check
                    .returned
                    .insert(id.clone(), *observed(&after)?.get(id)?);
            }
            if check.project_with_map(&dir, &reader, &mut after, &map)? != links
                || !archive_only(&data, &after, id, field.remote)
            {
                return Some(pause("archiveVerificationFailed"));
            }
            reader.close();
            check.current(&dir)?;
            field.save(&dir, policy.dataset(), sync, id, &published.as_ref()?.0)?;
            let mut r = pause("archiveVerified");
            r["data"]["archiveBaselineAdvanced"] = json!(true);
            r["error"] = json!("已核实本机归档状态，请重新运行同步核对发布。");
            r["data"]["next"] = json!("sync");
            return Some(r);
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

        // Compare the live name against a common field, independent of the
        // inherited history offset. A sent name is not yet an acknowledgement.
        let mut titles = BTreeMap::new();
        if !recovering && self.recover_thread.is_none() {
            for (id, plan) in &check.increments {
                let (version, peer) = check.peer.as_ref()?;
                let old = published
                    .as_ref()?
                    .1
                    .members
                    .iter()
                    .find(|m| m.thread == *id)?;
                let remote = peer.members.iter().find(|m| m.thread == *id)?;
                let projected = data.threads.iter().find(|h| h.metadata["id"] == *id)?;
                let local = if plan.active == *id {
                    plan.name.clone()
                } else {
                    plan.name.clone().or_else(|| old.info.name.clone())
                };
                let incoming = &remote.info.name;
                let base = &plan.title_base(&store, (version, peer), &old.info)?;
                if old.info.title != remote.info.title
                    || projected.archived != Some(false)
                    || (local != *incoming && check.tip.as_ref() != Some(version))
                {
                    return Some(pause("titleUnknown"));
                }
                let ours = title_key(&local);
                let theirs = title_key(incoming);
                let chosen = if local == *incoming || ours == *base {
                    incoming
                } else if theirs == *base {
                    &local
                } else {
                    return Some(pause("titleConflict"));
                };
                titles.insert(
                    id.clone(),
                    if chosen == incoming {
                        json!([theirs, null])
                    } else {
                        json!([base, version])
                    },
                );
                let target = links.get(id).unwrap_or(id);
                let current = if plan.receive {
                    thread_info(projected).ok()?.name
                } else {
                    plan.name.clone()
                };
                if current == *chosen {
                    continue;
                }
                let Some(name) = chosen else {
                    return Some(pause("titleUnknown"));
                };
                // A successor is not the active target until publication. Only
                // update a nonempty name we wrote and verified on this handoff.
                let source = plan
                    .consumed
                    .as_ref()
                    .map(|x| &x.0)
                    .or_else(|| check.prepared.get(id))
                    .unwrap_or(version);
                let receipt = |value| json!([source, target, title_key(value)]);
                if !answers.is_empty()
                    || (plan.receive
                        && match plan.row.get(9) {
                            Some(saved) => *saved != receipt(&current),
                            None => current.is_some(),
                        })
                {
                    return Some(pause("titleChanged"));
                }
                let verified = receipt(chosen);
                let mut writer = connect(true)?;
                let mut fresh = live(&writer, &dir, self.source, &policy, b)?;
                let listed = fresh
                    .threads
                    .iter()
                    .find(|h| h.metadata["id"] == *target)
                    .map(|h| h.metadata.clone());
                if check.project(&dir, &writer, &mut fresh).as_ref() != Some(&links)
                    || fresh != data
                {
                    return Some(pause("titleChanged"));
                }
                check.current(&dir)?;
                plan.unchanged(&dir, policy.dataset())?;
                let native = b["nativeProject"].as_str()?;
                let mut before = writer
                    .history(
                        native,
                        target,
                        false,
                        listed.as_ref().map(|v| (false, v)),
                        None,
                    )
                    .ok()?;
                before.archived = Some(false);
                if plan.receive {
                    if before.metadata["name"] != json!(current) {
                        return Some(pause("titleChanged"));
                    }
                } else if plan.check(&before).is_none() {
                    return Some(pause("titleChanged"));
                }
                *record = true;
                let receipt = writer.set_name(target, name);
                writer.close();
                if receipt.is_none() {
                    return Some(pause("titleReceiptUnknown"));
                }
                let mut reader = connect(false)?;
                let mut live_after = live(&reader, &dir, self.source, &policy, b)?;
                before.metadata["name"] = json!(name);
                let key = id.clone();
                let prior = plan.row.clone();
                let apply = !plan.receive;
                if apply {
                    check.increments.get_mut(&key)?.stamp = increment::stamp(&before)?;
                }
                data.threads
                    .iter_mut()
                    .find(|h| h.metadata["id"] == key)?
                    .metadata["name"] = json!(name);
                if check.project(&dir, &reader, &mut live_after).as_ref() != Some(&links)
                    || observed(&live_after)? != observed(&data)?
                {
                    return Some(pause("titleVerificationFailed"));
                }
                reader.close();
                check.current(&dir)?;
                let mut r = pause("titleVerified");
                if apply {
                    save_field(&dir, policy.dataset(), prior, 8, titles.remove(&key)?, None)?;
                    r["data"]["titleBaselineAdvanced"] = json!(true);
                } else {
                    save_field(&dir, policy.dataset(), prior, 9, verified, None)?;
                }
                r["error"] = json!("已核实本机标题，请重新运行同步核对发布。");
                r["data"]["next"] = json!("sync");
                return Some(r);
            }
        }

        let selection = formal::Selection {
            home: self.home,
            source: self.source,
            key: crate::setup::comparison_key,
            sync,
        };
        let mut pending = BTreeSet::new();
        let repair = if recovering {
            if !answers.is_empty() || settled(&dir, &policy, &store, prior.as_ref()).is_none() {
                return Some(pause("verifyCurrentBatch"));
            }
            let (v, local) = published.as_ref()?;
            // Deferred projection also contains newly repaired members. Only
            // count work left beyond the publication we are repairing.
            pending.extend(missing.iter().cloned());
            fn fields(info: &ThreadInfo) -> Option<(bool, Option<&str>, Option<&str>)> {
                Some((info.archived?, info.name.as_deref(), info.title.as_deref()))
            }
            let published_members = local
                .members
                .iter()
                .map(|m| {
                    Some((
                        m.thread.as_str(),
                        (m.info.turns.as_ref()?.len(), fields(&m.info)?),
                    ))
                })
                .collect::<Option<BTreeMap<_, _>>>()?;
            for m in &check.peer.as_ref()?.1.members {
                let count = m.info.turns.as_ref()?.len();
                let remote = fields(&m.info)?;
                if published_members
                    .get(m.thread.as_str())
                    .is_none_or(|&(n, metadata)| count > n || remote != metadata)
                {
                    pending.insert(m.thread.clone());
                }
            }
            for h in &data.threads {
                let id = h.metadata["id"].as_str()?;
                let info = thread_info(h).ok()?;
                if published_members.get(id) != Some(&(h.turns.len(), fields(&info)?)) {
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
        let incomplete = |mut outcome: Value, reason: &str| {
            outcome["success"] = json!(false);
            outcome["data"]["reason"] = json!(reason);
            outcome["error"] = json!("发布结果已返回，共同版本未全部核实，请重新核对。");
            Some(outcome)
        };
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        let _repo = lock(root).ok()?;
        let store = Local::repository(root, &dir)?;
        let c = own(&store, &policy, &dir, self.source)??
            .projects
            .into_iter()
            .find(|c| c.sync_id == sync)?;
        let (ref v, snapshot) = archived(&store, &policy, policy.own, &c)?;
        if report["data"]["snapshotId"] != v.snapshot
            && report["data"]["versions"][0]["snapshot"] != v.snapshot
            && report["data"]["projectVersions"][0]["reusedSnapshot"] != v.snapshot
        {
            if report["data"]["publicationStatus"] == "verified"
                && report["data"]["changed"] == false
            {
                return Some(report);
            }
            return incomplete(report, "verifyCurrentBatch");
        }
        let client = connect(false)?;
        let mut after = live(&client, &dir, self.source, &policy, b)?;
        let links = check.project(&dir, &client, &mut after)?;
        if after != data
            || snapshot.skipped != 0
            || (!recovering && snapshot.members.len() != after.threads.len())
        {
            return incomplete(report, "historyChanged");
        }
        let mut identity = Local::open(dir.join("identity")).ok()?;

        let mut rows = vec![];
        let mut writes = vec![];
        for m in &snapshot.members {
            let id = &m.thread;
            if recovering
                && !first_local.contains(id)
                && !check.increments.get(id).is_some_and(|i| i.recovery)
            {
                continue;
            }
            let mut matching = after.threads.iter().filter(|h| h.metadata["id"] == *id);
            let Some(history) = matching.next() else {
                return incomplete(report, "historyChanged");
            };
            if matching.next().is_some() {
                return incomplete(report, "historyChanged");
            }
            let copy =
                crate::redaction::reopen(&store, &m.receipt, &source(id, &v.snapshot)).ok()?;
            let records = copy.native_candidate().ok()?;
            let media = m.original.as_ref()?.verified_media(records)?;
            if links.contains_key(id) {
                // The inherited projection contains only inline originals. Reopen the
                // local publication and compare its bytes to those exact events.
                let mut grants = match media {
                    MediaIndex::Absent => [].iter(),
                    MediaIndex::V1(index) => index.iter(),
                };
                for record in records {
                    for slot in 0..record.assets.len() {
                        let grant = &grants.next()?.0;
                        let expected = grant.expected();
                        let bytes = crate::media::read(&store, record, slot, grant).ok()?;
                        if expected.missing
                            || expected.position.thread != *id
                            || expected.position.kind != crate::assets::Kind::Inline
                            || record.event["item"]
                                .pointer(&expected.position.pointer)?
                                .as_str()?
                                != crate::media_restore::convert(&bytes, false).ok()?
                        {
                            return incomplete(report, "verificationFailed");
                        }
                    }
                }
            }
            if recovering {
                let mut info = thread_info(history).ok()?;
                let turns = info.turns.take()?;
                info.turns = m.info.turns.clone();
                let prefix = info.turns.as_ref()?;
                if info != m.info
                    || history.metadata["cwd"] != m.original.as_ref()?.cwd
                    || !turns.starts_with(prefix)
                    || increment::extension(
                        prefix,
                        &turns,
                        &increment::original(&store, &snapshot, id)?,
                        &history
                            .entries
                            .iter()
                            .flatten()
                            .cloned()
                            .collect::<Vec<_>>(),
                    )
                    .is_none()
                {
                    return incomplete(report, "verificationFailed");
                }
            } else if !records
                .iter()
                .map(|r| &r.event)
                .eq(history.entries.iter().flatten())
                || thread_info(history).ok()? != m.info
                || history.metadata["cwd"] != m.original.as_ref()?.cwd
            {
                return incomplete(report, "verificationFailed");
            }
            let name = baseline(&dir, policy.dataset(), sync, id)?;
            let plan = check.increments.get(id);
            let retired = plan.map(Increment::saved).unwrap_or(json!({}));
            let (peer, offset) = if let Some(i) = plan.filter(|i| !i.receive) {
                (i.row[4].clone(), usize::try_from(i.row[7].as_u64()?).ok()?)
            } else if let Some(target) = links.get(id) {
                let (version, snap) = check.peer.as_ref()?;
                let (source, count) = match plan.and_then(|i| i.consumed.as_ref()) {
                    Some((v, n)) => (v, *n),
                    None => (
                        check.prepared.get(id).unwrap_or(version),
                        increment::member_turns(snap, id)?.len(),
                    ),
                };
                (json!([source, target]), count)
            } else {
                (Value::Null, 0)
            };
            let mut record = json!([sync, id, v, m.business, peer]);
            if let Some(f) = fields.get(id) {
                if f.expected != m.info.archived? {
                    return incomplete(report, "archiveChanged");
                }
                record.as_array_mut()?.push(f.checkpoint.clone());
            }

            let mut title = json!([title_key(&m.info.name), null]);
            let prior = match identity.read_ref(&name) {
                Ok(_) if recovering && first_local.contains(id) => {
                    return incomplete(report, "historyChanged")
                }
                Ok(r) => {
                    let prior = identity.get(&r.object).ok()?;
                    let row: Value = decode(&prior).ok()?;
                    if ObjectRef::seal(&prior).key() != r.object
                        || row[0] != sync
                        || row[1] != *id
                        || !c.versions.iter().any(|v| row[2] == json!(v))
                    {
                        return None;
                    }
                    title = titles.remove(id).unwrap_or_else(|| row[8].clone());
                    if !fields.contains_key(id) && !row[5].is_null() {
                        record.as_array_mut()?.push(row[5].clone());
                    }
                    Some(r)
                }
                Err(Storage::Missing) => None,
                _ => return None,
            };
            if record.as_array()?.len() == 5 {
                record.as_array_mut()?.push(Value::Null);
            }
            record
                .as_array_mut()?
                .extend([retired, json!(offset), title]);
            let raw = bytes(&record).ok()?;
            let object = ObjectRef::seal(&raw).key();
            rows.push(json!({"threadId":id,"targetThreadId":links.get(id),"snapshotId":v.snapshot,"verified":true}));
            writes.push((name, prior, object, raw));
        }
        for (name, prior, object, raw) in writes {
            if prior.as_ref().is_none_or(|r| r.object != object) {
                check.current(&dir)?;
                identity.put(&object, &raw).ok()?;
                identity
                    .compare_exchange(&name, prior.map(|r| r.version), &object)
                    .ok()?;
                report["data"]["baselineAdvanced"] = json!(true);
            }
            if identity.read_ref(&name).ok()?.object != object || identity.get(&object).ok()? != raw
            {
                return None;
            }
        }
        report["data"]["commonVersions"] = json!(rows);
        if !pending.is_empty() {
            report["success"] = json!(false);
            if !missing.is_empty() {
                report["data"]["reason"] = json!("localMissingWithoutBaseline");
            }
            report["error"] = json!("已恢复可核实的共同版本，仍有会话待处理，请再次同步。");
        }
        Some(report)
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
    verified_history(store, snap, &peer.thread, Some(&info))
}
// A peer may have republished our exact original alongside its own sessions.
fn returned_digest(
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

    let echoed = verified_history(store, remote, thread, Some(&info))?;
    let local = verified_history(store, prior, thread, None)?;
    if !echoed.images.is_empty() || local.inline != echoed.inline {
        return None;
    }
    let original = load(
        store,
        &catalog.scope(&version.dataset, version.device.parse().ok()?),
        version,
    )
    .ok()?;
    let source = handoff_history(store, &original, peer, confirmed)?;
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
            let bytes = crate::media::read(store, record, slot, grant).ok()?;
            let url = crate::media_restore::convert(&bytes, false).ok()?;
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

fn baseline(dir: &Path, dataset: &str, sync: &str, id: &str) -> Option<String> {
    let key = crate::identity::Device::open(Local::open(dir.join("identity")).ok()?)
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
    pub(super) fn projected<T: Transport>(
        &self,
        dir: &Path,
        host: &Path,
        sync: &str,
        client: &Client<T>,
        p: &mut Project,
        versions: &mut BTreeMap<String, Vec<Seen>>,
    ) -> Option<BTreeSet<String>> {
        let mut mapped = BTreeSet::new();
        let Some(c) = self
            .branches
            .get(&self.policy.own)
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync))
        else {
            return Some(mapped);
        };
        let identity = Local::open(dir.join("identity")).ok()?;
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
            let name = baseline(dir, self.policy.dataset(), sync, id)?;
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
                    root: self.policy.root()?,
                    snapshot: &peer.snapshot,
                    thread: id,
                },
            };
            if p.threads.iter().any(|h| h.metadata["id"] == *id) {
                return None;
            }
            let target = restore::chain::project_member(&item, client, &peer, p, None)?;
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
                    if returned_digest(self.store, c, member, &remote, &prior, false).is_some() {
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
    let latest = verified_history(store, s, id, None)?;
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
        let history = verified_history(store, &snap, id, None)?;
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
    dir: &Path,
    dataset: &str,
    mut row: Value,
    index: usize,
    mut checkpoint: Value,
    checked: Option<&VersionRef>,
) -> Option<()> {
    let mut identity = Local::open(dir.join("identity")).ok()?;
    let name = baseline(dir, dataset, row[0].as_str()?, row[1].as_str()?)?;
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
        let store = Local::repository(self.policy.root()?, dir)?;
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
                let middle = verified_history(&store, &s, id, None)?;
                let last = verified_history(&store, peer, id, None)?;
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
        let identity = Local::open(dir.join("identity")).ok()?;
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
            let name = baseline(dir, self.policy.dataset(), sync, id)?;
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
                            let store = Local::repository(self.policy.root()?, dir)?;
                            let d = own(&store, &self.policy, dir, self.source)??;
                            let c = d.projects.iter().find(|c| c.sync_id == sync)?;
                            same_member(&store, c, &row, v, s)?;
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
                            && self.intervening_archive(dir, id, !common, &row[5][2])?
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
            let apply = local != remote && local == base?;
            let expected = if apply { remote } else { local };
            let common = if expected == remote { remote } else { base? };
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
