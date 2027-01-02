//! Only classify local handoff evidence. Restore owns history and version order.
use super::{
    succession::{self, series},
    *,
};
use macaron_core::storage::local::Platform;
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Default)]
struct Evidence {
    uncertain: bool,
    registered: HashSet<String>,
    found: HashSet<String>,
    slots: BTreeMap<usize, Value>,
    local: BTreeMap<usize, Value>,
    sides: BTreeMap<usize, Value>,
    received: BTreeMap<usize, Value>,
}

impl Evidence {
    fn registration(
        &mut self,
        platform: Platform,
        path: &Path,
        suffix: &str,
        local: bool,
    ) -> Option<()> {
        let value = (platform.files.read_setup)(path).ok()?;
        if local {
            let index = registration_slot(suffix)?;
            self.slots.insert(index, value);
        } else {
            (value == suffix).then_some(())?;
            self.registered.insert(suffix.to_owned());
        }
        Some(())
    }

    // Only a matching receipt may name a target. A conflicting UUID in
    // either sidecar cannot assign the fault to another live thread.
    fn target(
        &mut self,
        platform: Platform,
        path: &Path,
        key: &str,
        formal: bool,
        intent: &Value,
    ) -> Option<Option<String>> {
        let scope = path.with_extension("scope");
        let registered = intent["registered"] == true;
        if registered == (platform.files.absent)(&scope).ok()? {
            return None;
        }
        let a = if intent.is_array() {
            intent
        } else {
            &intent["association"]
        };
        if !formal && !registered && intent.get("association").is_none() {
            let snapshot = intent["version"].as_str()?;
            Uuid::parse_str(snapshot).ok()?;
            let receipt = succession::receipt(platform, path, intent, false, key, snapshot)?;
            return Some(Some(receipt[0].as_str()?.into()));
        }
        let [proof, _, _, _, thread] = a.as_array()?.as_slice() else {
            return None;
        };
        let proof: Completion = serde_json::from_value(proof.clone()).ok()?;
        let version = &proof.version;
        let thread = thread.as_str()?;
        if !succession::matches_scope(formal, key, version, thread) {
            return None;
        }
        if intent.get("side").is_some() {
            let slot = succession::side_slot(platform, path, formal, intent)?;
            if (platform.files.read_setup)(&scope).ok()? != json!([version, thread])
                || self.sides.insert(slot, intent.clone()).is_some()
            {
                return None;
            }
            self.found.insert(digest(intent.clone()));
            return Some(None);
        }
        if registered {
            if (platform.files.read_setup)(&scope).ok()? != json!([version, thread]) {
                return None;
            }
            let id = digest(intent.clone());
            self.found.insert(id.clone());
            let previous = if intent["received"].as_bool()? {
                self.received.insert(proof.generation, a.clone())
            } else {
                self.local.insert(proof.generation, json!(id))
            };
            if previous.is_some() {
                return None;
            }
        }
        Uuid::parse_str(&version.snapshot).ok()?;
        let target = if formal && intent.is_array() {
            let id = (platform.files.read_setup)(&path.with_extension("created")).ok()?;
            Uuid::parse_str(id.as_str()?).ok()?;
            if !(platform.files.absent)(&path.with_extension("handed")).ok()?
                || (platform.files.read_setup)(&path.with_extension("ready")).ok()?
                    != json!([intent, id])
            {
                return None;
            }
            id
        } else {
            if !formal && intent["version"] != version.snapshot {
                return None;
            }
            succession::receipt(platform, path, intent, formal, key, &version.snapshot)?[0].take()
        };
        (target != thread).then_some(Some(target.as_str()?.to_owned()))
    }
}

pub(crate) struct Index {
    groups: BTreeMap<String, Evidence>,
    targets: BTreeMap<String, String>,
    archive: Option<Local>,
}
impl Index {
    pub(crate) fn load(platform: Platform, dir: &Path) -> Option<Self> {
        let mut groups = BTreeMap::<String, Evidence>::new();
        let mut targets = BTreeMap::new();
        let mut records = BTreeSet::new();
        for entry in std::fs::read_dir(dir).ok()? {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?;
            if let Some(tail) = name
                .strip_prefix("confirmation-series-")
                .or_else(|| name.strip_prefix("confirmation-local-"))
            {
                let (base, suffix) = tail.split_once('-').unwrap_or((tail, ""));
                let g = groups.entry(base.into()).or_default();
                g.uncertain |= g
                    .registration(
                        platform,
                        &path,
                        suffix,
                        name.starts_with("confirmation-local-"),
                    )
                    .is_none();
            } else if name.starts_with("restore-") || name.starts_with("single-") {
                records.insert(path.with_extension(""));
            }
        }
        for path in records {
            let (kind, key) = path.file_name()?.to_str()?.split_once('-')?;
            let formal = kind == "restore";
            let intent = (platform.files.read_setup)(&path).unwrap_or(Value::Null);
            let a = if intent.is_array() {
                &intent
            } else {
                &intent["association"]
            };
            let identify = |(v, t): (VersionRef, String)| {
                succession::matches_scope(formal, key, &v, &t).then(|| series(&v.dataset, &t))
            };
            let base = serde_json::from_value(json!([a[0]["version"], a[4]]))
                .ok()
                .and_then(identify)
                .or_else(|| {
                    serde_json::from_value(
                        (platform.files.read_setup)(&path.with_extension("scope")).ok()?,
                    )
                    .ok()
                    .and_then(identify)
                })
                .or_else(|| {
                    (!formal && intent.get("association").is_none() && key.len() == 64)
                        .then(|| key.to_owned())
                })?;
            let evidence = groups.entry(base.clone()).or_default();
            if let Some(target) = evidence.target(platform, &path, key, formal, &intent) {
                let Some(id) = target else { continue };
                if let Some(other) = targets.insert(id, base) {
                    evidence.uncertain = true;
                    groups.entry(other).or_default().uncertain = true;
                }
            } else {
                evidence.uncertain = true;
            }
        }
        for g in groups.values_mut() {
            g.uncertain |= succession::check_registration(
                std::mem::take(&mut g.registered),
                std::mem::take(&mut g.found),
                std::mem::take(&mut g.slots),
                std::mem::take(&mut g.local),
            )
            .is_none();
        }
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let root = crate::setup::state_path(dir, &config, "received")?;
        let archive = if (platform.files.absent)(&root).ok()? {
            None
        } else {
            Some(succession::archive(platform, dir, false)?)
        };
        Some(Self {
            groups,
            targets,
            archive,
        })
    }
    pub(super) fn unique_target(&self, dataset: &str, thread: &str, target: &str) -> Option<()> {
        let key = series(dataset, thread);
        (self.check(dataset, thread)?
            && self.targets.get(target) == Some(&key)
            && self.targets.values().filter(|v| **v == key).count() == 1
            && self.groups.get(&key)?.sides.is_empty())
        .then_some(())
    }
    // Some(false) means no evidence, Some(true) means linked. None is an
    // unresolved dependency. Never open source replicas or compare turns.
    pub(crate) fn check(&self, dataset: &str, thread: &str) -> Option<bool> {
        let base = series(dataset, thread);
        let mut linked = false;
        for key in std::iter::once(&base).chain(self.targets.get(thread)) {
            let slot = |i: usize| succession::received_key(key, i);
            let mut count = 0;
            if let Some(g) = self.groups.get(key) {
                if g.uncertain {
                    return None;
                }
                linked = true;
                for a in g.received.values() {
                    succession::received_header(self.archive.as_ref()?, &slot(count), a)?;
                    count += 1;
                }
                for (&i, saved) in &g.sides {
                    (i == count).then_some(())?;
                    succession::check_side(self.archive.as_ref()?, &slot(i), saved)?;
                    count += 1;
                }
            }
            if let Some(store) = &self.archive {
                if !matches!(store.get(&slot(count)), Err(Storage::Missing)) {
                    return None;
                }
            }
        }
        Some(linked)
    }
}

impl Index {
    // Only a registered fork of this selected source and mapped project may
    // replace the native handoff decision. A newer unverified tip still pauses.
    pub(crate) fn sides(
        &self,
        platform: Platform,
        dir: &Path,
        host: &Path,
        binding: &Value,
        (tip, project): (&VersionRef, &Snapshot),
    ) -> Option<Vec<Side>> {
        let mut sides = Vec::new();
        for member in project.members() {
            let thread = &member.thread;
            let Some(group) = self.groups.get(&series(&tip.dataset, thread)) else {
                continue;
            };
            if group.sides.is_empty() {
                continue;
            }
            self.check(&tip.dataset, thread)?;
            let mut matched = false;
            for saved in group.sides.values() {
                let a = &saved["association"];
                let proof: Completion = serde_json::from_value(a[0].clone()).ok()?;
                let version = &proof.version;
                if !tip.same_branch(version)
                    || proof.sync != project.sync_id
                    || proof.native != project.native_project
                    || a[1] != *binding
                    || a[2] != json!((platform.files.fingerprint)(host).ok()?)
                {
                    return None;
                }
                let replica = Replica {
                    connection: None,
                    root: Path::new(saved["replica"].as_str()?),
                    snapshot: &version.snapshot,
                    thread,
                };
                let path = replica.read_key(platform, dir)?;
                if (platform.files.absent)(&path).ok()? {
                    continue;
                }
                let grant = (platform.files.read_setup)(&path).ok()?;
                if grant["selection"] != saved["selection"]
                    || grant["binding"] != *binding
                    || grant["root"] != saved["selection"][0]
                    || json!(replica::current_grant(platform, dir, &grant)?) != a[0]
                {
                    return None;
                }
                let (_, verified) = succession::verified_side(platform, dir, a)?;
                if version == tip {
                    if &verified.member != member || verified.project != project.project {
                        return None;
                    }
                    matched = true;
                }
                sides.push(Side {
                    main: saved["side"]["main"].as_str()?.into(),
                    logical: saved["side"]["logical"].as_str()?.into(),
                    version: proof.version,
                    project: verified.project,
                    member: verified.member,
                });
            }
            if !matched {
                return None;
            }
        }
        Some(sides)
    }
}

pub(crate) fn side_risks(
    platform: Platform,
    dir: &Path,
    sides: &[Side],
) -> Option<Vec<risk::Summary>> {
    let archive = succession::archive(platform, dir, false)?;
    sides
        .iter()
        .map(|s| {
            let (copy, _) = verification::original(&archive, &s.version.snapshot, &s.member)?;
            if !copy.degraded().is_empty() {
                return None;
            }
            let records = copy.native_candidate().ok()?;
            s.member.info.groups(records, |_, _, _| Some(()))?;
            let report = risk::Summary::archived(&serde_json::to_value(s).ok()?, records);
            report
                .unchecked
                .keys()
                .all(|g| *g == risk::Gap::NonText)
                .then_some(report)
        })
        .collect()
}

pub(crate) fn stage_sides(
    platform: Platform,
    dir: &Path,
    store: &mut Local,
    sides: &[Side],
) -> Option<()> {
    let archive = succession::archive(platform, dir, false)?;
    verification::visit_sides(&archive, sides, |raw| put(store, raw).ok().map(|_| ()))
}
