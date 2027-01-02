// The moving device still has the old common publication. Resolve the live
// owner independently before accepting the other device's append.
use super::*;

impl Sync<'_> {
    pub(super) fn receive_move<T: Native>(
        &self,
        platform: Platform,
        policy: &Policy,
        ids: [&str; 2],
        peer: Uuid,
        answers: &[(&str, &str)],
        connect: &mut impl FnMut(bool) -> Option<T>,
    ) -> Option<Option<Value>> {
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let root = policy.checked_sync_root(platform, &dir, self.source)?;
        let _repo = (platform.files.lock)(root).ok()?;
        let store = platform.repository(root, &dir)?;
        let Some(local) = own(platform, &store, policy, &dir, self.source)? else {
            return Some(None);
        };
        let local = if local.batches.is_empty() {
            branch(&store, policy, policy.device())?
        } else {
            local
        };
        let remote = branch(&store, policy, peer)?;
        if !policy.current(platform, &dir)
            || !policy.access().participates(peer)
            || !remote.pending_moves.is_empty()
            || remote.unknown_owner
            || local.unknown_owner
        {
            return None;
        }
        let mut plans = BTreeMap::new();
        let client = connect(false)?;
        for [from, to] in [ids, [ids[1], ids[0]]] {
            let Some(old) = local.projects.iter().find(|c| c.sync_id == from) else {
                continue;
            };

            let Some(binding) = offline::scope(platform, &dir, to) else {
                continue;
            };
            let original = offline::scope(platform, &dir, from)?;
            if original["project"]["nativeProject"] != old.native_project {
                return None;
            }
            let mut dest = live(
                platform,
                &client,
                &dir,
                self.source,
                policy,
                &binding["project"],
            )?;
            let mut src = live(
                platform,
                &client,
                &dir,
                self.source,
                policy,
                &original["project"],
            )?;
            for (logical, source_id) in &remote.owners {
                let id = logical.as_str();
                if !local
                    .owners
                    .get(id)
                    .is_some_and(|owner| ids.contains(&owner.as_str()))
                {
                    continue;
                }
                let Some(row) = increment::read_row(platform, &dir, policy.dataset(), from, id)
                else {
                    continue;
                };
                let active = row[4][1].as_str().unwrap_or(id);
                if src.threads.iter().any(|h| h.metadata["id"] == active) {
                    continue;
                }
                let new = binding["project"]["nativeProject"].as_str()?;
                if !dest.threads.iter().any(|h| h.metadata["id"] == active) {
                    if active == id {
                        continue;
                    }
                    let Ok(mut h) = client.history(new, active, false, None, None) else {
                        continue;
                    };
                    if !h.turns.is_empty() {
                        return None;
                    }
                    h.archived = Some(false);
                    dest.threads.push(h);
                }
                let previous = move_base(&store, policy, &local, old, to, id, &row[2])?;
                let foreign = remote.projects.iter().find(|c| c.sync_id == *source_id)?;
                let incoming = archived(&store, policy, peer, foreign)?;
                if incoming.1.skipped != 0 || incoming.1.project.archived == Some(true) {
                    return None;
                }
                let inc = Increment::plan(
                    platform,
                    &client,
                    &dir,
                    &store,
                    (&previous.0, &previous.1),
                    (&incoming.0, &incoming.1),
                    (id, &dest),
                )?;
                if !inc.receive {
                    continue;
                }
                inc.prune_retired(&client, &mut src)?;
                if plans.contains_key(id) || inc.recovery {
                    return None;
                }
                // A previous attempt may belong to another revision of this
                // project. Never issue a new permit for an unresolved attempt.
                let mut sealed = false;
                for v in foreign
                    .versions
                    .iter()
                    .rev()
                    .skip_while(|v| **v != incoming.0)
                    .skip(1)
                {
                    if inc.row[4][0] == json!(v) {
                        break;
                    }
                    let key = restore::association_key(v, id);
                    let path = dir.join(format!("restore-{key}"));
                    if !(platform.files.absent)(&path).ok()? {
                        if inc.consumed.as_ref()?.0 != *v || sealed {
                            return None;
                        }
                        sealed = true;
                    }
                }
                if let Some((prior, _)) = &inc.consumed {
                    if !sealed {
                        return None;
                    }
                    let current = &incoming.1;
                    let member = current.members().iter().find(|m| m.thread == id)?;
                    let events = increment::original(&store, current, id)?;
                    for v in foreign
                        .versions
                        .iter()
                        .rev()
                        .skip_while(|v| **v != incoming.0)
                        .skip(1)
                    {
                        let s = load(
                            &store,
                            &crate::repository::Scope::project(foreign, policy.dataset(), peer),
                            v,
                        )
                        .ok()?;
                        let m = s.members().iter().find(|m| m.thread == id)?;
                        if s.skipped != 0
                            || s.native_project != current.native_project
                            || s.project != current.project
                            || m.info != member.info
                            // The business tag includes project coverage. Compare the
                            // member’s sealed records and cwd independently of siblings.
                            || m.original != member.original
                            || increment::original(&store, &s, id)? != events
                        {
                            return None;
                        }
                        if v == prior {
                            break;
                        }
                    }
                }
                let pin = json!([local.receipts.last()?, inc.row, inc.stamp]);
                // Only this member is needed again for post-handoff tail
                // verification. Keep the sealed version for whole-tip rechecks.
                let mut incoming = incoming;
                incoming.1.select(id)?;
                let check = Check {
                    moved_from: Some(original.clone()),
                    group: None,
                    deferred: BTreeSet::new(),
                    increments: BTreeMap::from([(id.to_owned(), inc)]),
                    policy: policy.clone(),
                    binding: binding.clone(),
                    source: self.source,
                    peer: Some(incoming),
                    tip: foreign.versions.last().cloned(),
                    returned: BTreeMap::new(),
                    recover: None,
                    images: ReusedImages::new(),
                    prepared: BTreeMap::new(),
                    field_targets: BTreeMap::new(),
                    named: BTreeMap::new(),
                    pin,
                };

                plans.insert(id.to_owned(), check);
            }
        }
        drop(client);
        if plans.is_empty() {
            return Some(None);
        }
        let mut run = |id: &str, check: &Check, answer: &[(&str, &str)]| -> Option<Value> {
            let (version, snapshot) = check.peer.as_ref()?;
            let version = check
                .increments
                .get(id)?
                .consumed
                .as_ref()
                .map_or(version, |(v, _)| v);
            let targets = check.moved_from.as_ref()?["project"]["roots"].as_array()?;
            let sources = snapshot.project.roots.as_ref()?;
            // Multi-root correspondence must come from the saved mapping.
            // Never pair paths by order, name, or prefix.
            let single;
            let map = match (sources.as_slice(), targets.as_slice()) {
                ([source], [target]) => {
                    single = [(
                        snapshot.sync_id.as_str(),
                        Some(source.as_str()),
                        target.as_str()?,
                    )];
                    single.as_slice()
                }
                _ => &[],
            };
            let item = restore::Restore {
                home: self.home,
                host: self.source,
                from_default: true,
                map,
                replica: restore::Replica {
                    root,
                    thread: id,
                    snapshot: &version.snapshot,
                    connection: self.connection.clone(),
                },
            };
            item.receive_moved(platform, &dir, check, answer, || connect(true))
        };
        if plans.len() == 1 {
            let (id, check) = plans.first_key_value()?;
            return run(id, check, answers).map(Some);
        }
        // Bind a single confirmation to all current per-thread permits. A sealed
        // success is read back only. Unknown outcomes never acquire a new permit.
        let mut previews = plans
            .iter()
            .map(|(id, c)| run(id, c, &[]))
            .collect::<Option<Vec<_>>>()?;
        let pending = previews.iter().any(|p| p["confirmations"].is_array());
        let mut confirmation = None;
        if pending {
            let key = format!(
                "{:x}",
                Sha256::digest(bytes(&("move-set", peer, ids)).ok()?)
            );
            let token = format!(
                "{:x}",
                Sha256::digest(bytes(&(restore::epoch(platform, &dir, &key)?, &previews)).ok()?)
            );
            if answers.is_empty() {
                confirmation = Some(
                    json!([{"id":token,"subject":"restoreProjects","question":"确认逐项交接已核实的移动续写？已完成项只读复核，部分失败后可重试。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]),
                );
            } else {
                if answers == [(token.as_str(), "cancel")] {
                    restore::advance(platform, &dir, &key)?;
                    return Some(Some(pause("cancelled")));
                }
                if answers != [(token.as_str(), "restore")] {
                    return None;
                }
                restore::advance(platform, &dir, &key)?;
                for ((id, c), preview) in plans.iter().zip(&mut previews) {
                    if let Some(permit) = preview["confirmations"][0]["id"].as_str() {
                        *preview = run(id, c, &[(permit, "restore")]).unwrap_or_else(|| {
                            json!({"success":false,"results":[{"threadId":id,"prepared":false,"decision":"paused"}]})
                        });
                        if let Some(error) = preview.get("error").cloned() {
                            preview["results"][0]["error"] = error;
                        }
                    }
                }
            }
        } else if !answers.is_empty() {
            return None;
        }
        let success = previews.iter().all(|p| p["success"] == true);
        let mut report = json!({"success":success,"data":{"published":false,"baselineAdvanced":false},"results":previews.iter().map(|p|&p["results"][0]).collect::<Vec<_>>()});
        if let Some(q) = confirmation {
            report["confirmations"] = q;
        } else if !success {
            report["error"] = json!("部分移动续写尚未交接，请核对各项结果。");
        }
        Some(Some(report))
    }
}

// Trace the exact common version through one atomic move. Later batches
// may change other members, but may not replace this history or move it back.
fn move_base(
    store: &Local,
    policy: &Policy,
    local: &directory::Directory,
    old: &Catalog,
    to: &str,
    id: &str,
    common: &Value,
) -> Option<(VersionRef, Snapshot)> {
    let version: VersionRef = serde_json::from_value(common.clone()).ok()?;
    let index = old.versions.iter().position(|v| v == &version)?;
    let open = |c: &Catalog, v: &VersionRef| {
        let s = load(
            store,
            &crate::repository::Scope::project(c, policy.dataset(), policy.device()),
            v,
        )
        .ok()?;
        (s.skipped == 0 && s.project.archived != Some(true)).then_some(s)
    };
    let base = open(old, &version)?;
    let turns = increment::member_turns(&base, id)?;
    let events = increment::original(store, &base, id)?;
    let unchanged = |s: &Snapshot| {
        (increment::member_turns(s, id)? == turns && increment::original(store, s, id)? == events)
            .then_some(())
    };
    let mut left = None;
    for v in &old.versions[index + 1..] {
        let s = open(old, v)?;
        if s.members().iter().any(|m| m.thread == id) {
            if left.is_some() {
                return None;
            }
            unchanged(&s)?;
        } else {
            left.get_or_insert(v);
        }
    }
    let owner = local.owners.get(id)?;
    if let Some(exit) = left {
        if owner != to {
            return None;
        }
        let batch = local.batches.iter().find(|b| b.changed.contains(exit))?;
        if !batch.move_sync || batch.partial {
            return None;
        }
        let target = local.projects.iter().find(|c| c.sync_id == to)?;
        let entered = target
            .versions
            .iter()
            .position(|v| batch.changed.contains(v))?;
        for v in &target.versions[entered..] {
            unchanged(&open(target, v)?)?;
        }
    } else if owner != &old.sync_id {
        return None;
    }
    Some((version, base))
}
