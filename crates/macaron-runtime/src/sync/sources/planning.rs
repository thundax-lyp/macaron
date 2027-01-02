use super::*;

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
                    &crate::repository::Scope::project(c, self.policy.dataset(), id),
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
            self.prior = std::mem::take(&mut d.owners);
            self.unknown_owner = d.unknown_owner;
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
        let mut versions: BTreeMap<String, Vec<Seen>> = BTreeMap::new();
        let binding = self.bindings.get(sync);
        let bound = binding.is_some();
        let mut paused = self
            .failures
            .iter()
            .any(|r| r["reason"] == "sourceUnavailable");
        let mut prior_info = None;
        for (&id, d) in &self.branches {
            let Some(c) = d.projects.iter().find(|c| c.sync_id == sync) else {
                continue;
            };
            let checked = archived(self.store, self.policy, id, c).and_then(|(_, snapshot)| {
                let entries = index(self.store, &snapshot)?;
                let partial = snapshot.skipped != 0 || snapshot.project.archived == Some(true);
                if id == self.policy.device() {
                    prior_info = Some(snapshot.project);
                }
                Some((partial, entries))
            });
            let Some((partial, entries)) = checked else {
                self.failures.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"observationFailed"}));
                paused = true;
                continue;
            };
            if partial
                || id != self.policy.device()
                    && d.pending_moves.values().any(|old| old.contains(sync))
            {
                self.actions.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"incompleteOrArchived"}));
                paused = true;
                continue;
            }
            for (thread, seen) in entries {
                versions.entry(thread).or_default().push(seen);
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
            mapped = self.projected(dir, source, sync, client, &mut p, &mut versions)?;
            let rows = observed(&p)?;
            for thread in rows.keys().filter(|id| !mapped.contains(*id)) {
                self.observed_owners
                    .entry(thread.clone())
                    .and_modify(|owner| *owner = None)
                    .or_insert_with(|| Some(sync.into()));
            }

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
        if let Some(d) = self.branches.get(&self.policy.device()) {
            let key = crate::setup::comparison_key(
                platform,
                dir,
                (platform.files.effective_uid)(),
                false,
                &self.policy.scope["setup"],
            )?;
            for thread in local.keys() {
                let pending = d.pending_moves.get(&formal::move_key(&key, thread));
                if self.prior.get(thread).is_some_and(|old| old != sync)
                    || pending.is_some_and(|old| old.iter().any(|p| p != sync))
                {
                    self.moves.insert(thread.clone(), sync.into());
                }
            }
        }
        for id in local.keys() {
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
            let (action, reason) =
                if (dependent && !mapped.contains(&thread)) || blocked.contains(&thread) {
                    ("pause", "dependencyReview")
                } else if bound
                    && !local.contains_key(&thread)
                    && self.prior.get(&thread).is_some_and(|p| p == sync)
                {
                    let native = binding?["nativeProject"].as_str()?;
                    (
                        "pause",
                        match client.moved_from(&thread, native) {
                            Ok(Some(true)) => "moveNeedsBoth",
                            Err(_) => {
                                self.ownership_failed = true;
                                "ownershipUnknown"
                            }
                            _ => "ownershipUnknown",
                        },
                    )
                } else if self.unknown_owner
                    && local.contains_key(&thread)
                    && !self.prior.contains_key(&thread)
                {
                    ("pause", "ownershipUnknown")
                } else {
                    decision(self.policy.device(), local.get(&thread), &seen, bound)
                };
            let sources: Vec<_> = seen
                .iter()
                .map(|v| v.id)
                .filter(|id| *id != self.policy.device())
                .collect();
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
    let policy = Policy::load(platform, dir)?;
    if (platform.files.overlap)(policy.root()?, source) || (platform.files.overlap)(dir, source) {
        return None;
    }
    let _guard =
        (platform.files.try_directory_lock)(policy.root()?, crate::local::LockMode::Shared)?;
    let store = platform.repository(policy.root()?, dir)?;
    // Discovery only populates pending candidates. Check every selected UUID independently.
    let known = policy.discovered(&store);
    let selected = resolve(&policy, &store, from, false)?;
    let mut plan = Plan {
        platform,
        store: &store,
        policy: &policy,
        branches: BTreeMap::new(),
        dependencies: restore::dependencies::Index::load(platform, dir),
        unknown_owner: false,
        ownership_failed: false,
        prior: BTreeMap::new(),
        moves: BTreeMap::new(),
        observed_owners: BTreeMap::new(),
        bindings: BTreeMap::new(),
        diff: page.is_some(),
        actions: vec![],
        failures: vec![],
    };
    let settings = Settings::open(platform, &dir.join("identity"), policy.dataset(), &[])
        .ok()?
        .bindings();
    for b in &settings {
        plan.bindings
            .insert(b["syncId"].as_str()?.into(), b.clone());
    }
    plan.bindings
        .insert(directory::DEFAULT.into(), policy.scope["project"].clone());
    let mut all: BTreeSet<_> = plan.bindings.keys().cloned().collect();

    for id in selected.iter().copied().chain([policy.device()]) {
        let directory = match store.read_ref(&reference(policy.dataset(), id)) {
            Ok(head) => directory::preview(&store, policy.dataset(), id, &head).ok(),
            Err(Storage::Missing) if id == policy.device() => continue,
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
    if let Some(saved) = plan
        .branches
        .get(&policy.device())
        .and_then(|d| d.source_tag)
    {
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
    plan.owners();
    for id in &ids {
        if plan.project(platform, id, &client, dir, source).is_none() {
            plan.failures
                .push(json!({"projectId":id,"action":"pause","reason":"observationFailed"}));
        }
    }
    // A move between two individually consistent captures can make a
    // first-time member appear twice. Never disclose a newly observed target.
    let mut unstable = BTreeSet::new();
    for (thread, owner) in &plan.observed_owners {
        let moved = match owner {
            None => true,
            Some(id) => {
                match client.moved_from(thread, plan.bindings.get(id)?["nativeProject"].as_str()?) {
                    Ok(result) => result != Some(false),
                    Err(_) => {
                        plan.ownership_failed = true;
                        true
                    }
                }
            }
        };
        if moved {
            unstable.insert(thread.clone());
        }
    }
    if !policy.current(platform, dir)
        || settings
            != Settings::open(platform, &dir.join("identity"), policy.dataset(), &[])
                .ok()?
                .bindings()
    {
        return None;
    }
    // One decision per moved logical thread. Do not expose unselected
    // project IDs, and never suggest independent remove/add operations.
    plan.actions.retain_mut(|row| {
        let Some(thread) = row["threadId"].as_str() else {
            return true;
        };
        if plan.diff && unstable.remove(thread) {
            row["action"] = json!("pause");
            row["reason"] = json!("ownershipUnknown");
            return true;
        }
        if unstable.contains(thread) {
            return false;
        }
        let Some(target) = plan.moves.get(thread) else {
            return true;
        };
        if row["projectId"] != *target {
            return false;
        }
        let both = plan.prior.get(thread).is_some_and(|old| ids.contains(old));
        row["action"] = json!("pause");
        row["reason"] = json!(if both { "moveReview" } else { "moveNeedsBoth" });
        true
    });
    for thread in unstable {
        plan.actions
            .push(json!({"threadId":thread,"action":"pause","reason":"ownershipUnknown"}));
    }
    let ok = !plan.ownership_failed && plan.failures.is_empty();
    plan.actions.extend(plan.failures);
    let count = |kind: &str| plan.actions.iter().filter(|a| a["action"] == kind).count();
    let mut report = json!({"success":ok,"data":{
        "complete":false,"enumeration":"unknown","preview":true,"published":false,
        "requiresRecheck":true,"dataset":policy.dataset(),"device":policy.device(),
        "projects":ids,
        "threads":plan.actions.iter().filter(|a|a.get("threadId").is_some()).count(),
        "changed":count("publish")+count("restore"),"unchanged":count("unchanged"),
        "skipped":count("pause"),"actions":plan.actions
    }});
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
