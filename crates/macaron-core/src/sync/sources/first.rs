// First coordination only. Every write reopens the authorized Local pair.
use super::*;
use crate::local::checks::{fingerprint, lock};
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
    policy: Policy,
    pub(crate) binding: Value,
    source: &'a Path,
    peer: Option<(VersionRef, Snapshot)>,
    pub(crate) returned: BTreeMap<String, [u8; 32]>,
    pub(crate) recover: Option<String>,
    images: ReusedImages,
    prepared: BTreeMap<String, VersionRef>,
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
                if self.returned.contains_key(&m.thread) {
                    continue;
                }
                if !map.is_empty() && !deps.check(self.policy.dataset(), &m.thread)? {
                    continue;
                }
                if p.threads.iter().any(|h| h.metadata["id"] == m.thread) {
                    return None;
                }
                let v = self.prepared.get(&m.thread).unwrap_or(v);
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
                let target = restore::chain::project_member(&item, client, v, p)?;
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
            let _ =
                crate::config::recent::observe(&dir, id, &s.sync_id, &v.snapshot, entries.len());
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
                    let (_, prior) = published.as_ref()?;
                    let peer = s.members.iter().find(|m| m.thread == thread)?;
                    returned_digest(&store, old?, peer, &s, prior)
                };
                if data.threads.iter().any(|h| h.metadata["id"] == thread) {
                    if let Some(proof) = echo().filter(|p| current.get(&thread) == Some(&p.native))
                    {
                        images.extend(proof.images);
                        returned.insert(thread, proof.native);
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
                            if !row[4].is_null() && row[2] == json!(published.as_ref()?.0) {
                                let prev: VersionRef =
                                    serde_json::from_value(row[4][0].clone()).ok()?;
                                if prev != v && c.versions.contains(&prev) {
                                    let snap =
                                        load(&store, &c.scope(policy.dataset(), id), &prev).ok()?;
                                    let previous = verified_history(&store, &snap, &thread, None)?;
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
            if returned.is_empty() || !receive.is_empty() || !missing.is_empty() {
                prepared.clear();
            }
            Some((v, s))
        } else {
            None
        };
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
        let check = Check {
            policy: policy.clone(),
            binding,
            source: self.source,
            tip,
            images,
            recover,
            prepared,
            returned,
            peer,
            pin,
        };
        if (!receive.is_empty() || data.threads.is_empty())
            && settled(&dir, &policy, &store, prior.as_ref()).is_none()
        {
            return Some(pause("verifyCurrentBatch"));
        }
        if !receive.is_empty() {
            let (v, s) = check.peer.as_ref()?;
            let [target] = b["roots"].as_array()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            let [source] = s.project.roots.as_ref()?.as_slice() else {
                return Some(pause("mappingRequired"));
            };
            let map = [(s.sync_id.as_str(), Some(source.as_str()), target.as_str()?)];
            let Some(linked) = check.project_with_map(&dir, &client, &mut data, &map) else {
                return Some(pause("dependencyReview"));
            };
            receive.extend(linked.into_keys());
            client.close();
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
        if !missing.is_empty() {
            *record = answers.is_empty();
            let mut r = pause("localMissingWithoutBaseline");
            r["data"]["snapshotId"] = json!(check.peer.as_ref().map(|(v, _)| &v.snapshot));
            r["data"]["paused"] = json!(missing);
            return Some(r);
        }
        if check.peer.as_ref().is_some_and(|(_, s)| {
            s.members.iter().any(|m| {
                !check.returned.contains_key(&m.thread)
                    && data.threads.iter().any(|h| h.metadata["id"] == m.thread)
            })
        }) {
            return Some(pause("noCommonVersion"));
        }
        if check.project(&dir, &client, &mut data).is_none() {
            return Some(pause("dependencyReview"));
        }
        client.close();
        if data.threads.is_empty() {
            *record = answers.is_empty();
            let mut r = json!({"success":true,"data":{"threads":0,"published":false,"changed":0,"baselineAdvanced":false}});
            describe(&mut r);
            return answers.is_empty().then_some(r);
        }
        drop((store, repo, config, home));
        let selection = formal::Selection {
            home: self.home,
            source: self.source,
            key: crate::setup::comparison_key,
            sync,
        };
        let started = std::cell::Cell::new(false);
        let result = selection.sync(&check, || connect(false), answers, &started);
        *record = answers.is_empty() || started.get();
        let mut report = result?;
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
        if after != data || snapshot.skipped != 0 || snapshot.members.len() != after.threads.len() {
            return incomplete(report, "historyChanged");
        }
        let mut identity = Local::open(dir.join("identity")).ok()?;

        let mut rows = vec![];
        for m in &snapshot.members {
            let id = &m.thread;
            let history = after.threads.iter().find(|h| h.metadata["id"] == *id)?;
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
            if !records
                .iter()
                .map(|r| &r.event)
                .eq(history.entries.iter().flatten())
                || thread_info(history).ok()? != m.info
                || history.metadata["cwd"] != m.original.as_ref()?.cwd
            {
                return incomplete(report, "verificationFailed");
            }
            let name = baseline(&dir, policy.dataset(), sync, id)?;
            let peer = links
                .get(id)
                .zip(check.peer.as_ref())
                .map(|(target, (version, _))| {
                    json!([check.prepared.get(id).unwrap_or(version), target])
                });
            let raw = bytes(&json!([sync, id, v, m.business, peer])).ok()?;
            let object = ObjectRef::seal(&raw).key();
            let prior = match identity.read_ref(&name) {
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
                    Some(r)
                }
                Err(Storage::Missing) => None,
                _ => return None,
            };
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
            rows.push(json!({"threadId":id,"targetThreadId":links.get(id),"snapshotId":v.snapshot,"verified":true}));
        }
        report["data"]["commonVersions"] = json!(rows);
        Some(report)
    }
}

// A peer may have republished our exact original alongside its own sessions.
fn returned_digest(
    store: &Local,
    catalog: &Catalog,
    peer: &Member,
    remote: &Snapshot,
    prior: &Snapshot,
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
    let source = verified_history(store, &original, thread, None)?;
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
    let info = info.unwrap_or(&member.info);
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
            let target = restore::chain::project_member(&item, client, &peer, p)?;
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
                    if let Some(proof) = returned_digest(self.store, c, member, &remote, &prior) {
                        seen.push(Seen {
                            id: device,
                            masked: false,
                            digest: Some(proof.native),
                            snapshot: remote.snapshot.clone(),
                        });
                    }
                }
            }
        }
        Some(mapped)
    }
}
