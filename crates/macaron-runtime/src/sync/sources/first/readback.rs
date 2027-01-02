use super::*;
use macaron_core::storage::local::Platform;
pub(super) struct Readback {
    pub fields: BTreeMap<String, Field>,
    pub titles: BTreeMap<String, Value>,
    pub first_local: BTreeSet<String>,
    pub recovering: bool,
    pub pending: BTreeSet<String>,
    pub missing: BTreeSet<String>,
    pub data: Project,
}
impl Readback {
    pub(super) fn verify<T: Native>(
        self,
        platform: Platform,
        task: &Sync,
        check: &Check,
        b: &Value,
        mut report: Value,
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let Self {
            fields,
            mut titles,
            first_local,
            recovering,
            pending,
            missing,
            data,
        } = self;
        let dir = task.home.join(".macaron");
        let policy = &check.policy;
        let root = policy.root()?;
        let sync = b["syncId"].as_str()?;
        let incomplete = |mut outcome: Value, reason: &str| {
            outcome["success"] = json!(false);
            outcome["data"]["reason"] = json!(reason);
            outcome["error"] = json!("发布结果已返回，共同版本未全部核实，请重新核对。");
            Some(outcome)
        };
        let _home = (platform.files.lock)(task.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let _repo = (platform.files.lock)(root).ok()?;
        let store = platform.repository(root, &dir)?;
        let c = own(platform, &store, policy, &dir, task.source)??
            .projects
            .into_iter()
            .find(|c| c.sync_id == sync)?;
        let (ref v, snapshot) = archived(&store, policy, policy.device(), &c)?;
        if report["data"]["snapshotId"] != v.snapshot
            && report["data"]["versions"][0]["snapshot"] != v.snapshot
            && report["data"]["projectVersions"][0]["reusedSnapshot"] != v.snapshot
        {
            if report["data"]["publicationStatus"] == "verified"
                && report["data"]["changed"] == false
            {
                return Some(report);
            }
            return incomplete(report, "verifyCurrentBatch");
        }
        let client = connect(false)?;
        let mut after = live(platform, &client, &dir, task.source, policy, b)?;
        let links = check.project(platform, &dir, &client, &mut after)?;
        if after != data
            || snapshot.skipped != 0
            || (!recovering && snapshot.members().len() != after.threads.len())
        {
            return incomplete(report, "historyChanged");
        }
        let mut identity = platform.open(dir.join("identity")).ok()?;

        let mut rows = vec![];
        let mut writes = vec![];
        for m in snapshot.members() {
            let id = &m.thread;
            if recovering
                && !first_local.contains(id)
                && !check.increments.get(id).is_some_and(|i| i.recovery)
            {
                continue;
            }
            let mut matching = after.threads.iter().filter(|h| h.metadata["id"] == *id);
            let Some(history) = matching.next() else {
                return incomplete(report, "historyChanged");
            };
            if matching.next().is_some() {
                return incomplete(report, "historyChanged");
            }
            let copy =
                crate::redaction::reopen(&store, &m.receipt, &source(id, &v.snapshot)).ok()?;
            let records = copy.native_candidate().ok()?;
            let media = m.original.as_ref()?.verified_media(records)?;
            if links.contains_key(id) {
                // The inherited projection contains only inline originals. Reopen the
                // local publication and compare its bytes to those exact events.
                let mut grants = match media {
                    MediaIndex::Absent => [].iter(),
                    MediaIndex::V1(index) => index.iter(),
                };
                for record in records {
                    for slot in 0..record.assets.len() {
                        let grant = &grants.next()?.0;
                        let expected = grant.expected();
                        let bytes =
                            crate::media::read(platform, &store, record, slot, grant).ok()?;
                        if expected.missing
                            || expected.position.thread != *id
                            || expected.position.kind != crate::assets::Kind::Inline
                            || record.event["item"]
                                .pointer(&expected.position.pointer)?
                                .as_str()?
                                != crate::media_restore::convert(platform, &bytes, false).ok()?
                        {
                            return incomplete(report, "verificationFailed");
                        }
                    }
                }
            }
            if recovering {
                let mut info = thread_info(history).ok()?;
                let turns = info.turns.take()?;
                info.turns = m.info.turns.clone();
                let prefix = info.turns.as_ref()?;
                if info != m.info
                    || history.metadata["cwd"] != m.original.as_ref()?.cwd
                    || !turns.starts_with(prefix)
                    || increment::extension(
                        prefix,
                        &turns,
                        &increment::original(&store, &snapshot, id)?,
                        &history
                            .entries
                            .iter()
                            .flatten()
                            .cloned()
                            .collect::<Vec<_>>(),
                    )
                    .is_none()
                {
                    return incomplete(report, "verificationFailed");
                }
            } else if !records
                .iter()
                .map(|r| &r.event)
                .eq(history.entries.iter().flatten())
                || thread_info(history).ok()? != m.info
                || history.metadata["cwd"] != m.original.as_ref()?.cwd
            {
                return incomplete(report, "verificationFailed");
            }
            let name = baseline(platform, &dir, policy.dataset(), sync, id)?;
            let plan = check.increments.get(id);
            let retired = plan.map(Increment::saved).unwrap_or(json!({}));
            let (peer, offset) = if let Some(i) = plan.filter(|i| !i.receive) {
                (i.row[4].clone(), usize::try_from(i.row[7].as_u64()?).ok()?)
            } else if let Some(target) = links.get(id) {
                let (version, snap) = check.peer.as_ref()?;
                let (source, count) = match plan.and_then(|i| i.consumed.as_ref()) {
                    Some((v, n)) => (v, *n),
                    None => (
                        check.prepared.get(id).unwrap_or(version),
                        increment::member_turns(snap, id)?.len(),
                    ),
                };
                (json!([source, target]), count)
            } else {
                (Value::Null, 0)
            };
            let mut record = json!([sync, id, v, m.business, peer]);
            if let Some(f) = fields.get(id) {
                if f.expected != m.info.archived? {
                    return incomplete(report, "archiveChanged");
                }
                record.as_array_mut()?.push(f.checkpoint.clone());
            }

            let mut title = json!([title_key(&m.info.name), null]);
            let prior = match identity.read_ref(&name) {
                Ok(_) if recovering && first_local.contains(id) => {
                    return incomplete(report, "historyChanged")
                }
                Ok(r) => {
                    let prior = identity.get(&r.object).ok()?;
                    let row: Value = decode(&prior).ok()?;
                    if ObjectRef::seal(&prior).key() != r.object
                        || row[0] != sync
                        || row[1] != *id
                        || !c.versions.iter().any(|v| row[2] == json!(v))
                    {
                        return None;
                    }
                    title = titles.remove(id).unwrap_or_else(|| row[8].clone());
                    if !fields.contains_key(id) && !row[5].is_null() {
                        record.as_array_mut()?.push(row[5].clone());
                    }
                    Some(r)
                }
                Err(Storage::Missing) => None,
                _ => return None,
            };
            if record.as_array()?.len() == 5 {
                record.as_array_mut()?.push(Value::Null);
            }
            record
                .as_array_mut()?
                .extend([retired, json!(offset), title]);
            let raw = bytes(&record).ok()?;
            let object = ObjectRef::seal(&raw).key();
            rows.push(json!({"threadId":id,"targetThreadId":links.get(id),"snapshotId":v.snapshot,"verified":true}));
            writes.push((name, prior, object, raw));
        }
        for (name, prior, object, raw) in writes {
            if prior.as_ref().is_none_or(|r| r.object != object) {
                check.current(platform, &dir)?;
                identity.put(&object, &raw).ok()?;
                identity
                    .compare_exchange(&name, prior.map(|r| r.version), &object)
                    .ok()?;
                report["data"]["baselineAdvanced"] = json!(true);
            }
            if identity.read_ref(&name).ok()?.object != object || identity.get(&object).ok()? != raw
            {
                return None;
            }
        }
        report["data"]["commonVersions"] = json!(rows);
        if !pending.is_empty() {
            report["success"] = json!(false);
            if !missing.is_empty() {
                report["data"]["reason"] = json!("localMissingWithoutBaseline");
            }
            report["error"] = json!("已恢复可核实的共同版本，仍有会话待处理，请再次同步。");
        }
        // Refresh only after the common-version refs and objects were read back.
        // Observation failures cannot turn a verified sync into a failure.
        if pending.is_empty() && !recovering {
            let refresh = || {
                let (version, remote) = check.peer.as_ref()?;
                let tip = check.tip.as_ref()?;
                check.current(platform, &dir)?;
                let entries = index(&store, remote)?;
                let current = live(platform, &client, &dir, task.source, policy, b)?;
                let deps = restore::dependencies::Index::load(platform, &dir)?;
                let counts = classification::observe_members(
                    platform,
                    &dir,
                    (task.source, root),
                    &store,
                    &client,
                    &current,
                    &deps,
                    Some((&c, &(v.clone(), snapshot))),
                    (version, remote),
                    &entries,
                );
                crate::config::recent::observe(
                    platform,
                    &dir,
                    version.device.parse().ok()?,
                    &remote.sync_id,
                    &tip.snapshot,
                    remote.members().len(),
                    counts,
                )
            };
            let _ = refresh();
        }
        Some(report)
    }
}
