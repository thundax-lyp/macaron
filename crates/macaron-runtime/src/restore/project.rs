//! Project selection is read-only. Each write consumes an existing single-item
//! confirmation under the same home/config locks as the project preview.
use super::*;
use macaron_core::storage::local::Platform;
use sources::candidates::Adoption;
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
mod project_set;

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

    pub(crate) fn sync_locked<T: Native>(
        &self,

        check: &dyn ReceiveGuard,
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
        (check, other): (Option<&dyn ReceiveGuard>, Option<&Selection>),
        started: &mut bool,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let group = if self.device.is_none()
            && self.snapshot.is_none()
            && self.from_default
            && config.get("git").is_none()
            && config.get("s3").is_none()
        {
            let project = self.project.or(self.map.first().map(|m| m.0))?;
            match sources::candidates::Group::restore(platform, &dir, project)? {
                Ok(Some(g)) => Some(g),
                Ok(None) => None,
                Err(report) => return Some(report),
            }
        } else {
            None
        };
        if group.as_ref().is_some_and(|g| !g.parts.is_empty()) {
            let g = group?;
            if dry {
                if !answers.is_empty() {
                    return None;
                }
                let mut data = Value::Null;
                let mut rows: Vec<_> = g
                    .paused
                    .iter()
                    .map(|t| json!({"threadId":t,"decision":"paused"}))
                    .collect();
                let mut actions = 0;
                let mut complete = rows.is_empty();
                for part in g.parts {
                    let mut plan = self.apply_one(
                        &[],
                        (true, include),
                        &mut connect,
                        (check, other),
                        started,
                        Some(part),
                    )?;
                    if plan["data"]["mappingRequired"] == true {
                        return Some(plan);
                    }
                    let detail = &plan["data"];
                    if data.is_null() || detail["actions"].as_u64().unwrap_or(0) > 0 {
                        data = detail.clone();
                    }
                    actions += detail["actions"].as_u64().unwrap_or(0);
                    complete &= plan["success"] == true;
                    rows.extend(std::mem::take(plan["results"].as_array_mut()?));
                }
                data["actions"] = json!(actions);
                return Some(json!({"success":complete,"data":data,"results":rows}));
            }
            return g.dispatch(answers, |part, replies| {
                self.apply_one(
                    replies,
                    (dry, include),
                    &mut connect,
                    (check, other),
                    started,
                    Some(part),
                )
            });
        }
        self.apply_one(
            answers,
            (dry, include),
            connect,
            (check, other),
            started,
            group,
        )
    }
    fn apply_one<T: Native>(
        &self,
        answers: &[(&str, &str)],
        (dry, include): (bool, bool),
        mut connect: impl FnMut() -> Option<T>,
        (check, other): (Option<&dyn ReceiveGuard>, Option<&Selection>),
        started: &mut bool,
        group: Option<sources::candidates::Group>,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let local = configured_root(platform, self.home)?;
        let group = match group {
            Some(g) => Some(g.select(platform, &dir, answers)?),
            None => None,
        };
        let original = group.as_ref().and_then(|g| g.original());
        let mut request = ProjectRestore {
            connection: self.connection.clone(),
            snapshot: original.map(|v| v.snapshot.as_str()).or(self.snapshot),
            device: group
                .as_ref()
                .map(|g| g.version.device.as_str())
                .or(self.device),
            ..*self
        };
        let selected = request.select(platform, &config)?;
        let s = &selected.snapshot;
        let versions = &selected.catalog.versions;
        let v = &versions[selected.index];
        if group
            .as_ref()
            .is_some_and(|g| original.unwrap_or(&g.version) != v)
        {
            return None;
        }
        if self.source_scope.is_some_and(|scope| {
            !s.matches(
                v,
                scope.dataset,
                scope.device,
                scope.sync_id,
                scope.native_project,
            )
        }) {
            return None;
        }
        let sources = s.project.roots.as_ref()?;
        let own = config["device"] == v.device;
        let mut data = json!({"snapshotId":v.snapshot,"sourceDevice":v.device,"dataset":v.dataset,"projectId":s.sync_id,"sourceRoots":sources,"skipped":s.skipped,"baselineAdvanced":false,"warning":"仅核对所选 Local 仓库，未核对远端后续删除或变化。"});
        chain::describe_source(&mut data, v, None);
        if dry {
            data["preview"] = json!(true);
            data["threads"] = json!(s.members().len());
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
        if s.members().is_empty() {
            data["empty"] = json!(true);
            return Some(json!({"success":answers.is_empty(),"data":data,"results":[]}));
        }
        let candidates = group.as_ref().or_else(|| check?.candidates());
        let choice = candidates.and_then(|g| g.choice.as_ref());
        let adjusted;
        if let (Some(_), [(id, from, to)], [root]) = (
            candidates.and_then(|g| g.thread.as_ref()),
            self.map,
            sources.as_slice(),
        ) {
            if from.is_some_and(|source| {
                source != root && choice.is_none_or(|c| !c.roots.contains(source))
            }) {
                return None;
            }
            adjusted = [(*id, Some(root.as_str()), *to)];
            request.map = &adjusted;
        }
        let Some(mapping) = mapping(platform, &dir, &config, v, &s.sync_id, sources, request.map)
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
        let focus = candidates.and_then(|g| g.thread.as_deref());
        data["previousMappings"] = mapping.consent_prior(focus.is_some())["pairs"].clone();
        let project = row["nativeProject"].as_str()?;
        let binding = offline::scope(platform, &dir, row["syncId"].as_str()?)?;
        let recover = check.and_then(|g| g.recovery());
        if let Some(guard) = check {
            guard.verify_images(platform, &dir)?;
            let (expected, pin) = guard.destination();
            if binding != *expected {
                return None;
            }
            if let Some(id) = recover {
                data["recoverThreadId"] = json!(id);
            }
            data["syncScope"] = json!(digest(pin.clone()));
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
        if let Some(g) = &group {
            g.current(platform, &dir)?;
            if prior
                .as_ref()
                .is_some_and(|d| d.projects.iter().any(|c| c.sync_id == s.sync_id))
            {
                return None;
            }
            data["candidateScope"] = json!(g.scope());
        }
        if let Some(g) = candidates {
            g.bound(self.host, row)?;
        }
        if candidates.is_some() && !existing.is_empty() {
            return None;
        }
        let own_default = own && s.sync_id == directory::DEFAULT;
        data["targetProject"] = json!(project);
        data["targetRoots"] = row["roots"].clone();
        if let [source] = sources.as_slice() {
            data["targetRoot"] = json!(mapping.pairs.get(source)?);
        }
        data["localCount"] = json!(existing.len());
        if dry {
            if let Some(c) = choice.filter(|c| matches!(c.stage, Adoption::Choose(_))) {
                data["actions"] = json!(0);
                let mut row = c.report["data"]["projects"][0]["threads"][0].clone();
                row["decision"] = json!("choiceRequired");
                return Some(json!({"success":true,"data":data,"results":[row]}));
            }
        }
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

        let members = s.focused(focus);
        if members.is_empty() {
            return None;
        }
        for m in members {
            let id = &m.thread;
            if check.is_some_and(|guard| {
                guard.unchanged(id) ||
                // During single-member recovery the remaining in-scope targets
                // have already been verified during projection.
                (recover.is_some_and(|t|t!=id) && self.source_scope.is_some_and(|scope| scope.threads.contains(&id.as_str())))
            }) {
                unchanged += 1;
                results.push(json!({"threadId":id,"prepared":false,"decision":"unchanged"}));
                continue;
            }
            let mut result = json!({"threadId":id,"prepared":false});
            let item = request.item(&local, &v.snapshot, id);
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
                if let Some(Adoption::Registered { target, .. }) = choice.map(|c| &c.stage) {
                    let path = dir.join(format!("restore-{}.created", plan.key));
                    if (platform.files.read_setup)(&path).ok()? != *target {
                        return None;
                    }
                }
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
                        NativeMode::ProjectPreview(&plan, batch, increment, focus.is_some())
                    },
                )?;
                if report["data"]["frozen"] == true {
                    return Some("frozen");
                }
                result["preview"] = report["data"].clone();
                if focus.is_some() {
                    result["preview"]["previousMappings"] = data["previousMappings"].clone();
                }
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
            || bytes(&request.select(platform, &config)?.catalog).ok()?
                != bytes(&selected.catalog).ok()?
        {
            return None;
        }
        if verified_moves > 0 {
            data["verifiedMoves"] = json!(verified_moves);
        }
        // A project may include unrelated threads. Only label the whole set
        // when every member has the same verified origin.
        if let Some(first) = results
            .first()
            .and_then(|r| r["preview"]["originalSource"].as_str())
        {
            if s.skipped == 0
                && results.len() == s.members().len()
                && results
                    .iter()
                    .all(|r| r["preview"]["originalSource"] == first)
            {
                data["originalSource"] = json!(first);
            }
        }
        let complete = actions.len() + unchanged == results.len() && s.skipped == 0;
        if candidates.is_some() && !complete {
            return Some(
                json!({"success":false,"data":data,"results":results,"error":"候选未全部核实，未写入。"}),
            );
        }

        let key = digest(json!([
            "project-restore",
            s.sync_id,
            v.device,
            v.dataset,
            focus
        ]));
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
        let mut selected_main = false;
        if let Some(c) = choice {
            let [_] = actions.as_slice() else {
                return None;
            };
            if let Adoption::Registered { target, .. } = &c.stage {
                (results[0]["decision"] == "verifyExisting").then_some(())?;
                report["data"]["adoptedTarget"] = target.clone();
            } else {
                (results[0]["decision"] == "prepare").then_some(())?;
            }
            if matches!(c.stage, Adoption::Choose(_)) {
                let g = candidates?;
                g.current(platform, &dir)?;
                let id = digest(json!([
                    "primary",
                    focus,
                    g.pin,
                    binding,
                    c.roots,
                    row["roots"],
                    include,
                    check.is_some(),
                    self.project,
                    self.host
                ]));
                let mut prompt = c.report.clone();
                prompt["data"]["reason"] = json!("primaryRequired");
                prompt["data"]["targetRoots"] = row["roots"].clone();
                if answers.is_empty() {
                    prompt["confirmations"] = json!([{"id":id,"subject":"primary","question":"选择一个版本建立主会话，或稍后处理。","options":c.options}]);
                    return Some(prompt);
                }
                let [(answer, value)] = answers else {
                    return None;
                };
                if *answer != id
                    || *value == "defer"
                    || !c.options.iter().any(|o| o["value"] == *value)
                {
                    return Some(prompt);
                }
                selected_main = true;
            }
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
        if !selected_main && *answer != token {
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
        if !selected_main && !matches!(*choice, "cancel" | "restore") {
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
            let member = &members[index];
            let current = check.is_none_or(|guard| guard.verify_images(platform, &dir).is_some())
                && request.select(platform, &config).is_some_and(|now| {
                    now.catalog.versions == *versions && now.index == selected.index
                })
                && connect().and_then(scan).is_some_and(|mut now| {
                    now.retain(|id, _| !created.contains(id));
                    now == existing
                });
            let response = current
                .then(|| {
                    request.item(&local, &v.snapshot, &member.thread).native(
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
                                candidates,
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
                    if r["data"]["pendingApply"] == true {
                        result["pendingApply"] = json!(true);
                    }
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
        if ok && candidates.is_some_and(|g| g.choice.is_some()) {
            let g = candidates?;
            g.current(platform, &dir)?;
            g.choice
                .as_ref()?
                .save(platform, v, &report["results"][0]["targetThreadId"])?;
        }
        report["success"] = json!(ok);
        Some(report)
    }
}

// macOS/Linux/Windows share the same eligibility and refusal decisions.
#[cfg(test)]
mod tests {
    use super::pagination::preview_page;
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
