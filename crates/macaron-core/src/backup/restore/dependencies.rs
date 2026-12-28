//! Read only local handoffs. No source grant, native mutation, or recovery.
use super::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn series(dataset: &str, thread: &str) -> String {
    digest(json!(["single-v1", dataset, thread]))
}

#[derive(Default)]
struct Group {
    broken: bool,
    registered: HashSet<String>,
    found: HashSet<String>,
    slots: BTreeMap<usize, Value>,
    local: BTreeMap<usize, Value>,
    received: BTreeMap<usize, Value>,
    versions: BTreeMap<usize, Value>,
}

impl Group {
    // Pre-registration packages named their series directly and had
    // neither an association nor a scope. Check both matching receipts.
    fn legacy_pack(&mut self, path: &Path, key: &str, intent: &Value) -> Option<()> {
        if intent.get("association").is_some()
            || intent.get("registered").is_some()
            || intent["identity"].as_array()?.len() != 6
            || !intent["history"].is_array()
            || !intent["cross"].is_string()
            || !intent["sha256"].is_string()
            || !absent(&path.with_extension("scope")).ok()?
        {
            return None;
        }
        let snapshot = intent["version"].as_str()?;
        Uuid::parse_str(snapshot).ok()?;
        succession::receipt(path, intent, false, key, snapshot)?;
        self.versions
            .insert(0, intent.clone())
            .is_none()
            .then_some(())
    }
    fn record(
        &mut self,
        path: &Path,
        formal: bool,
        key: &str,
        a: &Value,
        intent: &Value,
    ) -> Option<()> {
        let [proof, binding, host, cwd, source] = a.as_array()?.as_slice() else {
            return None;
        };
        let proof: Completion = serde_json::from_value(proof.clone()).ok()?;
        let source = source.as_str()?;
        Uuid::parse_str(source).ok()?;
        let version = &proof.version;
        Uuid::parse_str(&version.snapshot).ok()?;
        let scope = path.with_extension("scope");
        let registered = intent["registered"] == true;
        if !registered && !absent(&scope).ok()? {
            return None;
        }
        if !binding["project"].is_object()
            || host.as_array()?.len() != 4
            || cwd.as_array()?.len() != 4
            || ((registered || !absent(&scope).ok()?)
                && read_setup(&scope).ok()? != json!([version, source]))
        {
            return None;
        }
        let id = read_setup(&path.with_extension("created")).ok()?;
        Uuid::parse_str(id.as_str()?).ok()?;
        if id == source {
            return None;
        }
        if intent.is_array() {
            if !formal
                || !absent(&path.with_extension("handed")).ok()?
                || read_setup(&path.with_extension("ready")).ok()? != json!([intent, id])
            {
                return None;
            }
        } else {
            if formal && intent["pin"].as_str()?.is_empty()
                || !formal && intent["version"] != version.snapshot
            {
                return None;
            }
            succession::receipt(path, intent, formal, key, &version.snapshot)?;
        }
        if self
            .versions
            .insert(proof.generation, intent.clone())
            .is_some()
        {
            return None;
        }
        if registered {
            let hash = digest(intent.clone());
            self.found.insert(hash.clone());
            if intent["received"].as_bool()? {
                self.received.insert(proof.generation, a.clone());
            } else {
                self.local.insert(proof.generation, json!(hash));
            }
        }
        Some(())
    }
    fn validate(&mut self) -> Option<()> {
        succession::check_registration(
            std::mem::take(&mut self.registered),
            std::mem::take(&mut self.found),
            std::mem::take(&mut self.slots),
            std::mem::take(&mut self.local),
        )?;
        if self.versions.len() > 1 {
            let mut prior: &[Value] = &[];
            let mut identity = None;
            for v in self.versions.values() {
                let a = &v["association"];
                let proof = &a[0];
                let current = json!([
                    proof["version"]["device"],
                    proof["sync"],
                    proof["native"],
                    a.as_array()?[1..]
                ]);
                if identity.get_or_insert(current.clone()) != &current {
                    return None;
                }
                let hashes = v["turnHashes"].as_array()?;
                if !hashes.starts_with(prior) || hashes.len() == prior.len() {
                    return None;
                }
                prior = hashes;
            }
        }
        Some(())
    }
}

pub(in crate::backup) struct Index {
    groups: BTreeMap<String, Group>,
    targets: BTreeMap<String, String>,
    archive: Option<Local>,
}
impl Index {
    pub(in crate::backup) fn load(dir: &Path) -> Option<Self> {
        let mut groups = BTreeMap::<String, Group>::new();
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
                let group = groups.entry(base.into()).or_default();
                if suffix.is_empty() {
                    group.broken = true;
                    continue;
                }
                let Ok(value) = read_setup(&path) else {
                    group.broken = true;
                    continue;
                };
                if name.starts_with("confirmation-series-") {
                    group.broken |= value != suffix;
                    group.registered.insert(suffix.into());
                } else if let Ok(slot) = suffix.parse::<usize>() {
                    group.broken |= slot.to_string() != suffix;
                    group.slots.insert(slot, value);
                } else {
                    group.broken = true;
                }
            } else if name.starts_with("restore-") || name.starts_with("single-") {
                records.insert(path.with_extension(""));
            }
        }
        for path in records {
            let (kind, key) = path.file_name()?.to_str()?.split_once('-')?;
            let formal = kind == "restore";
            let intent = read_setup(&path).ok();
            let a = intent
                .as_ref()
                .map(|v| if v.is_array() { v } else { &v["association"] });
            // A scope can isolate a torn record only when its identity
            // independently recomputes the exact operation filename.
            let identify = |(v, t): (VersionRef, String)| {
                let base = series(&v.dataset, &t);
                let matches = if formal {
                    key == association_key(&v, &t)
                } else {
                    key == base || key == digest(json!(["single-v2", base, v.snapshot]))
                };
                matches.then_some((base, json!([v, t])))
            };
            let hinted = read_setup(&path.with_extension("scope"))
                .ok()
                .and_then(|v| serde_json::from_value(v).ok())
                .and_then(identify);
            let actual = a.and_then(|a| {
                identify((
                    serde_json::from_value(a[0]["version"].clone()).ok()?,
                    a[4].as_str()?.into(),
                ))
            });
            let legacy = !formal
                && actual.is_none()
                && hinted.is_none()
                && key.len() == 64
                && key.bytes().all(|b| b.is_ascii_hexdigit());
            let base = if legacy {
                key.to_owned()
            } else {
                actual.as_ref().or(hinted.as_ref())?.0.clone()
            };
            // A damaged created receipt cannot invalidate unrelated groups.
            // Retain the target as a pause hint only, never as proof of success.
            let created = read_setup(&path.with_extension("created")).ok();
            let ready = read_setup(&path.with_extension("ready")).ok();
            let hint = ready.as_ref().and_then(|value| {
                let saved = intent.as_ref()?;
                if formal {
                    (value[0] == *saved).then(|| value[1].as_str()).flatten()
                } else {
                    let id = value["target"].as_str()?;
                    (value["payload"] == digest(json!([saved, id]))).then_some(id)
                }
            });
            let target = hint
                .or_else(|| created.as_ref()?.as_str())
                .filter(|id| Uuid::parse_str(id).is_ok());
            let conflict = target.and_then(|id| targets.insert(id.to_owned(), base.clone()));
            if let Some(other) = &conflict {
                groups.entry(other.clone()).or_default().broken = true;
            }
            let group = groups.entry(base.clone()).or_default();
            group.broken |= conflict.is_some() || target.is_none();
            if legacy {
                group.broken |= intent
                    .as_ref()
                    .and_then(|v| group.legacy_pack(&path, key, v))
                    .is_none();
            } else if let (Some(a), Some(intent), Some(_)) = (a, intent.as_ref(), &actual) {
                group.broken |= group.record(&path, formal, key, a, intent).is_none();
            } else {
                group.broken = true;
            }
            if let Some((other, _)) = hinted.filter(|hint| Some(hint) != actual.as_ref()) {
                groups.entry(other).or_default().broken = true;
            }
        }
        for group in groups.values_mut() {
            group.broken |= group.validate().is_none();
        }
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let root = crate::setup::state_path(dir, &config, "received")?;
        let archive = if absent(&root).ok()? {
            None
        } else {
            Some(succession::archive(dir, false)?)
        };
        Some(Self {
            groups,
            targets,
            archive,
        })
    }

    pub(in crate::backup) fn check(&self, dataset: &str, thread: &str) -> Option<bool> {
        let base = series(dataset, thread);
        let mut blocked = false;
        for key in std::iter::once(&base).chain(self.targets.get(thread)) {
            let group = self.groups.get(key);
            if let Some(g) = group {
                if g.broken || g.versions.is_empty() {
                    return None;
                }
                blocked = true;
            }
            let slot = |i: usize| Key::Named(format!("received-{key}-{i}"));
            let mut count = 0;
            if let Some(g) = group {
                for a in g.received.values() {
                    succession::received_header(self.archive.as_ref()?, &slot(count), a)?;
                    count += 1;
                }
            }
            if let Some(store) = &self.archive {
                if !matches!(store.get(&slot(count)), Err(Storage::Missing)) {
                    return None;
                }
            }
        }
        Some(blocked)
    }
}
