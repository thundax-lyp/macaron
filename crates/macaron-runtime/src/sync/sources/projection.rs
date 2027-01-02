use super::*;
use crate::sync::{baseline, execution::handoff::returned_digest};

impl Plan<'_> {
    // A preview may explain a prepared zero-turn target only after checking
    // both published versions, our own baseline, and the native handoff.
    pub(super) fn projected<T: Native>(
        &self,
        dir: &Path,
        host: &Path,
        (sync, relation): (&str, Option<&crate::sync::relationship::Relation>),
        client: &T,
        p: &mut Project,
        versions: &mut BTreeMap<String, Vec<Seen>>,
    ) -> Option<BTreeSet<String>> {
        let platform = self.platform;
        let mut mapped = BTreeSet::new();
        let Some(c) = self
            .branches
            .get(&self.policy.device())
            .and_then(|d| d.project(sync))
        else {
            return Some(mapped);
        };
        let identity = platform.open(dir.join("identity")).ok()?;
        let (version, prior) = archived(self.store, self.policy, self.policy.device(), c)?;
        for id in self.ownership.members(sync) {
            if !self
                .dependencies
                .as_ref()?
                .check(self.policy.dataset(), id)
                .unwrap_or(false)
            {
                continue;
            }
            let dataset = self.policy.dataset();
            let name = baseline::key(platform, dir, dataset, sync, id)?;
            let Some((_, row)) = identity.baseline(&name, (dataset, sync, id)).ok()? else {
                continue;
            };
            let Some((peer, expected)) = row.handoff() else {
                continue;
            };
            if *row.publication() != version {
                continue;
            }
            let device = peer.device.parse().ok()?;
            let Some(d) = self.branches.get(&device) else {
                continue;
            };
            let Some(owner) = d.owners.get(id) else {
                continue;
            };
            if relation.is_some_and(|r| !r.allows_projection(device, owner))
                || d.unknown_owner
                || d.pending_move_for(owner)
            {
                continue;
            }
            let source = d.project(owner)?;
            if archived(self.store, self.policy, device, source)?.0 != *peer {
                continue;
            }
            let item = restore::Restore::handoff(
                dir.parent()?,
                host,
                self.policy.root()?,
                peer,
                id,
                &[],
                None,
            );
            if p.threads.iter().any(|h| h.metadata["id"] == *id) {
                return None;
            }
            let target = restore::chain::project_member(platform, &item, client, peer, p, None)?;
            if expected != &target {
                return None;
            }
            // The verified handoff projects the source into its native target.
            // Comparing the raw source a second time would report a false fork.
            versions.get_mut(id)?.retain(|entry| entry.id != device);
            mapped.insert(id.clone());
        }
        // The source may never have restored from the receiver. Require
        // proof of the exact local publication for each returned member.
        for (&device, d) in &self.branches {
            if device == self.policy.device() {
                continue;
            }
            for source in &d.projects {
                if relation.is_some_and(|r| !r.allows_projection(device, &source.sync_id))
                    || source.sync_id == sync
                    || d.pending_move_for(&source.sync_id)
                    || !versions
                        .keys()
                        .any(|id| d.owners.get(id) == Some(&source.sync_id))
                {
                    continue;
                }
                let Some((_, remote)) = archived(self.store, self.policy, device, source) else {
                    continue;
                };
                if !remote.syncable_project() {
                    continue;
                }
                for member in remote.members() {
                    let Some(seen) = versions.get_mut(&member.thread) else {
                        continue;
                    };
                    let Some(original) = prior.member(&member.thread) else {
                        continue;
                    };
                    let local = (&prior, original);
                    let peer = (&remote, member);
                    if let Some((_, copy)) =
                        returned_digest(platform, self.store, c, peer, local, None)
                    {
                        // Preview compares the original rendition with the peer's actual archive flag.
                        let mut info = original.info.clone();
                        info.archived = member.info.archived;
                        let digest = info.record_signature(copy.query())?;
                        seen.retain(|entry| entry.id != device);
                        seen.push(Seen {
                            id: device,
                            content: Content::Digest(digest),
                            snapshot: remote.snapshot.clone(),
                        });
                    }
                }
            }
        }
        Some(mapped)
    }
}
