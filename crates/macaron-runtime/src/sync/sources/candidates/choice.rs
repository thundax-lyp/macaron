use super::*;
use crate::lineage::CandidateHistory;
use std::path::PathBuf;

#[derive(Clone)]
pub(crate) enum Adoption {
    Choose(Option<Value>),
    Resume(Value),
    Registered {
        original: VersionRef,
        target: Value,
        binding: Value,
        pending: bool,
    },
}
use Adoption::*;
fn binding(host: &Path, project: &Value) -> String {
    restore::digest(json!([host, project]))
}

#[derive(Clone)]
pub(crate) struct Choice {
    pub(crate) report: Value,
    pub(crate) options: Vec<Value>,
    versions: BTreeMap<String, VersionRef>,
    proof: String,
    key: String,
    pub(crate) stage: Adoption,
    pub(crate) roots: BTreeSet<String>,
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
    // Only initial planning needs a prompt. Revalidation repeats the same evidence checks.
    pub(super) fn resolve(
        store: &dyn ObjectStore,
        thread: &str,
        versions: &Versions,
        pins: &[SourcePin],
        part: Option<&mut Group>,
    ) -> Option<()> {
        if versions.len() == 1 {
            return Some(());
        }
        let mut options = vec![];
        let mut choices = BTreeMap::new();
        let mut histories = vec![];
        let mut origins = vec![];
        let mut roots = BTreeSet::new();
        for locations in versions.values() {
            let place = locations.first()?;
            let ((v, s), _) = pins.iter().find(|((v, _), _)| {
                place["source"] == v.device && place["snapshotId"] == v.snapshot
            })?;
            let [root] = s.project.roots.as_ref()?.as_slice() else {
                return None;
            };
            if part.is_some() {
                roots.insert(root.clone());
            }
            let member = s.member(thread)?;
            let (copy, _) = verification::original(store, &s.snapshot, member)?;
            if !copy.degraded().is_empty() {
                return None;
            }
            histories.push(CandidateHistory::from_original(&member.info, copy.query())?);
            origins.push((v, locations, root));
        }
        for index in CandidateHistory::competing(&histories)? {
            let (v, locations, root) = origins[index];
            let value = restore::digest(json!([thread, v, locations]));
            if part.is_some() {
                options.push(json!({"value":value,"label":format!("来源 {} 快照 {} 根目录 {}",v.device,v.snapshot,root),"locations":locations}));
            }
            choices.insert(value, v.clone());
        }
        (choices.len() >= 2).then_some(())?;
        let Some(group) = part else {
            return Some(());
        };
        options.push(json!({"value":"defer","label":"稍后处理"}));
        let sources = restore::digest(json!(versions
            .iter()
            .map(|(hash, locations)| (
                hash,
                locations.iter().map(|l| &l["source"]).collect::<Vec<_>>()
            ))
            .collect::<Vec<_>>()));
        group.choice = Some(Self {
            report: Value::Null,
            options,
            versions: choices,
            proof: restore::digest(json!([group.pin[0], group.ids, sources])),
            key: restore::digest(json!([group.project, thread])),
            stage: Choose(None),
            roots,
            path: PathBuf::new(),
        });
        Some(())
    }

    pub(in crate::sync) fn pending_for(&self, actual: &Value) -> Option<bool> {
        match &self.stage {
            Registered {
                target, pending, ..
            } if target == actual => Some(*pending),
            _ => None,
        }
    }
    pub(crate) fn save(
        &self,
        platform: Platform,
        version: &VersionRef,
        target: &Value,
    ) -> Option<()> {
        target.as_str()?;
        if matches!(self.stage, Registered { .. }) && !self.pending_for(target)? {
            return Some(());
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
    pub(crate) fn original(&self) -> Option<&VersionRef> {
        match &self.choice.as_ref()?.stage {
            Registered { original, .. } => Some(original),
            _ => None,
        }
    }
    pub(crate) fn scope(&self) -> String {
        restore::digest(self.pin.clone())
    }
    pub(crate) fn remember(&self, platform: Platform, host: &Path, project: &Value) -> Option<()> {
        let Some(c) = &self.choice else {
            return Some(());
        };
        let intent = json!({"version":self.version,"proof":c.proof,"scope":self.scope(),"binding":binding(host,project)});
        match &c.stage {
            Resume(saved) => (saved == &intent).then_some(()),
            Choose(old) => publish(
                platform,
                &c.path.with_extension("intent"),
                &intent,
                old.as_ref(),
            ),
            Registered { .. } => None,
        }
    }
    pub(crate) fn bound(&self, host: &Path, project: &Value) -> Option<()> {
        let saved = match self.choice.as_ref().map(|c| &c.stage) {
            Some(Resume(intent)) => &intent["binding"],
            Some(Registered { binding, .. }) => binding,
            _ => return Some(()),
        };
        (*saved == binding(host, project)).then_some(())
    }
    pub(crate) fn select(
        mut self,
        platform: Platform,
        dir: &Path,
        answers: &[(&str, &str)],
    ) -> Option<Self> {
        let Some(mut c) = self.choice.take() else {
            return Some(self);
        };
        let thread = self.thread.as_deref()?;
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        c.path = crate::setup::state_path(dir, &config, &format!("primary-{}", c.key))?;
        let path = c.path.with_extension("intent");
        if !(platform.files.absent)(&path).ok()? {
            let intent = (platform.files.read_setup)(&path).ok()?;
            let pending = (platform.files.absent)(&c.path).ok()?;
            let original: VersionRef = serde_json::from_value(intent["version"].clone()).ok()?;
            let proven = intent["proof"] == c.proof;
            let current = c.versions.values().find(|v| v.device == original.device);
            let exact = proven && intent["scope"] == self.scope() && current == Some(&original);
            let key = restore::association_key(&original, thread);
            let reservation = dir.join(format!("restore-{key}"));
            let read = |ext| (platform.files.read_setup)(&reservation.with_extension(ext)).ok();
            if pending && (platform.files.absent)(&reservation).ok()? {
                for ext in ["scope", "created", "ready", "handed"] {
                    (platform.files.absent)(&reservation.with_extension(ext))
                        .ok()?
                        .then_some(())?;
                }
                c.stage = if exact {
                    self.version = original;
                    Resume(intent)
                } else {
                    // Publication rechecks the old intent under the configuration lock.
                    Choose(Some(intent))
                };
            } else {
                if !proven || (pending && !exact) {
                    return None;
                }
                self.version = current?.clone();
                let target = read("created")?;
                target.as_str()?;
                if read("scope")? != json!([original, thread])
                    || read("ready")?
                        != json!([(platform.files.read_setup)(&reservation).ok()?, target])
                    || (!pending
                        && (platform.files.read_setup)(&c.path).ok()?
                            != json!({"version":original,"target":target}))
                {
                    return None;
                }
                c.stage = Registered {
                    original,
                    target,
                    binding: intent["binding"].clone(),
                    pending,
                };
            }
        } else {
            (platform.files.absent)(&c.path).ok()?.then_some(())?;
            c.stage = Choose(None);
        }
        if let (Choose(_), [(_, value)]) = (&c.stage, answers) {
            if let Some(v) = c.versions.get(*value) {
                self.version = v.clone();
            }
        }
        self.choice = Some(c);
        Some(self)
    }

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
