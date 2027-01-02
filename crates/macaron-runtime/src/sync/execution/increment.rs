use macaron_core::storage::local::Platform;
// Sync alone may supersede a continued handoff. Bind every retired native
// thread to its exact observed history so a later edit cannot disappear.
use super::*;
use crate::lineage::extension;
use crate::{capture::History, objects::Record, redaction::Opened};

use macaron_core::sync::baseline::{Interrupted, Prepared};

use crate::session::{check_stamp, stamp};
pub(super) fn original(store: &Local, s: &Snapshot, m: &Member) -> Option<Vec<Value>> {
    let (copy, _) = verification::original(store, &s.snapshot, m)?;
    original_events(&copy, m)
}
pub(super) fn original_events(copy: &Opened, m: &Member) -> Option<Vec<Value>> {
    let records = original_records(copy, m)?;
    Some(records.iter().map(|r| r.event.clone()).collect())
}
pub(super) fn original_records<'a>(copy: &'a Opened, m: &Member) -> Option<&'a [Record]> {
    let records = copy.query();
    (copy.degraded().is_empty() && m.masked == 0 && !Record::has_assets(records)).then_some(records)
}

pub(super) fn read_row(
    platform: Platform,
    dir: &Path,
    dataset: &str,
    sync: &str,
    id: &str,
) -> Option<Option<Baseline>> {
    let identity = platform.open(dir.join("identity")).ok()?;
    let name = baseline(platform, dir, dataset, sync, id)?;
    let prior = identity.baseline(&name, (dataset, sync, id)).ok()?;
    Some(prior.map(|(_, row)| row))
}

fn through(store: &Local, scope: &Scope<'_>, tip: &VersionRef) -> Option<Vec<VersionRef>> {
    let mut versions = crate::repository::versions(store, scope).ok()?;
    versions.truncate(tip.position(&versions)? + 1);
    Some(versions)
}

pub(super) fn canonical_events(h: &History, active: &str, id: &str) -> Option<Vec<Value>> {
    let mut events = h.entries.iter().flatten().cloned().collect::<Vec<_>>();
    for e in &mut events {
        crate::objects::Record::retarget(e, active, Some(id))?;
    }
    Some(events)
}

use crate::lineage::verify_local_extension;

pub(super) fn plan<T: Native>(
    platform: Platform,
    client: &T,
    dir: &Path,
    store: &Local,
    local: (&VersionRef, &Snapshot, &Member),
    peer: (&VersionRef, &Snapshot),
    (row, p): (Option<&Baseline>, &Project),
) -> Option<Increment> {
    let row = row?;
    let id = row.thread();
    let threads = &[id];
    let (v, s, tip) = local;
    let own = scope((v, s), threads)?;
    let foreign = scope(peer, threads)?;
    let (remote, r) = peer;
    if !row.matches(&v.dataset, &s.sync_id, &tip.thread) {
        return None;
    }
    // Replay only the immediately preceding plan. The caller verifies the
    // entire projected history against the published tip before selection.
    let recovery = row.needs_history(v, tip)?;
    let tip_turns = tip.info.turns.as_deref()?;
    let tip_events = original(store, s, tip)?;
    let (versions, prior, prior_events);
    let (v, s, m, base) = if recovery {
        versions = crate::repository::versions(store, &own).ok()?;
        let last = row.predecessor(&versions, v)?;
        prior = own.syncable(store, last)?;
        let member = prior.member(id)?;
        row.matches_member(member).then_some(())?;
        prior_events = original(store, &prior, member)?;
        (last, &prior, member, &prior_events)
    } else {
        (v, s, tip, &tip_events)
    };
    let old = m.info.turns.as_deref()?;
    let interrupted = recovery.then(|| Baseline::interrupted(old, tip_turns, base, &tip_events));
    let (v, s, m, base) = if matches!(interrupted, Some(Interrupted::Local)) {
        (local.0, local.1, tip, &tip_events)
    } else {
        (v, s, m, base)
    };
    let active = row.active();

    let observed;
    let h = if let Some(h) = p.thread(active) {
        h
    } else {
        if active == id {
            return None;
        }
        observed = client
            .history(&s.native_project, active, false, None, None)
            .ok()?
            .active_target(active, false)?;
        &observed
    };
    Increment::check_target(h, &m.original.as_ref()?.cwd)?;

    let previous = m.info.turns.as_ref()?;

    // A later publication cannot stand in for the handoff we consumed.

    let (historical, snap);
    let (remote, incoming, other) = if matches!(interrupted, Some(Interrupted::Peer)) {
        let first = tip_turns.get(previous.len())?;
        let origin = first.inherited.as_ref()?;
        origin.identifies(remote, id, &first.id).then_some(())?;
        historical = through(store, &foreign, remote)?
            .into_iter()
            .find(|v| v.snapshot == origin.snapshot)?;
        restore::chain::prepared(platform, dir, &historical, id)?.then_some(())?;
        snap = foreign.syncable(store, &historical)?;
        let m = snap.member(id)?;
        let turns = m.info.turns.as_deref()?;
        let other = original(store, &snap, m)?;
        crate::lineage::matches_inherited_prefix(
            previous.len(),
            &historical,
            id,
            turns,
            tip_turns,
            &other,
            &tip_events,
        )
        .then_some(())?;
        (&historical, turns, other)
    } else {
        let m = r.member(id)?;
        (remote, m.info.turns.as_deref()?, original(store, r, m)?)
    };

    let evidence = |scope: &Scope<'_>, source: &VersionRef| {
        let mut snap = scope.syncable(store, source)?;
        snap.select(id)?;
        let events = original(store, &snap, snap.members().first()?)?;
        Some((snap.into_members().pop()?.info.turns?, events))
    };
    let reception = row.reception(
        (v, previous, base),
        (remote, incoming, &other),
        interrupted,
        |snapshot| {
            let versions = through(store, &own, v)?;
            let source = versions.iter().find(|x| x.snapshot == snapshot)?;
            evidence(&own, source)
        },
        || {
            if restore::chain::prepared(platform, dir, remote, id)? {
                return Some(Prepared::Tip);
            }
            let versions = crate::repository::versions(store, &foreign).ok()?;
            for candidate in row.earlier(&versions, remote)? {
                if restore::chain::prepared(platform, dir, candidate, id)? {
                    let data = evidence(&foreign, candidate)?;
                    return Some(Prepared::Earlier(candidate.clone(), data));
                }
            }
            Some(Prepared::Absent)
        },
    )?;
    let info = thread_info(h).ok()?;
    row.check_increment_metadata(recovery, &info, &m.info)?;
    let turns = info.turns.as_ref()?;
    let offset = if active == id { 0 } else { row.offset() };

    let events = canonical_events(h, active, id)?;
    verify_local_extension(previous, base, turns, &events, offset, reception.receives())?;
    Some(Increment {
        row: row.clone(),
        reception,
        previous: previous.clone(),
        name: info.name,
        stamp: stamp(h)?,
    })
}
// An intervening peer publication may have accepted our last title
// before another rename. Compare to that common value, not a stale echo.
pub(super) fn title_adopted(
    pending: &VersionRef,
    store: &Local,
    peer: (&VersionRef, &Snapshot),
    old: &Member,
) -> Option<bool> {
    let id = old.thread.as_str();
    let threads = &[id];
    let foreign = scope(peer, threads)?;
    let versions = crate::repository::versions(store, &foreign).ok()?;
    for version in &pending.span(peer.0, &versions)?[1..] {
        let s = foreign.syncable(store, version)?;
        let m = s.member(id)?;
        if m.info.name == old.info.name {
            let tip = peer.1.member(id)?;
            extension(
                m.info.turns.as_deref()?,
                tip.info.turns.as_deref()?,
                &original(store, &s, m)?,
                &original(store, peer.1, tip)?,
            )?;
            return Some(true);
        }
    }
    Some(false)
}
pub(super) fn unchanged(
    platform: Platform,
    dir: &Path,
    dataset: &str,
    id: &str,
    row: &Baseline,
) -> Option<()> {
    (read_row(platform, dir, dataset, row.project(), id)?? == *row).then_some(())
}
pub(super) fn prune<T: Native>(
    plan: &Increment,
    client: &T,
    p: &mut Project,
    retired_only: bool,
) -> Option<()> {
    for (id, expected, retired) in plan.targets() {
        if !retired && retired_only {
            continue;
        }
        if let Some(i) = p.threads.iter().position(|h| h.metadata["id"] == id) {
            check_stamp(&p.threads[i], expected)?;
            if retired || plan.reception.receives() {
                p.threads.remove(i);
            }
        } else {
            let h = client
                .history(p.metadata["id"].as_str()?, id, false, None, None)
                .ok()?
                .active_target(id, false)?;
            check_stamp(&h, expected)?;
        }
    }
    Some(())
}
impl ReceiveGuard for Check<'_> {
    fn candidates(&self) -> Option<&candidates::Group> {
        self.group.as_ref()
    }
    fn recovery(&self) -> Option<&String> {
        self.batch.missing()
    }
    fn unchanged(&self, id: &str) -> bool {
        self.returned.contains_key(id)
            || self
                .batch
                .increments()
                .get(id)
                .is_some_and(|i| !i.reception.receives())
    }
    fn moved_from(&self) -> Option<&Value> {
        self.moved_from.as_ref()
    }
    fn destination(&self) -> (&Value, &Value) {
        (&self.binding, &self.pin)
    }
    fn verify_images(&self, platform: Platform, dir: &Path) -> Option<()> {
        self.current(platform, dir)?;
        if self.images.is_empty() {
            return Some(());
        }
        let store = platform.repository(self.policy.root()?, dir)?;
        let mut verified = std::collections::HashSet::new();
        for (_, blob) in self.images.values() {
            if verified.insert(blob) {
                crate::objects::read(&store, blob).ok()?;
            }
        }
        Some(())
    }
    fn before_receive(&self, platform: Platform, dir: &Path, id: &str) -> Option<&Increment> {
        self.current(platform, dir)?;
        let plan = self.batch.increments().get(id)?;
        plan.reception.receives().then_some(())?;
        unchanged(platform, dir, self.policy.dataset(), id, &plan.row)?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let d = own(platform, &store, &self.policy, dir, self.source)??;
        if let Some(previous) = &self.moved_from {
            return (self.pin == json!([d.receipts.last()?, plan.row, plan.stamp])
                && offline::scope(platform, dir, plan.row.project())? == *previous)
                .then_some(plan);
        }
        let c = d
            .projects
            .iter()
            .find(|c| c.sync_id == plan.row.project())?;
        let (v, _) = archived(&store, &self.policy, self.policy.device(), c)?;
        (*plan.row.publication() == v).then_some(plan)
    }
    // A handed target may already have been used. Its native turns must form
    // a strict tail of the exact snapshot delivered by the sealed receipt.
    fn moved_tail(
        &self,
        platform: Platform,
        dir: &Path,
        client: &dyn Native,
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
        let h = p.thread(target)?;
        let m = s.member(id)?;
        let prefix = m.info.turns.as_deref()?;
        let info = thread_info(h).ok()?;
        let turns = info.turns.as_deref()?;
        if turns.is_empty() || !Increment::active_history(h) || h.metadata["cwd"] != json!(cwd) {
            return None;
        }
        verify_local_extension(
            prefix,
            &original(&store, s, m)?,
            turns,
            &canonical_events(h, target, id)?,
            prefix.len(),
            false,
        )?;
        Some(turns.len())
    }
    fn advancing(&self, id: &str) -> bool {
        self.batch
            .increments()
            .get(id)
            .is_some_and(|i| i.reception.receives())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::TurnInfo;

    #[test]
    fn equal_redacted_histories_do_not_prove_an_original_prefix() {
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
    }
}
