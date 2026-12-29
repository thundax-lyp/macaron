use super::*;
use crate::local::{try_directory_lock, LockMode};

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
    c.versions.truncate(index + 1);
    let latest = archived(store, policy, id, &c)?;
    let v = c.versions.pop()?;
    if !fixed && latest.publication == Some(Publication::Mask) && index > 0 {
        let Some(prior) = archived(store, policy, id, &c) else {
            return Some(((v, latest), None));
        };
        if pair_matches(&latest, &prior, Publication::Original)
            && prior
                .members
                .iter()
                .all(|m| m.original.is_some() && m.masked == 0)
        {
            return Some(((v, latest), Some((c.versions.pop()?, prior))));
        }
    }
    Some(((v, latest), None))
}

impl Candidates {
    fn add(
        &mut self,
        store: &Local,
        (pin, prior): (Pin, Option<Pin>),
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
        if s.members.is_empty() {
            self.locations.push(location);
            return Some(());
        }
        let threads = s
            .members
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
        for candidate in prior.iter().chain([&pin]) {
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
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    snapshot: Option<&str>,
) -> Option<Value> {
    let policy = Policy::load(dir)?;
    let root = policy.root()?;
    if crate::local::overlap(root, source)
        || crate::local::overlap(dir, source)
        || snapshot.is_some() && from.is_some()
    {
        return None;
    }
    let _guard = try_directory_lock(root, LockMode::Shared)?;
    let store = Local::repository(root, dir)?;
    let (key, bytes) = crate::local::checks::metadata(policy.dataset().parse().ok()?);
    let repo = store.read_ref("repository").ok()?;
    if repo.version != 1 || repo.object != key || store.get(&key).ok()? != bytes {
        return None;
    }
    let ids = if let Some(s) = snapshot {
        Uuid::parse_str(s).ok()?;
        // A marker only locates a device. Verify its catalog prefix below.
        match store.get(&restore::marker(s)) {
            Ok(raw) => {
                let hint: Value = decode(&raw).ok()?;
                let id = hint["version"]["device"].as_str()?.parse().ok()?;
                if !policy.allows(id) {
                    return None;
                }
                Devices::from([id])
            }
            Err(Storage::Missing) => {
                let mut allowed = policy.state.authorized.clone();
                allowed.insert(policy.own);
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
            Err(Storage::Missing) if snapshot.is_some() || (id == policy.own && from.is_none()) => {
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
            plan.add(&store, pin, &current)?;
        }
        heads.push((name, head));
    }
    if snapshot.is_some() && matched.is_none()
        || !policy.current(dir)
        || heads
            .iter()
            .any(|(name, h)| store.read_ref(name).ok().as_ref() != Some(h))
    {
        return None;
    }
    Some(plan.report())
}
