mod choice;
use super::*;
use crate::local::LockMode;
use macaron_core::storage::local::Platform;

type Versions = BTreeMap<[u8; 32], Vec<Value>>;
#[derive(Default)]
struct Candidates {
    projects: BTreeMap<String, BTreeMap<String, Versions>>,
    incomplete: bool,
    locations: Vec<Value>,
    skipped: Vec<Value>,
}

type Pin = (VersionRef, Snapshot);
fn selected(
    store: &Local,
    policy: &Policy,
    id: Uuid,
    mut c: Catalog,
    index: usize,
    fixed: bool,
) -> Option<(Pin, Option<Pin>)> {
    let scope = Scope {
        dataset: policy.dataset(),
        device: id,
        sync_id: &c.sync_id.clone(),
        native_project: &c.native_project.clone(),
        threads: &[],
    };
    let (chosen, s) = restore::representation(store, &scope, &mut c, index, !fixed)?;
    let pin = (c.versions[chosen].clone(), s);
    if chosen == index {
        return Some((pin, None));
    }
    // Keep the tip for members whose adjacent original cannot be reopened.
    let (_, tip) = restore::representation(store, &scope, &mut c, index, false)?;
    Some(((c.versions[index].clone(), tip), Some(pin)))
}

impl Candidates {
    fn add(
        &mut self,
        store: &Local,
        (pin, prior): (&Pin, Option<Pin>),
        current: &dyn Fn() -> bool,
    ) -> Option<()> {
        let s = &pin.1;
        if s.project.archived == Some(true) {
            return Some(());
        }
        let project = self.projects.entry(s.sync_id.clone()).or_default();
        let location =
            json!({"projectId":s.sync_id,"source":s.origin.id(),"snapshotId":s.snapshot});

        self.incomplete |= s.skipped != 0;
        if s.members().is_empty() {
            self.locations.push(location);
            return Some(());
        }
        let threads = s
            .members()
            .iter()
            .map(|m| m.thread.as_str())
            .collect::<Vec<_>>();
        if threads.iter().any(|t| !clean(t)) {
            return None;
        }
        let scope = Scope {
            dataset: &s.dataset,
            device: s.origin.id(),
            sync_id: &s.sync_id,
            native_project: &s.native_project,
            threads: &threads,
        };
        let mut proven = BTreeSet::new();
        // Prefer a matching original only for members that actually reopen.
        for candidate in prior.iter().chain([pin]) {
            let preferred = candidate.0 != pin.0;
            let mut place = location.clone();
            place["snapshotId"] = json!(candidate.0.snapshot);
            let mut used = false;
            published::Published::new(store, Scope { ..scope }, &threads, current)
                .restricted(std::slice::from_ref(candidate))
                .restore_members(|thread, proof| {
                    if proven.contains(thread) || preferred && proof.is_err() {
                        return;
                    }
                    used = true;
                    match proof {
                        Ok(key) => {
                            proven.insert(thread.to_owned());
                            project
                                .entry(thread.into())
                                .or_default()
                                .entry(key)
                                .or_default()
                                .push(place.clone())
                        }
                        Err(reason) => {
                            self.incomplete = true;
                            self.skipped
                                .push(json!({"threadId":thread,"location":place,"reason":reason}));
                        }
                    }
                })?;
            if used || !preferred && proven.is_empty() {
                self.locations.push(place)
            }
        }
        Some(())
    }

    fn report(self) -> Value {
        let mut projects = vec![];
        for (id, threads) in self.projects {
            let mut rows = vec![];
            for (thread, versions) in threads {
                let mut versions = versions.into_values().collect::<Vec<_>>();
                versions.sort_by_key(|v| v[0].to_string());
                let versions = versions
                    .into_iter()
                    .map(|locations| json!({"locations":locations}))
                    .collect::<Vec<_>>();
                rows.push(json!({"threadId":thread,"choiceRequired":versions.len()>1,"versions":versions}));
            }
            projects.push(json!({"projectId":id,"threads":rows}));
        }
        json!({"success":!self.incomplete,"data":{"preview":true,"complete":!self.incomplete,"projects":projects,"skipped":self.skipped,"snapshots":self.locations}})
    }
}

// Caller holds the configuration lock through delivery. No consent or plan is saved.
pub fn preview(
    platform: Platform,
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    snapshot: Option<&str>,
) -> Option<Value> {
    let policy = Policy::load(platform, dir)?;
    let root = policy.root()?;
    if (platform.files.overlap)(root, source)
        || (platform.files.overlap)(dir, source)
        || snapshot.is_some() && from.is_some()
    {
        return None;
    }
    let _guard = (platform.files.try_directory_lock)(root, LockMode::Shared)?;
    let store = platform.repository(root, dir)?;
    let (key, bytes) = crate::local::checks::metadata(policy.dataset().parse().ok()?);
    let repo = store.read_ref("repository").ok()?;
    if repo.version != 1 || repo.object != key || store.get(&key).ok()? != bytes {
        return None;
    }
    let ids = if let Some(s) = snapshot {
        Uuid::parse_str(s).ok()?;
        // A marker only locates a device. Verify its catalog prefix below.
        match store.get(&publication::marker(s)) {
            Ok(raw) => {
                let hint: Value = decode(&raw).ok()?;
                let id = hint["version"]["device"].as_str()?.parse().ok()?;
                if !policy.access().allows(id) {
                    return None;
                }
                Devices::from([id])
            }
            Err(Storage::Missing) => {
                let mut allowed = policy.state.authorized().clone();
                allowed.insert(policy.device());
                allowed
            }
            _ => return None,
        }
    } else {
        resolve(&policy, &store, from, true)?
    };
    let mut plan = Candidates::default();
    let mut heads = vec![];
    let mut matched = None;
    for id in ids {
        let name = reference(policy.dataset(), id);
        let head = match store.read_ref(&name) {
            Ok(h) => h,
            Err(Storage::Missing)
                if snapshot.is_some() || (id == policy.device() && from.is_none()) =>
            {
                continue
            }
            _ => return None,
        };
        let d = directory::preview(&store, policy.dataset(), id, &head).ok()?;
        let batch = snapshot.and_then(|s| d.batches.iter().find(|b| b.id == s));
        let current = || store.read_ref(&name).ok().as_ref() == Some(&head);
        for c in d.projects {
            if !clean(&c.sync_id) {
                return None;
            }
            if projects.is_some_and(|p| !p.contains(&c.sync_id.as_str())) {
                continue;
            }
            let index = if let Some(s) = snapshot {
                let Some(i) = c.versions.iter().position(|v| {
                    batch.map_or(v.snapshot == s, |b| {
                        b.covered.get(&c.sync_id) == Some(&v.snapshot)
                    })
                }) else {
                    continue;
                };
                plan.incomplete |= batch.is_some_and(|b| b.partial);
                if matched.replace(id).is_some_and(|old| old != id) {
                    return None;
                }
                i
            } else {
                c.versions.len().checked_sub(1)?
            };
            let pin = selected(&store, &policy, id, c, index, snapshot.is_some())?;
            plan.add(&store, (&pin.0, pin.1), &current)?;
        }
        heads.push((name, head));
    }
    if snapshot.is_some() && matched.is_none()
        || !policy.current(platform, dir)
        || heads
            .iter()
            .any(|(name, h)| store.read_ref(name).ok().as_ref() != Some(h))
    {
        return None;
    }
    Some(plan.report())
}

// A representative is usable only when every participating copy proves the
// same complete set of members. Keep all heads, including non-representatives.
#[derive(Clone)]
pub(crate) struct Group {
    pub(super) planning: bool,
    pub(crate) parts: Vec<Self>,
    pub(crate) paused: Vec<String>,
    pub(crate) thread: Option<String>,
    pub(crate) choice: Option<choice::Choice>,
    policy: Policy,
    ids: Devices,
    project: Option<String>,
    pub(crate) version: VersionRef,
    pub(crate) pin: Value,
}

impl Group {
    pub(crate) fn restore(
        platform: Platform,
        dir: &Path,
        project: &str,
    ) -> Option<std::result::Result<Option<Self>, Value>> {
        let policy = Policy::load(platform, dir)?;
        let store = platform.repository(policy.root()?, dir)?;
        let ids = resolve(&policy, &store, None, false)?;
        if ids.len() < 2 {
            return Some(Ok(None));
        }
        // Leave single-source Restore (including nonempty targets) intact.
        // Its own discovery must still resolve exactly one catalog.
        let mut matches = 0;
        for &id in &ids {
            let directory = branch(&store, &policy, id)?;
            if directory.projects.iter().any(|c| c.sync_id == project) {
                matches += 1;
            }
        }
        if matches < 2 {
            return Some(Ok(None));
        }
        Some(Self::observe(&store, &policy, &ids, Some(project))?.map(Some))
    }

    pub(crate) fn observe(
        store: &Local,
        policy: &Policy,
        ids: &Devices,
        project: Option<&str>,
    ) -> Option<std::result::Result<Self, Value>> {
        let mut plan = Candidates::default();
        let mut heads = vec![];
        let mut versions = vec![];
        let mut pins = vec![];
        let mut observed = vec![];
        for &id in ids {
            if !policy.access().participates(id) {
                return None;
            }
            let name = reference(policy.dataset(), id);
            let head = store.read_ref(&name).ok()?;
            let d = directory::preview(store, policy.dataset(), id, &head).ok()?;
            observed.push((
                id,
                head.version,
                ObjectRef::seal(&store.get(&head.object).ok()?),
            ));
            if !d.pending_moves.is_empty() {
                return None;
            }
            let c = if let Some(p) = project {
                let Some(c) = d.projects.iter().find(|c| c.sync_id == p) else {
                    // Still recheck devices proven to have no selected project.
                    heads.push((name, head));
                    continue;
                };
                c
            } else {
                let [c] = d.projects.as_slice() else {
                    return None;
                };
                c
            };
            let (v, s) = archived(store, policy, id, c)?;
            if s.skipped != 0
                || s.project.archived == Some(true)
                || s.members().is_empty()
                || s.members().iter().any(|m| m.info.archived == Some(true))
            {
                return None;
            }
            versions.push((v.clone(), c.versions.last()?.clone()));
            pins.push((v, s));
            plan.add(store, (pins.last()?, None), &|| {
                store.read_ref(&name).ok().as_ref() == Some(&head)
            })?;
            heads.push((name, head));
        }
        if heads
            .iter()
            .any(|(n, h)| store.read_ref(n).ok().as_ref() != Some(h))
        {
            return None;
        }
        let mut group = Self {
            choice: None,
            planning: false,
            parts: vec![],
            paused: vec![],
            thread: None,
            policy: policy.clone(),
            ids: ids.clone(),
            project: project.map(str::to_owned),
            version: versions.first()?.0.clone(),
            pin: json!([policy.version, observed, versions, pins.first()?.1.sync_id]),
        };
        let (sync, rows) = plan.projects.first_key_value()?;
        let complete = versions.len() >= 2
            && !plan.incomplete
            && plan.projects.len() == 1
            && !rows.is_empty()
            && rows
                .values()
                .all(|v| v.values().map(Vec::len).sum::<usize>() == versions.len());
        if complete && rows.values().all(|v| v.len() == 1) {
            return Some(Ok(group));
        }
        let mut parts = vec![];
        let mut paused = vec![];
        if complete {
            for (thread, variants) in rows {
                let mut part = group.clone();
                part.thread = Some(thread.clone());
                if variants.len() > 1 {
                    part.choice = choice::Choice::build(store, sync, thread, variants, &pins);
                    if part.choice.is_none() {
                        paused.push(thread.clone());
                        continue;
                    }
                }
                parts.push(part);
            }
        }
        let one = rows.len() == 1;
        let mut report = plan.report();
        report["success"] = json!(false);
        report["data"]["reason"] = json!("ambiguousSources");
        if parts.is_empty() {
            return Some(Err(report));
        }
        for part in &mut parts {
            if let Some(c) = &mut part.choice {
                c.report = report.clone();
                c.report["data"]["projects"][0]["threads"]
                    .as_array_mut()?
                    .retain(|r| r["threadId"] == c.thread);
            }
        }
        if one {
            return Some(Ok(parts.pop()?));
        }
        group.paused = paused;
        group.parts = parts;
        Some(Ok(group))
    }

    pub(super) fn matches_sources(&self, selected: &Devices) -> bool {
        self.ids == *selected
    }
    pub(crate) fn current(&self, platform: Platform, dir: &Path) -> Option<()> {
        let store = platform.repository(self.policy.root()?, dir)?;
        let now = Self::observe(&store, &self.policy, &self.ids, self.project.as_deref())?.ok()?;
        (now.pin == self.pin && self.policy.current(platform, dir)).then_some(())
    }
}
