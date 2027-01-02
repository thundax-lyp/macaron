use macaron_core::storage::local::Platform;
// Sync alone may supersede a continued handoff. Bind every retired native
// thread to its exact observed history so a later edit cannot disappear.
use super::*;
pub(super) use crate::lineage::extension;
use crate::{capture::History, session::TurnInfo};

#[derive(Serialize)]
pub(super) struct Increment {
    // Header [project, logical ID, publication, business, handoff],
    // then retired targets, prefix length and [common name digest, pending peer].
    pub(super) row: Value,
    pub(super) recovery: bool,
    pub(super) consumed: Option<(VersionRef, usize)>,
    previous: Vec<TurnInfo>,
    retired: BTreeMap<String, String>,
    pub(super) active: String,
    #[serde(skip)]
    pub(super) name: Option<String>,
    pub(super) stamp: String,
    pub(super) receive: bool,
}

pub(super) fn stamp(h: &History) -> Option<String> {
    Some(format!(
        "{:x}",
        Sha256::digest(
            bytes(&json!([
                h.metadata["id"],
                h.metadata["projectId"],
                h.metadata["cwd"],
                h.metadata["forkedFromId"],
                thread_info(h).ok()?,
                h.entries
            ]))
            .ok()?
        )
    ))
}

pub(super) fn original(store: &Local, s: &Snapshot, id: &str) -> Option<Vec<Value>> {
    let m = s.members().iter().find(|m| m.thread == id)?;
    let copy = crate::redaction::reopen(store, &m.receipt, &source(id, &s.snapshot)).ok()?;
    let records = copy.native_candidate().ok()?;
    m.original.as_ref()?.verified_media(records)?;
    if !copy.degraded().is_empty() || m.masked != 0 || records.iter().any(|r| !r.assets.is_empty())
    {
        return None;
    }
    Some(records.iter().map(|r| r.event.clone()).collect())
}

pub(super) fn member_turns<'a>(s: &'a Snapshot, id: &str) -> Option<&'a [TurnInfo]> {
    s.members()
        .iter()
        .find(|m| m.thread == id)?
        .info
        .turns
        .as_deref()
}

fn scope<'a>((v, s): (&'a VersionRef, &'a Snapshot), threads: &'a [&'a str]) -> Option<Scope<'a>> {
    Some(Scope {
        dataset: &v.dataset,
        device: v.device.parse().ok()?,
        sync_id: &s.sync_id,
        native_project: &s.native_project,
        threads,
    })
}

fn reopen(store: &Local, scope: &Scope<'_>, v: &VersionRef) -> Option<Snapshot> {
    let s = load(store, scope, v).ok()?;
    (s.skipped == 0 && s.project.archived != Some(true)).then_some(s)
}

pub(super) fn read_row(
    platform: Platform,
    dir: &Path,
    dataset: &str,
    sync: &str,
    id: &str,
) -> Option<Value> {
    let identity = platform.open(dir.join("identity")).ok()?;
    let head = identity
        .read_ref(&baseline(platform, dir, dataset, sync, id)?)
        .ok()?;
    let raw = identity.get(&head.object).ok()?;
    let row: Value = decode(&raw).ok()?;
    (ObjectRef::seal(&raw).key() == head.object && row[0] == sync && row[1] == id).then_some(row)
}

fn through(store: &Local, scope: &Scope<'_>, tip: &VersionRef) -> Option<Vec<VersionRef>> {
    let mut versions = crate::repository::versions(store, scope).ok()?;
    versions.truncate(versions.iter().position(|x| x == tip)? + 1);
    Some(versions)
}

fn canonical_events(h: &History, active: &str, id: &str) -> Option<Vec<Value>> {
    let mut events = h.entries.iter().flatten().cloned().collect::<Vec<_>>();
    for e in &mut events {
        if let Some(key) = e.get_mut("threadId") {
            if *key != active {
                return None;
            }
            *key = json!(id);
        }
    }
    Some(events)
}

fn verify_local_extension(
    previous: &[TurnInfo],
    base: &[Value],
    turns: &[TurnInfo],
    events: Vec<Value>,
    offset: usize,
    receive: bool,
) -> Option<()> {
    let start = if offset == previous.len() {
        base.len()
    } else {
        base.iter()
            .position(|e| e["turnId"] == previous[offset].id)?
    };
    if !turns.starts_with(&previous[offset..])
        || !events.starts_with(&base[start..])
        || (receive
            && (turns.len() != previous.len() - offset || events.len() != base.len() - start))
    {
        return None;
    }
    if turns.len() > previous.len() - offset {
        let mut all = previous[..offset].to_vec();
        all.extend_from_slice(turns);
        let mut records = base[..start].to_vec();
        records.extend(events);
        if !extension(previous, &all, base, &records)? {
            return None;
        }
    }
    Some(())
}

impl Increment {
    pub(super) fn plan<T: Native>(
        platform: Platform,
        client: &T,
        dir: &Path,
        store: &Local,
        local: (&VersionRef, &Snapshot),
        peer: (&VersionRef, &Snapshot),
        (id, p): (&str, &Project),
    ) -> Option<Self> {
        let threads = &[id];
        let own = scope(local, threads)?;
        let foreign = scope(peer, threads)?;
        let (v, s) = local;
        let (remote, r) = peer;
        let row = read_row(platform, dir, &v.dataset, &s.sync_id, id)?;
        // Replay only the immediately preceding plan. The caller verifies the
        // entire projected history against the published tip before selection.
        let recovery = row[2] != json!(v);
        let tip_turns = member_turns(s, id)?;
        let prior;
        let (v, s) = if recovery {
            let versions = crate::repository::versions(store, &own).ok()?;
            let [.., last, current] = versions.as_slice() else {
                return None;
            };
            if current != v || row[2] != json!(last) {
                return None;
            }
            prior = (last.clone(), reopen(store, &own, last)?);
            (&prior.0, &prior.1)
        } else {
            (v, s)
        };
        let m = s.members().iter().find(|m| m.thread == id)?;
        if row[3] != json!(m.business) {
            return None;
        }

        // A peer may already have consumed a local append. Validate that
        // append independently before comparing its echo against the tip.
        let local_prefix = if recovery {
            let old = m.info.turns.as_ref()?;
            let new = tip_turns;
            new.starts_with(old)
                && extension(
                    old,
                    new,
                    &original(store, s, id)?,
                    &original(store, local.1, id)?,
                )
                .is_some()
        } else {
            false
        };
        let (v, s) = if local_prefix { local } else { (v, s) };
        let m = s.members().iter().find(|m| m.thread == id)?;
        let retired: BTreeMap<String, String> = serde_json::from_value(row[6].clone()).ok()?;
        let active = row[4][1].as_str().unwrap_or(id).to_owned();

        let mut observed;
        let h = if let Some(h) = p.threads.iter().find(|h| h.metadata["id"] == active) {
            h
        } else {
            observed = client
                .history(&s.native_project, &active, false, None, None)
                .ok()?;
            if !observed.turns.is_empty() || active == id {
                return None;
            }
            observed.archived = Some(false);
            &observed
        };
        if h.archived != Some(false)
            || !h.metadata["forkedFromId"].is_null()
            || h.metadata["cwd"] != m.original.as_ref()?.cwd
            || retired.contains_key(&active)
        {
            return None;
        }

        let previous = m.info.turns.clone()?;
        let base = original(store, s, id)?;

        // A later publication cannot stand in for the handoff we consumed.
        let mut consumed = None;
        let historical;
        let (remote, r) = if recovery && !local_prefix {
            let turns = tip_turns;
            let origin = turns.get(previous.len())?.inherited.as_ref()?;
            if origin.device != remote.device
                || origin.dataset != remote.dataset
                || origin.thread != id
            {
                return None;
            }
            let versions = through(store, &foreign, remote)?;
            let v = versions.iter().find(|v| v.snapshot == origin.snapshot)?;
            historical = (v.clone(), reopen(store, &foreign, v)?);
            let source_turns = member_turns(&historical.1, id)?;
            if !restore::chain::prepared(platform, dir, v, id)?
                || extension(
                    source_turns,
                    turns,
                    &original(store, &historical.1, id)?,
                    &original(store, local.1, id)?,
                )
                .is_none()
            {
                return None;
            }
            consumed = Some((v.clone(), source_turns.len()));
            (&historical.0, &historical.1)
        } else {
            (remote, r)
        };
        let other = original(store, r, id)?;
        let incoming = member_turns(r, id)?;

        let same_parent = row[4][0] == json!(remote);
        let mut receive = false;
        if !same_parent {
            if !row[4].is_null() && row[4][0]["device"] != remote.device {
                return None;
            }
            if incoming.len() < previous.len() {
                extension(incoming, &previous, &other, &base)?;
            } else {
                receive = extension(&previous, incoming, &base, &other)?;
            }
            // The source of a returned turn is the snapshot actually consumed
            // by the peer. Several local publications may precede that read.
            let mut verified = BTreeMap::new();
            for (n, (old, t)) in previous.iter().zip(incoming).enumerate() {
                if let Some(origin) = &old.inherited {
                    if t.inherited.as_ref() != Some(origin)
                        && !(origin.device == remote.device
                            && t.inherited.is_none()
                            && !row[4].is_null())
                    {
                        return None;
                    }
                    continue;
                }
                let origin = t.inherited.as_ref()?;
                if origin.dataset != v.dataset
                    || origin.device != v.device
                    || origin.thread != id
                    || origin.turn != old.id
                {
                    return None;
                }
                if origin.snapshot == v.snapshot {
                    continue;
                }
                if !verified.contains_key(&origin.snapshot) {
                    let versions = through(store, &own, v)?;
                    let source = versions.iter().find(|x| x.snapshot == origin.snapshot)?;
                    let snap = reopen(store, &own, source)?;
                    let turns = member_turns(&snap, id)?;
                    if !previous.starts_with(turns)
                        || !base.starts_with(&original(store, &snap, id)?)
                    {
                        return None;
                    }
                    verified.insert(&origin.snapshot, turns.len());
                }
                if n >= *verified.get(&origin.snapshot)? {
                    return None;
                }
            }
        }

        // A handed target can precede local publication. Finish the exact
        // source first, even if a later append is already visible.
        if receive && !recovery && !restore::chain::prepared(platform, dir, remote, id)? {
            for candidate in through(store, &foreign, remote)?.iter().rev().skip(1) {
                if row[4][0] == json!(candidate) {
                    break;
                }
                if !restore::chain::prepared(platform, dir, candidate, id)? {
                    continue;
                }
                let snap = reopen(store, &foreign, candidate)?;
                let turns = member_turns(&snap, id)?;
                if turns.len() <= previous.len() {
                    break;
                }
                let records = original(store, &snap, id)?;
                if !incoming.starts_with(turns)
                    || !extension(&previous, turns, &base, &records)?
                    || !other.starts_with(&records)
                {
                    return None;
                }
                consumed = Some((candidate.clone(), turns.len()));
                break;
            }
        }
        // Finish the interrupted baseline first. Further peer additions
        // are processed by the next plan with a durable common record.
        if local_prefix {
            receive = false;
        }
        let info = thread_info(h).ok()?;
        if info.title != m.info.title || (recovery && active == id && info.name != m.info.name) {
            return None;
        }
        let turns = info.turns.as_ref()?;
        let offset = if active == id {
            0
        } else {
            usize::try_from(row[7].as_u64()?).ok()?
        };
        if offset > previous.len() {
            return None;
        }
        let events = canonical_events(h, &active, id)?;
        verify_local_extension(&previous, &base, turns, events, offset, receive)?;
        if same_parent && (!base.starts_with(&other) || incoming.len() > previous.len()) {
            return None;
        }

        Some(Self {
            row,
            recovery,
            consumed,
            previous,
            retired,
            name: info.name,
            active,
            stamp: stamp(h)?,
            receive,
        })
    }
    // An intervening peer publication may have accepted our last title
    // before another rename. Compare to that common value, not a stale echo.
    pub(super) fn title_base(
        &self,
        store: &Local,
        peer: (&VersionRef, &Snapshot),
        old: &ThreadInfo,
    ) -> Option<Value> {
        let field = &self.row[8];
        let base = field[0].as_str()?;
        if field[1].is_null() {
            return Some(json!(base));
        }
        let id = self.row[1].as_str()?;
        let threads = &[id];
        let foreign = scope(peer, threads)?;
        let versions = through(store, &foreign, peer.0)?;
        let start = versions.iter().position(|v| json!(v) == field[1])?;
        for version in versions.iter().skip(start + 1) {
            let s = reopen(store, &foreign, version)?;
            let m = s.members().iter().find(|m| m.thread == id)?;
            if m.info.name == old.name {
                extension(
                    member_turns(&s, id)?,
                    member_turns(peer.1, id)?,
                    &original(store, &s, id)?,
                    &original(store, peer.1, id)?,
                )?;
                return Some(title_key(&old.name));
            }
        }
        Some(json!(base))
    }
    pub(super) fn unchanged(&self, platform: Platform, dir: &Path, dataset: &str) -> Option<()> {
        (read_row(
            platform,
            dir,
            dataset,
            self.row[0].as_str()?,
            self.row[1].as_str()?,
        )? == self.row)
            .then_some(())
    }
    pub(super) fn parent(&self) -> Option<VersionRef> {
        serde_json::from_value(self.row[4][0].clone()).ok()
    }
    pub(super) fn saved(&self) -> Value {
        let mut retired = self.retired.clone();
        if self.receive {
            retired.insert(self.active.clone(), self.stamp.clone());
        }
        json!(retired)
    }
    pub(super) fn check(&self, h: &History) -> Option<()> {
        (stamp(h)? == self.stamp && h.metadata["id"] == self.active).then_some(())
    }
    pub(super) fn prune_retired<T: Native>(&self, client: &T, p: &mut Project) -> Option<()> {
        let absent = |id: &str| {
            let mut h = client
                .history(p.metadata["id"].as_str()?, id, false, None, None)
                .ok()?;
            h.archived = Some(false);
            stamp(&h)
        };
        for (id, expected) in &self.retired {
            let now = match p.threads.iter().position(|h| h.metadata["id"] == *id) {
                Some(i) => stamp(&p.threads.remove(i))?,
                None => absent(id)?,
            };
            if now != *expected {
                return None;
            }
        }
        Some(())
    }
    pub(super) fn prune<T: Native>(&self, client: &T, p: &mut Project) -> Option<()> {
        self.prune_retired(client, p)?;
        let Some(i) = p
            .threads
            .iter()
            .position(|h| h.metadata["id"] == self.active)
        else {
            let mut h = client
                .history(p.metadata["id"].as_str()?, &self.active, false, None, None)
                .ok()?;
            h.archived = Some(false);
            return self.check(&h);
        };
        self.check(&p.threads[i])?;
        if self.receive {
            p.threads.remove(i);
        }
        Some(())
    }
    pub(super) fn normalize(&self, h: &mut History, consumed: usize) -> Option<()> {
        if h.turns.len() < self.previous.len() {
            return None;
        }
        for (t, old) in h.turns.iter_mut().zip(&self.previous) {
            if t["id"] != old.id {
                return None;
            }
            t["macaronInherited"] = json!(old.inherited);
        }
        // The verified handoff supplies only the source prefix. Local turns
        // written before publication must form their own complete extension.
        if self.receive && h.turns.len() > consumed {
            let turns = thread_info(h).ok()?.turns?;
            let boundary = h
                .entries
                .get(..consumed)?
                .iter()
                .map(Vec::len)
                .sum::<usize>();
            let events = h.entries.iter().flatten().cloned().collect::<Vec<_>>();
            if !extension(
                turns.get(..consumed)?,
                &turns,
                events.get(..boundary)?,
                &events,
            )? {
                return None;
            }
        }
        Some(())
    }
}

impl Check<'_> {
    pub(crate) fn moved_origin(&self, thread: &str, id: &str) -> Option<&Value> {
        let previous = self.moved_from.as_ref()?;
        self.increments
            .get(thread)?
            .retired
            .contains_key(id)
            .then_some(&previous["project"])
    }
    // A handed target may already have been used. Its native turns must form
    // a strict tail of the exact snapshot delivered by the sealed receipt.
    pub(crate) fn moved_tail<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        id: &str,
        target: &str,
        cwd: &Path,
    ) -> Option<usize> {
        self.moved_from.as_ref()?;
        let (_, s) = self.peer.as_ref()?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let p = live(
            platform,
            client,
            dir,
            self.source,
            &self.policy,
            &self.binding["project"],
        )?;
        let h = p.threads.iter().find(|h| h.metadata["id"] == target)?;
        let prefix = member_turns(s, id)?;
        let info = thread_info(h).ok()?;
        let turns = info.turns.as_deref()?;
        if turns.is_empty()
            || h.archived != Some(false)
            || h.metadata["cwd"] != json!(cwd)
            || turns
                .iter()
                .any(|t| prefix.iter().any(|old| old.id == t.id))
        {
            return None;
        }
        verify_local_extension(
            prefix,
            &original(&store, s, id)?,
            turns,
            canonical_events(h, target, id)?,
            prefix.len(),
            false,
        )?;
        Some(turns.len())
    }
    pub(crate) fn advancing(&self, id: &str) -> bool {
        self.increments.get(id).is_some_and(|i| i.receive)
    }
    pub(crate) fn targets(&self, id: &str) -> Option<Vec<&str>> {
        let i = self.increments.get(id)?;
        Some(
            i.retired
                .keys()
                .chain([&i.active])
                .map(String::as_str)
                .collect(),
        )
    }
    pub(crate) fn verify_target(&self, id: &str, h: &History) -> Option<()> {
        let i = self.increments.get(id)?;
        let key = h.metadata["id"].as_str()?;
        if key == i.active {
            return i.check(h);
        }
        (stamp(h)? == *i.retired.get(key)?).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_prefix_and_new_business_turn_are_both_required() {
        let turn = |id: &str| TurnInfo {
            inherited: None,
            id: id.into(),
            status: "completed".into(),
            started_at: None,
            completed_at: None,
            duration_ms: None,
        };
        let old = [turn("one")];
        let next = [turn("one"), turn("two")];
        let events = |id: &str, text: &str| {
            [
                json!({"turnId":id,"item":{"type":"userMessage","content":[{"type":"text","text":text}]}}),
                json!({"turnId":id,"item":{"type":"agentMessage","text":"reply"}}),
            ]
        };
        let base = events("one", "original");
        let tail = events("two", "next");
        let valid = [base.clone(), tail.clone()].concat();
        assert_eq!(extension(&old, &next, &base, &valid), Some(true));
        assert_eq!(extension(&old, &next, &base, &base), None);
        assert_eq!(extension(&old, &old, &base, &valid), None);
        let rewrite = events("one", "different");
        assert_eq!(extension(&old, &old, &base, &rewrite), None);
        assert_eq!(
            extension(&old, &next, &base, &[rewrite, tail].concat()),
            None
        );
        let masked = |events: &[Value]| {
            use crate::{objects::Record, redaction, segments, storage::Memory};
            let mut store = Memory::default();
            let src = source("t", "s");
            let records = events
                .iter()
                .map(|event| Record {
                    event: event.clone(),
                    assets: vec![],
                })
                .collect::<Vec<_>>();
            let a = segments::encode(src.clone(), &records, 4096).unwrap();
            let mut put = |b: &[u8]| {
                let o = ObjectRef::seal(b);
                store.put(&o.key(), b).unwrap();
                o
            };
            for b in a.segments.iter().chain(&a.messages) {
                put(b);
            }
            let root = put(&a.index.bytes().unwrap());
            let copy =
                redaction::stage(macaron_adapters::PLATFORM, &store, &root, &src, None, false)
                    .unwrap();
            assert!(copy.masked > 0);
            copy.archive.segments
        };
        let a = events("one", "password=AAA");
        let b = events("one", "password=BBB");
        assert!(masked(&a) == masked(&b));
        assert_eq!(
            extension(&old, &next, &a, &[b, events("two", "next")].concat()),
            None
        );
        let mut changed = next.clone();
        changed[0].status = "interrupted".into();
        assert_eq!(extension(&old, &changed, &base, &valid), None);
        let mut partial = next;
        partial[1].status = "failed".into();
        assert_eq!(extension(&old, &partial, &base, &valid), None);
    }
}
