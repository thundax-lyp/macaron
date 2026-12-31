use super::*;

impl Check<'_> {
    pub(crate) fn existing_image(
        &self,
        p: &crate::assets::Position,
        path: &str,
    ) -> Option<&ObjectRef> {
        let (name, blob) = self.images.get(p)?;
        (name == path).then_some(blob)
    }
    pub(crate) fn read_image(
        &self,
        platform: Platform,
        dir: &Path,
        blob: &ObjectRef,
        limit: usize,
    ) -> Option<Vec<u8>> {
        if blob.length > limit as u64 {
            return None;
        }
        // Selected::read has just checked the live binding and source tip.
        let bytes = platform
            .repository(self.policy.root()?, dir)?
            .get(&blob.key())
            .ok()?;
        (ObjectRef::seal(&bytes) == *blob).then_some(bytes)
    }
    pub(crate) fn current(&self, platform: Platform, dir: &Path) -> Option<()> {
        if let Some(group) = &self.group {
            group.current(platform, dir)?;
        }
        if !self.policy.current(platform, dir)
            || offline::scope(platform, dir, self.binding["project"]["syncId"].as_str()?)?
                != self.binding
        {
            return None;
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        if let Some((v, s)) = &self.peer {
            let id = v.device.parse().ok()?;
            let d = branch(&store, &self.policy, id)?;
            let c = d.projects.iter().find(|c| c.sync_id == s.sync_id)?;
            if (self.moved_from.is_none() && d.projects.len() != 1)
                || (self.moved_from.is_some()
                    && (d.unknown_owner
                        || self
                            .increments
                            .keys()
                            .any(|t| d.owners.get(t) != Some(&s.sync_id))))
                || !d.pending_moves.is_empty()
                || c.versions.last() != self.tip.as_ref()
                || archived(&store, &self.policy, id, c)?.0 != *v
                || !self.policy.participates(id)
            {
                return None;
            }
        }
        Some(())
    }
    pub(crate) fn verify_images(&self, platform: Platform, dir: &Path) -> Option<()> {
        self.current(platform, dir)?;
        if self.images.is_empty() {
            return Some(());
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        let mut verified = BTreeSet::new();
        for (_, blob) in self.images.values() {
            if verified.insert((blob.sha256, blob.length))
                && ObjectRef::seal(&store.get(&blob.key()).ok()?) != *blob
            {
                return None;
            }
        }
        Some(())
    }
    pub(crate) fn before_receive(&self, platform: Platform, dir: &Path, id: &str) -> Option<()> {
        self.current(platform, dir)?;
        let plan = self.increments.get(id)?;
        plan.unchanged(platform, dir, self.policy.dataset())?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let d = own(platform, &store, &self.policy, dir, self.source)??;
        if let Some(previous) = &self.moved_from {
            return (plan.receive
                && self.pin == json!([d.receipts.last()?, plan.row, plan.stamp])
                && offline::scope(platform, dir, plan.row[0].as_str()?)? == *previous)
                .then_some(());
        }
        let c = d.projects.iter().find(|c| c.sync_id == plan.row[0])?;
        let (v, _) = archived(&store, &self.policy, self.policy.own, c)?;
        (plan.receive && plan.row[2] == json!(v)).then_some(())
    }
    pub(crate) fn project<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        p: &mut Project,
    ) -> Option<BTreeMap<String, String>> {
        self.project_with_map(platform, dir, client, p, &[])
    }
    pub(super) fn project_with_map<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        p: &mut Project,
        map: &[(&str, Option<&str>, &str)],
    ) -> Option<BTreeMap<String, String>> {
        self.verify_images(platform, dir)?;
        let deps = restore::dependencies::Index::load(platform, dir)?;
        let mut linked = BTreeMap::new();
        if !self.returned.is_empty() {
            let current = observed(p)?;
            for (id, digest) in &self.returned {
                if current.get(id) != Some(digest) {
                    return None;
                }
            }
        }
        if let Some((v, s)) = &self.peer {
            for m in &s.members {
                if self.returned.contains_key(&m.thread) || self.deferred.contains(&m.thread) {
                    continue;
                }
                let inc = self.increments.get(&m.thread);
                if let Some(i) = inc {
                    i.unchanged(platform, dir, self.policy.dataset())?;
                    i.prune(client, p)?;
                    if !i.receive && i.row[4].is_null() {
                        continue;
                    }
                    if i.receive && i.consumed.is_none() && !map.is_empty() {
                        continue;
                    }
                }
                if !map.is_empty() && !deps.check(self.policy.dataset(), &m.thread)? {
                    continue;
                }
                if p.threads.iter().any(|h| h.metadata["id"] == m.thread) {
                    return None;
                }
                let v = inc
                    .and_then(|i| i.consumed.as_ref())
                    .map(|x| &x.0)
                    .or_else(|| self.prepared.get(&m.thread))
                    .unwrap_or(v);
                // A peer may echo our latest publication. Reopen the specific
                // handoff that created this native target, never the echo.
                let parent = inc.filter(|i| !i.receive).and_then(Increment::parent);
                let v = parent.as_ref().unwrap_or(v);
                let item = restore::Restore {
                    home: dir.parent()?,
                    host: self.source,
                    from_default: true,
                    map,
                    replica: restore::Replica {
                        connection: None,
                        root: self.policy.root()?,
                        snapshot: &v.snapshot,
                        thread: &m.thread,
                    },
                };
                let confirmed = if let Some(row) = self.named.get(&m.thread) {
                    if increment::read_row(
                        platform,
                        dir,
                        self.policy.dataset(),
                        row[0].as_str()?,
                        &m.thread,
                    )? != *row
                    {
                        return None;
                    }
                    Some((row[4][1].as_str()?, m.info.name.as_deref()?))
                } else {
                    None
                };
                let target = restore::chain::project_sync(
                    platform,
                    &item,
                    client,
                    v,
                    p,
                    self.field_targets.get(&m.thread).map(String::as_str),
                    (inc.is_some(), confirmed),
                )?;
                if let Some(i) = inc {
                    if !i.receive && i.row[4][1] != target {
                        return None;
                    }
                    let incoming = m.info.turns.as_ref()?.len();
                    let consumed = i.consumed.as_ref().map_or(incoming, |x| x.1);
                    let projected = p.threads.last_mut()?;
                    // A later peer append and a local append from the same
                    // handed prefix form a fork, even before local publication.
                    if !i.recovery && consumed < incoming && projected.turns.len() > consumed {
                        return None;
                    }
                    i.normalize(projected, consumed)?;
                }
                if !deps.check(self.policy.dataset(), &m.thread)?
                    || !deps.check(self.policy.dataset(), &target)?
                    || linked.values().any(|t| t == &target)
                {
                    return None;
                }
                linked.insert(m.thread.clone(), target);
            }
        }
        let mut independent = Project {
            metadata: p.metadata.clone(),
            requested_sources: p.requested_sources,
            threads: vec![],
        };
        for mut h in std::mem::take(&mut p.threads) {
            let id = h.metadata["id"].as_str()?;
            if linked.contains_key(id) {
                p.threads.push(h);
                continue;
            }
            if deps.check(self.policy.dataset(), id)? {
                return None;
            }
            for t in &mut h.turns {
                t.as_object_mut()?.remove("macaronInherited");
            }
            independent.threads.push(h)
        }
        if !attachments(client, &independent)?.is_empty() {
            return None;
        }
        p.threads.extend(independent.threads);
        Some(linked)
    }
}
