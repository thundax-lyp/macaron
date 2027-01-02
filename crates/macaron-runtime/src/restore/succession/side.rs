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
            let project = crate::repository::Scope::project(c, scope.dataset, scope.device);
            for v in c.versions.iter().rev() {
                let snap = load(&store, &project, v).ok()?;
                if snap.members().iter().any(|m| m.thread == thread) {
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
        if !policy.access().allows(Uuid::parse_str(&ver.device).ok()?) {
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
            || !policy.access().allows(Uuid::parse_str(&o.device).ok()?)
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

// Independently reopen inputs including the ancestor. OriginTurn is only a locator.
fn comparable(v: &Verified) -> Option<Vec<String>> {
    let records = v.data.native_candidate().ok()?;
    v.member.original.as_ref()?.verified_media(records)?;
    if v.member.masked != 0 || !v.data.degraded().is_empty() {
        return None;
    }
    // The original seal was checked above. Only normalize the native ID and
    // the inheritance locator, which Fork validates independently.
    let mut result = vec![];
    groups(v, |turn, records| {
        let mut t = turn.clone();
        t.inherited = None;
        let mut group = json!(records);
        for record in group.as_array_mut()? {
            if let Some(id) = record["event"].get_mut("threadId") {
                if *id != v.member.thread {
                    return None;
                }
                *id = Value::Null;
            }
        }
        result.push(digest(json!([t, group])));
        Some(())
    })?;
    (!result.is_empty()).then_some(result)
}

pub(in crate::restore) struct Fork<'a> {
    pub ancestor: &'a Verified,
    pub main: &'a Verified,
    pub incoming: &'a Verified,
}

impl Fork<'_> {
    fn proof(&self) -> Option<Value> {
        let base = self.ancestor;
        let version = &base.proof.version;
        let prefix = comparable(base)?;
        let turns = base.member.info.turns.as_ref()?;
        let check = |v: &Verified| {
            let src = &v.proof.version;
            let same = src.device == version.device
                && src.dataset == version.dataset
                && v.member.thread == base.member.thread;
            if same
                && (v.proof.generation <= base.proof.generation
                    || v.proof.sync != base.proof.sync
                    || v.proof.native != base.proof.native)
            {
                return None;
            }
            let hashes = comparable(v)?;
            if !hashes.starts_with(&prefix) || hashes.len() <= prefix.len() {
                return None;
            }
            let all = v.member.info.turns.as_ref()?;
            for (t, old) in all.iter().zip(turns) {
                let expected = if same {
                    old.inherited.clone()
                } else {
                    Some(old.inherited.clone().unwrap_or_else(|| OriginTurn {
                        dataset: version.dataset.clone(),
                        device: version.device.clone(),
                        snapshot: version.snapshot.clone(),
                        thread: base.member.thread.clone(),
                        turn: old.id.clone(),
                    }))
                };
                if t.inherited != expected {
                    return None;
                }
            }
            if all[prefix.len()..].iter().any(|t| t.inherited.is_some()) {
                return None;
            }
            Some(hashes)
        };
        let left = check(self.main)?;
        let right = check(self.incoming)?;
        if self.main.member.thread == self.incoming.member.thread
            && self.main.proof.version.device == self.incoming.proof.version.device
            && self.main.proof.version.dataset == self.incoming.proof.version.dataset
        {
            return None;
        }
        if relation(prefix.len(), &left, &right)? != Decision::KeepLocalAndRemoteSide {
            return None;
        }
        // A transitive locator alone cannot authenticate an earlier logical owner.
        if turns.iter().any(|t| t.inherited.is_some()) {
            return None;
        }
        let logical = &base.member.thread;
        Some(json!({"logical":logical,"main":self.main.member.thread,
            "ancestor":digest(json!([base.proof,base.member.thread,prefix]))}))
    }
}

impl Route {
    // Caller holds the Restore locks and rechecks both selection and main
    // before and after this operation. Never create a native attachment here.
    pub(in crate::restore) fn preserve(
        &self,
        platform: Platform,
        dir: &Path,
        fork: &Fork<'_>,
        association: &Value,
        cross: &str,
        (source, root): (&Local, &Path),
    ) -> Option<Value> {
        let v = fork.incoming;
        let ver = &v.proof.version;
        let thread = &v.member.thread;
        if association[0] != json!(v.proof)
            || association[4] != *thread
            || self.base != series(&ver.dataset, thread)
        {
            return None;
        }
        if !self.peer.is_null() || self.reverse {
            return None;
        }
        let mut side = fork.proof()?;
        let hashes = history(v)?;
        for prior in &self.sides {
            let old = &prior["side"];
            if old["logical"] != side["logical"]
                || old["main"] != side["main"]
                || old["ancestor"] != side["ancestor"]
            {
                return None;
            }
            if prior["association"] != *association {
                let before = prior["turnHashes"].as_array()?;
                let after = hashes.as_array()?;
                let generation = prior["association"][0]["generation"].as_u64()?;
                let order = generation.cmp(&(v.proof.generation as u64));
                if order.is_eq() || before != after {
                    strict(before, after, order)?;
                }
            } else {
                return (prior["cross"] == cross
                    && prior["turnHashes"] == hashes
                    && prior["replica"] == json!(root)
                    && prior["selection"] == v.selection)
                    .then(|| prior.clone());
            }
        }
        let objects = single::closure(source, &v.project, &v.member, &v.data)?;
        let manifest = receive(platform, dir, v, &objects)?;
        side["slot"] = json!(self.received);
        side["manifest"] = json!(ObjectRef::seal(&manifest));
        let saved = json!({"selection":v.selection,"replica":root,"v":2,"registered":true,"received":true,"side":side,
            "turnHashes":hashes,"association":association,"cross":cross});
        let key = association_key(ver, thread);
        let path = dir.join(format!("restore-{key}"));
        (platform.files.absent)(&path).ok()?.then_some(())?;
        persist(
            platform,
            &path.with_extension("scope"),
            &json!([ver, thread]),
        )?;
        self.reserve(platform, &path, &saved, Some(manifest))?;
        verify_received(
            &archive(platform, dir, false)?,
            &self.slot(self.received),
            association,
            &hashes,
        )?;
        Some(saved)
    }
}
