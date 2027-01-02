//! Repair common records after a publication interrupted before readback.
use super::*;
use crate::lineage::matches_inherited_prefix;

pub(super) fn new_members(
    locked: &Locked<'_>,
    dir: &Path,
    old: &Catalog,
    live: &Live<'_>,
    (tip, local): &(VersionRef, Snapshot),
    remote: &Snapshot,
    increments: &BTreeMap<String, Increment>,
) -> Option<BTreeSet<String>> {
    let (platform, store, policy) = (locked.platform, &locked.store, &locked.policy);
    let sync = &old.sync_id;
    let mut new = BTreeSet::new();
    if old.versions.len() <= 1 {
        return Some(new);
    }
    let identity = platform.open(dir.join("identity")).ok()?;
    for m in local.members() {
        let id = &m.thread;
        if increments.contains_key(id) || !live.contains_key(id) {
            continue;
        }
        let name = baseline(platform, dir, policy.dataset(), sync, id)?;
        match identity.read_ref(&name) {
            Ok(_) => continue,
            Err(Storage::Missing) => (),
            _ => return None,
        }
        let turns = m.info.turns.as_ref()?;
        if turns.is_empty() || turns.iter().any(|t| t.inherited.is_some()) {
            return None;
        }
        if let Some(peer) = remote.member(id) {
            if !matches_inherited_prefix(
                0,
                tip,
                id,
                turns,
                peer.info.turns.as_deref()?,
                &increment::original(store, local, m)?,
                &increment::original(store, remote, peer)?,
            ) {
                return None;
            }
        }
        new.insert(id.clone());
    }
    if !new.is_empty() {
        let scope = Scope::project(old, policy.dataset(), policy.device());
        for v in old.versions.iter().rev().skip(1) {
            let prior = load(store, &scope, v).ok()?;
            if prior.skipped != 0 || prior.members().iter().any(|m| new.contains(&m.thread)) {
                return None;
            }
        }
    }
    Some(new)
}
