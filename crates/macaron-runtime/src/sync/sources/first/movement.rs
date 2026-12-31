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
            branch(&store, policy, policy.own)?
        } else {
            local
        };
        let remote = branch(&store, policy, peer)?;
        let [foreign] = remote.projects.as_slice() else {
            return Some(None);
        };
        if !policy.current(platform, &dir)
            || !policy.participates(peer)
            || !remote.pending_moves.is_empty()
            || remote.unknown_owner
            || local.unknown_owner
        {
            return None;
        }
        let incoming = archived(&store, policy, peer, foreign)?;
        if incoming.1.skipped != 0 || incoming.1.project.archived == Some(true) {
            return None;
        }
        let mut found = None;
        let client = connect(false)?;
        for [from, to] in [ids, [ids[1], ids[0]]] {
            let Some(old) = local.projects.iter().find(|c| c.sync_id == from) else {
                continue;
            };
            let (previous, published) = move_base(&store, policy, &local, old, to)?;
            let Some(binding) = offline::scope(platform, &dir, to) else {
                continue;
            };
            let original = offline::scope(platform, &dir, from)?;
            if previous.1.skipped != 0
                || previous.1.project.archived == Some(true)
                || original["project"]["nativeProject"] != old.native_project
            {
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
            for member in &previous.1.members {
                let id = member.thread.as_str();
                if !incoming.1.members.iter().any(|m| m.thread == id) {
                    continue;
                }
                let owner = local.owners.get(id)?.as_str();
                if let Some(current) = &published {
                    if owner != to {
                        continue;
                    }
                    if increment::member_turns(current, id)?
                        != increment::member_turns(&previous.1, id)?
                        || increment::original(&store, current, id)?
                            != increment::original(&store, &previous.1, id)?
                    {
                        return None;
                    }
                } else if owner != from {
                    return None;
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
                if remote.owners.get(id).map(String::as_str) != Some(foreign.sync_id.as_str())
                    || row[2] != json!(previous.0)
                {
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
                if found.is_some() || inc.recovery || inc.consumed.is_some() {
                    return None;
                }
                found = Some((id.to_owned(), inc, original.clone(), binding.clone()));
            }
        }
        let Some((id, inc, original, binding)) = found else {
            return Some(None);
        };
        drop(client);
        let [target] = original["project"]["roots"].as_array()?.as_slice() else {
            return None;
        };
        let [source] = incoming.1.project.roots.as_ref()?.as_slice() else {
            return None;
        };
        let snap = incoming.0.snapshot.clone();
        let source = source.clone();
        let item = restore::Restore {
            home: self.home,
            host: self.source,
            from_default: true,
            map: &[(&foreign.sync_id, Some(&source), target.as_str()?)],
            replica: restore::Replica {
                root,
                thread: &id,
                snapshot: &snap,
                connection: self.connection.clone(),
            },
        };
        let pin = json!([local.receipts.last()?, inc.row, inc.stamp]);
        let check = Check {
            moved_from: Some(original.clone()),
            group: None,
            deferred: BTreeSet::new(),
            increments: BTreeMap::from([(id.clone(), inc)]),
            policy: policy.clone(),
            binding,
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
        item.receive_moved(platform, &dir, &check, answers, || connect(true))
            .map(Some)
    }
}

// A published move must have removed and inserted the member atomically.
// Otherwise only the live native change against the current base is eligible.
fn move_base(
    store: &Local,
    policy: &Policy,
    local: &directory::Directory,
    old: &Catalog,
    to: &str,
) -> Option<((VersionRef, Snapshot), Option<Snapshot>)> {
    let current = archived(store, policy, policy.own, old)?;
    let Some(target) = local.projects.iter().find(|c| c.sync_id == to) else {
        return Some((current, None));
    };
    let [.., base, left] = old.versions.as_slice() else {
        return Some((current, None));
    };
    let entered = target.versions.last()?;
    if !local.batches.last().is_some_and(|b| {
        b.move_sync && !b.partial && b.changed.contains(left) && b.changed.contains(entered)
    }) {
        return Some((current, None));
    }
    let before = load(store, &old.scope(policy.dataset(), policy.own), base).ok()?;
    if !before
        .members
        .iter()
        .any(|m| local.owners.get(&m.thread).is_some_and(|owner| owner == to))
    {
        return Some((current, None));
    }
    let (tip, dest) = archived(store, policy, policy.own, target)?;
    if &current.0 != left
        || &tip != entered
        || [&current.1, &dest]
            .iter()
            .any(|s| s.skipped != 0 || s.project.archived == Some(true))
    {
        return None;
    }
    Some(((base.clone(), before), Some(dest)))
}
