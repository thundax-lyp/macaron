//! Compare immutable handoffs under the existing home, binding and host locks.
//! A package and a replica share the same source identity and record evidence.
use super::*;

pub(super) fn history(v: &Verified) -> Option<Value> {
    let turns = v.member.info.turns.as_ref()?;
    let mut records = v.data.query().iter().peekable();
    let mut hashes = Vec::new();
    for turn in turns {
        let mut group = vec![];
        while records.peek().is_some_and(|r| r.event["turnId"] == turn.id) {
            group.push(records.next()?);
        }
        if group.is_empty() {
            return None;
        }
        hashes.push(digest(json!([turn, group])));
    }
    records.next().is_none().then(|| json!(hashes))
}

#[derive(PartialEq, Serialize)]
pub(super) struct Route {
    pub key: String,
    pub native: Uuid,
    base: String,
    derived: String,
    received: usize,
    local_slots: usize,
    pub peer: Value,
    pub prior: Vec<Value>,
    pub base_owned: bool,
    pub reverse: bool,
}

pub(super) fn series(dataset: &str, thread: &str) -> String {
    digest(json!(["single-v1", dataset, thread]))
}

// Only the identity that reproduces the operation filename can scope a fault.
pub(super) fn matches_scope(formal: bool, key: &str, version: &VersionRef, thread: &str) -> bool {
    if formal {
        return key == association_key(version, thread);
    }
    let first = series(&version.dataset, thread);
    key == first || key == digest(json!(["single-v2", first, version.snapshot]))
}

pub(super) fn receipt(
    path: &Path,
    intent: &Value,
    formal: bool,
    key: &str,
    snapshot: &str,
) -> Option<Value> {
    let id = read_setup(&path.with_extension("created")).ok()?;
    Uuid::parse_str(id.as_str()?).ok()?;
    let pair = json!([intent, id]);
    let payload = digest(pair.clone());
    let ready = read_setup(&path.with_extension("ready")).ok()?;
    let owner = if formal {
        if intent["v"] != 2
            || ready != pair
            || read_setup(&path.with_extension("handed")).ok()? != payload
        {
            return None;
        }
        Uuid::parse_str(intent["key"].as_str()?).ok()?.to_string()
    } else {
        if ready != json!({"target":id,"payload":payload})
            || read_setup(&path.with_extension(snapshot)).ok()? != json!([ready, intent["sha256"]])
        {
            return None;
        }
        key.to_owned()
    };
    Some(json!([id, owner, payload]))
}

pub(super) fn check_registration(
    registered: HashSet<String>,
    found: HashSet<String>,
    slots: std::collections::BTreeMap<usize, Value>,
    in_place: std::collections::BTreeMap<usize, Value>,
) -> Option<()> {
    (registered == found && slots.into_iter().eq(in_place.into_values().enumerate())).then_some(())
}

impl Restore<'_> {
    pub(super) fn route(
        &self,
        dir: &Path,
        association: &Value,
        history: &Value,
        cross: &str,
        package: bool,
    ) -> Option<Route> {
        let proof: Completion = serde_json::from_value(association[0].clone()).ok()?;
        let v = &proof.version;
        let base = series(&v.dataset, self.replica.thread);
        let next = |snapshot: &str| digest(json!(["single-v2", base, snapshot]));
        let mut route = Route {
            key: base.clone(),
            native: Uuid::from_bytes(
                Sha256::digest(self.replica.operation_key(v))[..16]
                    .try_into()
                    .ok()?,
            ),
            base: base.clone(),
            received: 0,
            local_slots: 0,
            derived: next(&v.snapshot),
            peer: Value::Null,
            prior: vec![],
            base_owned: false,
            reverse: false,
        };
        let mut entries = std::fs::read_dir(dir)
            .ok()?
            .map(|e| e.map(|x| x.path()))
            .collect::<std::result::Result<Vec<_>, _>>()
            .ok()?;
        entries.sort();
        // A per-session register survives loss of a complete restore-* or
        // single-* family, including an intermediate version of either kind.
        let prefix = format!("confirmation-series-{base}-");
        // In-place restores need no second copy of the archive. Keep a
        // separate ordered record even when there is no received manifest.
        let local_prefix = format!("confirmation-local-{base}-");
        let mut slots = std::collections::BTreeMap::new();
        let mut in_place = std::collections::BTreeMap::new();
        let mut registered = HashSet::new();
        let mut found = HashSet::new();
        let mut chain = std::collections::BTreeMap::new();
        let mut received = std::collections::BTreeMap::new();
        let mut exact = false;
        for path in entries {
            if let Some(index) = path
                .file_name()?
                .to_str()
                .and_then(|n| n.strip_prefix(&local_prefix))
            {
                let slot: usize = index.parse().ok()?;
                if slot.to_string() != index {
                    return None;
                }
                slots.insert(slot, read_setup(&path).ok()?);
                continue;
            }
            if let Some(id) = path
                .file_name()?
                .to_str()
                .and_then(|n| n.strip_prefix(&prefix))
            {
                if read_setup(&path).ok()? != id {
                    return None;
                }
                registered.insert(id.to_owned());
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            let formal = name.starts_with("restore-");
            let Some(key) = name.strip_prefix(if formal { "restore-" } else { "single-" }) else {
                continue;
            };
            if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            // A complete intent is visited once, independently of its sidecars.
            let root = path.with_extension("");
            if path.extension().is_some() && !absent(&root).ok()? {
                continue;
            }
            // Only a scope whose identity recomputes the filename can isolate
            // a torn write from another session. Never trust a bare owner hint.
            let scope = path.with_extension("scope");
            if !absent(&scope).ok()? {
                let matches = |(version, thread): &(VersionRef, String)| {
                    matches_scope(formal, key, version, thread)
                };
                let hint = read_setup(&scope)
                    .ok()
                    .and_then(|x| serde_json::from_value(x).ok())
                    .filter(matches);
                let damaged = hint.is_none();
                let (version, thread) = hint.or_else(|| {
                    let record = read_setup(&root).ok()?;
                    let a = &record["association"];
                    Some((
                        serde_json::from_value(a[0]["version"].clone()).ok()?,
                        a[4].as_str()?.to_owned(),
                    ))
                    .filter(matches)
                })?;
                if version.dataset != v.dataset || thread != self.replica.thread {
                    continue;
                }
                if damaged || absent(&root).ok()? {
                    return None;
                }
            }
            if let Some(ext) = path.extension() {
                if (matches!(ext.to_str()?, "created" | "ready" | "handed")
                    || Uuid::parse_str(ext.to_str()?).is_ok())
                    && absent(&path.with_extension("")).ok()?
                {
                    return None;
                }
                continue;
            }
            let saved = read_setup(&path).ok()?;
            let a = if saved.is_array() {
                &saved
            } else {
                &saved["association"]
            };
            if a.is_null() {
                if key == base {
                    if saved["version"] != v.snapshot || saved["cross"] != cross || exact {
                        return None;
                    }
                    route.base_owned = true;
                    exact = true;
                    if !package {
                        route.peer = receipt(&path, &saved, false, key, &v.snapshot)?;
                    }
                } else if formal {
                    return None;
                }
                continue;
            }
            let old: Completion = serde_json::from_value(a[0].clone()).ok()?;
            if !absent(&scope).ok()? && read_setup(&scope).ok()? != json!([old.version, a[4]]) {
                return None;
            }
            if old.version.dataset != v.dataset || a[4] != self.replica.thread {
                if key == base {
                    return None;
                }
                continue;
            }
            if saved["registered"] == true {
                let id = digest(saved.clone());
                if saved["received"] == false
                    && in_place.insert(old.generation, json!(id)).is_some()
                {
                    return None;
                }
                found.insert(id);
            }
            let snap = &old.version.snapshot;
            if formal {
                if key != self.replica.operation_key(&old.version) {
                    return None;
                }
            } else if key == base {
                route.base_owned = true;
            } else if key != next(snap) {
                return None;
            }
            if old.version.device != v.device
                || old.sync != proof.sync
                || old.native != proof.native
                || a.as_array()?[1..] != association.as_array()?[1..]
            {
                return None;
            }
            if saved["received"] == true
                && received
                    .insert(old.generation, (a.clone(), saved["turnHashes"].clone()))
                    .is_some()
            {
                return None;
            }
            if snap == &v.snapshot {
                if exact || a != association || (!saved.is_array() && saved["cross"] != cross) {
                    return None;
                }
                exact = true;
                if formal != package {
                    if !formal {
                        route.key = key.to_owned();
                    }
                    continue;
                }
                route.peer = receipt(&path, &saved, formal, key, snap)?;
                continue;
            }
            let link = receipt(&path, &saved, formal, key, snap)?;
            if link[0] == self.replica.thread
                || chain
                    .insert(
                        old.generation,
                        (saved["turnHashes"].as_array()?.clone(), link),
                    )
                    .is_some()
            {
                return None;
            }
        }
        route.local_slots = slots.len();
        check_registration(registered, found, slots, in_place)?;
        // Immutable manifests occupy consecutive slots per source thread.
        // A surviving manifest beyond the handoffs blocks even an unknown
        // snapshot (a standalone package has no catalog of earlier IDs).
        route.received = received.len();
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let root = crate::setup::state_path(dir, &config, "received")?;
        if !absent(&root).ok()? {
            let store = archive(dir, false)?;
            for (slot, (a, hashes)) in received.into_values().enumerate() {
                verify_received(&store, &route.slot(slot), &a, &hashes)?;
            }
            if !matches!(
                store.get(&route.slot(route.received)),
                Err(Storage::Missing)
            ) {
                return None;
            }
        } else if route.received != 0 {
            return None;
        }
        if (!exact || !route.peer.is_null()) && !chain.is_empty() {
            route.key = next(&v.snapshot);
        }
        if !route.peer.is_null() && route.peer[0] == self.replica.thread {
            return None;
        }
        if chain.is_empty() {
            return Some(route);
        }
        // Remote replicas retain their previous single-version boundary.
        let setup = &association[1]["setup"];
        if setup.get("git").is_some() || setup.get("s3").is_some() {
            return None;
        }
        let current = history.as_array()?;
        if current.is_empty() {
            return None;
        }
        let mut previous: &[Value] = &[];
        for (generation, (turns, link)) in &chain {
            if !turns.starts_with(previous) || turns.len() == previous.len() {
                return None;
            }
            previous = turns;
            match generation.cmp(&proof.generation) {
                std::cmp::Ordering::Less
                    if current.starts_with(turns) && current.len() > turns.len() =>
                {
                    route.prior.push(link.clone());
                }
                std::cmp::Ordering::Greater
                    if turns.starts_with(current) && turns.len() > current.len() =>
                {
                    if !exact {
                        route.peer = link.clone();
                        route.reverse = true;
                    }
                }
                _ => return None,
            }
        }
        Some(route)
    }
}

impl Route {
    fn slot(&self, index: usize) -> Key {
        Key::Named(format!("received-{}-{index}", self.base))
    }

    pub fn reserve(&self, path: &Path, intent: &Value, manifest: Option<Vec<u8>>) -> Option<()> {
        if intent["received"] != manifest.is_some() {
            return None;
        }
        let id = digest(intent.clone());
        if let Some(bytes) = manifest {
            let mut store = archive(path.parent()?, false)?;
            put_checked(&mut store, self.slot(self.received), &bytes).ok()?;
        } else {
            let slot = path.with_file_name(format!(
                "confirmation-local-{}-{}",
                self.base, self.local_slots
            ));
            persist(&slot, &json!(id))?;
        }
        let register = path.with_file_name(format!("confirmation-series-{}-{id}", self.base));
        persist(&register, &json!(id))?;
        persist(path, intent)
    }

    pub fn available<T: Transport>(&self, c: &Client<T>) -> bool {
        let free = |k: &str| single::unclaimed(c, k) == Some(true);
        (self.base_owned || free(&self.base))
            && free(&self.derived)
            && free(&self.native.to_string())
    }
    pub fn hold<T: Transport>(
        &self,
        writing: bool,
        connect: &mut impl FnMut() -> Option<Client<T>>,
        project: &str,
        cwd: &Path,
        roots: &Value,
    ) -> Option<Option<Client<T>>> {
        if !writing || self.prior.is_empty() || !self.peer.is_null() {
            return Some(None);
        }
        // Keep this dedicated server alive across the new target's reconnect.
        let guard = connect()?;
        for link in &self.prior {
            single::reuse(&guard, link, project, cwd, json!({}))?;
            if !guard.restore_trust_safe(cwd) {
                return None;
            }
            let resumed=guard.restore_rpc("thread/resume",json!({"threadId":link[0],"projectId":project,"cwd":cwd,"runtimeWorkspaceRoots":roots})).ok()?;
            let id = NativeThreadId(link[0].as_str()?.into());
            if resumed["runtimeWorkspaceRoots"] != *roots
                || !recovery::unchanged(&resumed["thread"], &id, project, cwd, true)
            {
                return None;
            }
        }
        Some(Some(guard))
    }
    pub fn check<T: Transport>(
        &self,
        guard: &Option<Client<T>>,
        project: &str,
        cwd: &Path,
    ) -> Option<()> {
        if let Some(client) = guard {
            for link in &self.prior {
                let id = NativeThreadId(link[0].as_str()?.into());
                if !recovery::unchanged(&client.read(&id).ok()?["thread"], &id, project, cwd, true)
                {
                    return None;
                }
                single::reuse(client, link, project, cwd, json!({}))?;
            }
        }
        Some(())
    }
}

// Private receiving archive. Reuse the publisher's immutable segments and media,
// never import its head, configuration, reading grants or device identity.
pub(super) fn receive(
    dir: &Path,
    v: &Verified,
    objects: &std::collections::BTreeMap<String, String>,
) -> Option<Vec<u8>> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut archive = archive(dir, true)?;
    for (digest, encoded) in objects {
        let raw = STANDARD.decode(encoded).ok()?;
        if &format!("{:x}", Sha256::digest(&raw)) != digest {
            return None;
        }
        put(&mut archive, &raw).ok()?;
    }
    let reopened = crate::redaction::reopen(
        &archive,
        &v.member.receipt,
        &source(&v.member.thread, &v.proof.version.snapshot),
    )
    .ok()?;
    if !reopened.degraded().is_empty()
        || single::closure(&archive, &v.project, &v.member, &reopened)? != *objects
    {
        return None;
    }
    encode(&(&v.proof, &v.project, &v.member)).ok()
}
pub(super) fn archive(dir: &Path, create: bool) -> Option<Local> {
    let config = read_setup(&dir.join("setup.json")).ok()?;
    let root = crate::setup::state_path(dir, &config, "received")?;
    if create && absent(&root).ok()? {
        crate::local::create_dir(&root).ok()?;
    }
    private(&root).ok()?;
    let mut archive = Local::open(&root).ok()?;
    if config["encrypted"] == true {
        archive.codec = Some(Local::repository(Path::new(config["target"].as_str()?), dir)?.codec?);
    } else if config["encrypted"] != false {
        return None;
    }

    Some(archive)
}
pub(super) fn received_header(
    store: &Local,
    key: &Key,
    a: &Value,
) -> Option<(Completion, ProjectInfo, Member, ObjectRef)> {
    let proof: Completion = serde_json::from_value(a[0].clone()).ok()?;
    let thread = a[4].as_str()?;
    let raw = store.get(key).ok()?;
    let (saved, project, member): (Completion, ProjectInfo, Member) = decode(&raw).ok()?;
    if json!(saved) != a[0] || member.thread != thread {
        return None;
    }
    Some((proof, project, member, ObjectRef::seal(&raw)))
}
fn verify_received(store: &Local, key: &Key, a: &Value, hashes: &Value) -> Option<()> {
    let (proof, project, member, head) = received_header(store, key, a)?;
    let thread = a[4].as_str()?;
    let data = crate::redaction::reopen(
        store,
        &member.receipt,
        &source(thread, &proof.version.snapshot),
    )
    .ok()?;
    if !data.degraded().is_empty() {
        return None;
    }
    single::closure(store, &project, &member, &data)?;
    let v = Verified {
        proof,
        project,
        member,
        data,
        head,
        selection: Value::Null,
    };
    (history(&v)? == *hashes).then_some(())
}
