//! Project selection is read-only. Each write consumes an existing single-item
//! confirmation under the same home/config locks as the project preview.
use super::*;
use macaron_core::storage::local::Platform;
use std::collections::BTreeMap;

pub struct ProjectRestore<'a> {
    pub platform: Platform,
    pub connection: Option<crate::remote::Connection>,
    /// Trusted caller's optional restriction on full-history access. Never
    /// derive this from the replica. Project metadata access is independent.
    pub source_scope: Option<&'a Scope<'a>>,
    pub home: &'a Path,
    pub host: &'a Path,
    pub root: &'a Path,
    pub from_default: bool,
    pub device: Option<&'a str>,
    pub project: Option<&'a str>,
    pub snapshot: Option<&'a str>,
    pub map: &'a [Pair<'a>],
}

struct Selection {
    catalog: Catalog,
    snapshot: Snapshot,
    index: usize,
}

mod discovery;
mod movement;
mod pagination;
use pagination::preview_page;
fn metadata_key(dataset: &str) -> Option<(Key, Vec<u8>)> {
    Some(crate::local::checks::metadata(
        Uuid::parse_str(dataset).ok()?,
    ))
}

type Inventory = BTreeMap<String, String>;
fn inventory<T: Native>(
    client: &T,
    host: &Path,
    project: &str,
    roots: &Value,
) -> Option<Inventory> {
    project_matches(project, roots, |cursor| {
        client.projects(host.to_str()?, 100, cursor).ok()
    })?;
    let mut rows = Inventory::new();
    for archived in [false, true] {
        let mut args = json!({"projectId":project,"archived":archived,"modelProviders":[],"sourceKinds":crate::capture::SOURCES,"limit":50});
        let mut cursors = HashSet::new();
        loop {
            let page = client.inspect("thread/list", args.clone()).ok()?;
            let data = page["data"].as_array()?;
            for row in data {
                let id = row["id"].as_str()?;
                if id.is_empty()
                    || row["projectId"] != project
                    || !row["attachedToThreadId"].is_null()
                    || rows
                        .insert(
                            id.into(),
                            digest(json!([
                                archived,
                                row["updatedAt"],
                                row["cwd"],
                                row["status"]
                            ])),
                        )
                        .is_some()
                {
                    return None;
                }
            }
            match page.get("nextCursor")? {
                Value::Null => break,
                Value::String(s)
                    if !s.is_empty()
                        && !data.is_empty()
                        && cursors.len() < 10000
                        && cursors.insert(s.clone()) =>
                {
                    args["cursor"] = json!(s)
                }
                _ => return None,
            }
        }
    }
    Some(rows)
}

// None is unverified evidence. A missing list member never supplies a deletion.
fn blocked(
    deleted: Option<bool>,
    present: bool,
    own: bool,
    other_version: bool,
) -> Option<&'static str> {
    match deleted {
        None => Some("deletionUnknown"),
        Some(true) => Some("deleted"),
        Some(false) if present || other_version => Some("relationshipUnknown"),
        Some(false) if own => Some("localMissing"),
        _ => None,
    }
}

impl ProjectRestore<'_> {
    fn item<'a>(&'a self, local: &Path, snapshot: &'a str, thread: &'a str) -> Restore<'a> {
        Restore {
            // One receipt identity for the configured repository, even when
            // explicitly selected. The project token still binds the spelling.
            from_default: self.root == local,
            home: self.home,
            host: self.host,
            map: self.map,
            replica: Replica {
                connection: self.connection.clone(),
                root: self.root,
                snapshot,
                thread,
            },
        }
    }
    pub fn execute<T: Native>(
        &self,

        answers: &[(&str, &str)],
        dry: bool,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        self.projects(&[], &[], answers, dry, false, connect)
    }
    pub fn projects<T: Native>(
        &self,

        ids: &[&str],
        maps: &[(&str, Option<&str>, &str)],
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;

        let mut started = false;
        let report = self.run_projects(ids, maps, answers, (dry, include), connect, &mut started);
        if !started || configured_root(platform, self.home).as_deref() != Some(self.root) {
            return report;
        }
        crate::config::recent::finish(
            platform,
            &dir,
            crate::config::recent::Operation::Restore,
            report,
            || None,
        )
    }
    fn run_projects<T: Native>(
        &self,

        ids: &[&str],
        maps: &[(&str, Option<&str>, &str)],
        answers: &[(&str, &str)],
        (dry, include): (bool, bool),
        mut connect: impl FnMut() -> Option<T>,
        started: &mut bool,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let local = configured_root(platform, self.home)?;
        if (self.from_default && local != self.root)
            || (local != self.root && (platform.files.overlap)(&local, self.root))
            || (platform.files.overlap)(self.host, self.root)
            || (platform.files.overlap)(&dir, self.root)
        {
            return None;
        }
        if ids.is_empty()
            && maps.is_empty()
            && (self.project.is_some() || !self.map.is_empty() || self.source_scope.is_some())
        {
            return self.apply(answers, dry, include, &mut connect, (None, None), started);
        }
        let list = self.discover(platform, &config)?;
        let mut selected = BTreeMap::new();
        let mut devices = HashSet::new();
        for row in list {
            let id = row.catalog.sync_id.clone();
            if !ids.is_empty() && !ids.contains(&id.as_str()) {
                continue;
            }
            devices.insert(row.catalog.versions[row.index].device.clone());
            if selected.insert(id, row).is_some() {
                return None;
            }
        }
        if devices.len() != 1
            || ids.iter().any(|id| !selected.contains_key(*id))
            || maps.iter().any(|m| !selected.contains_key(m.0))
        {
            return None;
        }
        let mut plans = vec![];
        let mut previews = vec![];
        let mut roots = HashSet::new();
        let groups: Vec<_> = selected
            .keys()
            .map(|id| {
                maps.iter()
                    .copied()
                    .filter(|m| m.0 == id)
                    .collect::<Vec<_>>()
            })
            .collect();
        // Preserve the ordinary project-set workflow unless an in-scope
        // member has a prior handoff in the other selected project.
        let linked = |from: &Selection, to: &Selection| {
            from.catalog.versions.iter().any(|v| {
                to.snapshot.members.iter().any(|m| {
                    let key = association_key(v, &m.thread);
                    (platform.files.absent)(&dir.join(format!("restore-{key}"))).ok() == Some(false)
                })
            })
        };
        let paired = match ids {
            [a, b]
                if a != b
                    && self.snapshot.is_none()
                    && self.root == local
                    && config.get("git").is_none()
                    && config.get("s3").is_none() =>
            {
                let (a, b) = (selected.get(*a)?, selected.get(*b)?);
                linked(a, b) || linked(b, a)
            }
            _ => false,
        };
        let counterpart = |id: &str| {
            if !paired {
                return None;
            }
            selected.values().find(|s| s.catalog.sync_id != id)
        };
        for (id, map) in selected.keys().zip(&groups) {
            let plan = ProjectRestore {
                connection: self.connection.clone(),
                project: Some(id),
                map,
                ..*self
            };
            if selected.len() == 1 && !ids.is_empty() {
                return plan.apply(answers, dry, include, &mut connect, (None, None), started);
            }
            let other = counterpart(id);
            let preview = plan.apply(&[], dry, include, &mut connect, (None, other), &mut false)?;
            if let Some(target) = preview["data"]["targetProject"].as_str() {
                if !roots.insert(target.to_owned()) {
                    return None;
                }
            }
            previews.push(preview);
            plans.push(plan);
        }
        if plans.len() == 1 {
            // Single implicit selection still binds the complete current scope.
            if !answers.is_empty() {
                return plans[0].apply(answers, dry, include, &mut connect, (None, None), started);
            }
            return previews.pop();
        }
        let scope_key = digest(json!(["restore-set", self.device, self.snapshot, ids]));
        let token = digest(json!([
            "restore-set",
            epoch(platform, &dir, &scope_key)?,
            ids.is_empty(),
            include,
            &previews
        ]));
        let moved = previews
            .iter()
            .any(|p| p["data"]["verifiedMoves"].as_u64().unwrap_or(0) > 0);
        let mut report = json!({"success":(dry||moved)&&previews.iter().all(|p|p["success"]==true),"data":{"projects":plans.len()},"results":previews});
        if dry {
            report["data"]["preview"] = json!(true);
        }
        if report["success"] != true {
            report["error"] = json!("请核对各项目映射、跳过项与恢复确认。")
        }
        for p in report["results"].as_array_mut()? {
            p.as_object_mut()?.remove("confirmations");
        }
        if dry || !previews.iter().any(|p| p["confirmations"].is_array()) {
            return answers.is_empty().then_some(report);
        }
        if answers.is_empty() {
            report["confirmations"] = json!([{"id":token,"subject":"restoreProjects","question":"确认逐项目恢复已核实的成员并保存已核实的目录映射？未绑定和受限项跳过。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            return Some(report);
        }
        if answers == [(token.as_str(), "cancel")] {
            advance(platform, &dir, &scope_key)?;
            report["error"] = json!("已取消恢复");
            return Some(report);
        }
        if answers != [(token.as_str(), "restore")] {
            return None;
        }
        advance(platform, &dir, &scope_key)?;
        *started = true;
        for (i, (plan, p)) in plans.iter().zip(&previews).enumerate() {
            if let Some(permit) = p["confirmations"][0]["id"].as_str() {
                report["results"][i] = plan
                    .apply(
                        &[(permit, "restore")],
                        false,
                        include,
                        &mut connect,
                        (None, counterpart(plan.project?)),
                        &mut false,
                    )
                    .unwrap_or_else(
                        || json!({"success":false,"error":"计划变化或执行中断，请重新预览。"}),
                    )
            }
        }
        report["success"] = json!(report["results"]
            .as_array()?
            .iter()
            .all(|p| p["success"] == true));
        if report["success"] == true {
            report.as_object_mut()?.remove("error");
        }
        Some(report)
    }
    /// Only the device and mask representation covered by the current RPC
    /// grant may be inspected. Pin the resolved version before host inventory.
    pub fn rpc_preview<T: Native>(
        &self,

        binding: &offline::Binding,
        limit: u8,
        cursor: Option<&str>,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let platform = self.platform;
        let sync = self.project?;
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        if !self.from_default
            || self.root != configured_root(platform, self.home)?
            || (platform.files.overlap)(self.host, self.root)
            || (platform.files.overlap)(&dir, self.root)
            || self.snapshot.is_some() && self.device.is_some()
            || self.source_scope.is_some()
        {
            return None;
        }
        binding.read(platform, &dir, sync, |_, c, device, epoch| {
            let device = device.to_string();
            if c["syncId"] != sync || self.device.is_some_and(|id| id != device) {
                return None;
            }
            let scope = offline::scope(platform, &dir, sync)?;
            let row = &scope["project"];
            let roots = row["roots"].as_array()?;
            if self
                .map
                .iter()
                .any(|(id, _, to)| *id != sync || !roots.iter().any(|r| r == to))
            {
                return None;
            }
            let request = ProjectRestore {
                connection: self.connection.clone(),
                device: Some(&device),
                ..*self
            };
            let selected = request.select(platform, &scope["setup"])?;
            let snapshot = &selected.snapshot;
            let version = &selected.catalog.versions[selected.index];
            if snapshot.publication != Some(Publication::Mask)
                || snapshot.native_project != row["nativeProject"].as_str()?
                || self.snapshot.is_some_and(|id| id != version.snapshot)
            {
                return None;
            }
            let sources = snapshot.project.roots.as_ref()?;
            let mut seen = HashSet::new();
            for (_, from, _) in self.map {
                let source = (*from)?;
                if !sources.iter().any(|root| root == source) || !seen.insert(source) {
                    return None;
                }
            }
            let pinned = ProjectRestore {
                connection: self.connection.clone(),
                snapshot: Some(&version.snapshot),
                ..request
            };
            let mut report = pinned.locked(&[], true, false, connect)?;
            let data = &report["data"];
            if data["snapshotId"] != version.snapshot
                || data["sourceDevice"] != device
                || data
                    .get("targetProject")
                    .is_some_and(|id| *id != row["nativeProject"])
                || data.get("targetRoots").is_some_and(|r| *r != row["roots"])
            {
                return None;
            }
            // Never expose history, prior mappings or execution payloads on this method.
            report["data"].as_object_mut()?.remove("previousMappings");
            if let Some(items) = report.get_mut("results") {
                for item in items.as_array_mut()? {
                    item.as_object_mut()?
                        .retain(|k, _| matches!(k.as_str(), "threadId" | "decision" | "prepared"));
                }
            }
            let query = json!([epoch, sync, self.device, self.snapshot, self.map]);
            preview_page(report, query, limit, cursor)
        })
    }

    pub(crate) fn sync_locked<T: Native>(
        &self,

        check: &sources::Check,
        answers: &[(&str, &str)],
        connect: impl FnMut() -> Option<T>,
        started: &mut bool,
    ) -> Option<Value> {
        self.apply(answers, false, false, connect, (Some(check), None), started)
    }
    fn locked<T: Native>(
        &self,

        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        self.apply(answers, dry, include, connect, (None, None), &mut false)
    }
    fn apply<T: Native>(
        &self,

        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        mut connect: impl FnMut() -> Option<T>,
        (check, other): (Option<&sources::Check>, Option<&Selection>),
        started: &mut bool,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let local = configured_root(platform, self.home)?;
        let selected = self.select(platform, &config)?;
        let s = &selected.snapshot;
        let versions = &selected.catalog.versions;
        let v = &versions[selected.index];
        if self.source_scope.is_some_and(|scope| {
            scope.dataset != v.dataset
                || scope.device.to_string() != v.device
                || scope.sync_id != s.sync_id
                || scope.native_project != s.native_project
        }) {
            return None;
        }
        let sources = s.project.roots.as_ref()?;
        let own = config["device"] == v.device;
        let mut data = json!({"snapshotId":v.snapshot,"sourceDevice":v.device,"dataset":v.dataset,"projectId":s.sync_id,"sourceRoots":sources,"skipped":s.skipped,"baselineAdvanced":false,"warning":"仅核对所选 Local 仓库，未核对远端后续删除或变化。"});
        if dry {
            data["preview"] = json!(true);
            data["threads"] = json!(s.members.len());
            data["projects"] = json!(1);
        }
        if self.root == local && (config.get("git").is_some() || config.get("s3").is_some()) {
            data["storage"] = json!(if config.get("git").is_some() {
                "git"
            } else {
                "s3"
            });
            data["warning"] = json!("按选定远端来源复核，访问失败或版本变化时停止写入。");
        }
        if let [source] = sources.as_slice() {
            data["recommendedRoot"] = json!(source)
        }
        if s.project.archived == Some(true) && !include {
            return Some(json!({"success":false,"error":"项目已归档，默认跳过。","data":data}));
        }
        if s.members.is_empty() {
            data["empty"] = json!(true);
            return Some(json!({"success":answers.is_empty(),"data":data,"results":[]}));
        }
        let Some(mapping) = mapping(platform, &dir, &config, v, &s.sync_id, sources, self.map)
        else {
            if dry {
                data["mappingRequired"] = json!(true);
            }
            return Some(
                json!({"success":false,"data":data,"error":"请用 --map 逐根核对已绑定目标。"}),
            );
        };
        let row = &mapping.row;
        if dry {
            data["mappingRequired"] = json!(false);
        }
        data["mappings"] = json!(mapping.pairs);
        data["previousMappings"] = mapping.previous["pairs"].clone();
        let project = row["nativeProject"].as_str()?;
        let binding = offline::scope(platform, &dir, row["syncId"].as_str()?)?;
        let recover = check.and_then(|g| g.recover.as_ref());
        if let Some(guard) = check {
            guard.verify_images(platform, &dir)?;
            if binding != guard.binding {
                return None;
            }
            if let Some(id) = recover {
                data["recoverThreadId"] = json!(id);
            }
            data["syncScope"] = json!(digest(guard.pin.clone()));
        }
        if binding["project"] != *row
            || (own && row["syncId"] != s.sync_id && s.sync_id != directory::DEFAULT)
        {
            return None;
        }
        (platform.files.private)(self.host).ok()?;
        let scan = |mut client: T| {
            let list = inventory(&client, self.host, project, &row["roots"]);
            client.close();
            list
        };
        let mut client = connect()?;
        let existing = inventory(&client, self.host, project, &row["roots"])?;
        // A member already published by this device is not a fresh import,
        // even if another device now carries it under the same logical ID.
        let prior = if !own
            && self.root == local
            && config.get("git").is_none()
            && config.get("s3").is_none()
        {
            let device = config["device"].as_str()?.parse().ok()?;
            let local_store = platform.repository(&local, &dir)?;
            match local_store.read_ref(&reference(&v.dataset, device)) {
                Err(Storage::Missing) => None,
                head => {
                    Some(directory::preview(&local_store, &v.dataset, device, &head.ok()?).ok()?)
                }
            }
        } else {
            None
        };
        let own_default = own && s.sync_id == directory::DEFAULT;
        data["targetProject"] = json!(project);
        data["targetRoots"] = row["roots"].clone();
        if let [source] = sources.as_slice() {
            data["targetRoot"] = json!(mapping.pairs.get(source)?);
        }
        data["localCount"] = json!(existing.len());
        let mut results = Vec::new();
        let mut actions = Vec::new();
        let expected_head = json!(ObjectRef::seal(&bytes(&selected.catalog).ok()?));
        let batch =
            (self.root == local && config.get("git").is_none() && config.get("s3").is_none())
                .then(|| Batch::new(platform, self.root));
        let batch = batch.as_ref();
        let mut unchanged = 0;
        let mut verified_moves = 0;
        let mut verified_unchanged = 0;
        for m in &s.members {
            let id = &m.thread;
            if check.is_some_and(|guard| {
                guard.returned.contains_key(id) || (guard.targets(id).is_some() && !guard.advancing(id)) ||
                // During single-member recovery the remaining in-scope targets
                // have already been verified by Check::project_with_map.
                (recover.is_some_and(|t|t!=id) && self.source_scope.is_some_and(|scope| scope.threads.contains(&id.as_str())))
            }) {
                unchanged += 1;
                results.push(json!({"threadId":id,"prepared":false,"decision":"unchanged"}));
                continue;
            }
            let mut result = json!({"threadId":id,"prepared":false});
            let item = self.item(&local, &v.snapshot, id);
            if let Some(old) = other.filter(|_| {
                !own && !existing.contains_key(id)
                    && self.source_scope.is_none()
                    && prior
                        .as_ref()
                        .is_none_or(|d| !d.unknown_owner && !d.owners.contains_key(id))
            }) {
                if let Some(row) = item.moved_target(
                    self.platform,
                    &dir,
                    &client,
                    (old, &selected),
                    &binding,
                    &existing,
                )? {
                    if row["decision"] == "moveVerified" {
                        unchanged += 1;
                        verified_moves += 1;
                    } else if row["decision"] == "unchangedVerified" {
                        unchanged += 1;
                        verified_unchanged += 1;
                    }
                    results.push(row);
                    continue;
                }
            }
            let mut decide = || -> Option<&'static str> {
                Uuid::parse_str(id).ok()?;
                if self
                    .source_scope
                    .is_some_and(|scope| !scope.threads.contains(&id.as_str()))
                {
                    return Some("sourceDenied");
                }
                // Current Local format has no deletion records. M4 owns ingestion.
                // A Default source cannot be in the destination project.
                // Cross-version evidence is checked by the shared native plan.
                let increment = check.filter(|c| c.advancing(id));
                if increment.is_some()
                    && prior.as_ref().is_none_or(|d| {
                        d.unknown_owner
                            || d.owners.get(id).is_none_or(|owner| *owner != row["syncId"])
                    })
                {
                    return Some("relationshipUnknown");
                }
                if increment.is_none() {
                    if let Some(reason) = blocked(
                        Some(false),
                        existing.contains_key(id),
                        (own && !own_default)
                            || prior.as_ref().is_some_and(|d| {
                                d.unknown_owner
                                    || d.owners.get(id).is_some_and(|owner| {
                                        recover != Some(id) || *owner != row["syncId"]
                                    })
                            }),
                        false,
                    ) {
                        return Some(reason);
                    }
                }
                if own_default
                    && (s.native_project != crate::capture::UNASSIGNED
                        || client.verify_unassigned(id).is_err())
                {
                    return Some("missingOrUnverifiedSource");
                }
                if !include && m.info.archived == Some(true) {
                    return Some("archived");
                }
                if m.original.is_none() {
                    return Some("queryOnly");
                }
                let Some(plan) = item.plan_in(self.platform, &dir, include, batch) else {
                    return Some(
                        if item
                            .replica
                            .verify(platform, &dir, Purpose::Restore)
                            .is_none()
                        {
                            "missingOrUnverifiedSource"
                        } else {
                            "unsupportedContentOrMapping"
                        },
                    );
                };
                if plan.project != project
                    || plan.binding != binding
                    || plan.pin != json!([plan.identity, expected_head])
                {
                    return None;
                }
                // Read-only media has no native action, whether or not the
                // user has already granted access to this replica.
                if plan.items.as_array()?.is_empty() {
                    result["preview"] = plan.preview;
                    result["preview"]["newThread"] = json!(false);
                    return Some("archiveOnly");
                }
                if plan.sensitive {
                    return Some("risk");
                }
                let report = item.native::<T>(
                    self.platform,
                    &dir,
                    &[],
                    (false, include),
                    || None,
                    if recover == Some(id) {
                        NativeMode::Recover(Some(&plan), v)
                    } else {
                        NativeMode::ProjectPreview(&plan, batch, increment)
                    },
                )?;
                if report["data"]["frozen"] == true {
                    return Some("frozen");
                }
                result["preview"] = report["data"].clone();
                let mut permits = report["confirmations"]
                    .as_array()?
                    .iter()
                    .filter(|q| q["subject"] == "restore");
                let token = permits.next()?["id"].as_str()?;
                if permits.next().is_some() {
                    return None;
                }
                actions.push((results.len(), token.to_owned()));
                Some(if report["data"]["newThread"] == true {
                    "prepare"
                } else {
                    "verifyExisting"
                })
            };
            result["decision"] = json!(decide().unwrap_or("unverified"));
            results.push(result);
        }
        client.close();
        if existing != scan(connect()?)?
            || bytes(&self.select(platform, &config)?.catalog).ok()?
                != bytes(&selected.catalog).ok()?
        {
            return None;
        }
        if verified_moves > 0 {
            data["verifiedMoves"] = json!(verified_moves);
        }
        let complete = actions.len() + unchanged == results.len() && s.skipped == 0;
        let key = digest(json!(["project-restore", s.sync_id, v.device, v.dataset]));
        let token = digest(json!([
            &key,
            epoch(platform, &dir, &key)?,
            self.source_scope,
            include,
            self.snapshot,
            self.project,
            self.device,
            self.from_default,
            self.map,
            binding,
            existing,
            data,
            results,
            actions
        ]));
        let mut report = json!({"success":false,"data":data,"results":results});
        if dry {
            report["data"]["actions"] = json!(actions.len());
        }
        if !complete {
            report["error"] = json!("部分会话无法恢复，请逐项核对决定和未覆盖数量。");
        }
        let save_move = verified_moves > 0
            && complete
            && !self.map.is_empty()
            && if s.sync_id == directory::DEFAULT {
                default_target(platform, &dir, &config, &s.sync_id)?.is_none()
            } else {
                mapping.previous["pairs"] != json!(mapping.pairs)
            };
        if dry || (actions.is_empty() && !save_move) {
            report["success"] = json!(
                (dry || verified_moves > 0 || verified_unchanged > 0)
                    && complete
                    && answers.is_empty()
            );
            return Some(report);
        }
        if answers.is_empty() {
            report["confirmations"] = json!([{"id":token,"subject":"restoreProject","question":"确认准备合格缺项并复核原目标？续写版须独占核验旧线程、接收归档并另建目标。必要时独占未交接线程并补关联，已有回执不重复注入。跳过项不写入，不授权阅读。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            if let Some(id) = recover {
                report["confirmations"][0]["options"]
                    .as_array_mut()?
                    .push(json!({"value":"defer","label":"稍后处理"}));
                report["confirmations"][0]["question"] = json!(format!("本机备份中的会话 {id} 已缺失，确认从所列同版来源补回该会话？补回后须再次同步核验。"));
            }
            return Some(report);
        }
        let [(answer, choice)] = answers else {
            return None;
        };
        if *answer != token {
            return None;
        }
        if let (Some(id), "defer") = (recover, *choice) {
            let row = report["results"]
                .as_array_mut()?
                .iter_mut()
                .find(|r| r["threadId"] == *id)?;
            row["decision"] = json!("deferred");
            advance(platform, &dir, &key)?;
            report["data"]["published"] = json!(false);
            report["error"] = json!("已暂缓该缺项，重新同步时将再次核实。");
            return Some(report);
        }
        if !matches!(*choice, "cancel" | "restore") {
            return None;
        }
        advance(platform, &dir, &key)?;
        if *choice == "cancel" {
            report["error"] = json!("已取消项目恢复。");
            return Some(report);
        }
        *started = true;
        let mut ok = complete;
        let mut created = HashSet::<String>::new();
        for (index, permit) in actions {
            let result = &mut report["results"][index];
            let member = &s.members[index];
            let current = check.is_none_or(|guard| guard.verify_images(platform, &dir).is_some())
                && self.select(platform, &config).is_some_and(|now| {
                    now.catalog.versions == *versions && now.index == selected.index
                })
                && connect().and_then(scan).is_some_and(|mut now| {
                    now.retain(|id, _| !created.contains(id));
                    now == existing
                });
            let response = current
                .then(|| {
                    self.item(&local, &v.snapshot, &member.thread).native(
                        self.platform,
                        &dir,
                        &[(&permit, "restore")],
                        (false, include),
                        &mut connect,
                        if recover == Some(&member.thread) {
                            NativeMode::Recover(None, v)
                        } else {
                            NativeMode::ProjectWrite(
                                batch,
                                check.filter(|c| c.advancing(&member.thread)),
                            )
                        },
                    )
                })
                .flatten();
            if let Some(capacity) = response.as_ref().and_then(|r| r["data"].get("capacity")) {
                result["capacity"] = capacity.clone();
            }
            if let Some(r) = response.as_ref().filter(|r| r["success"] == true) {
                result["association"] = r["data"]["association"].clone();
                result["listed"] = r["data"]["listed"].clone();
                result["prepared"] = json!(true);
                result["targetThreadId"] = r["data"]["targetThreadId"].clone();
                result["reused"] = r["data"]["reused"].clone();
                if result["reused"] == false {
                    created.insert(result["targetThreadId"].as_str()?.to_owned());
                }
            } else {
                if let Some(r) = response {
                    result["frozen"] = json!(r["data"]["frozen"] == true);
                    result["error"] = r["error"].clone();
                }
                result["decision"] = json!(if current {
                    "paused"
                } else {
                    "targetOrSourceChanged"
                });
                ok = false;
            }
        }
        if ok && save_move && s.sync_id == directory::DEFAULT {
            mapping.pin_default(platform)?;
        }
        if ok && s.sync_id != directory::DEFAULT && !self.map.is_empty() {
            mapping.save(platform, &dir)?;
        }
        report["success"] = json!(ok);
        Some(report)
    }
}

// macOS/Linux/Windows share the same eligibility and refusal decisions.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_restore_pages() {
        let rows:Vec<_>=(0..901).map(|n|json!({"threadId":format!("{n:036}"),"decision":"missingOrUnverifiedSource","prepared":false})).collect();
        let mut report = json!({"success":false,"data":{"snapshotId":"v1"},"results":rows});
        let query = json!(["grant", "device"]);
        assert!(report.to_string().len() > 65536);
        let mut cursor: Option<String> = None;
        let mut seen = vec![];
        loop {
            let page = preview_page(report.clone(), query.clone(), 100, cursor.as_deref()).unwrap();
            let wire = json!({"jsonrpc":"2.0","id":u64::MAX,"result":page});
            assert!(wire.to_string().len() < 65536);
            assert_eq!(page["data"]["snapshotId"], "v1");
            seen.extend_from_slice(page["results"].as_array().unwrap());
            cursor = page["data"]["nextCursor"].as_str().map(str::to_owned);
            if cursor.is_none() {
                break;
            }
        }
        assert_eq!(seen, rows);
        let first = preview_page(report.clone(), query.clone(), 100, None).unwrap();
        let token = Some(first["data"]["nextCursor"].as_str().unwrap());
        assert!(preview_page(report.clone(), json!(["newGrant"]), 100, token).is_none());
        assert!(preview_page(report.clone(), query.clone(), 99, token).is_none());
        report["data"]["snapshotId"] = json!("v2");
        assert!(preview_page(report.clone(), query.clone(), 100, token).is_none());
        report["data"]["snapshotId"] = json!("v1");
        report["results"][555]["decision"] = json!("prepare");
        assert!(preview_page(report, query.clone(), 100, token).is_none());
        let large = "x".repeat(40000);
        let split = json!({"data":{},"results":[large,large]});
        let page = preview_page(split.clone(), query.clone(), 2, None).unwrap();
        assert_eq!(page["results"].as_array().unwrap().len(), 1);
        let last =
            preview_page(split, query.clone(), 2, page["data"]["nextCursor"].as_str()).unwrap();
        assert_eq!(last["results"], json!([large]));
        assert!(last["data"]["nextCursor"].is_null());
        let huge = "x".repeat(65536);
        for report in [
            json!({"data":{},"results":[huge]}),
            json!({"data":{"sourceRoots":[huge]}}),
        ] {
            assert!(preview_page(report, query.clone(), 1, None).is_none());
        }
    }

    #[test]
    fn verified_deletion_and_uncertainty_stop_only_the_affected_member() {
        let decisions =
            [Some(true), None, Some(false)].map(|evidence| blocked(evidence, false, false, false));
        assert_eq!(decisions, [Some("deleted"), Some("deletionUnknown"), None]);
        assert_eq!(
            blocked(Some(false), false, true, false),
            Some("localMissing")
        );
        assert_eq!(
            blocked(Some(false), true, false, false),
            Some("relationshipUnknown")
        );
        assert_eq!(
            blocked(Some(false), false, false, true),
            Some("relationshipUnknown")
        );
    }
}
