//! Compare immutable handoffs under the existing home, binding and host locks.
//! A package and a replica share the same source identity and record evidence.
use super::*;

use crate::lineage::{classify, Decision};
use crate::objects::Record;

fn groups(v: &Verified, mut visit: impl FnMut(&TurnInfo, &[Record]) -> Option<()>) -> Option<()> {
    let mut rest = v.data.query();
    let mut ids = HashSet::new();
    for turn in v.member.info.turns.as_ref()? {
        let n = rest
            .iter()
            .take_while(|r| r.event["turnId"] == turn.id)
            .count();
        if n == 0 || !ids.insert(&turn.id) {
            return None;
        }
        let (group, tail) = rest.split_at(n);
        visit(turn, group)?;
        rest = tail;
    }
    rest.is_empty().then_some(())
}

// Same-device order is checked on the unmodified turn and record digests.
pub(super) fn history(v: &Verified) -> Option<Value> {
    let mut hashes = vec![];
    groups(v, |turn, group| {
        hashes.push(digest(json!([turn, group])));
        Some(())
    })?;
    Some(json!(hashes))
}

fn relation<T: PartialEq>(base: usize, a: &[T], b: &[T]) -> Option<Decision> {
    let shared = a.iter().zip(b).take_while(|(l, r)| l == r).count();
    (shared >= base).then_some(())?;
    classify(base, a.len(), b.len(), shared).ok()
}

fn strict(a: &[Value], b: &[Value], order: std::cmp::Ordering) -> Option<bool> {
    match (order, relation(0, a, b)?) {
        (std::cmp::Ordering::Less, Decision::ExtendLocal { .. }) => Some(true),
        (std::cmp::Ordering::Greater, Decision::KeepLocal { .. }) => Some(false),
        _ => None,
    }
}

pub(super) fn received_key(base: &str, slot: usize) -> Key {
    Key::Named(format!("received-{base}-{slot}"))
}

#[derive(PartialEq, Serialize)]
pub(super) struct Route {
    pub key: String,
    pub native: Uuid,
    base: String,
    derived: String,
    received: usize,
    local_slots: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sides: Vec<Value>,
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

pub(super) fn side_slot(path: &Path, formal: bool, saved: &Value) -> Option<usize> {
    let side = &saved["side"];
    if !formal
        || saved.as_object()?.len() != 9
        || !Path::new(saved["replica"].as_str()?).is_absolute()
        || saved["selection"][1] != saved["association"][0]
        || saved["selection"][2] != saved["association"][4]
        || saved["v"] != 2
        || saved["registered"] != true
        || saved["received"] != true
        || side.as_object()?.len() != 5
        || side["main"].as_str()?.is_empty()
        || side["logical"].as_str()?.is_empty()
        || side["ancestor"].as_str()?.len() != 64
        || saved["cross"].as_str()?.is_empty()
        || ["created", "ready", "handed"]
            .iter()
            .any(|ext| absent(&path.with_extension(ext)).ok() != Some(true))
    {
        return None;
    }
    side["slot"].as_u64()?.try_into().ok()
}
pub(super) fn check_side(store: &Local, key: &Key, saved: &Value) -> Option<Verified> {
    let v = verify_received(store, key, &saved["association"], &saved["turnHashes"])?;
    (json!(v.head) == saved["side"]["manifest"]).then_some(v)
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
            sides: vec![],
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
        let mut sides = std::collections::BTreeMap::new();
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
            if saved.get("side").is_some() {
                let slot = side_slot(&path, formal, &saved)?;
                if absent(&scope).ok()?
                    || (snap == &v.snapshot
                        && (package
                            || a != association
                            || saved["cross"] != cross
                            || saved["turnHashes"] != *history))
                    || sides.insert(slot, saved).is_some()
                {
                    return None;
                }
                continue;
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
            for (slot, saved) in sides {
                if slot != route.received {
                    return None;
                }
                let key = route.slot(slot);
                check_side(&store, &key, &saved)?;
                route.sides.push(saved);
                route.received += 1;
            }
            if !matches!(
                store.get(&route.slot(route.received)),
                Err(Storage::Missing)
            ) {
                return None;
            }
        } else if route.received != 0 || !sides.is_empty() {
            return None;
        }
        // Never consume a side receipt as a native handoff.
        if !route.sides.is_empty() && package && !exact {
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
            strict(previous, turns, std::cmp::Ordering::Less)?;
            previous = turns;
            if strict(turns, current, generation.cmp(&proof.generation))? {
                route.prior.push(link.clone());
            } else if !exact {
                route.peer = link.clone();
                route.reverse = true;
            }
        }
        Some(route)
    }
}

impl Route {
    fn slot(&self, index: usize) -> Key {
        received_key(&self.base, index)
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
// Positive evidence only. Other versions in the series do not imply a handoff.
pub(super) fn received_version(dir: &Path, proof: &Completion, thread: &str) -> bool {
    let Some(store) = archive(dir, false) else {
        return false;
    };
    let base = series(&proof.version.dataset, thread);
    // Count verified registrations, never a slot number supplied by a record.
    let prefix = format!("confirmation-series-{base}-");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let count = entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|n| n.strip_prefix(&prefix)) else {
                return false;
            };
            id.len() == 64
                && id
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                && read_setup(&entry.path()).is_ok_and(|v| v == id)
        })
        .count();
    for slot in 0..count {
        let Ok(raw) = store.get(&received_key(&base, slot)) else {
            continue;
        };
        if decode::<(Completion, ProjectInfo, Member)>(&raw)
            .is_ok_and(|(saved, _, member)| member.thread == thread && json!(saved) == json!(proof))
        {
            return true;
        }
    }
    false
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
fn verify_received(store: &Local, key: &Key, a: &Value, hashes: &Value) -> Option<Verified> {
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
    (history(&v)? == *hashes).then_some(v)
}

// Inputs must be independently reopened under the current selection, including
// the ancestor. OriginTurn is a locator, never a grant or proof by itself.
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

pub(super) struct Fork<'a> {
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
    pub(super) fn preserve(
        &self,
        dir: &Path,
        fork: &Fork<'_>,
        association: &Value,
        cross: &str,
        source: &Local,
        root: &Path,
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
        let manifest = receive(dir, v, &objects)?;
        side["slot"] = json!(self.received);
        side["manifest"] = json!(ObjectRef::seal(&manifest));
        let saved = json!({"selection":v.selection,"replica":root,"v":2,"registered":true,"received":true,"side":side,
            "turnHashes":hashes,"association":association,"cross":cross});
        let key = association_key(ver, thread);
        let path = dir.join(format!("restore-{key}"));
        absent(&path).ok()?.then_some(())?;
        persist(&path.with_extension("scope"), &json!([ver, thread]))?;
        self.reserve(&path, &saved, Some(manifest))?;
        verify_received(
            &archive(dir, false)?,
            &self.slot(self.received),
            association,
            &hashes,
        )?;
        Some(saved)
    }
}

// Only the selected slot can authorize a read. A torn later reservation
// freezes further writes without hiding an earlier complete receipt.
pub(super) fn verified_side(dir: &Path, association: &Value) -> Option<(Local, Verified)> {
    let ver: VersionRef = serde_json::from_value(association[0]["version"].clone()).ok()?;
    let thread = association[4].as_str()?;
    let path = dir.join(format!("restore-{}", association_key(&ver, thread)));
    let saved = read_setup(&path).ok()?;
    let slot = side_slot(&path, true, &saved)?;
    let base = series(&ver.dataset, thread);
    let id = digest(saved.clone());
    if saved["association"] != *association
        || read_setup(&path.with_extension("scope")).ok()? != json!([ver, thread])
        || read_setup(&dir.join(format!("confirmation-series-{base}-{id}"))).ok()? != id
    {
        return None;
    }
    let store = archive(dir, false)?;
    let key = received_key(&base, slot);
    let v = check_side(&store, &key, &saved)?;
    Some((store, v))
}
pub(super) fn read_side(
    dir: &Path,
    association: &Value,
    live: impl Fn() -> bool,
) -> Option<(published::History, Value)> {
    live().then_some(())?;
    let (store, v) = verified_side(dir, association)?;
    let (media, unindexed) = resources(&v, &store)?;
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

pub(super) struct Branch {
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
    pub(super) fn branch(
        &self,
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
        let incoming = self.replica.verify(dir, restore_purpose(include))?;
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
        let policy = sources::Policy::load(dir)?;
        if policy.dataset() != ver.dataset {
            return None;
        }
        let thread = match back {
            Some(o) => o.thread.as_str(),
            None => prior?[0].as_str()?,
        };
        let root = Path::new(cfg["target"].as_str()?);
        let sync = p.binding["project"]["syncId"].as_str()?;
        let store = Local::repository(root, dir)?;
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
            root,
            thread,
            snapshot: &latest.snapshot,
        };
        replica.read(dir)?;
        let main = replica.verify(dir, Purpose::Restore)?;
        if &main.proof.version != latest
            || main.proof.sync != sync
            || main.proof.native != p.project
            || main.member.original.as_ref()?.cwd != p.cwd.to_str()?
        {
            return None;
        }
        let o = back.cloned().or_else(|| origin(&main))?;
        let mut base = Replica {
            root,
            thread: &o.thread,
            snapshot: &o.snapshot,
        };
        let auth = read_setup(&base.read_key(dir)?).ok()?;
        let intent;
        if back.is_none() {
            // Reopen only the native handoff that produced this published target.
            let proof: Completion = serde_json::from_value(auth["selection"][1].clone()).ok()?;
            let key = base.operation_key(&proof.version);
            let path = dir.join(format!("restore-{key}"));
            intent = read_setup(&path).ok()?;
            if receipt(&path, &intent, true, &key, &o.snapshot)? != *prior?
                || intent["association"][0] != json!(proof)
                || intent["association"][1] != p.binding
                || intent["association"][4] != o.thread
            {
                return None;
            }
            base.root = Path::new(intent["replica"].as_str()?);
        }
        if auth["binding"] != p.binding || auth["root"] != json!(fingerprint(base.root).ok()?) {
            return None;
        }
        let same_source = back.is_none()
            && o.device == ver.device
            && o.dataset == ver.dataset
            && o.thread == self.replica.thread;
        let ancestor = base.verify(dir, restore_purpose(include && same_source))?;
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
        base.read(dir)?;
        if read_setup(&base.read_key(dir)?).ok()? != auth || ancestor.selection != auth["selection"]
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
