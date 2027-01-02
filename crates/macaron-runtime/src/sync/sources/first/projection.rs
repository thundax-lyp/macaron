use super::*;

impl Plan<'_> {
    // A preview may explain a prepared zero-turn target only after checking
    // both published versions, our own baseline, and the native handoff.
    pub(in crate::sync::sources) fn projected<T: Native>(
        &self,
        dir: &Path,
        host: &Path,
        sync: &str,
        client: &T,
        p: &mut Project,
        versions: &mut BTreeMap<String, Vec<Seen>>,
    ) -> Option<BTreeSet<String>> {
        let platform = self.platform;
        let mut mapped = BTreeSet::new();
        let Some(c) = self
            .branches
            .get(&self.policy.device())
            .and_then(|d| d.projects.iter().find(|c| c.sync_id == sync))
        else {
            return Some(mapped);
        };
        let identity = platform.open(dir.join("identity")).ok()?;
        let (version, prior) = archived(self.store, self.policy, self.policy.device(), c)?;
        for (id, owner) in &self.prior {
            if owner != sync
                || !self
                    .dependencies
                    .as_ref()?
                    .check(self.policy.dataset(), id)
                    .unwrap_or(false)
            {
                continue;
            }
            let name = baseline(platform, dir, self.policy.dataset(), sync, id)?;
            let head = match identity.read_ref(&name) {
                Err(Storage::Missing) => continue,
                r => r.ok()?,
            };
            let raw = identity.get(&head.object).ok()?;
            let row: Value = decode(&raw).ok()?;
            if ObjectRef::seal(&raw).key() != head.object || row[0] != sync || row[1] != *id {
                return None;
            }
            if row[2] != json!(version) || row[4].is_null() {
                continue;
            }
            let peer: VersionRef = serde_json::from_value(row[4][0].clone()).ok()?;
            let device = peer.device.parse().ok()?;
            let Some(d) = self.branches.get(&device) else {
                continue;
            };
            let Some(owner) = d.owners.get(id) else {
                continue;
            };
            if d.unknown_owner || d.pending_moves.values().any(|old| old.contains(owner)) {
                continue;
            }
            let source = d.projects.iter().find(|c| c.sync_id == *owner)?;
            if archived(self.store, self.policy, device, source)?.0 != peer {
                continue;
            }
            let item = restore::Restore {
                home: dir.parent()?,
                host,
                from_default: true,
                map: &[],
                replica: restore::Replica {
                    connection: None,
                    root: self.policy.root()?,
                    snapshot: &peer.snapshot,
                    thread: id,
                },
            };
            if p.threads.iter().any(|h| h.metadata["id"] == *id) {
                return None;
            }
            let target = restore::chain::project_member(platform, &item, client, &peer, p, None)?;
            if row[4][1] != target {
                return None;
            }
            mapped.insert(id.clone());
        }
        // The source may never have restored from the receiver. Require
        // proof of the exact local publication for each returned member.
        for (&device, d) in &self.branches {
            if device == self.policy.device() {
                continue;
            }
            for source in &d.projects {
                if source.sync_id == sync
                    || d.pending_moves
                        .values()
                        .any(|old| old.contains(&source.sync_id))
                    || !versions
                        .keys()
                        .any(|id| d.owners.get(id) == Some(&source.sync_id))
                {
                    continue;
                }
                let Some((_, remote)) = archived(self.store, self.policy, device, source) else {
                    continue;
                };
                if remote.skipped != 0 || remote.project.archived == Some(true) {
                    continue;
                }
                for member in remote.members() {
                    let Some(seen) = versions.get_mut(&member.thread) else {
                        continue;
                    };
                    if returned_digest(platform, self.store, c, member, &remote, &prior, false)
                        .is_some()
                    {
                        // Preview compares the original rendition with the peer's actual archive flag.
                        let original =
                            prior.members().iter().find(|m| m.thread == member.thread)?;
                        let mut info = original.info.clone();
                        info.archived = member.info.archived;
                        let copy = crate::redaction::reopen(
                            self.store,
                            &original.receipt,
                            &self::source(&original.thread, &prior.snapshot),
                        )
                        .ok()?;
                        let digest = signature(
                            &info,
                            copy.native_candidate()
                                .ok()?
                                .iter()
                                .map(|r| &r.event)
                                .collect(),
                        )?;
                        seen.push(Seen {
                            id: device,
                            masked: false,
                            digest: Some(digest),
                            snapshot: remote.snapshot.clone(),
                        });
                    }
                }
            }
        }
        Some(mapped)
    }
}
