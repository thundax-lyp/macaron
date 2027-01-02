use super::*;
use macaron_core::sync::coordination::{decide, Ownership};

fn moved(client: &impl Native, failed: &mut bool, id: &str, binding: &Value) -> Option<bool> {
    client
        .moved_from(id, binding["nativeProject"].as_str()?)
        .inspect_err(|_| *failed = true)
        .ok()?
}

impl Plan<'_> {
    fn by_name<T: Native>(
        &self,
        client: &T,
        source: &Path,
        all: &BTreeSet<String>,
        list: &[&str],
    ) -> Option<BTreeSet<String>> {
        let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut cursor = None;
        loop {
            let page = client
                .projects(source.to_str()?, 100, cursor.as_deref())
                .ok()?;
            for candidate in page.items {
                for (id, b) in &self.bindings {
                    if b["nativeProject"] == candidate.id {
                        names
                            .entry(candidate.name.clone())
                            .or_default()
                            .insert(id.clone());
                    }
                }
            }
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
        }
        for (&id, branch) in &self.branches {
            for c in &branch.projects {
                if self.bindings.contains_key(&c.sync_id) {
                    continue;
                }
                let snap = load(
                    self.store,
                    &Scope::project(c, self.policy.dataset(), id),
                    c.versions.last()?,
                )
                .ok()?;
                if let Some(name) = snap.project.name {
                    names.entry(name).or_default().insert(c.sync_id.clone());
                }
            }
        }
        list.iter()
            .map(|name| {
                if all.contains(*name) {
                    return Some(name.to_string());
                }
                let matches = names.get(*name)?;
                if matches.len() != 1 {
                    return None;
                }
                matches.first().cloned()
            })
            .collect()
    }

    // Read only the prior local ownership index outside a fixed selection.
    // Never collect live histories in unselected projects.
    fn owners(&mut self) {
        if let Some(d) = self.branches.get_mut(&self.policy.device()) {
            self.ownership =
                Ownership::from_directory(std::mem::take(&mut d.owners), d.unknown_owner);
        }
    }
    fn project<T: Native>(
        &mut self,
        platform: Platform,
        sync: &str,
        client: &T,
        dir: &Path,
        source: &Path,
    ) -> Option<()> {
        let own = self.policy.device();
        let mut versions: BTreeMap<String, Vec<Seen>> = BTreeMap::new();
        let binding = self.bindings.get(sync);
        let bound = binding.is_some();

        let relation = if let Some(b) = binding.filter(|_| sync != directory::DEFAULT) {
            let Some(r) = crate::sync::relationship::read(
                platform,
                dir,
                source,
                self.policy,
                b,
                self.selected,
            ) else {
                self.initialization
                    .insert(sync.into(), "INIT_STATE_INVALID");
                self.failures
                    .push(json!({"projectId":sync,"action":"pause","reason":"INIT_STATE_INVALID"}));
                return Some(());
            };
            Some(r)
        } else {
            None
        };
        let mut paused = self
            .failures
            .iter()
            .any(|r| r["reason"] == "sourceUnavailable");
        let mut prior_info = None;
        for (&id, d) in &self.branches {
            let target = relation
                .as_ref()
                .map_or(sync, |r| r.preview_project(id, sync));
            let Some(c) = d.project(target) else {
                continue;
            };
            let source = archived(self.store, self.policy, id, c);
            let Some((snapshot, entries)) = source
                .as_ref()
                .and_then(|(_, s)| Some((s, index(self.store, s)?)))
            else {
                self.failures.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"observationFailed"}));
                paused = true;
                continue;
            };
            if !snapshot.syncable_project() || id != own && d.pending_move_for(target) {
                self.actions.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"incompleteOrArchived"}));
                paused = true;
                continue;
            }
            for (member, content) in entries {
                versions
                    .entry(member.thread.clone())
                    .or_default()
                    .push(Seen {
                        id: snapshot.origin.id(),
                        snapshot: snapshot.snapshot.clone(),
                        content,
                    });
            }
            if id == own {
                prior_info = Some(source?.1.project);
            }
        }
        let dependencies = self.dependencies.as_ref()?;
        if paused {
            return Some(());
        }
        let mut mapped = BTreeSet::new();
        let (local, blocked) = if let Some(b) = binding {
            let mut p = live(platform, client, dir, source, self.policy, b)?;
            let blocked = attachments(client, &p)?;
            // Unreadable manifests are reported by the selected project itself.
            if let Some(r) = relation.as_ref().filter(|_| !self.diff).filter(|r| {
                r.missing()
                    .all(|id| self.branches.get(id).is_some_and(|d| !d.unknown_owner))
            }) {
                let status = if r.ready() {
                    "ready"
                } else if crate::sync::relationship::inspect(
                    r,
                    self.store,
                    self.policy,
                    &self.branches,
                    (b, &p),
                    client,
                    &mut Default::default(),
                )?
                .is_some()
                {
                    "INIT_REQUIRED"
                } else {
                    "automatic"
                };
                self.initialization.insert(sync.into(), status);
            }
            mapped = self.projected(
                dir,
                source,
                (sync, relation.as_ref()),
                client,
                &mut p,
                &mut versions,
            )?;
            let rows = observed(&p)?;

            if let Some(old) = prior_info {
                let current = ProjectInfo {
                    name: field(&p.metadata, "name").ok()?,
                    title: field(&p.metadata, "title").ok()?,
                    archived: old.archived,
                    roots: None,
                };
                if !rows.is_empty() && old.business() != current.business() {
                    self.actions.push(json!({"projectId":sync,"action":"publish","reason":"projectMetadataChanged"}));
                }
            }
            (rows, blocked)
        } else {
            (BTreeMap::new(), BTreeSet::new())
        };
        let pending = if let Some(d) = self.branches.get(&own) {
            let key = crate::setup::comparison_key(
                platform,
                dir,
                (platform.files.effective_uid)(),
                false,
                &self.policy.scope["setup"],
            )?;
            Some((&d.pending_moves, key))
        } else {
            None
        };
        for id in local.keys() {
            self.ownership.observe(
                id,
                sync,
                mapped.contains(id),
                pending
                    .as_ref()
                    .and_then(|(moves, key)| moves.get(&formal::move_key(key, id))),
            );
            versions.entry(id.clone()).or_default();
        }
        if versions.is_empty() {
            let (action, reason) = if bound {
                ("none", "empty")
            } else {
                ("pause", "mappingRequired")
            };
            self.actions
                .push(json!({"projectId":sync,"action":action,"reason":reason}));
        }
        for (thread, seen) in versions {
            let Some(dependent) = dependencies.check(self.policy.dataset(), &thread) else {
                self.failures
                    .push(json!({"projectId":sync,"action":"pause","reason":"observationFailed"}));
                continue;
            };
            let ownership = self.ownership.decision(
                &thread,
                sync,
                local.contains_key(&thread),
                bound,
                (dependent && !mapped.contains(&thread)) || blocked.contains(&thread),
                || moved(client, &mut self.ownership_failed, &thread, binding?),
            );
            let (action, reason) = decision(
                ownership.unwrap_or_else(|| decide(own, local.get(&thread), &seen, bound)),
            );
            let sources: Vec<_> = seen.iter().map(|v| v.id).filter(|id| *id != own).collect();
            let mut row = json!({"projectId":sync,"threadId":thread,"sources":sources,"action":action,"reason":reason});
            if self.diff {
                row["localObserved"] = json!(local.contains_key(&thread));
                row["versions"] = json!(seen
                    .iter()
                    .map(|v| json!({"device":v.id,"snapshotId":v.snapshot}))
                    .collect::<Vec<_>>());
            }
            self.actions.push(row);
        }
        Some(())
    }
}

/// Pure preview. Both entry points pin the configuration through output.
/// No receipt or identifier returned here can authorize a future write.
pub fn preview<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    observe(platform, dir, source, projects, from, None, connect)
}
pub fn diff<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    project: &str,
    from: Option<&[&str]>,
    (limit, cursor): (usize, Option<&str>),
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    if !(1..=100).contains(&limit) {
        return None;
    }
    observe(
        platform,
        dir,
        source,
        Some(&[project]),
        from,
        Some((limit, cursor)),
        connect,
    )
}
fn observe<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    page: Option<(usize, Option<&str>)>,
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    let (policy, scopes) = Policy::with_projects(platform, dir)?;
    let root = policy.checked_sync_root(platform, dir, source)?;
    let _guard = (platform.files.try_directory_lock)(root, crate::local::LockMode::Shared)?;
    let store = platform.repository(root, dir)?;
    // Discovery only populates pending candidates. Check every selected UUID independently.
    let known = policy.discovered(&store);
    let selected = resolve(&policy, &store, from, false)?;
    let mut plan = Plan {
        platform,
        store: &store,
        policy: &policy,
        branches: BTreeMap::new(),
        dependencies: restore::dependencies::Index::load(platform, dir),
        ownership: Ownership::default(),
        ownership_failed: false,
        bindings: scopes.projects,
        selected: &selected,
        diff: page.is_some(),
        initialization: BTreeMap::new(),
        actions: vec![],
        failures: vec![],
    };
    let mut all: BTreeSet<_> = plan.bindings.keys().cloned().collect();

    let own = policy.device();
    for id in selected.iter().copied().chain([own]) {
        let directory = match store.read_ref(&reference(policy.dataset(), id)) {
            Ok(head) => directory::preview(&store, policy.dataset(), id, &head).ok(),
            Err(Storage::Missing) if id == own => continue,
            Err(_) => None,
        };
        if let Some(d) = directory {
            all.extend(d.projects.iter().map(|c| c.sync_id.clone()));
            plan.branches.insert(id, d);
        } else {
            plan.failures
                .push(json!({"device":id,"reason":"sourceUnavailable","action":"pause"}))
        }
    }
    if let Some(saved) = plan.branches.get(&own).and_then(|d| d.source_tag) {
        if !policy.source_matches(platform, dir, source, saved)? {
            plan.failures
                .insert(0, json!({"action":"pause","reason":"sourceMismatch"}));
            let mut report = json!({"success":false,"data":{"preview":true,"published":false,"changed":0,"skipped":plan.failures.len(),"requiresRecheck":true,"complete":false,"enumeration":"unknown","actions":plan.failures}});
            if let Some((limit, cursor)) = page {
                diff_page(&mut report["data"], limit, cursor)?;
            }
            return Some(report);
        }
    }
    let client = connect()?;
    let ids = match projects {
        None => all,
        Some(list) if !list.is_empty() && list.iter().all(|s| all.contains(*s)) => {
            list.iter().map(|s| s.to_string()).collect()
        }
        Some(list) if !list.is_empty() => match plan.by_name(&client, source, &all, list) {
            Some(ids) => ids,
            None if !plan.failures.is_empty() => list
                .iter()
                .filter(|s| all.contains(**s))
                .map(|s| s.to_string())
                .collect(),
            None => return None,
        },
        _ => return None,
    };
    if page.is_some() && ids.len() != 1 {
        return None;
    }
    if let (Some([a, b]), Some(&peer)) = (projects, selected.first()) {
        if a != b
            && selected.len() == 1
            && plan.failures.is_empty()
            && ids.iter().all(|id| plan.bindings.contains_key(id))
        {
            let ctx = crate::sync::execution::ownership::Context {
                platform,
                dir,
                host: source,
                policy: &policy,
                store: &store,
                peer,
            };
            if let Some(action) = ctx.preview([a, b], &client) {
                policy.check_projects(platform, dir, &plan.bindings)?;
                let mut data = json!({"complete":false,"enumeration":"unknown","preview":true,"published":false,"requiresRecheck":true,"dataset":policy.dataset(),"device":own,"projects":ids,"threads":1,"changed":0,"unchanged":0,"skipped":1,"actions":[action],"initialization":{(*a):"ready",(*b):"ready"}});
                describe_sources(&mut data, &policy, &selected, known.as_ref());
                return Some(json!({"success":true,"data":data}));
            }
        }
    }
    plan.owners();
    for id in &ids {
        if plan.project(platform, id, &client, dir, source).is_none() {
            plan.failures
                .push(json!({"projectId":id,"action":"pause","reason":"observationFailed"}));
        }
    }
    let mut decisions = plan.ownership.resolve(&ids, |thread, id| {
        moved(
            &client,
            &mut plan.ownership_failed,
            thread,
            plan.bindings.get(id)?,
        )
    });
    policy.check_projects(platform, dir, &plan.bindings)?;
    plan.actions.retain_mut(|row| {
        let Some(thread) = row["threadId"].as_str() else {
            return true;
        };
        let Some((target, d)) = decisions.get(thread) else {
            return true;
        };
        if let Some(project) = target {
            if row["projectId"] != *project {
                return false;
            }
        } else if !plan.diff {
            return false;
        }
        let (action, reason) = decision(*d);
        // Diff selects one project and versions is keyed by thread. Keep its evidence in place.
        if plan.diff {
            decisions.remove(thread);
        }
        row["action"] = json!(action);
        row["reason"] = json!(reason);
        true
    });
    for (thread, (target, d)) in decisions {
        if target.is_none() {
            let (action, reason) = decision(d);
            plan.actions
                .push(json!({"threadId":thread,"action":action,"reason":reason}));
        }
    }
    let ok = !plan.ownership_failed && plan.failures.is_empty();
    plan.actions.extend(plan.failures);
    let count = |kind: &str| plan.actions.iter().filter(|a| a["action"] == kind).count();
    let mut report = json!({"success":ok,"data":{
        "complete":false,"enumeration":"unknown","preview":true,"published":false,
        "requiresRecheck":true,"dataset":policy.dataset(),"device":own,
        "projects":ids,
        "threads":plan.actions.iter().filter(|a|a.get("threadId").is_some()).count(),
        "changed":count("publish")+count("restore"),"unchanged":count("unchanged"),
        "skipped":count("pause"),"actions":plan.actions
    }});
    if page.is_none() {
        if plan
            .initialization
            .values()
            .any(|s| *s == "INIT_STATE_INVALID")
        {
            report["data"]["code"] = json!("INIT_STATE_INVALID");
            report["error"] = json!("初始化记录损坏或不可读，请核实本机状态。");
        } else if plan.initialization.values().any(|s| *s == "INIT_REQUIRED") {
            report["data"]["code"] = json!("INIT_REQUIRED");
            report["data"]["next"] = json!("init");
        }
        report["data"]["initialization"] = json!(plan.initialization);
    }
    describe_sources(&mut report["data"], &policy, &selected, known.as_ref());
    if let Some((limit, cursor)) = page {
        diff_page(&mut report["data"], limit, cursor)?;
    }
    Some(report)
}
fn diff_page(data: &mut Value, limit: usize, cursor: Option<&str>) -> Option<()> {
    let stamp = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(limit, &*data)).ok()?)
    );
    let project = data["projects"][0].clone();
    let mut items = vec![];
    let mut notices = vec![];
    for mut row in data["actions"].take().as_array()?.iter().cloned() {
        if row.get("threadId").is_none() {
            notices.push(row);
            continue;
        }
        row["projectId"] = project.clone();
        row["direction"] = match row["action"].as_str()? {
            "publish" => "outgoing",
            "restore" => "incoming",
            "unchanged" => "none",
            _ => "blocked",
        }
        .into();
        row["change"] = match row["reason"].as_str()? {
            "localOnly" | "remoteOnly" => "added",
            "localChanged" => "modified",
            "sameObservedHistory" => "unchanged",
            "dependencyReview" => "unknown",
            _ if row["localObserved"] == false
                && row["versions"]
                    .as_array()?
                    .iter()
                    .any(|v| v["device"] == data["device"]) =>
            {
                "missing"
            }
            "moveNeedsBoth" | "moveReview" => "moved",
            "divergentSources" => "conflict",
            _ => "unknown",
        }
        .into();
        items.push(row);
    }
    let total = items.len();
    if let Some(token) = cursor {
        let (hash, n) = token.split_once('.')?;
        let offset = n.parse::<usize>().ok()?;
        if hash != stamp || offset == 0 || offset >= items.len() || !offset.is_multiple_of(limit) {
            return None;
        }
        items.drain(..offset);
    }
    data["nextCursor"] = if items.len() > limit {
        let next = total - items.len() + limit;
        items.truncate(limit);
        json!(format!("{stamp}.{next}"))
    } else {
        Value::Null
    };
    data["items"] = json!(items);
    data["notices"] = json!(notices);
    data.as_object_mut()?.remove("actions");
    Some(())
}
