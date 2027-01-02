mod choice;
use super::*;
use crate::local::LockMode;
pub(crate) use choice::Adoption;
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
// Selected content and the catalog tip can be adjacent publications.
type SourcePin = (Pin, VersionRef);
pub(in crate::sync) fn selected(
    store: &Local,
    policy: &Policy,
    id: Uuid,
    mut c: Catalog,
    index: usize,
    fixed: bool,
) -> Option<(Pin, Option<Pin>)> {
    let (chosen, s, mask) =
        restore::representation(store, (policy.dataset(), id), &mut c, index, !fixed)?;
    let pin = (c.versions[chosen].clone(), s);
    Some(match mask {
        Some(tip) => ((c.versions[index].clone(), tip), Some(pin)),
        None => (pin, None),
    })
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

    fn complete(&self, count: usize) -> Option<(&BTreeMap<String, Versions>, bool)> {
        let rows = self.projects.values().next()?;
        if count < 2 || self.incomplete || self.projects.len() != 1 || rows.is_empty() {
            return None;
        }
        let mut unanimous = true;
        for variants in rows.values() {
            (variants.values().map(Vec::len).sum::<usize>() == count).then_some(())?;
            unanimous &= variants.len() == 1;
        }
        Some((rows, unanimous))
    }
    fn recheck(
        &self,
        store: &dyn ObjectStore,
        pins: &[SourcePin],
        thread: Option<&str>,
    ) -> Option<()> {
        let (rows, unanimous) = self.complete(pins.len())?;
        match thread {
            Some(id) => choice::Choice::resolve(store, id, rows.get(id)?, pins, None),
            None => unanimous.then_some(()),
        }
    }
    fn row(thread: &str, versions: Versions) -> Value {
        let mut versions = versions.into_values().collect::<Vec<_>>();
        versions.sort_by_key(|v| v[0].to_string());
        let versions = versions
            .into_iter()
            .map(|locations| json!({"locations":locations}))
            .collect::<Vec<_>>();
        json!({"threadId":thread,"choiceRequired":versions.len()>1,"versions":versions})
    }
    fn report(self) -> Value {
        let mut projects = vec![];
        for (id, threads) in self.projects {
            let rows = threads
                .into_iter()
                .map(|(id, v)| Self::row(&id, v))
                .collect::<Vec<_>>();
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
    let own = policy.device();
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
                let mut allowed = policy.access().authorized().clone();
                allowed.insert(own);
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
            Err(Storage::Missing) if snapshot.is_some() || (id == own && from.is_none()) => {
                continue
            }
            _ => return None,
        };
        let d = directory::preview(&store, policy.dataset(), id, &head).ok()?;
        let current = || store.read_ref(&name).ok().as_ref() == Some(&head);
        for (c, index, partial) in d.select(snapshot) {
            if projects.is_some_and(|p| !p.contains(&c.sync_id.as_str())) {
                continue;
            }
            plan.incomplete |= partial;
            if snapshot.is_some() && matched.replace(id).is_some_and(|old| old != id) {
                return None;
            }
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
    pub(in crate::sync) planning: bool,
    pub(crate) parts: Vec<Self>,
    pub(crate) paused: Vec<String>,
    pub(crate) thread: Option<String>,
    pub(crate) choice: Option<choice::Choice>,
    policy: Policy,
    ids: Devices,
    project: String,
    require_all: bool,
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
        let ids = policy.access().participants(false);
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
        Some(Self::observe(&store, &policy, &ids, project, false)?.map(Some))
    }

    fn evidence(
        store: &Local,
        policy: &Policy,
        ids: &Devices,
        project: &str,
        require_all: bool,
    ) -> Option<(Candidates, Vec<SourcePin>, Value)> {
        let mut plan = Candidates::default();
        let mut heads = vec![];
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
            if !d.moves_settled() || (require_all && d.projects.len() != 1) {
                return None;
            }
            let Some(mut c) = d.projects.into_iter().find(|c| c.sync_id == project) else {
                if require_all {
                    return None;
                }
                heads.push((name, head));
                continue;
            };
            let (v, s) = archived(store, policy, id, &c)?;
            if !s.syncable_project()
                || s.members().is_empty()
                || s.members().iter().any(|m| m.info.archived == Some(true))
            {
                return None;
            }
            let pin = (v, s);
            plan.add(store, (&pin, None), &|| {
                store.read_ref(&name).ok().as_ref() == Some(&head)
            })?;
            pins.push((pin, c.versions.pop()?));
            heads.push((name, head));
        }
        if heads
            .iter()
            .any(|(n, h)| store.read_ref(n).ok().as_ref() != Some(h))
        {
            return None;
        }
        let versions = pins
            .iter()
            .map(|((v, _), tip)| (v, tip))
            .collect::<Vec<_>>();
        let pin = json!([policy.version, observed, versions, project]);
        Some((plan, pins, pin))
    }
    pub(crate) fn observe(
        store: &Local,
        policy: &Policy,
        ids: &Devices,
        project: &str,
        require_all: bool,
    ) -> Option<std::result::Result<Self, Value>> {
        let (mut plan, pins, pin) = Self::evidence(store, policy, ids, project, require_all)?;
        let ((version, _), _) = pins.first()?;
        let mut group = Self {
            choice: None,
            planning: false,
            parts: vec![],
            paused: vec![],
            thread: None,
            policy: policy.clone(),
            ids: ids.clone(),
            project: project.to_owned(),
            require_all,
            version: version.clone(),
            pin,
        };
        let mut parts = vec![];
        let mut paused = vec![];
        if let Some((rows, unanimous)) = plan.complete(pins.len()) {
            if unanimous {
                return Some(Ok(group));
            }
            for (thread, variants) in rows {
                let mut part = group.clone();
                part.thread = Some(thread.clone());
                if choice::Choice::resolve(store, thread, variants, &pins, Some(&mut part))
                    .is_some()
                {
                    parts.push(part);
                } else {
                    paused.push(thread.clone());
                }
            }
        }
        let ambiguous = |plan: Candidates| {
            let mut report = plan.report();
            report["success"] = json!(false);
            report["data"]["reason"] = json!("ambiguousSources");
            report
        };
        if parts.is_empty() {
            return Some(Err(ambiguous(plan)));
        }
        let mut rows = std::mem::take(plan.projects.first_entry()?.get_mut());
        let one = rows.len() == 1;
        if parts.iter().any(|p| p.choice.is_some()) {
            let template = ambiguous(plan);
            for part in &mut parts {
                if let Some(c) = &mut part.choice {
                    let thread = part.thread.as_deref()?;
                    c.report = template.clone();
                    c.report["data"]["projects"][0]["threads"] =
                        Value::Array(vec![Candidates::row(thread, rows.remove(thread)?)]);
                }
            }
        }
        if one {
            return Some(Ok(parts.pop()?));
        }
        group.paused = paused;
        group.parts = parts;
        Some(Ok(group))
    }

    pub(in crate::sync) fn matches_sources(&self, selected: &Devices) -> bool {
        self.ids == *selected
    }
    pub(crate) fn current(&self, platform: Platform, dir: &Path) -> Option<()> {
        let store = platform.repository(self.policy.root()?, dir)?;
        let (plan, pins, pin) = Self::evidence(
            &store,
            &self.policy,
            &self.ids,
            &self.project,
            self.require_all,
        )?;
        if pin != self.pin {
            return None;
        }
        plan.recheck(&store, &pins, self.thread.as_deref())?;
        self.policy.current(platform, dir).then_some(())
    }
}

#[test]
fn an_unrelated_same_version_cannot_cover_a_failed_reopen() {
    let store = crate::storage::Memory::default();
    let mut plan = Candidates::default();
    let rows = plan.projects.entry("p".into()).or_default();
    let mut pins = vec![];
    for n in [1u8, 2] {
        let device = Uuid::from_u128(n.into());
        let key = ObjectRef::seal(&[n]);
        let v = VersionRef {
            dataset: "d".into(),
            device: device.to_string(),
            snapshot: n.to_string(),
            manifest: key.clone(),
        };
        let location = json!({"source":device,"snapshotId":v.snapshot});
        for (thread, hash) in [("common", 0), ("conflict", n)] {
            rows.entry(thread.into())
                .or_default()
                .entry([hash; 32])
                .or_default()
                .push(location.clone());
        }
        let s:Snapshot=serde_json::from_value(json!({
            "dataset":"d","origin":{"deviceId":device,"deviceName":"test"},"sync_id":"p",
            "native_project":"native","snapshot":v.snapshot,"project":{"roots":["root"]},"skipped":0,
            "members":(["common","conflict"].map(|id|json!({"thread":id,"business":vec![n;32],"info":{},"receipt":key,"content":key,"masked":0})))
        })).unwrap();
        pins.push(((v.clone(), s), v));
    }
    // Simulate a complete first pass followed by unavailable original objects.
    assert!(plan.complete(2).is_some());
    assert!(plan.recheck(&store, &pins, Some("common")).is_some());
    for focus in [Some("conflict"), Some("missing"), None] {
        assert!(plan.recheck(&store, &pins, focus).is_none());
    }
    plan.projects.get_mut("p").unwrap().remove("conflict");
    assert!(plan.recheck(&store, &pins, None).is_some());
    plan.incomplete = true;
    assert!(plan.recheck(&store, &pins, Some("common")).is_none());
}
