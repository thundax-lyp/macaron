use super::*;
use macaron_core::storage::local::Platform;
// Only the selected slot can authorize a read. A torn later reservation
// freezes further writes without hiding an earlier complete receipt.
pub(in crate::restore) fn verified_side(
    platform: Platform,
    dir: &Path,
    association: &Value,
) -> Option<(Local, Verified)> {
    let ver: VersionRef = serde_json::from_value(association[0]["version"].clone()).ok()?;
    let thread = association[4].as_str()?;
    let path = dir.join(format!("restore-{}", association_key(&ver, thread)));
    let saved = (platform.files.read_setup)(&path).ok()?;
    let slot = side_slot(platform, &path, true, &saved)?;
    let base = series(&ver.dataset, thread);
    let id = digest(saved.clone());
    if saved["association"] != *association
        || (platform.files.read_setup)(&path.with_extension("scope")).ok()? != json!([ver, thread])
        || (platform.files.read_setup)(&dir.join(format!("confirmation-series-{base}-{id}")))
            .ok()?
            != id
    {
        return None;
    }
    let store = archive(platform, dir, false)?;
    let key = received_key(&base, slot);
    let v = check_side(&store, &key, &saved)?;
    Some((store, v))
}
pub(in crate::restore) fn read_side(
    platform: Platform,
    dir: &Path,
    association: &Value,
    live: impl Fn() -> bool,
) -> Option<(published::History, Value)> {
    live().then_some(())?;
    let (store, v) = verified_side(platform, dir, association)?;
    let (media, unindexed) = resources(platform, &v, &store)?;
    if unindexed {
        return None;
    }
    let thread = &v.member.thread;
    let grant = member_grant(&v.proof.version, v.member.clone());
    let reading = crate::reader::read(&store, &grant.source, |_| {
        live()
            .then(|| grant.clone())
            .ok_or(crate::reader::Access::Denied)
    })
    .ok()?;
    let opened = history::display(
        published::History {
            info: v.member.info,
            updated_at: v.member.updated_at,
            reading,
        },
        thread,
    )?;
    live().then_some((opened, media))
}

pub(in crate::restore) struct Branch {
    pub policy: sources::Policy,
    pub main: Verified,
    pub ancestor: Verified,
    pub incoming: Verified,
}
impl Branch {
    pub fn live_main(&self, t: &Value) -> Option<()> {
        let rows = t["turns"].as_array()?;
        let mut live = rows.iter();
        groups(&self.main, |turn, records| {
            if turn.inherited.is_some() {
                return Some(());
            }
            let row = live.next()?;
            if row["id"] != turn.id || row["status"] != turn.status || turn.status != "completed" {
                return None;
            }
            records
                .iter()
                .map(|r| &r.event["item"])
                .eq(row["items"].as_array()?)
                .then_some(())
        })?;
        live.next().is_none().then_some(())
    }
    pub fn fork(&self) -> Fork<'_> {
        Fork {
            ancestor: &self.ancestor,
            main: &self.main,
            incoming: &self.incoming,
        }
    }
    pub fn pin(&self) -> Option<Value> {
        Some(json!([
            self.fork().proof()?,
            self.main.selection,
            self.main.head,
            self.ancestor.selection
        ]))
    }
}
impl Restore<'_> {
    pub(in crate::restore) fn branch(
        &self,
        platform: Platform,
        dir: &Path,
        p: &Plan,
        route: &Route,
        include: bool,
    ) -> Option<Option<Branch>> {
        let cfg = &p.binding["setup"];
        let ver = &p.proof.version;
        if cfg.get("git").is_some()
            || cfg.get("s3").is_some()
            || ver.dataset != cfg["dataset"]
            || cfg["device"] == ver.device
        {
            return Some(None);
        }
        let incoming = self
            .replica
            .verify(platform, dir, restore_purpose(include))?;
        if incoming.selection != p.selection || json!([p.identity, incoming.head]) != p.pin {
            return None;
        }
        let origin = |v: &Verified| v.member.info.turns.as_ref()?.first()?.inherited.clone();
        if route.sides.iter().any(|s| {
            s["association"][0] == json!(p.proof)
                && (s["selection"] != p.selection || s["replica"] != json!(self.replica.root))
        }) {
            return None;
        }
        let parent = origin(&incoming);
        let back = parent
            .as_ref()
            .filter(|o| o.device == cfg["device"] && o.dataset == ver.dataset);
        let prior = route.prior.last();
        if back.is_none() && prior.is_none() {
            if incoming.member.info.turns.as_ref()?.iter().any(|t| {
                t.inherited
                    .as_ref()
                    .is_some_and(|o| o.device == cfg["device"])
            }) {
                return None;
            }
            return Some(None);
        }
        let policy = sources::Policy::load(platform, dir)?;
        if policy.dataset() != ver.dataset {
            return None;
        }
        let thread = match back {
            Some(o) => o.thread.as_str(),
            None => prior?[0].as_str()?,
        };
        let root = Path::new(cfg["target"].as_str()?);
        let sync = p.binding["project"]["syncId"].as_str()?;
        let store = platform.repository(root, dir)?;
        let scope = Scope {
            dataset: policy.dataset(),
            device: policy.device(),
            sync_id: sync,
            native_project: &p.project,
            threads: &[thread],
        };
        let head = match store.read_ref(&scope.name().ok()?) {
            Err(Storage::Missing) if prior.is_some() && back.is_none() => return Some(None),
            result => result.ok()?,
        };
        let local = directory::read(&store, scope.dataset, scope.device, &head).ok()?;
        let mut latest = None;
        for c in &local.projects {
            let project = c.scope(scope.dataset, scope.device);
            for v in c.versions.iter().rev() {
                let snap = load(&store, &project, v).ok()?;
                if snap.members.iter().any(|m| m.thread == thread) {
                    if c.sync_id != sync
                        || c.native_project != p.project
                        || Some(v) != c.versions.last()
                    {
                        return None;
                    }
                    latest = Some(v);
                    break;
                }
            }
        }
        // Only a never-published target can use the unchanged-target guard.
        let Some(latest) = latest else {
            return back.is_none().then_some(None);
        };
        if !policy.allows(Uuid::parse_str(&ver.device).ok()?) {
            return None;
        }
        let replica = Replica {
            connection: None,
            root,
            thread,
            snapshot: &latest.snapshot,
        };
        replica.read(platform, dir)?;
        let main = replica.verify(platform, dir, Purpose::Restore)?;
        if &main.proof.version != latest
            || main.proof.sync != sync
            || main.proof.native != p.project
            || main.member.original.as_ref()?.cwd != p.cwd.to_str()?
        {
            return None;
        }
        let o = back.cloned().or_else(|| origin(&main))?;
        let mut base = Replica {
            connection: None,
            root,
            thread: &o.thread,
            snapshot: &o.snapshot,
        };
        let auth = (platform.files.read_setup)(&base.read_key(platform, dir)?).ok()?;
        crate::restore::replica::current_grant(platform, dir, &auth)?;
        let intent;
        if back.is_none() {
            // Reopen only the native handoff that produced this published target.
            let proof: Completion = serde_json::from_value(auth["selection"][1].clone()).ok()?;
            let key = base.operation_key(&proof.version);
            let path = dir.join(format!("restore-{key}"));
            intent = (platform.files.read_setup)(&path).ok()?;
            if receipt(platform, &path, &intent, true, &key, &o.snapshot)? != *prior?
                || intent["association"][0] != json!(proof)
                || intent["association"][1] != p.binding
                || intent["association"][4] != o.thread
            {
                return None;
            }
            base.root = Path::new(intent["replica"].as_str()?);
        }
        if auth["binding"] != p.binding
            || auth["root"] != json!((platform.files.fingerprint)(base.root).ok()?)
        {
            return None;
        }
        let same_source = back.is_none()
            && o.device == ver.device
            && o.dataset == ver.dataset
            && o.thread == self.replica.thread;
        let ancestor = base.verify(platform, dir, restore_purpose(include && same_source))?;
        if ancestor.proof.version.device != o.device
            || ancestor.proof.version.dataset != policy.dataset()
            || ancestor.proof.version.dataset != o.dataset
            || !policy.allows(Uuid::parse_str(&o.device).ok()?)
        {
            return None;
        }
        if back.is_none() && !same_source {
            return None;
        }
        base.read(platform, dir)?;
        if (platform.files.read_setup)(&base.read_key(platform, dir)?).ok()? != auth
            || ancestor.selection != auth["selection"]
        {
            return None;
        }
        Some(Some(Branch {
            policy,
            main,
            ancestor,
            incoming,
        }))
    }
}
