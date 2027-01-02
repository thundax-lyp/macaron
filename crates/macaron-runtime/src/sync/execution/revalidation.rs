use super::*;

impl Check<'_> {
    // Multi-root moves require a saved mapping. Never infer one from root order.
    pub(super) fn mapping(&self) -> Option<Option<(&str, Option<&str>, &str)>> {
        let project = match &self.moved_from {
            Some(previous) => &previous["project"],
            None if matches!(self.batch.action(), BatchAction::Receive(_)) => {
                &self.binding["project"]
            }
            None => return Some(None),
        };
        let targets = project["roots"].as_array()?;
        if targets.len() != 1 && self.moved_from.is_none() {
            return Some(None);
        }
        let s = &self.peer.as_ref()?.1;
        Some(match (s.project.roots.as_deref()?, targets.as_slice()) {
            ([from], [to]) => Some((&s.sync_id, Some(from), to.as_str()?)),
            _ => None,
        })
    }
    pub(super) fn projection(
        &self,
    ) -> impl Iterator<Item = (&Member, Option<&Increment>, &VersionRef, Option<usize>)> {
        self.peer
            .iter()
            .flat_map(|(v, s)| s.members().iter().map(move |m| (v, m)))
            .filter(|(_, m)| {
                !self.sides.iter().any(|s| s.member.thread == m.thread)
                    && !self.returned.contains_key(&m.thread)
                    && !self.batch.deferred(&m.thread)
            })
            .map(|(v, m)| {
                let (inc, (source, count)) = self.batch.source(&m.thread, v);
                (m, inc, source, count)
            })
    }
    pub(super) fn current(&self, platform: Platform, dir: &Path) -> Option<()> {
        if let Some(group) = &self.group {
            group.current(platform, dir)?;
        }
        let (policy, scopes) = Policy::with_projects(platform, dir)?;
        if self.policy != policy
            || scopes.get(self.binding["project"]["syncId"].as_str()?)? != self.binding
        {
            return None;
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        if let Some((v, s)) = &self.peer {
            if !self.sides.is_empty() {
                let deps = restore::dependencies::Index::load(platform, dir)?;
                if deps.sides(platform, dir, self.source, &self.binding, (v, s))? != self.sides {
                    return None;
                }
            }
            let id = v.device.parse().ok()?;
            let d = branch(&store, &self.policy, id)?;
            let c = d.project(&s.sync_id)?;
            if (self.moved_from.is_none()
                && relationship::read(
                    platform,
                    dir,
                    self.source,
                    &self.policy,
                    &self.binding["project"],
                    &[id].into_iter().collect(),
                )?
                .project(id)
                    != Some(&s.sync_id))
                || (self.moved_from.is_some()
                    && (d.unknown_owner
                        || self
                            .batch
                            .increments()
                            .keys()
                            .any(|t| d.owners.get(t) != Some(&s.sync_id))))
                || !d.moves_settled()
                || c.versions.last() != self.tip.as_ref()
                || archived(&store, &self.policy, id, c)?.0 != *v
                || !self.policy.access().participates(id)
            {
                return None;
            }
        }
        Some(())
    }
    pub(super) fn project<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        p: &mut Project,
    ) -> Option<BTreeMap<String, String>> {
        let mapping = self.mapping()?;
        let map = mapping.as_slice();
        self.verify_images(platform, dir)?;
        let deps = restore::dependencies::Index::load(platform, dir)?;
        let dataset = self.policy.dataset();
        let mut linked = BTreeMap::new();
        if !self.returned.is_empty() {
            let current = observed(p)?;
            for (id, digest) in &self.returned {
                if current.get(id) != Some(digest) {
                    return None;
                }
            }
        }
        for (m, inc, source, count) in self.projection() {
            if let Some(i) = inc {
                increment::unchanged(platform, dir, dataset, &m.thread, &i.row)?;
                increment::prune(i, client, p, false)?;
                if i.direct() || (i.reception.receives() && count.is_none() && !map.is_empty()) {
                    continue;
                }
            }
            if !map.is_empty() && !deps.check(dataset, &m.thread)? {
                continue;
            }
            if p.thread(&m.thread).is_some() {
                return None;
            }
            // A peer may echo our latest publication. Reopen the specific
            // handoff that created this native target, never the echo.
            let retained = inc
                .filter(|i| !i.reception.receives())
                .and_then(|i| i.row.handoff());
            let v = retained.map_or(source, |(v, _)| v);
            let item = restore::Restore::handoff(
                dir.parent()?,
                self.source,
                self.policy.root()?,
                v,
                &m.thread,
                map,
                None,
            );
            let confirmed = if let Some(row) = self.named.get(&m.thread) {
                increment::unchanged(platform, dir, dataset, &m.thread, row)?;
                Some((row.target()?, m.info.name.as_deref()?))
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
                if retained.is_some_and(|(_, id)| *id != target) {
                    return None;
                }
                i.normalize(p.threads.last_mut()?, m.info.turns.as_ref()?.len(), |h| {
                    thread_info(h).ok()
                })?;
            }
            if !deps.check(dataset, &m.thread)?
                || !deps.check(dataset, &target)?
                || linked.values().any(|t| t == &target)
            {
                return None;
            }
            linked.insert(m.thread.clone(), target);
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
            if self.sides.iter().any(|s| s.main == id) {
                let mut branch = Project {
                    metadata: p.metadata.clone(),
                    requested_sources: p.requested_sources,
                    threads: vec![h],
                };
                restore::extend(
                    platform,
                    client,
                    dir,
                    self.source,
                    self.binding["project"]["syncId"].as_str()?,
                    &mut branch,
                )?;
                p.threads.extend(branch.threads);
                continue;
            }
            if deps.check(dataset, id)? {
                return None;
            }
            crate::session::OriginTurn::discard_unverified(&mut h.turns)?;
            independent.threads.push(h)
        }
        if !attachments(client, &independent)?.is_empty() {
            return None;
        }
        p.threads.extend(independent.threads);
        Some(linked)
    }
}
