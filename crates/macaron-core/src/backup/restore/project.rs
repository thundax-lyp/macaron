//! Project selection is read-only. Each write consumes an existing single-item
//! confirmation under the same home/config locks as the project preview.
use super::*;
use std::collections::BTreeMap;

pub struct ProjectRestore<'a> {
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

impl ProjectRestore<'_> {
    fn select(&self, config: &Value) -> Option<Selection> {
        let mut rows = self.discover(config)?;
        (rows.len() == 1).then(|| rows.remove(0))
    }
    fn discover(&self, config: &Value) -> Option<Vec<Selection>> {
        private(self.root).ok()?;
        ensure_files(self.root).ok()?;
        let dir = self.home.join(".macaron");
        let remote = if config["target"].as_str().map(Path::new) == Some(self.root) {
            crate::remote::Store::configured(config).ok()?
        } else {
            None
        };
        let (store, root) = if let Some(g) = &remote {
            if !crate::remote::identical(
                &Local::open(self.root).ok()?,
                &Local::open(g.view()).ok()?,
            ) {
                return None;
            }
            let store = if let Some(id) = self.snapshot {
                g.snapshot(id, &dir, config)?
            } else {
                let (mut local, _guard) = g.device(Uuid::parse_str(self.device?).ok()?).ok()?;
                local.attach(&dir, config).ok()?;
                local
            };
            (store, g.view())
        } else {
            (Local::repository(self.root, &dir)?, self.root)
        };
        let dataset = config["dataset"].as_str()?;
        let (key, bytes_expected) = metadata_key(dataset)?;
        let r = store.read_ref("repository").ok()?;
        if r.version != 1 || r.object != key || store.get(&key).ok()? != bytes_expected {
            return None;
        }
        let project = self.project.or(self.map.first().map(|m| m.0));
        if self.map.iter().any(|m| Some(m.0) != project) {
            return None;
        }
        let mut selection = Vec::new();
        // Local has no index of devices. Names are only discovery hints.
        // Reopen the hashed reference and validate its entire catalog.
        for entry in std::fs::read_dir(root).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let name = name.to_str()?;
            if !name.starts_with("ref-") {
                continue;
            }
            ensure_file(&entry.path()).ok()?;
            if name == format!("ref-{:x}", Sha256::digest("repository")) {
                continue;
            }
            let raw = std::fs::read(entry.path()).ok()?;
            let data = match &store.codec {
                Some(codec) => codec.decode(name, &raw).ok()?,
                None => raw,
            };
            let hint: Value = serde_json::from_slice(&data).ok()?;
            let reference = hint["name"].as_str()?;
            let file = format!("ref-{:x}", Sha256::digest(reference));
            let expected = store
                .codec
                .as_ref()
                .map_or_else(|| file.clone(), |c| c.address(&file));
            if name != expected {
                return None;
            }
            let id = reference.strip_prefix("device:")?.split_once(':')?.0;
            if self.device.is_some_and(|s| s != id) {
                continue;
            }
            let device = Uuid::parse_str(id).ok()?;
            let head = store.read_ref(reference).ok()?;
            let directory = directory::read(&store, dataset, device, &head).ok()?;
            for c in &directory.projects {
                let scope = Scope {
                    dataset,
                    device,
                    sync_id: &c.sync_id,
                    native_project: &c.native_project,
                    threads: &["selection"],
                };
                if scope.name().ok()? != reference {
                    return None;
                }
                let mut catalog = c.clone();
                if project.is_some_and(|p| p != catalog.sync_id) {
                    continue;
                }
                let index = match self.snapshot {
                    Some(s) => match catalog.versions.iter().position(|v| {
                        v.snapshot == s
                            || directory.batches.iter().any(|b| {
                                b.id == s && b.covered.get(&c.sync_id) == Some(&v.snapshot)
                            })
                    }) {
                        Some(i) => i,
                        None => continue,
                    },
                    None => catalog.versions.len().checked_sub(1)?,
                };

                let mut verified = |i: usize| -> Option<Snapshot> {
                    let v = catalog.versions[i].clone();
                    let proof: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
                    let tail = catalog.versions.split_off(i + 1);
                    let prefix = bytes(&catalog).ok()?;
                    catalog.versions.extend(tail);
                    if proof.version != v
                        || proof.sync != catalog.sync_id
                        || proof.native != catalog.native_project
                        || proof.generation != i + 1
                        || ObjectRef::seal(&prefix) != proof.catalog
                        || store.get(&proof.catalog.key()).ok()? != prefix
                    {
                        return None;
                    }
                    load(&store, &scope, &v).ok()
                };
                let snapshot = verified(index)?;
                let mut selected_index = index;
                let snapshot = if self.snapshot.is_none()
                    && index > 0
                    && snapshot.publication == Some(Publication::Mask)
                {
                    if let Some(other) = verified(index - 1).filter(|other| {
                        pair_matches(&snapshot, other, Publication::Original)
                            && other
                                .members
                                .iter()
                                .all(|m| m.original.is_some() && m.masked == 0)
                    }) {
                        selected_index = index - 1;
                        other
                    } else {
                        snapshot
                    }
                } else {
                    snapshot
                };
                if snapshot
                    .members
                    .iter()
                    .any(|m| Uuid::parse_str(&m.thread).is_err())
                    || !clean(&c.sync_id)
                {
                    return None;
                }
                snapshot.publication?;
                selection.push(Selection {
                    catalog,
                    snapshot,
                    index: selected_index,
                });
            }
        }
        if remote.is_some_and(|g| !g.still_current()) {
            return None;
        }
        Some(selection)
    }
}

fn metadata_key(dataset: &str) -> Option<(Key, Vec<u8>)> {
    Some(crate::local::checks::metadata(
        Uuid::parse_str(dataset).ok()?,
    ))
}

type Inventory = BTreeMap<String, String>;
fn inventory<T: Transport>(
    client: &Client<T>,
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
                root: self.root,
                snapshot,
                thread,
            },
        }
    }
    pub fn execute<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        self.projects(&[], &[], answers, dry, false, connect)
    }
    pub fn projects<T: Transport>(
        &self,
        ids: &[&str],
        maps: &[(&str, Option<&str>, &str)],
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        mut connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let local = configured_root(self.home)?;
        if (self.from_default && local != self.root)
            || (local != self.root && overlap(&local, self.root))
            || overlap(self.host, self.root)
            || overlap(&dir, self.root)
        {
            return None;
        }
        if ids.is_empty()
            && maps.is_empty()
            && (self.project.is_some() || !self.map.is_empty() || self.source_scope.is_some())
        {
            return self.locked(answers, dry, include, &mut connect);
        }
        let list = self.discover(&config)?;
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
        for (id, map) in selected.keys().zip(&groups) {
            let plan = ProjectRestore {
                project: Some(id),
                map,
                ..*self
            };
            if selected.len() == 1 && !ids.is_empty() {
                return plan.locked(answers, dry, include, &mut connect);
            }
            let preview = plan.locked(&[], dry, include, &mut connect)?;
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
                return plans[0].locked(answers, dry, include, &mut connect);
            }
            return previews.pop();
        }
        let scope_key = digest(json!(["restore-set", self.device, self.snapshot, ids]));
        let token = digest(json!([
            "restore-set",
            epoch(&dir, &scope_key)?,
            ids.is_empty(),
            include,
            &previews
        ]));
        let mut report = json!({"success":dry&&previews.iter().all(|p|p["success"]==true),"data":{"projects":plans.len()},"results":previews});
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
            report["confirmations"] = json!([{"id":token,"subject":"restoreProjects","question":"确认逐项目恢复已核实的成员？未绑定和受限项跳过。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            return Some(report);
        }
        if answers == [(token.as_str(), "cancel")] {
            advance(&dir, &scope_key)?;
            report["error"] = json!("已取消恢复");
            return Some(report);
        }
        if answers != [(token.as_str(), "restore")] {
            return None;
        }
        advance(&dir, &scope_key)?;
        for (i, (plan, p)) in plans.iter().zip(&previews).enumerate() {
            if let Some(permit) = p["confirmations"][0]["id"].as_str() {
                report["results"][i] = plan
                    .locked(&[(permit, "restore")], false, include, &mut connect)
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
    pub fn rpc_preview<T: Transport>(
        &self,
        binding: &offline::Binding,
        limit: u8,
        cursor: Option<&str>,
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        let sync = self.project?;
        let dir = self.home.join(".macaron");
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        if !self.from_default
            || self.root != configured_root(self.home)?
            || overlap(self.host, self.root)
            || overlap(&dir, self.root)
            || self.snapshot.is_some() && self.device.is_some()
            || self.source_scope.is_some()
        {
            return None;
        }
        binding.read(&dir, sync, |_, c, device, epoch| {
            let device = device.to_string();
            if c["syncId"] != sync || self.device.is_some_and(|id| id != device) {
                return None;
            }
            let scope = offline::scope(&dir, sync)?;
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
                device: Some(&device),
                ..*self
            };
            let selected = request.select(&scope["setup"])?;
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

    pub(in crate::backup) fn sync_locked<T: Transport>(
        &self,
        check: &sources::first::Check,
        answers: &[(&str, &str)],
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        self.apply(answers, false, false, connect, Some(check))
    }
    fn locked<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        self.apply(answers, dry, include, connect, None)
    }
    fn apply<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        mut connect: impl FnMut() -> Option<Client<T>>,
        check: Option<&sources::first::Check>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let local = configured_root(self.home)?;
        let selected = self.select(&config)?;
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
        let Some(mapping) = mapping(&dir, &config, v, &s.sync_id, sources, self.map) else {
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
        let binding = offline::scope(&dir, row["syncId"].as_str()?)?;
        if let Some(guard) = check {
            guard.current(&dir)?;
            if binding != guard.binding {
                return None;
            }
            data["syncScope"] = json!(digest(guard.pin.clone()));
        }
        if binding["project"] != *row
            || (own && row["syncId"] != s.sync_id && s.sync_id != directory::DEFAULT)
        {
            return None;
        }
        private(self.host).ok()?;
        let scan = |mut client: Client<T>| {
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
            let local_store = Local::repository(&local, &dir)?;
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
        for m in &s.members {
            let id = &m.thread;
            let mut result = json!({"threadId":id,"prepared":false});
            let item = self.item(&local, &v.snapshot, id);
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
                if let Some(reason) = blocked(
                    Some(false),
                    existing.contains_key(id),
                    (own && !own_default)
                        || prior
                            .as_ref()
                            .is_some_and(|d| d.unknown_owner || d.owners.contains_key(id)),
                    false,
                ) {
                    return Some(reason);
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
                let Some(plan) = item.plan(&dir, include) else {
                    return Some(if item.replica.verify(&dir, Purpose::Restore).is_none() {
                        "missingOrUnverifiedSource"
                    } else {
                        "unsupportedContentOrMapping"
                    });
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
                    &dir,
                    &[],
                    false,
                    include,
                    || None,
                    NativeMode::ProjectPreview(&plan),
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
            || bytes(&self.select(&config)?.catalog).ok()? != bytes(&selected.catalog).ok()?
        {
            return None;
        }
        let complete = actions.len() == results.len() && s.skipped == 0;
        let key = digest(json!(["project-restore", s.sync_id, v.device, v.dataset]));
        let token = digest(json!([
            &key,
            epoch(&dir, &key)?,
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
        if dry || actions.is_empty() {
            report["success"] = json!(dry && complete && answers.is_empty());
            return Some(report);
        }
        if answers.is_empty() {
            report["confirmations"] = json!([{"id":token,"subject":"restoreProject","question":"确认准备合格缺项并复核原目标？续写版须独占核验旧线程、接收归档并另建目标。必要时独占未交接线程并补关联，已有回执不重复注入。跳过项不写入，不授权阅读。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            return Some(report);
        }
        let [(answer, choice)] = answers else {
            return None;
        };
        if *answer != token || !matches!(*choice, "cancel" | "restore") {
            return None;
        }
        advance(&dir, &key)?;
        if *choice == "cancel" {
            report["error"] = json!("已取消项目恢复。");
            return Some(report);
        }
        let mut ok = complete;
        let mut created = HashSet::<String>::new();
        for (index, permit) in actions {
            let result = &mut report["results"][index];
            let member = &s.members[index];
            let current = check.is_none_or(|guard| guard.current(&dir).is_some())
                && self.select(&config).is_some_and(|now| {
                    now.catalog.versions == *versions && now.index == selected.index
                })
                && connect().and_then(scan).is_some_and(|mut now| {
                    now.retain(|id, _| !created.contains(id));
                    now == existing
                });
            let response = current
                .then(|| {
                    self.item(&local, &v.snapshot, &member.thread).native(
                        &dir,
                        &[(&permit, "restore")],
                        false,
                        include,
                        &mut connect,
                        NativeMode::ProjectWrite,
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
        if ok && s.sync_id != directory::DEFAULT && !self.map.is_empty() {
            mapping.save(&dir)?;
        }
        report["success"] = json!(ok);
        Some(report)
    }
}

// Leave room for the JSON-RPC envelope, the longest u64 id and LF.
fn preview_page(mut report: Value, query: Value, limit: u8, cursor: Option<&str>) -> Option<Value> {
    const MAX_RESULT: usize = 65536 - 80;
    if !(1..=100).contains(&limit) {
        return None;
    }
    let pin = digest(json!([query, limit, report]));
    let encode = |offset: usize| format!("{offset}.{}", digest(json!([pin, offset])));
    let start = match cursor {
        None => 0,
        Some(token) => {
            let offset: usize = token.split_once('.')?.0.parse().ok()?;
            if offset == 0 || token != encode(offset) {
                return None;
            }
            offset
        }
    };
    let rows = report.as_object_mut()?.remove("results");
    let items = match &rows {
        Some(v) => v.as_array()?.as_slice(),
        None => &[],
    };
    if start != 0 && start >= items.len() {
        return None;
    }
    let mut end = items.len().min(start.checked_add(limit.into())?);
    loop {
        if rows.is_some() {
            report["results"] = json!(&items[start..end]);
        }
        report["data"]["nextCursor"] = json!((end < items.len()).then(|| encode(end)));
        if serde_json::to_vec(&report).ok()?.len() <= MAX_RESULT {
            return Some(report);
        }
        if end <= start + 1 {
            return None;
        }
        end = start + (end - start) / 2;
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
