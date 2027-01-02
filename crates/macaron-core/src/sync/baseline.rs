//! Decisions over verified facts. Neither a matching digest nor a saved
//! correspondence authorizes a write.
use crate::{
    objects::{ObjectRef, VersionRef},
    snapshot::model::Member,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub(super) fn title_key(name: &Option<String>) -> String {
    format!("{:x}", Sha256::digest(json!(name).to_string()))
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveState {
    pub device: String,
    pub common: bool,
    pub pending: Option<VersionRef>,
    pub checked: Option<VersionRef>,
    pub previous: Option<ObjectRef>,
}
impl ArchiveState {
    fn accepts(&self, publication: &VersionRef, v: &VersionRef) -> bool {
        v.device == self.device && v.dataset == publication.dataset
    }
    fn fits(&self, publication: &VersionRef) -> bool {
        self.checked.is_some() == self.previous.is_some()
            && self
                .checked
                .as_ref()
                .is_none_or(|v| publication.same_branch(v))
            && self
                .pending
                .as_ref()
                .is_none_or(|v| self.accepts(publication, v))
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleState {
    pub(super) key: String,
    pub pending: Option<VersionRef>,
}
impl TitleState {
    pub fn selected(name: &Option<String>, remote: &Option<String>, version: &VersionRef) -> Self {
        Self {
            key: title_key(remote),
            pending: (name != remote).then(|| version.clone()),
        }
    }
    pub fn confirmed(name: &Option<String>) -> Self {
        Self {
            key: title_key(name),
            pending: None,
        }
    }
    fn fits(&self, publication: &VersionRef) -> bool {
        self.pending
            .as_ref()
            .is_none_or(|v| v.dataset == publication.dataset)
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    project: String,
    thread: String,
    publication: VersionRef,
    business: [u8; 32],
    handoff: Option<(VersionRef, String)>,
    archive: Option<ArchiveState>,
    retired: BTreeMap<String, String>,
    offset: usize,
    title: TitleState,
    receipt: Option<TitleReceipt>,
    deferred_titles: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TitleReceipt {
    source: VersionRef,
    target: String,
    key: String,
    reviewed: Option<(VersionRef, String)>,
}
pub enum TitleUpdate {
    Unchanged(TitleState),
    Active(TitleState),
    Reviewed(
        VersionRef,
        String,
        Option<String>,
        Box<(VersionRef, String)>,
    ),
    Handoff(VersionRef, String, Option<String>),
}
use crate::session::TurnInfo;
type History<'a> = (&'a VersionRef, &'a [TurnInfo], &'a [Value]);

type Evidence = (Vec<TurnInfo>, Vec<Value>);

fn prefix_len((_, turns, events): History<'_>, (old, base): &Evidence) -> Option<usize> {
    (!old.is_empty() && !base.is_empty() && turns.starts_with(old) && events.starts_with(base))
        .then_some(old.len())
}

pub enum Interrupted {
    Local,
    Peer,
}
pub enum Prepared {
    Tip,
    Earlier(VersionRef, Evidence),
    Absent,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum Reception {
    Keep,
    Download,
    Tip,
    Earlier((VersionRef, usize)),
    FinishLocal,
    Replay((VersionRef, usize)),
}
impl Reception {
    pub fn receives(&self) -> bool {
        !matches!(self, Self::Keep | Self::FinishLocal)
    }
    pub fn repairing(&self) -> bool {
        matches!(self, Self::FinishLocal | Self::Replay(_))
    }
    pub fn consumed(&self) -> Option<&(VersionRef, usize)> {
        match self {
            Self::Earlier(position) | Self::Replay(position) => Some(position),
            _ => None,
        }
    }
}

impl Baseline {
    pub fn interrupted(
        old: &[TurnInfo],
        tip: &[TurnInfo],
        base: &[Value],
        events: &[Value],
    ) -> Interrupted {
        if super::lineage::strict_extension(old, tip, base, events) {
            Interrupted::Local
        } else {
            Interrupted::Peer
        }
    }
    pub fn reception(
        &self,
        local: History<'_>,
        peer: History<'_>,
        interrupted: Option<Interrupted>,
        earlier: impl FnMut(&str) -> Option<Evidence>,
        prepared: impl FnOnce() -> Option<Prepared>,
    ) -> Option<Reception> {
        let receive = self.receives(local, peer, earlier)?;
        let (_, previous, base) = local;
        let (remote, incoming, _) = peer;
        Some(match interrupted {
            Some(Interrupted::Local) => Reception::FinishLocal,
            Some(Interrupted::Peer) => {
                receive.then_some(())?;
                Reception::Replay((remote.clone(), incoming.len()))
            }
            None if !receive => Reception::Keep,
            None => match prepared()? {
                Prepared::Tip => Reception::Tip,
                Prepared::Absent => Reception::Download,
                Prepared::Earlier(_, (turns, _)) if turns.len() <= previous.len() => {
                    Reception::Download
                }
                Prepared::Earlier(v, evidence) => {
                    let (turns, records) = &evidence;
                    if !v.same_branch(remote)
                        || !super::lineage::extension(previous, turns, base, records)?
                    {
                        return None;
                    }
                    Reception::Earlier((v, prefix_len(peer, &evidence)?))
                }
            },
        })
    }
    pub fn published(
        project: &str,
        thread: &str,
        publication: VersionRef,
        business: [u8; 32],
        name: &Option<String>,
    ) -> Self {
        Self {
            project: project.into(),
            thread: thread.into(),
            publication,
            business,
            handoff: None,
            archive: None,
            retired: BTreeMap::new(),
            offset: 0,
            title: TitleState::confirmed(name),
            receipt: None,
            deferred_titles: Vec::new(),
        }
    }
    pub fn project(&self) -> &str {
        &self.project
    }
    pub fn thread(&self) -> &str {
        &self.thread
    }
    pub fn publication(&self) -> &VersionRef {
        &self.publication
    }
    pub fn matches_member<P>(&self, member: &Member<P>) -> bool {
        member.matches_business(&self.thread, &self.business)
    }
    // A later publication requires independent evidence of continuity.
    pub fn needs_history<P>(&self, version: &VersionRef, member: &Member<P>) -> Option<bool> {
        if &self.publication == version {
            return self.matches_member(member).then_some(false);
        }
        (self.thread == member.thread).then_some(true)
    }
    /// A name override for an echo must still belong to the direct publication.
    pub fn echo_title<'a, P>(
        &self,
        publication: &VersionRef,
        local: &Member<P>,
        peer: &'a Member<P>,
        version: &VersionRef,
    ) -> Option<&'a str> {
        if self.publication() != publication || self.target().is_some() {
            return None;
        }
        self.confirmed_title(local, peer, version)
    }
    pub fn confirmed_title<'a, P>(
        &self,
        local: &Member<P>,
        peer: &'a Member<P>,
        version: &VersionRef,
    ) -> Option<&'a str> {
        let name = peer.info.name.as_deref()?;
        (self.matches_member(local)
            && peer.thread == self.thread
            && local.info.name.as_deref() == Some(name)
            && version.dataset == self.publication.dataset
            && self.title.pending.as_ref().map_or_else(
                || self.title.key == title_key(&peer.info.name),
                |v| v.same_branch(version),
            ))
        .then_some(name)
    }
    pub fn archive(&self) -> Option<&ArchiveState> {
        self.archive.as_ref()
    }
    pub fn deferred_titles(&self) -> &[String] {
        &self.deferred_titles
    }
    pub fn title(&self) -> &TitleState {
        &self.title
    }
    pub fn retired(&self) -> &BTreeMap<String, String> {
        &self.retired
    }
    pub fn offset(&self) -> usize {
        self.offset
    }
    pub fn handoff(&self) -> Option<&(VersionRef, String)> {
        self.handoff.as_ref()
    }
    pub fn matches(&self, dataset: &str, project: &str, thread: &str) -> bool {
        self.publication.dataset == dataset && self.project == project && self.thread == thread
    }
    pub(super) fn accepts_target(&self, source: &VersionRef, target: &str) -> bool {
        source.dataset == self.publication.dataset
            && !target.is_empty()
            && !self.retired.contains_key(target)
    }
    pub fn valid(&self) -> bool {
        !self.project.is_empty()
            && !self.thread.is_empty()
            && self.handoff.as_ref().map_or_else(
                || self.offset == 0 && !self.retired.contains_key(&self.thread),
                |(v, id)| self.accepts_target(v, id),
            )
            && self
                .archive
                .as_ref()
                .is_none_or(|a| a.fits(&self.publication))
            && self
                .deferred_titles
                .iter()
                .all(|id| self.retired.contains_key(id))
            && self.title.fits(&self.publication)
            && self.receipt.as_ref().is_none_or(|r| {
                r.source.dataset == self.publication.dataset && !r.target.is_empty()
            })
    }
    pub fn attach(&mut self, source: &VersionRef, target: &str, count: usize) -> Option<()> {
        (self.handoff.is_none() && self.accepts_target(source, target)).then_some(())?;
        self.handoff = Some((source.clone(), target.into()));
        self.offset = count;
        Some(())
    }
    pub(super) fn accepts_name(
        &self,
        source: &VersionRef,
        target: &str,
        current: &Option<String>,
    ) -> bool {
        self.accepts_target(source, target)
            && self.receipt.as_ref().map_or_else(
                || current.is_none(),
                |r| {
                    r.reviewed.is_none()
                        && r.source == *source
                        && r.target == target
                        && r.key == title_key(current)
                },
            )
    }
    pub fn reviewed_title(
        &self,
        source: &VersionRef,
        target: &str,
        current: &Option<String>,
        version: &VersionRef,
        stamp: &str,
    ) -> bool {
        self.receipt.as_ref().is_some_and(|r| {
            r.source == *source
                && r.target == target
                && r.key == title_key(current)
                && r.reviewed
                    .as_ref()
                    .is_some_and(|(v, s)| v == version && s == stamp)
        })
    }
    pub fn record_title(&mut self, update: TitleUpdate, observed: &Option<String>) -> Option<()> {
        observed.as_ref()?;
        let key = title_key(observed);
        match update {
            TitleUpdate::Active(title)
                if title.fits(&self.publication)
                    && (title.pending.is_some() || title.key == key) =>
            {
                self.deferred_titles.clear();
                self.title = title
            }
            TitleUpdate::Reviewed(source, target, _, review)
                if self.accepts_target(&source, &target)
                    && target != self.active()
                    && review.0.dataset == source.dataset
                    && !review.1.is_empty() =>
            {
                self.receipt = Some(TitleReceipt {
                    source,
                    target,
                    key,
                    reviewed: Some(*review),
                })
            }
            TitleUpdate::Handoff(v, id, current) if self.accepts_name(&v, &id, &current) => {
                self.receipt = Some(TitleReceipt {
                    source: v,
                    target: id,
                    key,
                    reviewed: None,
                })
            }
            _ => return None,
        }
        Some(())
    }
    fn archive_for(&self, v: &VersionRef) -> Option<Option<&ArchiveState>> {
        match self.archive() {
            Some(a) => a.accepts(&self.publication, v).then_some(Some(a)),
            None => (self.publication.dataset == v.dataset).then_some(None),
        }
    }
    pub fn observed_archive(&self, version: &VersionRef, original: Option<bool>) -> Option<bool> {
        match self.archive_for(version)? {
            Some(a) => a.pending.is_none().then_some(a.common),
            None => original,
        }
    }
    pub fn target(&self) -> Option<&str> {
        self.handoff.as_ref().map(|(_, id)| id.as_str())
    }
    pub fn parent(&self) -> Option<&VersionRef> {
        self.handoff.as_ref().map(|(v, _)| v)
    }
    pub fn check_increment_metadata(
        &self,
        recovery: bool,
        native: &crate::session::ThreadInfo,
        published: &crate::session::ThreadInfo,
    ) -> Option<()> {
        (native.title == published.title
            && (!recovery || self.active() != self.thread() || native.name == published.name))
            .then_some(())
    }
    pub fn active(&self) -> &str {
        self.target().unwrap_or(&self.thread)
    }
    /// Independently validate a peer's echoes, even when business content matches.
    fn receives(
        &self,
        local: History<'_>,
        peer: History<'_>,
        mut earlier: impl FnMut(&str) -> Option<Evidence>,
    ) -> Option<bool> {
        use super::lineage::extension;
        let (v, previous, base) = local;
        let (remote, incoming, other) = peer;
        if !self.publication.same_branch(v)
            || v.dataset != remote.dataset
            || self.parent().is_some_and(|p| p.device != remote.device)
        {
            return None;
        }
        if self.parent() == Some(remote) {
            return (!other.is_empty()
                && !incoming.is_empty()
                && base.starts_with(other)
                && incoming.len() <= previous.len())
            .then_some(false);
        }
        let receive = if incoming.len() < previous.len() {
            extension(incoming, previous, other, base)?;
            false
        } else {
            extension(previous, incoming, base, other)?
        };
        let mut verified = BTreeMap::new();
        for (n, (old, t)) in previous.iter().zip(incoming).enumerate() {
            if let Some(origin) = &old.inherited {
                if t.inherited.as_ref() != Some(origin)
                    && !(origin.identifies(remote, &self.thread, &t.id)
                        && t.inherited.is_none()
                        && self.target().is_some())
                {
                    return None;
                }
                continue;
            }
            let origin = t.inherited.as_ref()?;
            if !origin.identifies(v, &self.thread, &old.id) {
                return None;
            }
            if origin.snapshot != v.snapshot {
                let count = verified
                    .entry(&origin.snapshot)
                    .or_insert_with(|| prefix_len(local, &earlier(&origin.snapshot)?));
                if n >= (*count)? {
                    return None;
                }
            }
        }
        Some(receive)
    }
    pub fn earlier<'a>(
        &'a self,
        versions: &'a [VersionRef],
        tip: &VersionRef,
    ) -> Option<impl Iterator<Item = &'a VersionRef> + Clone> {
        let earlier = versions[..tip.position(versions)?].iter().rev();
        Some(earlier.take_while(move |v| Some(*v) != self.parent()))
    }

    // Only the immediately preceding publication can be replayed after interruption.
    pub fn predecessor<'a>(
        &self,
        versions: &'a [VersionRef],
        tip: &VersionRef,
    ) -> Option<&'a VersionRef> {
        match versions {
            [.., last, current] if current == tip && last == &self.publication => Some(last),
            _ => None,
        }
    }
    /// Only carry coordinated fields forward within the same published history.
    pub(super) fn inherit(
        &mut self,
        mut old: Self,
        versions: &[VersionRef],
        title: Option<TitleState>,
        plan: Option<(&Reception, &str)>,
        target: Option<&str>,
    ) -> Option<()> {
        if !old.valid()
            || !old.matches(&self.publication.dataset, &self.project, &self.thread)
            || title.as_ref().is_some_and(|t| !t.fits(&self.publication))
        {
            return None;
        }
        old.publication.span(&self.publication, versions)?;
        if title.is_none() {
            self.deferred_titles = std::mem::take(&mut old.deferred_titles);
        }
        if let Some((reception, stamp)) = plan {
            if reception.receives() {
                if stamp.is_empty() || target? == old.active() {
                    return None;
                }
                if title.is_none() && !reception.repairing() {
                    self.deferred_titles.push(old.active().into());
                }
                old.retired.insert(old.active().into(), stamp.into());
            } else {
                (target == old.target()).then_some(())?;
                self.handoff = old.handoff;
                self.offset = old.offset;
            }
            self.retired = old.retired;
        }
        self.title = title.unwrap_or(old.title);
        self.archive = old.archive;
        Some(())
    }
}

/// A field-only update retains the verified common publication. A full
/// readback instead confirms the expected value on the next publication.
pub struct ArchiveUpdate {
    prior: Option<Baseline>,
    checkpoint: ArchiveState,
}
impl ArchiveUpdate {
    pub fn plan(
        prior: Option<Baseline>,
        version: &VersionRef,
        (local, remote): (bool, bool),
        (target, direct, advancing): (Option<&str>, bool, bool),
        adopted: impl FnOnce(bool, &VersionRef) -> Option<bool>,
    ) -> Option<Option<Self>> {
        let base = if let Some(row) = &prior {
            if (local != remote || (!advancing && row.target().is_some())) && row.target() != target
            {
                return None;
            }
            if let Some(a) = row.archive_for(version)? {
                let mut common = a.common;
                if let Some(pending) = a.pending.as_ref().filter(|_| local != remote) {
                    if adopted(!common, pending)? {
                        common = !common
                    }
                }
                Some(common)
            } else if let Some(parent) = row.parent() {
                if !parent.same_branch(version) {
                    return None;
                }
                Some(false)
            } else if direct {
                if !local && !remote {
                    return Some(None);
                }
                Some(false)
            } else {
                None
            }
        } else {
            None
        };
        // With a binary field, a local-only change leaves the peer at the
        // common value. Otherwise the peer is the value to confirm.
        let pending = local != remote && base? == remote;
        Some(Some(Self {
            prior: prior.filter(|_| local != remote),
            checkpoint: ArchiveState {
                device: version.device.clone(),
                common: remote,
                pending: pending.then(|| version.clone()),
                checked: None,
                previous: None,
            },
        }))
    }
    pub fn apply(&self) -> bool {
        self.prior.is_some() && self.checkpoint.pending.is_none()
    }
    pub fn evidence(&self) -> (&ArchiveState, Option<&Baseline>) {
        (&self.checkpoint, self.prior.as_ref())
    }
    pub fn confirm(
        &self,
        row: &mut Baseline,
        observed: bool,
        prior: Option<(&VersionRef, ObjectRef)>,
    ) -> Option<()> {
        let agrees = observed == self.checkpoint.common;
        (agrees == self.checkpoint.pending.is_none()).then_some(())?;
        let mut state = self.checkpoint.clone();
        if let Some((v, previous)) = prior {
            (self.apply() && self.prior.as_ref() == Some(row)).then_some(())?;
            state.checked = Some(v.clone());
            state.previous = Some(previous);
        }
        state.fits(&row.publication).then_some(())?;
        row.archive = Some(state);
        Some(())
    }
}
