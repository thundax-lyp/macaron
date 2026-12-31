use super::*;
use crate::lineage::{classify, Decision};
use std::path::PathBuf;

type History = Vec<([u8; 32], [u8; 32])>;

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
        let mut turn = t.clone();
        turn.inherited = None;
        turns.push((
            Sha256::digest(bytes(&content).ok()?).into(),
            Sha256::digest(bytes(&(turn, records)).ok()?).into(),
        ));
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
    pub(crate) roots: BTreeSet<String>,
    thread: String,
    pending: bool,
    path: PathBuf,
}

// Both entry points hold the configuration directory lock. Only publish
// fully synced JSON, never replace a receipt encountered under the lock.
fn publish(platform: Platform, path: &Path, value: &Value) -> Option<()> {
    let stage = path.with_extension(format!("{}.stage", Uuid::new_v4()));
    restore::persist(platform, &stage, value)?;
    (platform.files.absent)(path).ok()?.then_some(())?;
    (platform.files.publish_record)(&stage, path).ok()?;
    ((platform.files.read_setup)(path).ok()?.eq(value)).then_some(())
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
        let mut histories = vec![];
        let mut roots = BTreeSet::new();
        for locations in versions.values() {
            let place = locations.first()?;
            let (v, s) = pins
                .iter()
                .find(|(v, _)| place["source"] == v.device && place["snapshotId"] == v.snapshot)?;
            let [root] = s.project.roots.as_ref()?.as_slice() else {
                return None;
            };
            roots.insert(root.clone());
            histories.push((history(store, s)?, v, locations, root));
        }
        // A complete shorter history is not a competing tip. Equal content
        // under different metadata still cannot authorize a decision.
        for (h, v, locations, root) in &histories {
            let mut covered = false;
            for (other, peer, _, _) in &histories {
                if v == peer {
                    continue;
                }
                let common = h.iter().zip(other).take_while(|(a, b)| a.0 == b.0).count();
                if h[..common] != other[..common] {
                    return None;
                }
                match classify(0, h.len(), other.len(), common).ok()? {
                    Decision::ExtendLocal { .. } => covered = true,
                    Decision::KeepLocal { .. } | Decision::KeepLocalAndRemoteSide => (),
                    _ => return None,
                }
            }
            if covered {
                continue;
            }
            let value = restore::digest(json!([thread, v, locations]));
            options.push(json!({"value":value,"label":format!("来源 {} 快照 {} 根目录 {}",v.device,v.snapshot,root),"locations":locations}));
            choices.insert(value, (*v).clone());
        }
        if choices.len() < 2 {
            return None;
        }
        options.push(json!({"value":"defer","label":"稍后处理"}));
        Some(Self {
            report: Value::Null,
            options,
            versions: choices,
            key: restore::digest(json!([project, thread])),
            saved: None,
            roots,
            thread: thread.clone(),
            pending: false,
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
        if let Some(saved) = &self.saved {
            if saved["target"] != *target {
                return None;
            }
            if !self.pending {
                return Some(());
            }
        }
        publish(
            platform,
            &self.path,
            &json!({"version":version,"target":target}),
        )
    }
}

impl Group {
    pub(crate) fn remember(&self, platform: Platform, host: &Path, project: &Value) -> Option<()> {
        let Some(c) = &self.choice else {
            return Some(());
        };
        let intent = json!({"version":self.version,"scope":restore::digest(self.pin.clone()),"binding":restore::digest(json!([host,project]))});
        publish(platform, &c.path.with_extension("intent"), &intent)
    }
    pub(crate) fn bound(&self, host: &Path, project: &Value) -> Option<()> {
        if let Some(saved) = self.choice.as_ref().and_then(|c| c.saved.as_ref()) {
            if saved["binding"] != restore::digest(json!([host, project])) {
                return None;
            }
        }
        Some(())
    }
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
        let path = c.path.with_extension("intent");
        if !(platform.files.absent)(&path).ok()? {
            let mut intent = (platform.files.read_setup)(&path).ok()?;
            if intent["scope"] != restore::digest(self.pin.clone()) {
                return None;
            }
            self.version = c
                .versions
                .values()
                .find(|v| intent["version"] == json!(v))?
                .clone();
            let key = restore::association_key(&self.version, &c.thread);
            let reservation = dir.join(format!("restore-{key}"));
            let read = |ext| (platform.files.read_setup)(&reservation.with_extension(ext)).ok();
            let target = read("created")?;
            target.as_str()?;
            if read("scope")? != json!([self.version, c.thread])
                || read("ready")?
                    != json!([(platform.files.read_setup)(&reservation).ok()?, target])
            {
                return None;
            }
            c.pending = (platform.files.absent)(&c.path).ok()?;
            if !c.pending
                && (platform.files.read_setup)(&c.path).ok()?
                    != json!({"version":self.version,"target":target})
            {
                return None;
            }
            intent["target"] = target;
            c.saved = Some(intent);
        } else if !(platform.files.absent)(&c.path).ok()? {
            return None;
        } else if let [(_, value)] = answers {
            if let Some(v) = c.versions.get(*value) {
                self.version = v.clone();
            }
        }
        Some(self)
    }
}
