use super::*;
use crate::lineage::{classify, Decision};
use std::path::PathBuf;

type History = Vec<([u8; 32], [u8; 32])>;

fn history(store: &Local, s: &Snapshot, thread: &str) -> Option<History> {
    let m = s.members().iter().find(|m| m.thread == thread)?;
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

#[derive(Clone)]
pub(crate) struct Choice {
    pub(crate) report: Value,
    pub(crate) options: Vec<Value>,
    versions: BTreeMap<String, VersionRef>,
    superseded: Option<Value>,
    proof: String,
    pub(crate) original: Option<VersionRef>,
    pub(crate) resume: bool,
    key: String,
    pub(crate) saved: Option<Value>,
    pub(crate) roots: BTreeSet<String>,
    pub(super) thread: String,
    pub(in crate::sync::sources) pending: bool,
    path: PathBuf,
}

// Both entry points hold the configuration directory lock. Only publish
// fully synced JSON, never replace a receipt encountered under the lock.
fn publish(platform: Platform, path: &Path, value: &Value, previous: Option<&Value>) -> Option<()> {
    let stage = path.with_extension(format!("{}.stage", Uuid::new_v4()));
    restore::persist(platform, &stage, value)?;
    if let Some(old) = previous {
        ((platform.files.read_setup)(path).ok()? == *old).then_some(())?;
    } else {
        (platform.files.absent)(path).ok()?.then_some(())?;
    }
    (platform.files.publish_record)(&stage, path).ok()?;
    ((platform.files.read_setup)(path).ok()?.eq(value)).then_some(())
}
impl Choice {
    pub(super) fn build(
        store: &Local,
        project: &str,
        thread: &str,
        versions: &Versions,
        pins: &[Pin],
    ) -> Option<Self> {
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
            histories.push((history(store, s, thread)?, v, locations, root));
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
            superseded: None,
            proof: restore::digest(json!(versions
                .iter()
                .map(|(hash, locations)| (
                    hash,
                    locations.iter().map(|l| &l["source"]).collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>())),
            original: None,
            resume: false,
            key: restore::digest(json!([project, thread])),
            saved: None,
            roots,
            thread: thread.to_owned(),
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
        if let Some(saved) = self.saved.as_ref().filter(|_| !self.resume) {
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
            None,
        )
    }
}

impl Group {
    pub(crate) fn remember(&self, platform: Platform, host: &Path, project: &Value) -> Option<()> {
        let Some(c) = &self.choice else {
            return Some(());
        };
        let intent = json!({"version":self.version,"proof":restore::digest(json!([self.pin[0],self.ids,c.proof])),"scope":restore::digest(self.pin.clone()),"binding":restore::digest(json!([host,project]))});
        if c.resume {
            return (c.saved.as_ref()? == &intent).then_some(());
        }
        publish(
            platform,
            &c.path.with_extension("intent"),
            &intent,
            c.superseded.as_ref(),
        )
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
            c.pending = (platform.files.absent)(&c.path).ok()?;
            let original: VersionRef = serde_json::from_value(intent["version"].clone()).ok()?;
            let proof = restore::digest(json!([self.pin[0], self.ids, c.proof]));
            let current = c.versions.values().find(|v| v.device == original.device);
            let exact = intent["proof"] == proof
                && intent["scope"] == restore::digest(self.pin.clone())
                && current == Some(&original);
            let key = restore::association_key(&original, &c.thread);
            let reservation = dir.join(format!("restore-{key}"));
            let read = |ext| (platform.files.read_setup)(&reservation.with_extension(ext)).ok();
            if c.pending && (platform.files.absent)(&reservation).ok()? {
                for ext in ["scope", "created", "ready", "handed"] {
                    (platform.files.absent)(&reservation.with_extension(ext))
                        .ok()?
                        .then_some(())?;
                }
                if !exact {
                    // Only a fresh primary confirmation may supersede an unregistered intent.
                    c.superseded = Some(intent);
                    if let [(_, value)] = answers {
                        if let Some(v) = c.versions.get(*value) {
                            self.version = v.clone();
                        }
                    }
                    return Some(self);
                }
                self.version = original;
                c.resume = true;
                c.saved = Some(intent);
                return Some(self);
            }
            if intent["proof"] != proof || (c.pending && !exact) {
                return None;
            }
            self.version = current?.clone();
            let target = read("created")?;
            target.as_str()?;
            if read("scope")? != json!([original, c.thread])
                || read("ready")?
                    != json!([(platform.files.read_setup)(&reservation).ok()?, target])
            {
                return None;
            }
            if !c.pending
                && (platform.files.read_setup)(&c.path).ok()?
                    != json!({"version":original,"target":target})
            {
                return None;
            }
            c.original = Some(original);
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

impl Group {
    // Resolve every supplied answer against the read-only plans before allowing
    // any writes. Missing answers and deferrals grant no authority to that item.
    pub(crate) fn dispatch(
        self,
        answers: &[(&str, &str)],
        mut run: impl FnMut(Self, &[(&str, &str)]) -> Option<Value>,
    ) -> Option<Value> {
        let mut plans = vec![];
        let mut prompts = vec![];
        let mut matched = BTreeSet::new();
        for part in self.parts {
            let thread = part.thread.as_ref()?;
            let mut plan = part.clone();
            plan.planning = true;
            let report = run(plan, &[]).unwrap_or(Value::Null);
            let mut answer = None;
            if let Some(q) = report["confirmations"].get(0) {
                let id = q["id"].as_str()?;
                if let Some(&(key, value)) = answers.iter().find(|(key, _)| *key == id) {
                    if !matched.insert(key)
                        || !q["options"].as_array()?.iter().any(|o| o["value"] == value)
                    {
                        return None;
                    }
                    answer = Some((key, value));
                } else {
                    let mut q = q.clone();
                    q["threadId"] = json!(thread);
                    q["question"] = json!(format!("会话 {thread} {}", q["question"].as_str()?));
                    prompts.push(q);
                }
            }
            plans.push((part, report, answer));
        }
        if matched.len() != answers.len() {
            return None;
        }
        let mut ok = self.paused.is_empty();
        let mut results: Vec<_> = self
            .paused
            .iter()
            .map(|id| json!({"threadId":id,"decision":"paused","reason":"ambiguousSources"}))
            .collect();
        for (part, mut report, answer) in plans {
            let thread = part.thread.clone()?;
            if let Some(pair) = answer {
                if matches!(pair.1, "defer" | "cancel") {
                    results.push(json!({"threadId":thread,"decision":"deferred"}));
                    ok = false;
                    continue;
                }
                report = run(part, &[pair]).unwrap_or(Value::Null);
            } else if report["data"]["reason"] == "pendingAdoption" {
                report = run(part, &[]).unwrap_or(Value::Null);
            }
            ok &= report["success"] == true;
            let mut row = report["results"]
                .get(0)
                .cloned()
                .unwrap_or_else(|| json!({"threadId":thread,"decision":"paused"}));
            if row["threadId"] != thread {
                return None;
            }
            if let Some(reason) = report["data"].get("reason") {
                row["reason"] = reason.clone();
            }
            results.push(row);
        }
        let mut r = json!({"success":ok,"results":results,"data":{"baselineAdvanced":false,"paused":self.paused}});
        if !prompts.is_empty() {
            r["confirmations"] = json!(prompts)
        }
        if !ok {
            r["error"] = json!("请逐项核对会话决定和接收结果，未推进共同版本。");
        }
        Some(r)
    }
}
