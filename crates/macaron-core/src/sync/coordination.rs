//! Project ownership and read-only comparisons over verified facts.
use crate::{
    objects::{Record, VersionRef},
    snapshot::model::Snapshot,
};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Content {
    QueryOnly,
    Media,
    Digest([u8; 32]),
}
impl Content {
    pub fn observe<P>(
        m: &crate::snapshot::model::Member<P>,
        masked: usize,
        records: &[Record],
    ) -> Option<Self> {
        Some(if masked != 0 || m.original.is_none() {
            Self::QueryOnly
        } else if Record::has_assets(records) {
            Self::Media
        } else {
            Self::Digest(m.info.record_signature(records)?)
        })
    }
}
pub struct Seen {
    pub id: Uuid,
    pub snapshot: String,
    pub content: Content,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    Unbound,
    LocalOnly,
    QueryOnly,
    MediaReview,
    Same,
    Changed,
    NoCommon,
    Missing,
    RemoteOnly,
    Divergent,
    DependencyReview,
    OwnershipUnknown,
    MoveNeedsBoth,
    MoveReview,
}
pub fn decide(own: Uuid, local: Option<&[u8; 32]>, seen: &[Seen], bound: bool) -> Decision {
    use Decision::*;
    if !bound {
        return Unbound;
    }
    let Some(first) = seen.first() else {
        return LocalOnly;
    };
    if seen.iter().any(|s| s.content == Content::QueryOnly) {
        return QueryOnly;
    }
    if seen.iter().any(|s| s.content == Content::Media) {
        return MediaReview;
    }
    match local {
        Some(hash) if seen.iter().all(|s| s.content == Content::Digest(*hash)) => Same,
        Some(_) if seen.iter().all(|s| s.id == own) => Changed,
        Some(_) => NoCommon,
        None if seen.iter().any(|s| s.id == own) => Missing,
        None if seen.iter().all(|s| s.content == first.content) => RemoteOnly,
        None => Divergent,
    }
}

#[derive(Default)]
pub struct Ownership {
    prior: BTreeMap<String, String>,
    incomplete: bool,
    observed: BTreeMap<String, Option<String>>,
    moves: BTreeMap<String, String>,
}
impl Ownership {
    pub fn confirmed_move(observed: Option<bool>) -> bool {
        observed == Some(true)
    }

    pub fn from_directory(prior: BTreeMap<String, String>, incomplete: bool) -> Self {
        Self {
            prior,
            incomplete,
            ..Self::default()
        }
    }
    pub fn members<'a>(&'a self, project: &'a str) -> impl Iterator<Item = &'a String> {
        self.prior
            .iter()
            .filter_map(move |(id, p)| (p == project).then_some(id))
    }
    pub fn observe(
        &mut self,
        id: &str,
        project: &str,
        mapped: bool,
        pending: Option<&BTreeSet<String>>,
    ) {
        if !mapped {
            self.observed
                .entry(id.into())
                .and_modify(|owner| *owner = None)
                .or_insert_with(|| Some(project.into()));
        }
        if self.prior.get(id).is_some_and(|p| p != project)
            || pending.is_some_and(|ps| ps.iter().any(|p| p != project))
        {
            self.moves.insert(id.into(), project.into());
        }
    }
    pub fn decision(
        &self,
        id: &str,
        project: &str,
        local: bool,
        bound: bool,
        unresolved: bool,
        moved: impl FnOnce() -> Option<bool>,
    ) -> Option<Decision> {
        if unresolved {
            return Some(Decision::DependencyReview);
        }
        if bound && !local && self.prior.get(id).is_some_and(|p| p == project) {
            return Some(if Self::confirmed_move(moved()) {
                Decision::MoveNeedsBoth
            } else {
                Decision::OwnershipUnknown
            });
        }
        (self.incomplete && local && !self.prior.contains_key(id))
            .then_some(Decision::OwnershipUnknown)
    }
    // A repeated capture or failed recheck overrides any provisional move.
    pub fn resolve(
        self,
        selected: &BTreeSet<String>,
        mut moved: impl FnMut(&str, &str) -> Option<bool>,
    ) -> BTreeMap<String, (Option<String>, Decision)> {
        let mut result = BTreeMap::new();
        for (id, project) in self.moves {
            let d = if self
                .prior
                .get(&id)
                .is_some_and(|old| selected.contains(old))
            {
                Decision::MoveReview
            } else {
                Decision::MoveNeedsBoth
            };
            result.insert(id, (Some(project), d));
        }
        for (id, owner) in self.observed {
            if owner.as_ref().and_then(|p| moved(&id, p)) != Some(false) {
                result.insert(id, (None, Decision::OwnershipUnknown));
            }
        }
        result
    }
}

use super::baseline::{title_key, Baseline, Reception, TitleState, TitleUpdate};
use crate::session::{ThreadInfo, TurnInfo};
use serde::Serialize;

type Metadata<'a> = (Option<bool>, Option<&'a str>, Option<&'a str>);
impl ThreadInfo {
    pub fn metadata(&self) -> Metadata<'_> {
        (self.archived, self.name.as_deref(), self.title.as_deref())
    }
    /// Comparable metadata and turn count. Neither proves history equivalence.
    pub fn sync_fields(&self) -> Option<(Metadata<'_>, usize)> {
        self.archived?;
        Some((self.metadata(), self.turns.as_ref()?.len()))
    }
}

#[derive(Serialize)]
pub struct Increment {
    pub row: Baseline,
    pub reception: Reception,
    pub previous: Vec<TurnInfo>,
    #[serde(skip)]
    pub name: Option<String>,
    pub stamp: String,
}

pub enum TitleError {
    Evidence,
    Unknown,
    Conflict,
}
impl Increment {
    pub fn title<'a>(
        &'a self,
        old: &'a ThreadInfo,
        remote: &'a ThreadInfo,
        adopted: impl FnOnce(&VersionRef) -> Option<bool>,
        archived: Option<bool>,
        version: &VersionRef,
        tip: Option<&VersionRef>,
    ) -> Result<(&'a Option<String>, TitleState), TitleError> {
        let local = if self.name.is_none() && self.row.active() != self.row.thread() {
            &old.name
        } else {
            &self.name
        };
        let incoming = &remote.name;
        if old.title != remote.title
            || archived != Some(false)
            || (local != incoming && tip != Some(version))
        {
            return Err(TitleError::Unknown);
        }
        let field = self.row.title();
        let base = match &field.pending {
            Some(v) if !v.same_branch(version) => return Err(TitleError::Unknown),
            Some(v) if adopted(v).ok_or(TitleError::Evidence)? => &title_key(&old.name),
            _ => &field.key,
        };
        if local == incoming || title_key(local) == *base {
            Ok((incoming, TitleState::confirmed(incoming)))
        } else if title_key(incoming) == *base {
            Ok((
                local,
                TitleState {
                    key: base.clone(),
                    pending: Some(version.clone()),
                },
            ))
        } else {
            Err(TitleError::Conflict)
        }
    }

    pub fn rename(
        &self,
        source: &VersionRef,
        target: &str,
        projected: impl FnOnce() -> Option<Option<String>>,
        chosen: &Option<String>,
        state: TitleState,
    ) -> Option<TitleUpdate> {
        let row = &self.row;
        if self.reception.receives() {
            let current = projected()?;
            if current == *chosen {
                return Some(TitleUpdate::Unchanged(state));
            }
            row.accepts_name(source, target, &current)
                .then(|| TitleUpdate::Handoff(source.clone(), target.into(), current))
        } else if self.name == *chosen {
            Some(TitleUpdate::Unchanged(state))
        } else {
            (target == row.active() && row.accepts_target(source, target))
                .then_some(TitleUpdate::Active(state))
        }
    }

    pub fn comparable(&self, local: &ThreadInfo, peer: &ThreadInfo) -> Option<()> {
        (!self.reception.receives()
            && !self.reception.repairing()
            && local.sync_fields()? == peer.sync_fields()?)
        .then_some(())
    }

    pub fn eligible(
        content: Content,
        local: &ThreadInfo,
        peer: &ThreadInfo,
        native: Option<&crate::capture::History>,
    ) -> bool {
        matches!(content, Content::Digest(_))
            && local.archived == Some(false)
            && peer.archived == Some(false)
            && native.is_none_or(Self::active_history)
    }
    pub fn active_history(h: &crate::capture::History) -> bool {
        h.archived == Some(false)
    }
    pub fn check_target(h: &crate::capture::History, cwd: &str) -> Option<()> {
        (Self::active_history(h)
            && h.metadata["forkedFromId"].is_null()
            && h.metadata["cwd"] == cwd)
            .then_some(())
    }
    pub fn direct(&self) -> bool {
        !self.reception.receives() && self.row.target().is_none()
    }

    /// Target ID, expected stamp and whether it belongs to the retired set.
    pub fn targets(&self) -> impl Iterator<Item = (&str, &str, bool)> {
        self.row
            .retired()
            .iter()
            .map(|(id, stamp)| (id.as_str(), stamp.as_str(), true))
            .chain([(self.row.active(), self.stamp.as_str(), false)])
    }
    pub fn expected_stamp(&self, id: &str) -> Option<&str> {
        if id == self.row.active() {
            Some(&self.stamp)
        } else {
            self.row.retired().get(id).map(String::as_str)
        }
    }

    // A later peer append and a local append from the same handed prefix fork.
    pub fn normalize(
        &self,
        history: &mut crate::capture::History,
        incoming: usize,
        read: impl FnOnce(&crate::capture::History) -> Option<ThreadInfo>,
    ) -> Option<()> {
        let consumed = self.reception.consumed().map_or(incoming, |x| x.1);
        if !self.reception.repairing() && consumed < incoming && history.turns.len() > consumed {
            return None;
        }
        for (turn, old) in history
            .turns
            .get_mut(..self.previous.len())?
            .iter_mut()
            .zip(&self.previous)
        {
            if turn["id"] != old.id {
                return None;
            }
            turn["macaronInherited"] = serde_json::json!(old.inherited);
        }
        if self.reception.receives() && history.turns.len() > consumed {
            let turns = read(history)?.turns?;
            let (prior, tail) = turns.split_at_checked(consumed)?;
            let (base, extra) = history.entries.split_at_checked(consumed)?;
            if prior.is_empty() || base.iter().all(Vec::is_empty) {
                return None;
            }
            super::lineage::complete_tail(prior, tail, &extra.concat())?;
        }
        Some(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BatchAction<'a> {
    Receive(&'a [String]),
    Repair,
    Pause,
    Publish,
}
/// A resolved batch owns its decisions. Only the live stamp can be refreshed.
#[derive(Default, Serialize)]
pub struct Recovery {
    increments: BTreeMap<String, Increment>,
    prepared: BTreeMap<String, VersionRef>,
    receive: Vec<String>,
    absent: BTreeSet<String>,
    new: BTreeSet<String>,
    deferred: Option<BTreeSet<String>>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum RecoveryError {
    RecheckMissing(BTreeSet<String>),
    NoCommonVersion,
    DependencyReview,
}
impl Recovery {
    fn register(&mut self, id: String, mut i: Increment) -> bool {
        if id != i.row.thread() {
            return false;
        }
        self.absent.remove(&id);
        // The queue owns download order. The increment records which version to apply.
        if i.reception == Reception::Download {
            self.receive.push(id.clone());
            i.reception = Reception::Tip;
        }
        self.increments.insert(id, i).is_none()
    }

    pub fn movement(id: &str, increment: Increment) -> Option<Self> {
        if !increment.reception.receives() || increment.reception.repairing() {
            return None;
        }
        let mut batch = Self::default();
        batch.register(id.into(), increment).then_some(batch)
    }
    /// Supply at most one decision per verified snapshot member, in snapshot order.
    pub fn resolve(
        requested: Option<&str>,
        ordered: impl IntoIterator<Item = (String, Option<Increment>)>,
        absent: BTreeSet<String>,
        unverified: &BTreeSet<String>,
        prepared: BTreeMap<String, VersionRef>,
        mut echo: impl FnMut(&str) -> bool,
        discover: impl FnOnce(&BTreeMap<String, Increment>) -> Option<BTreeSet<String>>,
    ) -> Result<Self, RecoveryError> {
        use RecoveryError::*;
        let mut candidate = None;
        let mut batch = Self {
            absent,
            ..Self::default()
        };
        for (id, increment) in ordered {
            if let Some(i) = increment {
                if !batch.register(id, i) {
                    return Err(RecheckMissing(batch.absent));
                }
            } else if !batch.absent.contains(&id) {
                batch.receive.push(id);
            } else if candidate.is_none() && requested.is_none_or(|r| r == id) && echo(&id) {
                candidate = Some(id);
            }
        }
        if candidate.is_none() && !batch.increments.is_empty() {
            batch.new = discover(&batch.increments).ok_or(NoCommonVersion)?;
        }
        if !unverified.is_subset(&batch.new) {
            return Err(DependencyReview);
        }
        if requested.is_some() && (candidate.is_none() || !batch.receive.is_empty()) {
            return Err(RecheckMissing(batch.absent));
        }
        if let Some(id) = candidate {
            if batch.receive.is_empty() {
                batch.receive.push(id);
            }
        } else if !batch.new.is_empty()
            || batch.increments.values().any(|i| i.reception.repairing())
        {
            batch.deferred = Some(
                batch
                    .receive
                    .drain(..)
                    .filter(|id| !batch.increments.contains_key(id))
                    .collect(),
            );
            for (id, i) in &mut batch.increments {
                if !Self::repair_member(&batch.new, id, Some(i)) {
                    i.reception = Reception::Keep;
                }
            }
        }
        if batch.absent.is_empty() {
            batch.prepared = prepared;
        }
        Ok(batch)
    }
    // Only a consumed prefix fixes the count independently of the peer snapshot.
    pub fn source<'a>(
        &'a self,
        id: &str,
        tip: &'a VersionRef,
    ) -> (Option<&'a Increment>, (&'a VersionRef, Option<usize>)) {
        let plan = self.increments.get(id);
        let source = match plan.and_then(|i| i.reception.consumed()) {
            Some((v, n)) => (v, Some(*n)),
            None => (self.prepared.get(id).unwrap_or(tip), None),
        };
        (plan, source)
    }
    pub fn advance<P>(
        &self,
        mut row: Baseline,
        old: Option<Baseline>,
        versions: &[VersionRef],
        title: Option<TitleState>,
        target: Option<&str>,
        peer: Option<&(VersionRef, Snapshot<P>)>,
    ) -> Option<Baseline> {
        let id = row.thread();
        let (plan, source) = match peer {
            Some((v, _)) => {
                let (i, src) = self.source(id, v);
                (i, Some(src))
            }
            None => (self.increments.get(id), None),
        };
        if plan.is_some_and(|i| old.as_ref() != Some(&i.row)) {
            return None;
        }
        if let Some(old) = old {
            (!self.new.contains(id)).then_some(())?;
            let evidence = plan.map(|i| (&i.reception, i.stamp.as_str()));
            row.inherit(old, versions, title, evidence, target)?;
        }
        if let Some(target) = target.filter(|_| row.target().is_none()) {
            let (v, n) = source?;
            row.attach(
                v,
                target,
                n.or_else(|| Some(peer?.1.turns(row.thread())?.len()))?,
            )?;
        }
        Some(row)
    }
    pub fn absent(&self) -> &BTreeSet<String> {
        &self.absent
    }
    /// A repaired publication can cover a shorter peer, but the live local
    /// projection must still have exactly the published turn count and fields.
    pub fn pending<'a, P>(
        &self,
        published: &Snapshot<P>,
        peer: &Snapshot<P>,
        live: impl Iterator<Item = Option<(&'a str, ThreadInfo)>>,
    ) -> Option<BTreeSet<String>> {
        (self.action() == BatchAction::Repair).then_some(())?;
        let mut members = BTreeMap::new();
        for m in published.members() {
            members.insert(m.thread.as_str(), m.info.sync_fields()?);
        }
        let mut pending = self.absent.clone();
        let mut compare = |id: &str, t: &ThreadInfo, local: bool| {
            let (fields, n) = t.sync_fields()?;
            if members.get(id).is_none_or(|(published, count)| {
                *published != fields || if local { n != *count } else { n > *count }
            }) {
                pending.insert(id.to_owned());
            }
            Some(())
        };
        for m in peer.members() {
            compare(&m.thread, &m.info, false)?;
        }
        for item in live {
            let (id, t) = item?;
            compare(id, &t, true)?;
        }
        Some(pending)
    }
    pub fn increments(&self) -> &BTreeMap<String, Increment> {
        &self.increments
    }
    pub fn restamp(&mut self, id: &str, stamp: String) -> Option<()> {
        let i = self.increments.get_mut(id)?;
        (!i.reception.receives() && !stamp.is_empty()).then_some(())?;
        i.stamp = stamp;
        Some(())
    }
    pub fn action(&self) -> BatchAction<'_> {
        match self.receive.as_slice() {
            [] if self.deferred.is_some() => BatchAction::Repair,
            [] if !self.absent.is_empty() => BatchAction::Pause,
            [] => BatchAction::Publish,
            queue => BatchAction::Receive(queue),
        }
    }
    pub fn missing(&self) -> Option<&String> {
        self.receive.first().filter(|id| self.absent.contains(*id))
    }
    pub fn deferred(&self, id: &str) -> bool {
        self.deferred
            .as_ref()
            .is_some_and(|d| self.new.contains(id) || self.absent.contains(id) || d.contains(id))
    }
    fn repair_member(new: &BTreeSet<String>, id: &str, plan: Option<&Increment>) -> bool {
        new.contains(id) || plan.is_some_and(|i| i.reception.repairing())
    }
    pub fn accepts(&self, id: &str) -> bool {
        match self.action() {
            BatchAction::Repair => Self::repair_member(&self.new, id, self.increments.get(id)),
            BatchAction::Receive(_) => self.missing().is_none(),
            BatchAction::Publish => true,
            BatchAction::Pause => false,
        }
    }
}

/// Persist the selected observations only. Totals are never a second source
/// of truth. Unknown change counts must remain unknown, including on reload.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum State {
    Query,
    Compared { local: bool, remote: bool },
    Unverified,
}
impl State {
    pub fn direct(
        row: &Baseline,
        version: &VersionRef,
        local: (&ThreadInfo, &[Record], &str),
        native: (&crate::capture::History, &[u8; 32]),
        peer: &ThreadInfo,
    ) -> Option<Self> {
        let (info, records, cwd) = local;
        let mut base = info.clone();
        let archive = row.observed_archive(version, base.archived)?;
        base.archived = Some(archive);
        Some(Self::Compared {
            local: *native.1 != base.record_signature(records)? || native.0.metadata["cwd"] != cwd,
            remote: peer.archived? != archive,
        })
    }

    /// A continued target has already been checked against the increment.
    pub fn handoff(
        parent: &VersionRef,
        version: &VersionRef,
        continued: bool,
        same: impl FnOnce() -> Option<bool>,
    ) -> Option<Self> {
        Some(Self::Compared {
            local: false,
            remote: parent != version && !continued && !same()?,
        })
    }

    pub fn status(state: Option<Self>) -> Status<bool> {
        let (synced, local_changed, remote_changed) = match state {
            Some(Self::Compared { local, remote }) => {
                (Some(!local && !remote), Some(local), Some(remote))
            }
            _ => (state.map(|_| false), None, None),
        };
        Status {
            synced,
            query_only: matches!(state, Some(Self::Query)),
            unverified: matches!(state, None | Some(Self::Unverified)),
            local_changed,
            remote_changed,
        }
    }
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Vec<(String,Option<State>)>")]
pub struct Observations(Vec<(String, Option<State>)>);
impl TryFrom<Vec<(String, Option<State>)>> for Observations {
    type Error = &'static str;
    fn try_from(rows: Vec<(String, Option<State>)>) -> Result<Self, Self::Error> {
        crate::session::unique_ids(rows.iter().map(|(id, _)| id.as_str()))
            .then_some(Self(rows))
            .ok_or("invalid observation membership")
    }
}
pub struct Status<T> {
    pub synced: Option<T>,
    pub query_only: T,
    pub unverified: T,
    pub local_changed: Option<T>,
    pub remote_changed: Option<T>,
}
impl Observations {
    pub fn members(&self) -> &[(String, Option<State>)] {
        &self.0
    }
    pub fn counts(&self) -> Status<usize> {
        let mut c = Status {
            synced: Some(0),
            query_only: 0,
            unverified: 0,
            local_changed: Some(0),
            remote_changed: Some(0),
        };
        let add = |n: Option<usize>, flag: Option<bool>| Some(n? + usize::from(flag?));
        for (_, state) in &self.0 {
            let s = State::status(*state);
            c.synced = add(c.synced, s.synced);
            c.query_only += usize::from(s.query_only);
            c.unverified += usize::from(s.unverified);
            c.local_changed = add(c.local_changed, s.local_changed);
            c.remote_changed = add(c.remote_changed, s.remote_changed);
        }
        c
    }
}
