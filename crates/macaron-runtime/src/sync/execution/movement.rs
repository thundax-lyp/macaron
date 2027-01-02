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
        let dir = self.request.home.join(".macaron");
        let _home = (platform.files.lock)(self.request.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let root = policy.checked_sync_root(platform, &dir, self.request.source)?;
        let _repo = (platform.files.lock)(root).ok()?;
        let store = platform.repository(root, &dir)?;
        let Some(local) = own(platform, &store, policy, &dir, self.request.source)? else {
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
            || !remote.moves_settled()
            || remote.unknown_owner
            || local.unknown_owner
        {
            return None;
        }
        let mut plans = BTreeMap::new();
        let client = connect(false)?;
        for [from, to] in [ids, [ids[1], ids[0]]] {
            let Some(old) = local.project(from) else {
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
                self.request.source,
                policy,
                &binding["project"],
            )?;
            let mut src = live(
                platform,
                &client,
                &dir,
                self.request.source,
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
                let Some(row) = increment::read_row(platform, &dir, policy.dataset(), from, id)?
                else {
                    continue;
                };
                let active = row.active();
                if src.thread(active).is_some() {
                    continue;
                }
                let new = binding["project"]["nativeProject"].as_str()?;
                if dest.thread(active).is_none() {
                    if active == id {
                        continue;
                    }
                    let Ok(h) = client.history(new, active, false, None, None) else {
                        continue;
                    };
                    dest.threads.push(h.active_target(active, false)?);
                }
                let previous = move_base(&store, policy, &local, old, to, id, row.publication())?;
                let foreign = remote.project(source_id)?;
                let incoming = archived(&store, policy, peer, foreign)?;
                if !incoming.1.syncable_project() {
                    return None;
                }
                let inc = increment::plan(
                    platform,
                    &client,
                    &dir,
                    &store,
                    (row.publication(), &previous, previous.member(id)?),
                    (&incoming.0, &incoming.1),
                    (Some(&row), &dest),
                )?;
                if !inc.reception.receives() {
                    continue;
                }
                // The active target already belongs to the destination.
                increment::prune(&inc, &client, &mut src, true)?;
                let std::collections::btree_map::Entry::Vacant(slot) = plans.entry(id.to_owned())
                else {
                    return None;
                };
                let batch = Recovery::movement(id, inc)?;
                let inc = batch.increments().get(id)?;
                {
                    // A previous attempt may belong to another revision of this
                    // project. Never issue a new permit for an unresolved attempt.
                    let mut expected = inc.reception.consumed().map(|(v, _)| v);
                    let earlier = inc.row.earlier(&foreign.versions, &incoming.0)?;
                    for v in earlier.clone() {
                        let key = restore::association_key(v, id);
                        let path = dir.join(format!("restore-{key}"));
                        if !(platform.files.absent)(&path).ok()? && expected.take() != Some(v) {
                            return None;
                        }
                    }
                    expected.is_none().then_some(())?;
                    if let Some((prior, _)) = inc.reception.consumed() {
                        let current = &incoming.1;
                        let member = current.member(id)?;
                        let events = increment::original(&store, current, member)?;
                        for v in earlier {
                            let s =
                                load(&store, &Scope::project(foreign, policy.dataset(), peer), v)
                                    .ok()?;
                            let m = s.member(id)?;
                            if s.skipped != 0
                                || s.native_project != current.native_project
                                || s.project != current.project
                                || m.info != member.info
                                // The business tag includes project coverage. Compare the
                                // member’s sealed records and cwd independently of siblings.
                                || m.original != member.original
                                || increment::original(&store,&s,m)? != events
                            {
                                return None;
                            }
                            if v == prior {
                                break;
                            }
                        }
                    }
                }
                let pin = json!([local.receipts.last()?, inc.row, inc.stamp]);
                // Only this member is needed again for post-handoff tail
                // verification. Keep the sealed version for whole-tip rechecks.
                let mut incoming = incoming;
                incoming.1.select(id)?;
                let check = Check {
                    sides: vec![],
                    moved_from: Some(original.clone()),
                    group: None,
                    batch,
                    policy: policy.clone(),
                    binding: binding.clone(),
                    source: self.request.source,
                    peer: Some(incoming),
                    tip: foreign.versions.last().cloned(),
                    returned: BTreeMap::new(),
                    images: ReusedImages::new(),
                    field_targets: BTreeMap::new(),
                    named: BTreeMap::new(),
                    pin,
                };

                slot.insert(check);
            }
        }
        drop(client);
        if plans.is_empty() {
            return Some(None);
        }
        let mut run = |id: &str, check: &Check, answer: &[(&str, &str)]| -> Option<Value> {
            let (version, _) = check.peer.as_ref()?;
            let (Some(_), (version, _)) = check.batch.source(id, version) else {
                return None;
            };
            let mapping = check.mapping()?;
            let item = restore::Restore::handoff(
                self.request.home,
                self.request.source,
                root,
                version,
                id,
                mapping.as_slice(),
                self.connection.clone(),
            );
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
    common: &VersionRef,
) -> Option<Snapshot> {
    let source = Scope::project(old, policy.dataset(), policy.device());
    let base = source.syncable(store, common)?;
    let original = base.member(id)?;
    let turns = original.info.turns.as_ref()?;
    let events = increment::original(store, &base, original)?;
    let unchanged = |s: &Snapshot| {
        let Some(m) = s.member(id) else {
            return Some(false);
        };
        (m.info.turns.as_ref()? == turns && increment::original(store, s, m)? == events)
            .then_some(true)
    };
    let departed = common.after_departure(&old.versions, |v| {
        if v == common {
            return Some(true);
        }
        unchanged(&source.syncable(store, v)?)
    })?;
    let owner = local.owners.get(id)?;
    if let Some(exit) = departed.first() {
        (owner == to).then_some(())?;
        let (batch, target, history) = local.arrival(exit, to)?;
        (batch.move_sync && !batch.partial).then_some(())?;
        let scope = Scope::project(target, policy.dataset(), policy.device());
        for v in history {
            unchanged(&scope.syncable(store, v)?)?.then_some(())?;
        }
    } else if owner != &old.sync_id {
        return None;
    }
    Some(base)
}
