// A receiver's native UUID differs from its logical ID. Only a sealed handoff
// and an unchanged, atomic peer move can authorize projecting that UUID.
use super::*;

struct Sibling {
    native: String,
    history: crate::lineage::VerifiedHistory,
    archived: bool,
    baseline: Option<Baseline>,
}

pub(super) struct Choice {
    row: Baseline,
    remote: VersionRef,
    owner: String,
    bindings: [Value; 2],
    aligned: bool,
    pin: Value,
    history: crate::lineage::VerifiedHistory,
    siblings: BTreeMap<String, Sibling>,
    linked: BTreeSet<String>,
}

pub(in crate::sync) struct Context<'a> {
    pub platform: Platform,
    pub dir: &'a Path,
    pub host: &'a Path,
    pub policy: &'a Policy,
    pub store: &'a Local,
    pub peer: Uuid,
}
impl Context<'_> {
    pub(super) fn discover(&self, ids: [&str; 2]) -> Option<Option<Choice>> {
        let Self {
            platform,
            dir,
            host,
            policy,
            store,
            peer,
        } = *self;
        let Some(local) = own(platform, store, policy, dir, host)? else {
            return Some(None);
        };
        let local = if local.batches.is_empty() {
            branch(store, policy, policy.device())?
        } else {
            local
        };
        let remote = branch(store, policy, peer)?;
        let mut result = None;
        for (id, owner) in &remote.owners {
            let Some(from) = local.owners.get(id) else {
                continue;
            };
            let Some(i) = ids.iter().position(|s| *s == from) else {
                continue;
            };
            let Some(row) = increment::read_row(platform, dir, policy.dataset(), from, id)? else {
                continue;
            };
            let Some((parent, _)) = row.handoff() else {
                continue;
            };
            if parent.device != peer.to_string() {
                continue;
            }
            let origin = remote
                .projects
                .iter()
                .find(|c| c.versions.contains(parent))?;
            if origin.sync_id == *owner {
                continue;
            }
            if result.is_some()
                || !remote.moves_settled()
                || remote.unknown_owner
                || local.unknown_owner
                || !policy.access().participates(peer)
            {
                return None;
            }
            let bindings = [
                offline::scope(platform, dir, from)?,
                offline::scope(platform, dir, ids[1 - i])?,
            ];
            let selected = [peer].into_iter().collect();
            let relation = |b: &Value| {
                relationship::read(platform, dir, host, policy, &b["project"], &selected)
            };
            let old_rel = relation(&bindings[0])?;
            let rel = relation(&bindings[1])?;
            if !old_rel.ready()
                || !rel.ready()
                || old_rel.project(peer) != Some(&origin.sync_id)
                || !row.retired().is_empty()
            {
                return None;
            }
            let old = local.project(from)?;
            if bindings[0]["project"]["nativeProject"] != old.native_project {
                return None;
            }
            let prior = Scope::project(old, policy.dataset(), policy.device())
                .syncable(store, old.versions.last()?)?;
            let member = prior.member(id)?;
            if member.info.archived != Some(false)
                || row.needs_history(old.versions.last()?, member)?
            {
                return None;
            }
            let dest = remote.project(owner)?;
            let version = dest.versions.last()?;
            let source = Scope::project(origin, policy.dataset(), peer);
            let base = source.syncable(store, parent)?;
            let (original, _) = verified_history(platform, store, &base, base.member(id)?, None)?;
            let left = parent.after_departure(&origin.versions, |v| {
                let snap = source.syncable(store, v)?;
                let Some(m) = snap.member(id) else {
                    return Some(false);
                };
                let (proof, _) = verified_history(platform, store, &snap, m, None)?;
                (m.info.archived == Some(false) && proof.same(&original)).then_some(true)
            })?;
            let (batch, _, arrivals) = remote.arrival(left.first()?, owner)?;
            if !batch.move_sync || batch.partial {
                return None;
            }
            let scope = Scope::project(dest, policy.dataset(), peer);
            let (history, _) = verified_history(platform, store, &prior, member, None)?;
            for v in arrivals {
                let snap = scope.syncable(store, v)?;
                let (current, _) =
                    verified_history(platform, store, &snap, snap.member(id)?, None)?;
                if snap.member(id)?.info.archived != Some(false) || !current.same(&original) {
                    return None;
                }
            }
            returned_digest(
                platform,
                store,
                origin,
                (&prior, member),
                (&base, base.member(id)?),
                None,
            )?;
            // A membership choice cannot grant publication of a sibling edit.
            let mut siblings = BTreeMap::new();
            let mut linked = BTreeSet::from([id.clone()]);
            for c in local
                .projects
                .iter()
                .filter(|c| ids.contains(&c.sync_id.as_str()))
            {
                let v = c.versions.last()?;
                let snap =
                    Scope::project(c, policy.dataset(), policy.device()).syncable(store, v)?;
                for m in snap.members().iter().filter(|m| m.thread != *id) {
                    let sibling = increment::read_row(
                        platform,
                        dir,
                        policy.dataset(),
                        &c.sync_id,
                        &m.thread,
                    )?;
                    if let Some((parent, _)) = sibling.as_ref().and_then(Baseline::handoff) {
                        if parent.device != peer.to_string()
                            || sibling.as_ref()?.needs_history(v, m)?
                            || !sibling.as_ref()?.retired().is_empty()
                        {
                            return None;
                        }
                        linked.insert(m.thread.clone());
                    }
                    let (proof, _) = verified_history(platform, store, &snap, m, None)?;
                    siblings.insert(
                        m.thread.clone(),
                        Sibling {
                            native: c.native_project.clone(),
                            history: proof,
                            archived: m.info.archived?,
                            baseline: sibling,
                        },
                    );
                }
            }
            let aligned = rel.project(peer) == Some(owner);
            let heads = [policy.device(), peer]
                .map(|device| store.read_ref(&reference(policy.dataset(), device)).ok());
            let head = |head: Option<crate::storage::Reference>| {
                let head = head?;
                let crate::storage::Key::Named(key) = head.object else {
                    return None;
                };
                Some((head.version, key))
            };
            let [local_head, peer_head] = heads;
            let pin = json!({"type":"ownership-v1","policy":policy.version,"peer":peer,
                "local":head(local_head)?,"remote":head(peer_head)?,"row":row,"bindings":bindings,
                "owner":owner,"version":version,"relations":[old_rel.version(),rel.version()],"aligned":aligned});
            result = Some(Choice {
                row,
                remote: version.clone(),
                owner: owner.clone(),
                bindings,
                aligned,
                pin,
                history,
                siblings,
                linked,
            });
        }
        Some(result)
    }

    pub(in crate::sync) fn preview<T: Native>(&self, ids: [&str; 2], client: &T) -> Option<Value> {
        let plan = self.discover(ids)??;
        for binding in &plan.bindings {
            let mut p = live(
                self.platform,
                client,
                self.dir,
                self.host,
                self.policy,
                &binding["project"],
            )?;
            plan.project(
                self.platform,
                self.dir,
                self.host,
                self.policy.root()?,
                client,
                &mut p,
            )?;
        }
        Some(
            json!({"threadId":plan.row.thread(),"action":"pause","reason":"projectOwnership",
            "from":plan.row.project(),"to":plan.bindings[1]["project"]["syncId"],"peerProject":plan.owner}),
        )
    }
}
impl Choice {
    fn project<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        host: &Path,
        root: &Path,
        client: &T,
        p: &mut Project,
    ) -> Option<()> {
        let id = self.row.thread();
        let (parent, target) = self.row.handoff()?;
        let [old, new] = &self.bindings;
        if p.metadata["id"] == old["project"]["nativeProject"] {
            if p.thread(id).is_some() || p.thread(target).is_some() {
                return None;
            }
        } else {
            let item =
                restore::Restore::handoff(dir.parent()?, host, root, &self.remote, id, &[], None);
            item.project_moved(platform, client, p, parent, target, (old, new))?;
            let h = p.thread(id)?;
            let mut info = thread_info(h).ok()?;
            info.archived.take()?;
            if !self
                .history
                .matches_native(signature(&info, h.entries.iter().flatten().collect()))
            {
                return None;
            }
        }
        let mut count = usize::from(p.thread(id).is_some());
        for (
            thread,
            Sibling {
                native,
                history: proof,
                archived,
                baseline,
            },
        ) in &self.siblings
        {
            if p.metadata["id"] != *native {
                continue;
            }
            count += 1;
            if let Some((v, active)) = baseline.as_ref().and_then(Baseline::handoff) {
                let item =
                    restore::Restore::handoff(dir.parent()?, host, root, v, thread, &[], None);
                let actual = restore::chain::project_member(platform, &item, client, v, p, None)?;
                if actual != *active {
                    return None;
                }
            }
            let h = p.thread(thread)?;
            let mut info = thread_info(h).ok()?;
            info.archived.take()?;
            if h.archived != Some(*archived)
                || !proof.matches_native(signature(&info, h.entries.iter().flatten().collect()))
            {
                return None;
            }
        }
        (p.threads.len() == count).then_some(())
    }
}
impl Sync<'_> {
    pub(super) fn apply_owner<T: Native>(
        &self,
        platform: Platform,
        policy: &Policy,
        plan: &Choice,
        answers: &[(&str, &str)],
        connect: impl FnOnce() -> Option<T>,
    ) -> Option<Value> {
        let dir = self.request.home.join(".macaron");
        let root = policy.root()?;
        let new = &plan.bindings[1];
        let id = plan.row.thread();
        let peer = plan.remote.device.parse().ok()?;
        let current = || {
            let store = platform.repository(root, &dir)?;
            let ctx = Context {
                platform,
                dir: &dir,
                host: self.request.source,
                policy,
                store: &store,
                peer,
            };
            let ids = [plan.row.project(), new["project"]["syncId"].as_str()?];
            (policy.current(platform, &dir) && ctx.discover(ids)??.pin == plan.pin).then_some(())
        };
        let project = |client: &T, p: &mut Project| {
            plan.project(platform, &dir, self.request.source, root, client, p)
        };
        let guard = formal::PublicationGuard {
            auto_mask: false,
            sides: &[],
            ownership: Some(formal::Ownership {
                thread: id,
                linked: &plan.linked,
                peer_project: &plan.owner,
                aligned: plan.aligned,
            }),
            pin: &plan.pin,
            images: &ReusedImages::new(),
            current: &current,
            project: &project,
        };
        self.selection(platform, plan.row.project()).sync_move(
            policy,
            new["project"]["syncId"].as_str()?,
            Some(&guard),
            connect,
            answers,
            &std::cell::Cell::new(false),
        )
    }
}
