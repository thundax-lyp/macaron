//! Local only. No project ref is made visible before the device CAS.
use super::*;
use crate::capture::UNASSIGNED;
use directory::{Batch, Directory, DEFAULT};
use macaron_core::storage::local::Platform;
use std::collections::{BTreeMap, BTreeSet};
mod staging;

pub(super) struct Context<'a> {
    pub platform: Platform,
    pub log: Journal,
    pub started: &'a std::cell::Cell<bool>,
    pub movement: Option<&'a sources::Policy>,
    pub check: Option<&'a Check<'a>>,
    pub archive: Option<bool>,
    pub dry: bool,
    pub home: &'a Path,
    pub source: &'a Path,
    pub dir: &'a Path,
    pub root: &'a Path,
    pub device: &'a Device,
    pub dataset: &'a str,
    pub settings: &'a [Value],
    pub key: &'a [u8; 32],
    pub valid: &'a dyn Fn() -> Option<()>,
    pub paths: &'a [&'a str],
}
struct Change {
    prepared: Prepared,
    snapshot: Uuid,
    carry: Vec<Member>,
}
type Captures = BTreeMap<String, Project>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Staging {
    intent: [u8; 32],
    // Old attempts and the first writer use the immutable legacy slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retry: Option<Uuid>,
    projects: Vec<(String, String, Uuid)>,
}
fn intent_slot(retry: Option<Uuid>) -> Key {
    Key::Named(match retry {
        None => INTENT.into(),
        Some(snapshot) => format!("{INTENT}:retry:{snapshot}"),
    })
}
fn staging_key(id: [u8; 32]) -> Key {
    Key::Named(format!(
        "batch-stage:{}",
        Uuid::from_bytes(id[..16].try_into().unwrap())
    ))
}

impl Context<'_> {
    fn seal(&self, source: [u8; 32], id: [u8; 32], stage: &Staging) -> Option<[u8; 32]> {
        Some(tag(
            self.key,
            &bytes(&("local-first", self.root, source, id, stage)).ok()?,
        ))
    }
    fn move_key(&self, thread: &str) -> String {
        super::move_key(self.key, thread)
    }
    fn retry(
        &self,
        store: &Local,
        name: &str,
        source: [u8; 32],
        attempts: &[[u8; 32]],
    ) -> Option<directory::PendingMoves> {
        if attempts.is_empty()
            || !matches!(store.read_ref(name), Err(Storage::Missing))
            || !matches!(store.get(&Key::Named(CLOSED.into())), Err(Storage::Missing))
        {
            return None;
        }
        let mut moves = directory::PendingMoves::new();
        let mut allowed = vec![];
        for &id in attempts {
            let key = staging_key(id);
            let (stage, mac): (Staging, [u8; 32]) = decode(&store.get(&key).ok()?).ok()?;
            let (sync, native, first) = stage.projects.first()?;
            if stage.retry.is_some_and(|s| s != *first) {
                return None;
            }
            let slot = intent_slot(stage.retry);
            let saved = match store.get(&slot) {
                Ok(value) if value == stage.intent => true,
                Err(Storage::Missing) => false,
                _ => return None,
            };
            if mac != self.seal(source, id, &stage)?
                || stage.intent
                    != tag(
                        self.key,
                        &bytes(&(INTENT, name, sync, native, self.root.to_str()?)).ok()?,
                    )
            {
                return None;
            }
            allowed.push(slot);
            allowed.push(key);
            for (sync, native, snapshot) in stage.projects {
                let marker = publication::marker(&snapshot.to_string());
                match store.get(&marker) {
                    Err(Storage::Missing) => continue,
                    Ok(raw) if saved => {
                        let v: Value = decode(&raw).ok()?;
                        let version: VersionRef =
                            serde_json::from_value(v["version"].clone()).ok()?;
                        if version.snapshot != snapshot.to_string()
                            || version.dataset != self.dataset
                            || version.device != self.device.source().id().to_string()
                        {
                            return None;
                        }
                        let c = Catalog {
                            format: FORMAT,
                            sync_id: sync,
                            native_project: native,
                            versions: vec![version],
                        };
                        publication::check_marker(store, &c, &c.versions[0])?;
                        let scope = c.scope(self.dataset, self.device.source().id());
                        verify(store, &scope, &c.versions[0])?;
                        for m in load(store, &scope, &c.versions[0]).ok()?.members {
                            moves
                                .entry(self.move_key(&m.thread))
                                .or_default()
                                .insert(c.sync_id.clone());
                        }
                        allowed.push(marker);
                    }
                    _ => return None,
                }
            }
        }
        store.check_staging(&allowed).ok()?;
        Some(moves)
    }

    fn check(&self, sync: &str, native: &str, roots: &[String]) -> Option<()> {
        let platform = self.platform;
        (self.valid)()?;
        if sync == DEFAULT {
            return (native == UNASSIGNED).then_some(());
        }
        let binding = self.settings.iter().find(|b| b["syncId"] == sync)?;
        let identity = self.dir.join("identity");
        let dataset = self.dataset;
        let id = self.device.source().id();
        if native == UNASSIGNED
            || binding["nativeProject"] != native
            || binding["roots"] != json!(roots)
            || roots.iter().any(|p| {
                [self.dir, self.source, self.root]
                    .iter()
                    .any(|r| (platform.files.overlap)(r, Path::new(p)))
            })
            || crate::setup::project_id(platform, dataset, id, native, self.source, roots).ok()?
                != sync
        {
            return None;
        }
        let grants = root_grants(native, roots);
        verify_binding(
            platform,
            &identity,
            dataset,
            &grants,
            roots,
            (sync, id),
            binding,
        )
    }

    fn capture<T: Native>(
        &self,

        client: &T,
        ids: &BTreeSet<&str>,
        all: bool,
    ) -> Option<(Captures, Vec<Value>)> {
        let mut captures = BTreeMap::new();
        let mut gaps = vec![];
        let mut members = HashSet::new();
        for &sync in ids {
            let (native, roots): (&str, Vec<String>) = if sync == DEFAULT {
                (UNASSIGNED, vec![DEFAULT.into()])
            } else {
                let b = self.settings.iter().find(|b| b["syncId"] == sync)?;
                (
                    b["nativeProject"].as_str()?,
                    serde_json::from_value(b["roots"].clone()).ok()?,
                )
            };
            let check = |row: &Value| {
                if crate::setup::live_roots(row).as_ref() != Some(&roots) {
                    return Err(CaptureGap::WrongIdentity);
                }
                self.check(sync, native, &roots)
                    .ok_or(CaptureGap::InvalidScope)
            };
            let observed = if sync == DEFAULT {
                client.unassigned(&check)
            } else {
                client.preview_project(native, &check)
            };
            match observed {
                Ok(mut p) => {
                    if let Some(check) = self.check {
                        check.project(self.platform, self.dir, client, &mut p)?;
                    } else {
                        restore::extend(
                            self.platform,
                            client,
                            self.dir,
                            self.source,
                            sync,
                            &mut p,
                        )?;
                    }
                    if p.threads
                        .iter()
                        .any(|h| !members.insert(h.metadata["id"].clone()))
                    {
                        return None;
                    }
                    captures.insert(sync.into(), p);
                }
                Err(e) if all && !matches!(e, CaptureGap::Attached | CaptureGap::InvalidScope) => {
                    gaps.push(json!({"projectId":sync,"reason":format!("{e:?}")}))
                }
                Err(_) => return None,
            }
        }
        Some((captures, gaps))
    }

    // Walk back through status-only versions to the batch that actually
    // transferred every member. An empty observation alone proves nothing.
    fn empty_archive(&self, store: &Local, d: &Directory, c: &Catalog) -> Option<EmptyArchive> {
        let prior = c.versions.last()?;
        let scope = c.scope(self.dataset, self.device.source().id());
        let mut moved = None;
        for v in c.versions.iter().rev() {
            let snapshot = load(store, &scope, v).ok()?;
            if snapshot.skipped != 0 {
                return None;
            }
            if snapshot.members.is_empty() {
                moved = Some(v);
                continue;
            }
            let first = moved?;
            let batch = d.batches.iter().find(|b| b.changed.contains(first))?;
            if !matches!(batch.action.as_str(), "mask" | "original") {
                return None;
            }
            let mut transferred = HashSet::new();
            for version in batch.changed.iter().filter(|v| *v != first) {
                let other = d.projects.iter().find(|p| p.versions.contains(version))?;
                if other.sync_id == c.sync_id {
                    return None;
                }
                let to = other.scope(self.dataset, self.device.source().id());
                for member in load(store, &to, version).ok()?.members {
                    if !transferred.insert(member.thread) {
                        return None;
                    }
                }
            }
            if !snapshot
                .members
                .iter()
                .all(|m| transferred.contains(&m.thread))
            {
                return None;
            }
            return Some(EmptyArchive {
                sync: c.sync_id.clone(),
                native: c.native_project.clone(),
                prior: prior.clone(),
                moved: first.clone(),
                archive: self.archive?,
            });
        }
        None
    }

    fn request<'a>(
        &'a self,
        scope: Scope<'a>,
        snapshot: Uuid,
        generation: Option<u64>,
    ) -> Option<Request<'a>> {
        Some(Request {
            scope,
            device: self.device,
            destination: self.root.to_str()?,
            snapshot,
            comparison_key: self.key,
            expected: generation,
        })
    }

    pub(super) fn execute<T: Native>(
        &self,

        store: &mut Local,
        prior: Option<directory::Prior>,
        requested: &[&str],
        answers: &[(&str, &str)],
        redaction: Option<&str>,
        connect: impl FnOnce() -> Option<T>,
    ) -> Option<Value> {
        let platform = self.platform;
        let all = requested.is_empty();
        let mut ids: BTreeSet<_> = requested.iter().copied().collect();
        if all {
            for b in self.settings {
                ids.insert(b["syncId"].as_str()?);
            }
            ids.insert(DEFAULT);
        }
        if ids
            .iter()
            .any(|s| *s != DEFAULT && !self.settings.iter().any(|b| b["syncId"] == **s))
            || answers.len() > 1
            || !matches!(redaction, None | Some("mask" | "original"))
        {
            return None;
        }
        let selection: Vec<String> = ids.iter().map(|s| s.to_string()).collect();
        let policy = match self.archive {
            Some(true) => "archive",
            Some(false) => "unarchive",
            None => redaction.unwrap_or("mask"),
        };
        let device = self.device.source().id();
        let dataset = self.dataset;
        let name = self.device.namespace(dataset).ok()?.device_ref();
        let target = self.root.to_str()?;
        let move_base = match prior.as_ref().map(|p| &p.head) {
            Some(crate::storage::Reference {
                version,
                object: Key::Named(key),
            }) => Some(tag(
                self.key,
                &bytes(&("move-base-v1", &name, target, version, key)).ok()?,
            )),
            Some(_) => return None,
            None => None,
        };
        let (prior, mut tips) = prior
            .map(|p| (Some(p.directory), p.tips))
            .unwrap_or_default();
        let generation = prior.as_ref().map(|d| d.receipts.len() as u64);
        let mut directory = prior.unwrap_or(Directory {
            owners: Default::default(),
            unknown_owner: false,
            projects: vec![],
            source_tag: None,
            pending_moves: Default::default(),
            retry_snapshot: None,
            receipts: vec![],
            batches: vec![],
        });
        let source_stamp = (platform.files.fingerprint)(self.source).ok()?;
        let source_tag = super::source_tag(self.key, dataset, device, &source_stamp)?;
        if directory.source_tag.is_some_and(|old| old != source_tag) {
            return None;
        }
        directory.source_tag = Some(source_tag);
        if let Some(first) = directory.projects.first() {
            let expected = tag(
                self.key,
                &bytes(&(INTENT, &name, &first.sync_id, &first.native_project, target)).ok()?,
            );
            let saved = store.get(&intent_slot(directory.retry_snapshot)).ok()?;
            if saved != expected {
                return None;
            }
        }
        let journal = crate::setup::state_path(
            self.dir,
            &(platform.files.read_setup)(&self.dir.join("setup.json")).ok()?,
            "publication.journal",
        )?;
        let missing = (platform.files.absent)(&journal).ok()?;
        let retry = generation.is_none() && !store.is_empty().ok()?;
        if retry {
            if missing || self.dry {
                return None;
            }
            (platform.files.ensure_file)(&journal).ok()?;
            self.log
                .recover_local_first(&journal, |attempts| {
                    self.retry(store, &name, source_tag, attempts)
                        .map(|pending| directory.pending_moves = pending)
                        .is_some()
                })
                .ok()?;
        }
        let recovery = if self.dry {
            crate::journal::Recovery::default()
        } else if missing {
            if generation.is_some() {
                return None;
            }
            crate::journal::Recovery::default()
        } else {
            (platform.files.ensure_file)(&journal).ok()?;
            self.log
                .reconcile_locked(
                    &journal,
                    &directory.receipts,
                    answers.first().filter(|a| a.1 == policy).map(|a| a.0),
                    move_base,
                    |_, _| false,
                )
                .ok()?
        };
        let mut prior_owner = std::mem::take(&mut directory.owners);
        for c in &directory.projects {
            let scope = c.scope(dataset, device);
            let (latest, older) = c.versions.split_last()?;
            for v in older {
                verify(store, &scope, v)?;
            }
            // Older single-project directories have no validated tip yet.
            if directory.batches.is_empty() {
                let tip = load(store, &scope, latest).ok()?;
                for member in &tip.members {
                    if prior_owner
                        .insert(member.thread.clone(), c.sync_id.clone())
                        .is_some()
                    {
                        return None;
                    }
                }
                tips.insert(latest.snapshot.clone(), tip);
            }
            let tip = tips.get(&latest.snapshot)?;
            verify_members(store, latest, &tip.members, |_, _| {})?;
            publication::check_marker(store, c, latest)?;
        }
        if let Some(receipt) = recovery.receipt {
            let b = directory.batches.iter().find(|b| b.id == receipt)?;
            if b.selection != selection
                || b.dynamic != all
                || b.action != policy
                || b.move_sync != self.movement.is_some()
            {
                return None;
            }
            // A covered project may reuse an earlier representation. Never
            // substitute the current tip or enumerate the live host here.
            let mut items = Vec::new();
            for (id, snapshot) in &b.covered {
                let c = directory.projects.iter().find(|c| &c.sync_id == id)?;
                let v = c.versions.iter().find(|v| &v.snapshot == snapshot)?;
                let saved = load(store, &c.scope(dataset, device), v).ok()?;
                items.extend(saved.members.iter().map(|m| {
                    json!({
                        "projectId":id,"snapshotId":snapshot,"threadId":m.thread,
                        "published":true,"queryOnly":m.original.is_none()
                    })
                }));
            }
            let skipped = if b.partial { b.skipped } else { Some(0) };
            let mut result = json!({"success":!b.partial,"data":{
                "scope":if all{"all"}else{"fixed"},
                "published":true,"changed":false,"batchId":b.id,"versions":b.changed,
                "publicationStatus":"verified","batchItems":items,"skipped":skipped,
                "complete":false,"enumeration":"unknown"
            }});
            if b.partial {
                result["error"] = json!("原批次仅部分发布，未重新扫描来源。");
            }
            return Some(result);
        }
        let client = connect()?;
        let (mut captures, mut gaps) = self.capture(&client, &ids, all)?;
        // Keep the full observation for a second check immediately before CAS.
        let observed = self.signature(&captures, &gaps)?;
        let mut owner = BTreeMap::new();
        let scanned = captures.keys().cloned().collect::<BTreeSet<_>>();
        for (sync, p) in &mut captures {
            p.threads.retain(|h| {
                let id = h.metadata["id"].as_str().expect("validated capture");
                let pending = self.move_key(id);
                if directory
                    .pending_moves
                    .get(&pending)
                    .is_some_and(|sources| {
                        sources
                            .iter()
                            .any(|old| old != sync && !scanned.contains(old))
                    })
                    || prior_owner
                        .get(id)
                        .is_some_and(|old| old != sync && !scanned.contains(old))
                {
                    gaps.push(json!({"projectId":sync,"reason":"moveNeedsBoth"}));
                    return false;
                }
                directory.pending_moves.remove(&pending);
                owner.insert(id.to_owned(), sync.clone());
                true
            });
        }
        let moves: Vec<_> = owner
            .iter()
            .filter_map(|(id, to)| {
                let from = prior_owner.get(id)?;
                (from != to).then_some((id, from, to))
            })
            .collect();
        if self.movement.is_some() {
            let deps = restore::dependencies::Index::load(platform, self.dir)?;
            if directory.unknown_owner
                || !directory.pending_moves.is_empty()
                || owner
                    .keys()
                    .any(|id| deps.check(dataset, id) != Some(false))
            {
                return Some(
                    json!({"success":false,"error":"关联目标或项目归属待核实，未移动。","data":{"reason":"dependencyReview","published":false}}),
                );
            }
        }
        let protection = Protection::Plain;
        let mut empty_archive = None;
        let mut archived_images = None;
        let mut changes = vec![];
        let mut reviews = vec![];
        let mut summary = vec![];
        let mut covered = BTreeMap::new();
        let mut count = 0;
        let mut query_only = 0;
        for (sync, p) in &captures {
            let native = p.metadata["id"].as_str()?;
            let c = directory
                .projects
                .iter()
                .find(|c| &c.sync_id == sync)
                .cloned()
                .unwrap_or_else(|| Catalog {
                    format: FORMAT,
                    sync_id: sync.clone(),
                    native_project: native.into(),
                    versions: vec![],
                });
            if c.native_project != native {
                return None;
            }
            let old = match c.versions.last() {
                Some(v) => Some(tips.remove(&v.snapshot)?),
                None => None,
            };
            let carry: Vec<Member> = old
                .iter()
                .flat_map(|s| &s.members)
                .filter(|m| !owner.contains_key(&m.thread))
                .cloned()
                .collect();
            if !carry.is_empty() {
                gaps.push(json!({"projectId":sync,"reason":"missingOrMoved","count":carry.len()}))
            }
            let moved_out = old
                .iter()
                .flat_map(|s| &s.members)
                .any(|m| owner.get(&m.thread).is_some_and(|to| to != sync));
            if p.threads.is_empty() && self.archive.is_some() {
                if !gaps.is_empty() || moved_out || !self.paths.is_empty() || !carry.is_empty() {
                    return None;
                }
                empty_archive = Some(self.empty_archive(store, &directory, &c)?);
            } else if p.threads.is_empty() && !moved_out {
                if old.as_ref().is_some_and(|s| s.members.is_empty()) {
                    // The last confirmed outgoing move already left this project
                    // empty. Reuse that version without inferring a new deletion.
                    let prior = &c.versions.last()?.snapshot;
                    covered.insert(sync.clone(), prior.clone());
                    summary.push(
                        json!({"projectId":sync,"members":0,"changed":false,"previous":prior}),
                    );
                } else if sync != DEFAULT || !all {
                    gaps.push(json!({"projectId":sync,"reason":"noObservedMembers"}))
                }
                continue;
            }
            let threads = p
                .threads
                .iter()
                .map(|h| h.metadata["id"].as_str())
                .collect::<Option<Vec<_>>>()?;
            let scope = Scope {
                dataset,
                device,
                sync_id: sync,
                native_project: native,
                threads: &threads,
            };
            let snapshot = Uuid::new_v4();
            let request = self.request(scope, snapshot, generation)?;
            if self.archive.is_some() && !self.paths.is_empty() {
                if !gaps.is_empty() || moved_out {
                    return None;
                }
                archived_images = Some(uploads::archive_index(
                    self.platform,
                    store,
                    old.as_ref()?,
                    self.paths,
                )?);
            }
            let mut uploads = uploads::Selected {
                platform,
                sync: self.check.map(|check| (check, self.dir)),
                histories: &p.threads,
                archived: archived_images.as_ref(),
                paths: self.paths,
                client: &client,
                excluded: [self.source, self.root, self.dir, &self.home.join(".codex")],
                live: self.valid,
            };
            let media =
                media_preview::with_uploads(self.platform, &p.threads, &mut uploads).ok()?;
            let allow = |e: &Expected| {
                (e.position.kind == crate::assets::Kind::Inline
                    || policy == "original"
                    || (archived_images.is_some()
                        && e.position.kind == crate::assets::Kind::LocalImage))
                    && media
                        .resources()
                        .iter()
                        .any(|r| r.blob.sha256 == e.blob.sha256 && r.owners.contains(&e.position))
            };
            let preserve = if self.archive.is_some() {
                old.as_ref()?.publication? == Publication::Original
            } else {
                policy == "original"
            };
            let mut prepared = prepare(
                store,
                &request,
                p,
                (self.platform, &mut uploads),
                allow,
                (CLOSED, preserve, protection),
                Some((c, &carry)),
            )
            .ok()?;
            if !carry.is_empty() && old.as_ref()?.publication != Some(prepared.publication) {
                return Some(
                    json!({"success":false,"error":"未核实成员阻止切换原文或遮盖策略。请保持原策略或先核实完整归属。","data":{"published":false}}),
                );
            }
            if !prepared.outcome.skipped.is_empty() {
                return Some(
                    json!({"success":false,"error":"部分成员未通过检查，整批暂停。","data":{"published":false,"skipped":prepared.outcome.skipped.len()}}),
                );
            }
            prepared.info.archived = old.as_ref().and_then(|s| s.project.archived);
            prepared.local_pair = true;
            let mut reuse_id = None;
            let mut reused = if carry.is_empty() {
                reuse_id = prepared
                    .reuse(store, &request.scope)
                    .ok()?
                    .map(|r| r.version.snapshot);
                reuse_id.is_some()
            } else {
                old.as_ref().is_some_and(|s| {
                    s.publication == Some(prepared.publication)
                        && s.project.business() == prepared.info.business()
                        && s.members.len() == prepared.selected.len() + carry.len()
                        && prepared.selected.iter().all(|t| t.same_business)
                })
            };
            if let Some(archive) = self.archive {
                if !reused
                    || !gaps.is_empty()
                    || !media.missing.is_empty()
                    || !media.gaps().is_empty()
                {
                    return Some(
                        json!({"success":false,"error":"归档状态未变。请先完整备份并核对项目。"}),
                    );
                }
                reused = prepared.info.archived.unwrap_or(false) == archive;
                prepared.info.archived = archive.then_some(true);
            }
            count += threads.len();
            query_only += prepared
                .selected
                .iter()
                .filter(|s| s.member.original.is_none())
                .count();
            reviews.push(
                confirmation::identifier(&request, p, &prepared, "batch-v1", redaction).ok()?,
            );
            let reused_snapshot = if reused {
                Some(reuse_id.unwrap_or(prepared.catalog.versions.last()?.snapshot.clone()))
            } else {
                None
            };
            summary.push(json!({"projectId":sync,"publication":prepared.publication,"reusedSnapshot":reused_snapshot,"members":threads.len(),"carried":carry.len(),"changed":!reused,"previous":prepared.catalog.versions.last().map(|v|&v.snapshot),"risks":format!("{:?}",prepared.notice.risks.counts),"unchecked":format!("{:?}",prepared.notice.risks.unchecked),"missingMedia":media.missing.len()}));
            covered.insert(
                sync.clone(),
                reused_snapshot.unwrap_or_else(|| snapshot.to_string()),
            );
            if !reused {
                changes.push(Change {
                    prepared,
                    snapshot,
                    carry,
                })
            }
        }
        let partial = !gaps.is_empty();
        if self.check.is_some() && (partial || query_only > 0) {
            return None;
        }
        let mut report = json!({"success":false,"data":{"scope":if all{"all"}else{"fixed"},"projectVersions":summary,"selected":count,"queryOnly":query_only,"skipped":gaps.len(),"gaps":gaps,"published":false,"changed":false,"complete":false,"enumeration":"unknown"}});
        if self.movement.is_some() {
            report["data"]["moves"] = json!(moves
                .iter()
                .map(|(id, from, to)| json!({"threadId":id,"from":from,"to":to}))
                .collect::<Vec<_>>());
            if partial || query_only > 0 || (moves.is_empty() && !changes.is_empty()) {
                report["data"]["reason"] = json!("moveNeedsBoth");
                report["error"] = json!("双项目同步仅提交已核实的移动，请核对两侧完整原文及归属。");
                return Some(report);
            }
        }
        if self.dry {
            report["data"]["dryRun"] = json!(true);
            report["success"] = json!(!partial && count > 0);
            return Some(report);
        }
        let eligible = count > 0 || empty_archive.is_some();
        if changes.is_empty() || !eligible {
            report["success"] = json!(!partial && eligible && answers.is_empty());
            if report["success"] != true {
                report["error"] = json!("未发布，请核对范围、失联成员和移动两侧。")
            }
            return Some(report);
        }
        let epoch = match self.check {
            Some(c) => tag(self.key, &bytes(&(recovery.epoch, &c.pin)).ok()?),
            None => recovery.epoch,
        };
        let ticket = tag(
            self.key,
            &bytes(&(
                "batch-v1",
                policy,
                epoch,
                restore::epoch(platform, self.dir, "batch")?,
                all,
                &selection,
                observed,
                &directory,
                &reviews,
                &report,
                (platform.files.fingerprint)(self.source).ok()?,
            ))
            .ok()?,
        )
        .map(|b| format!("{b:02x}"))
        .concat();
        if answers != [(ticket.as_str(), policy)] {
            if matches!(answers,[(id,"cancel"|"defer")] if *id==ticket) {
                restore::advance(platform, self.dir, "batch")?;
                report["error"] = json!("已取消或暂缓，未发布。");
                return Some(report);
            }
            report["error"] = json!("请核对项目范围、风险、缺口及移动后确认。");
            report["data"]["warning"] = json!("覆盖未知，未检查图片与语义。原文可能包含敏感信息。");
            report["data"]["risks"] =
                json!(summary.iter().map(|p| &p["risks"]).collect::<Vec<_>>());
            report["data"]["unchecked"] =
                json!(summary.iter().map(|p| &p["unchecked"]).collect::<Vec<_>>());
            report["confirmations"] = json!([{"id":ticket,"subject":"projects","question":format!("确认按 {policy} 发布本批项目？"),"options":[{"value":policy,"label":"确认发布"},{"value":"cancel","label":"取消"},{"value":"defer","label":"暂缓"}]}]);
            return Some(report);
        }
        let current = || {
            let (p, g) = self.capture(&client, &ids, all)?;
            if source_stamp != (platform.files.fingerprint)(self.source).ok()?
                || observed != self.signature(&p, &g)?
            {
                return None;
            }
            if let Some(index) = &archived_images {
                let mut uploads = uploads::Selected {
                    platform,
                    sync: None,
                    histories: &[],
                    archived: Some(index),
                    paths: self.paths,
                    client: &client,
                    excluded: [self.source, self.root, self.dir, &self.home.join(".codex")],
                    live: self.valid,
                };
                for (position, (name, _)) in index {
                    uploads
                        .read(position, name, crate::assets::MAX_BYTES)
                        .ok()?;
                }
            }
            Some(())
        };
        current()?;
        let task = Task {
            action: contracts::Action::Backup,
            selected: owner
                .iter()
                .map(|(id, sync)| contracts::Item {
                    operation_id: sync.clone(),
                    revision: Revision {
                        logical_thread_id: LogicalThreadId(id.clone()),
                        source_revision: ticket.clone(),
                    },
                    target_thread_id: None,
                })
                .collect(),
        };
        let tx = if let Some(proof) = empty_archive {
            if !task.selected.is_empty() || changes.len() != 1 || partial || generation.is_none() {
                return None;
            }
            Intent::local_empty_archive(&ticket, target, &proof).ok()?
        } else {
            Intent::new(&ticket, target, &ticket, &task).ok()?
        };
        let mut batch = Batch {
            id: tx.snapshot().to_string(),
            dynamic: all,
            action: policy.into(),
            move_sync: self.movement.is_some(),
            covered,
            selection,
            changed: vec![],
            partial,
            skipped: partial.then_some(gaps.len()),
        };
        if generation.is_none() && !retry {
            bootstrap(store, &name, &changes.first()?.prepared.intent, CLOSED).ok()?;
        }
        let initial = if generation.is_none() {
            let first = &changes.first()?.prepared.intent;

            directory.retry_snapshot = retry.then_some(changes.first()?.snapshot);
            let stage = Staging {
                intent: *first,
                retry: directory.retry_snapshot,
                projects: changes
                    .iter()
                    .map(|change| {
                        let c = &change.prepared.catalog;
                        (c.sync_id.clone(), c.native_project.clone(), change.snapshot)
                    })
                    .collect(),
            };
            let slot = intent_slot(stage.retry);
            let mac = self.seal(source_tag, tx.identity(), &stage)?;
            let key = staging_key(tx.identity());
            let raw = bytes(&(stage, mac)).ok()?;
            store.check_stage(&key, raw.len() as u64).ok()?;
            Some((key, raw, slot, *first))
        } else {
            None
        };
        self.started.set(true);
        if missing {
            self.log.create(&journal).ok()?;
        }
        (platform.files.ensure_file)(&journal).ok()?;
        let mut results = vec![];
        if generation.is_some() {
            for change in &changes {
                store
                    .track_marker(&publication::marker(&change.snapshot.to_string()))
                    .ok()?;
            }
        }
        let mut authenticated = false;
        let publish = |store: &mut Local| -> Option<(ObjectRef, [u8; 32])> {
            if let Some((key, raw, slot, first)) = initial {
                put_checked(store, key, &raw).ok()?;
                authenticated = true;
                put_checked(store, slot, &first).ok()?;
            }
            for change in changes {
                let (c, v) = self.stage_change(store, change, generation, &owner, &mut results)?;
                batch.changed.push(v);
                if let Some(old) = directory
                    .projects
                    .iter_mut()
                    .find(|p| p.sync_id == c.sync_id)
                {
                    *old = c
                } else {
                    directory.projects.push(c)
                }
            }
            let manifest = put(store, &bytes(&batch).ok()?).ok()?;
            directory.receipts.push(VersionRef {
                dataset: dataset.into(),
                device: device.to_string(),
                snapshot: batch.id.clone(),
                manifest: manifest.clone(),
            });
            report["data"]["batchId"] = json!(batch.id);
            report["data"]["versions"] = json!(batch.changed);
            directory.batches.push(batch);
            let root = put(store, &bytes(&directory).ok()?).ok()?;
            let reference = crate::storage::Reference {
                version: generation.unwrap_or(0) + 1,
                object: root.key(),
            };
            let staged = directory::read(store, dataset, device, &reference).ok()?;
            // A unique index alone cannot detect an omitted member. Both
            // sides must advance in this batch, even when one becomes empty.
            let last = staged.batches.last()?;
            for (id, from, to) in &moves {
                if staged.owners.get(*id) != Some(*to)
                    || ![*from, *to].iter().all(|side| {
                        last.covered
                            .get(*side)
                            .is_some_and(|s| last.changed.iter().any(|v| &v.snapshot == s))
                    })
                {
                    return None;
                }
            }
            current()?;
            Some((root, manifest.sha256))
        };
        let mut staged = None;
        let commit = |begin: &mut dyn FnMut() -> std::result::Result<(), Failure>| {
            let (root, receipt) = publish(store).ok_or_else(|| Failure::Failed(String::new()))?;
            (self.valid)().ok_or_else(|| Failure::Rejected(String::new()))?;
            if generation.is_none() {
                let seal = bytes(&root).map_err(|_| Failure::Failed(String::new()))?;
                store.check_first(&name, &root.key(), seal.len() as u64)?;
            }
            begin()?;
            if generation.is_none() {
                put_checked(
                    store,
                    Key::Named(CLOSED.into()),
                    &bytes(&root).map_err(|_| Failure::Unknown(String::new()))?,
                )
                .map_err(|_| Failure::Unknown(String::new()))?;
            }
            store
                .compare_exchange(&name, generation, &root.key())
                .map_err(Failure::from)?;
            staged = Some(root);
            Ok(receipt)
        };
        if generation.is_none() {
            if let Err(error) = self.log.run_local_first(&journal, &tx, commit) {
                return first_failure(store, authenticated, error, &tx);
            }
        } else {
            let result = if moves.is_empty() {
                self.log
                    .run(&journal, &tx, |_| None, |_| commit(&mut || Ok(())))
                    .map(|_| ())
            } else {
                self.log
                    .run_move(&journal, &tx, move_base?, || commit(&mut || Ok(())))
            };
            if let Err(error) = result {
                return discard_failed(store, &error);
            }
        }
        let root = staged?;
        let head = store.read_ref(&name).ok()?;
        if head.object != root.key()
            || directory::read(store, dataset, device, &head)
                .ok()?
                .receipts
                != directory.receipts
        {
            return None;
        }
        report["data"]["published"] = json!(true);
        report["data"]["changed"] = json!(true);
        report["results"] = json!(results);
        report["success"] = json!(!partial);
        if partial {
            report["error"] = json!("已发布独立更新，缺口保留原归属，请核对并补选移动两端。")
        }
        Some(report)
    }

    fn signature(&self, captures: &Captures, gaps: &[Value]) -> Option<[u8; 32]> {
        let mut digest = tag(self.key, &bytes(&gaps).ok()?);
        for (id, p) in captures {
            digest = tag(self.key, &bytes(&(digest, id, &p.metadata)).ok()?);
            for h in &p.threads {
                digest = tag(
                    self.key,
                    &bytes(&(
                        digest,
                        h.archived,
                        &h.metadata,
                        &h.turns,
                        &h.entries,
                        h.raw_entries.as_ref().map(|f| f.entries()),
                    ))
                    .ok()?,
                );
            }
        }
        Some(digest)
    }
}

// Keep the previously verified bytes, changing only the snapshot locator.
// Missing observations never become evidence of removal.
fn reindex(store: &mut Local, mut m: Member, snapshot: Uuid) -> Option<Member> {
    let mut receipt: Value = decode(&store.get(&m.receipt.key()).ok()?).ok()?;
    let pin: ObjectRef = serde_json::from_value(receipt["index"].clone()).ok()?;
    let mut index: segments::Index = decode(&store.get(&pin.key()).ok()?).ok()?;
    index.source = source(&m.thread, &snapshot.to_string());
    receipt["index"] = json!(put(store, &index.bytes().ok()?).ok()?);
    m.receipt = put(store, &bytes(&receipt).ok()?).ok()?;
    Some(m)
}

// A foreign writer's private MAC cannot grant permission. Account for the
// staging object only through the committed first directory and its markers.
pub(super) fn first_stage(store: &Local, initial: &Directory, intent: &[u8]) -> Option<Key> {
    let [batch] = initial.batches.as_slice() else {
        return None;
    };
    if initial.retry_snapshot.is_some()
        || batch.partial
        || batch.changed.len() != initial.projects.len()
    {
        return None;
    }
    let mut projects = vec![];
    for (c, v) in initial.projects.iter().zip(&batch.changed) {
        if c.versions.as_slice() != std::slice::from_ref(v) {
            return None;
        }
        projects.push((
            c.sync_id.clone(),
            c.native_project.clone(),
            Uuid::parse_str(&v.snapshot).ok()?,
        ));
    }
    // Intent::snapshot normalizes six UUID version/variant bits. Named
    // staging slots retain those bits. Reject ambiguity or any I/O error.
    let uuid = Uuid::parse_str(&batch.id).ok()?;
    let mut id = [0; 32];
    id[..16].copy_from_slice(uuid.as_bytes());
    let mut found = None;
    for n in 0..64u8 {
        id[6] = id[6] & 15 | (n << 4);
        id[8] = id[8] & 63 | ((n >> 4) << 6);
        let key = staging_key(id);
        let raw = match store.get(&key) {
            Err(Storage::Missing) => continue,
            result => result.ok()?,
        };
        let (stage, _): (Staging, [u8; 32]) = decode(&raw).ok()?;
        if found.is_some()
            || stage.intent != intent
            || stage.retry.is_some()
            || stage.projects != projects
        {
            return None;
        }
        found = Some(key);
    }
    found
}

fn first_failure(
    store: &Local,
    authenticated: bool,
    error: crate::journal::Error,
    tx: &Intent,
) -> Option<Value> {
    if store.capacity_failed() && (!authenticated || error != crate::journal::Error::Failed) {
        return Some(
            json!({"success":false,"data":{"publicationStatus":"unknown","batchId":tx.snapshot()},"error":"首次发布缺少可恢复的暂存证明或已进入提交阶段。保留仓库和发布日志，核对本机设备引用、批次 ID 与日志回执，禁止重发。"}),
        );
    }
    None
}

#[test]
fn quota_first_write_requires_reconciliation() {
    let platform = macaron_adapters::PLATFORM;
    use crate::journal::{Error as LogError, Point};
    use std::fs;
    for step in 0..3 {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        (platform.files.create_dir)(&root).unwrap();
        let dir = root.join("store");
        (platform.files.create_dir)(&dir).unwrap();
        let path = root.join("journal");
        Journal(&macaron_adapters::journal::Disk)
            .create(&path)
            .unwrap();
        let task = Task {
            action: contracts::Action::Backup,
            selected: vec![contracts::Item {
                operation_id: "test".into(),
                revision: Revision {
                    logical_thread_id: LogicalThreadId("thread".into()),
                    source_revision: "rev".into(),
                },
                target_thread_id: None,
            }],
        };
        let tx = Intent::new("batch", "local", "scope", &task).unwrap();
        let key = staging_key(tx.identity());
        let seal = Key::Named(CLOSED.into());
        let mut store = platform.open(&dir).unwrap();
        let error = Journal(&macaron_adapters::journal::Disk)
            .run_local_first(&path, &tx, |begin| {
                if step == 0 {
                    store.fill_next_write();
                }
                store.put(&key, b"stage")?;
                begin()?;
                if step == 1 {
                    store.fill_next_write();
                }
                store.put(&seal, b"closed")?;
                store.fill_next_write();
                store.compare_exchange("device", None, &key)?;
                Ok([0; 32])
            })
            .unwrap_err();
        assert_eq!(
            error,
            if step == 0 {
                LogError::Failed
            } else {
                LogError::Unknown
            }
        );
        let report = first_failure(&store, step != 0, error, &tx).unwrap();
        assert_eq!(report["data"]["publicationStatus"], "unknown");
        assert!(report["error"].as_str().unwrap().contains("禁止重发"));
        assert_eq!(
            Journal(&macaron_adapters::journal::Disk)
                .inspect(&path, &tx)
                .unwrap(),
            Some(if step == 0 {
                Point::Failed
            } else {
                Point::Intent
            })
        );
        let reader = platform.open(&dir).unwrap();
        assert_eq!(reader.read_ref("device"), Err(Storage::Missing));
        assert_eq!(reader.get(&key).is_ok(), step > 0);
        assert_eq!(reader.get(&seal).is_ok(), step == 2);
        assert_eq!(
            fs::read_dir(&dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with(".pending-"))
                .count(),
            0
        );
        fs::remove_dir_all(root).unwrap();
    }
}
