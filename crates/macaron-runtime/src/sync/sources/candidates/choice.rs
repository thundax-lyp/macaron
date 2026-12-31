use super::*;
use crate::lineage::{classify, Decision};
use std::path::PathBuf;

type History = Vec<[u8; 32]>;

fn history(store: &Local, s: &Snapshot) -> Option<History> {
    let [m] = s.members.as_slice() else {
        return None;
    };
    let copy = crate::redaction::reopen(store, &m.receipt, &source(&m.thread, &s.snapshot)).ok()?;
    if !copy.degraded().is_empty() {
        return None;
    }
    let mut rest = copy.native_candidate().ok()?;
    m.original.as_ref()?.verified_media(rest)?;
    let mut seen = BTreeSet::new();
    let mut turns = vec![];
    for t in m.info.turns.as_ref()? {
        let n = rest
            .iter()
            .take_while(|r| r.event["turnId"] == t.id)
            .count();
        if !seen.insert(&t.id)
            || t.status != "completed"
            || n < 2
            || rest[0].event["item"]["type"] != "userMessage"
            || rest[n - 1].event["item"]["type"] != "agentMessage"
        {
            return None;
        }
        let (records, tail) = rest.split_at(n);
        // Compare business content independently of native ids and metadata.
        let content = records
            .iter()
            .map(|r| {
                let mut item = r.event.get("item")?.clone();
                item.as_object_mut()?.remove("id");
                Some(item)
            })
            .collect::<Option<Vec<_>>>()?;
        turns.push(Sha256::digest(bytes(&content).ok()?).into());
        rest = tail;
    }
    (rest.is_empty() && !turns.is_empty()).then_some(turns)
}

pub(crate) struct Choice {
    pub(crate) report: Value,
    pub(crate) options: Vec<Value>,
    versions: BTreeMap<String, VersionRef>,
    key: String,
    pub(crate) saved: Option<Value>,
    path: PathBuf,
}

impl Choice {
    pub(super) fn build(store: &Local, plan: &Candidates, pins: &[Pin]) -> Option<Self> {
        let (project, rows) = plan.projects.first_key_value()?;
        let (thread, versions) = rows.first_key_value()?;
        if plan.incomplete
            || plan.projects.len() != 1
            || rows.len() != 1
            || versions.len() < 2
            || versions.values().map(Vec::len).sum::<usize>() != pins.len()
        {
            return None;
        }
        let mut choices = BTreeMap::new();
        let mut options = vec![];
        let mut histories: Vec<History> = vec![];
        for locations in versions.values() {
            let place = locations.first()?;
            let (v, s) = pins
                .iter()
                .find(|(v, _)| place["source"] == v.device && place["snapshotId"] == v.snapshot)?;
            let h = history(store, s)?;
            for old in &histories {
                let common = old.iter().zip(&h).take_while(|(a, b)| a == b).count();
                if !matches!(
                    classify(0, old.len(), h.len(), common).ok()?,
                    Decision::KeepLocalAndRemoteSide
                ) {
                    return None;
                }
            }
            histories.push(h);
            let value = restore::digest(json!([thread, v, locations]));
            options.push(json!({"value":value,"label":format!("来源 {} 快照 {}",v.device,v.snapshot),"locations":locations}));
            choices.insert(value, v.clone());
        }
        options.push(json!({"value":"defer","label":"稍后处理"}));
        Some(Self {
            report: Value::Null,
            options,
            versions: choices,
            key: restore::digest(json!([project, thread])),
            saved: None,
            path: PathBuf::new(),
        })
    }

    pub(crate) fn save(
        &self,
        platform: Platform,
        version: &VersionRef,
        target: &Value,
    ) -> Option<()> {
        target.as_str()?;
        restore::persist(
            platform,
            &self.path,
            &json!({"version":version,"target":target}),
        )
    }
}

impl Group {
    pub(crate) fn select(
        mut self,
        platform: Platform,
        dir: &Path,
        answers: &[(&str, &str)],
    ) -> Option<Self> {
        let Some(c) = &mut self.choice else {
            return Some(self);
        };
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        c.path = crate::setup::state_path(dir, &config, &format!("primary-{}", c.key))?;
        if !(platform.files.absent)(&c.path).ok()? {
            let saved = (platform.files.read_setup)(&c.path).ok()?;
            saved["target"].as_str()?;
            self.version = c
                .versions
                .values()
                .find(|v| saved["version"] == json!(v))?
                .clone();
            c.saved = Some(saved);
        } else if let [(_, value)] = answers {
            if let Some(v) = c.versions.get(*value) {
                self.version = v.clone();
            }
        }
        Some(self)
    }
}
