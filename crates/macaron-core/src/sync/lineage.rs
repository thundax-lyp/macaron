//! Compare authenticated histories. Equality alone establishes neither provenance
//! nor permission to append. Callers must revalidate their evidence before writing.
use crate::objects;
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    AtBase,
    SameContinuation,
    /// Local original has the additional records starting at this ordinal.
    KeepLocal {
        from: usize,
    },
    /// Remote original has the additional records starting at this ordinal.
    ExtendLocal {
        from: usize,
    },
    /// Preserve both complete histories. Never concatenate their tails.
    KeepLocalAndRemoteSide,
}
/// Stop at the first difference. Missing evidence is not divergence.
pub fn compare<T>(
    base: usize,
    a: &[T],
    b: &[T],
    equal: impl Fn(&T, &T) -> Option<bool>,
) -> Option<Decision> {
    let from = a.len().min(b.len());
    if from < base {
        return None;
    }
    for (i, (left, right)) in a.iter().zip(b).enumerate() {
        if !equal(left, right)? {
            return (i >= base).then_some(Decision::KeepLocalAndRemoteSide);
        }
    }
    Some(match a.len().cmp(&b.len()) {
        Ordering::Greater => Decision::KeepLocal { from },
        Ordering::Less => Decision::ExtendLocal { from },
        Ordering::Equal if from == base => Decision::AtBase,
        Ordering::Equal => Decision::SameContinuation,
    })
}

use crate::session::TurnInfo;
use serde_json::Value;
// The native identity may be inherited. Only a fresh, complete business
// turn can extend a history, and no record may be left outside a turn.
pub(super) fn complete_tail(
    previous: &[TurnInfo],
    tail: &[TurnInfo],
    events: &[Value],
) -> Option<()> {
    TurnInfo::groups(
        previous,
        tail,
        events,
        |event| event,
        |t, _, group| {
            (t.inherited.is_none() && t.complete(group.first()?, group.last()?)).then_some(())
        },
    )
}
/// Original turns must retain their inherited identities. An unchanged history also qualifies.
pub fn strict_extension(
    old: &[TurnInfo],
    new: &[TurnInfo],
    base: &[Value],
    events: &[Value],
) -> bool {
    extension_by(old, new, base, events, PartialEq::eq).is_some()
}
pub fn extension(
    old: &[TurnInfo],
    new: &[TurnInfo],
    base: &[Value],
    events: &[Value],
) -> Option<bool> {
    extension_by(old, new, base, events, |a, b| {
        if a.inherited == b.inherited {
            return a == b;
        }
        let mut t = b.clone();
        t.inherited = a.inherited.clone();
        *a == t
    })
}
fn extension_by(
    old: &[TurnInfo],
    new: &[TurnInfo],
    base: &[Value],
    events: &[Value],
    same: impl Fn(&TurnInfo, &TurnInfo) -> bool,
) -> Option<bool> {
    let tail = new.get(old.len()..)?;
    let extra = events.strip_prefix(base)?;
    if old.is_empty() || base.is_empty() || !old.iter().zip(new).all(|(a, b)| same(a, b)) {
        return None;
    }
    complete_tail(old, tail, extra)?;
    Some(!tail.is_empty())
}

pub fn verify_local_extension(
    previous: &[TurnInfo],
    base: &[Value],
    turns: &[TurnInfo],
    events: &[Value],
    offset: usize,
    receive: bool,
) -> Option<()> {
    let suffix = previous.get(offset..)?;
    let start = if offset == previous.len() {
        base.len()
    } else {
        base.iter()
            .position(|e| e["turnId"] == previous[offset].id)?
    };
    let tail = turns.strip_prefix(suffix)?;
    let extra = events.strip_prefix(&base[start..])?;
    if previous.is_empty() || base.is_empty() || (receive && !tail.is_empty()) {
        return None;
    }
    complete_tail(previous, tail, extra)
}

pub fn matches_inherited_prefix(
    offset: usize,
    tip: &crate::objects::VersionRef,
    id: &str,
    turns: &[TurnInfo],
    incoming: &[TurnInfo],
    local: &[Value],
    remote: &[Value],
) -> bool {
    // An unchanged prefix is valid here. Only an indeterminate extension fails.
    offset < turns.len()
        && extension(turns, incoming, local, remote).is_some()
        && turns.iter().zip(incoming).skip(offset).all(|(t, u)| {
            u.inherited
                .as_ref()
                .is_some_and(|o| o.matches(tip, id, &t.id))
        })
}

/// Competing complete originals. One digest compares visible business content;
/// the second prevents equal content with different evidence authorizing a choice.
pub struct CandidateHistory(Vec<([u8; 32], [u8; 32])>);
impl CandidateHistory {
    pub fn from_original(
        info: &crate::session::ThreadInfo,
        records: &[objects::Record],
    ) -> Option<Self> {
        use sha2::{Digest, Sha256};
        let mut turns = vec![];
        info.groups(records, |t, _, records| {
            if !t.complete(&records.first()?.event, &records.last()?.event) {
                return None;
            }
            let content = records
                .iter()
                .map(objects::Record::business_item)
                .collect::<Option<Vec<_>>>()?;
            let mut turn = t.clone();
            turn.inherited = None;
            turns.push((
                Sha256::digest(objects::encode(&content).ok()?).into(),
                Sha256::digest(objects::encode(&(turn, records)).ok()?).into(),
            ));
            Some(())
        })?;
        (!turns.is_empty()).then_some(Self(turns))
    }
    pub fn competing(histories: &[Self]) -> Option<Vec<usize>> {
        let mut tips = vec![true; histories.len()];
        for (i, h) in histories.iter().enumerate() {
            for (j, other) in histories.iter().enumerate().skip(i + 1) {
                match compare(0, &h.0, &other.0, |a, b| {
                    if a.0 != b.0 {
                        Some(false)
                    } else {
                        (a.1 == b.1).then_some(true)
                    }
                })? {
                    Decision::ExtendLocal { .. } => tips[i] = false,
                    Decision::KeepLocal { .. } => tips[j] = false,
                    Decision::KeepLocalAndRemoteSide => (),
                    _ => return None,
                }
            }
        }
        let ids: Vec<_> = tips
            .into_iter()
            .enumerate()
            .filter_map(|(i, tip)| tip.then_some(i))
            .collect();
        (ids.len() >= 2).then_some(ids)
    }
}

pub fn signature(info: &crate::session::ThreadInfo, events: Vec<&Value>) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    Some(Sha256::digest(objects::encode(&(info, events)).ok()?).into())
}

impl crate::session::ThreadInfo {
    pub fn record_signature(&self, records: &[objects::Record]) -> Option<[u8; 32]> {
        signature(self, records.iter().map(|r| &r.event).collect())
    }
}

/// Keep the native and embedded-image representations distinct. A peer may
/// echo the latter but may never supply a local upload path.
pub struct VerifiedHistory {
    native: [u8; 32],
    inline: [u8; 32],
    images: crate::assets::ReusedImages,
}
impl VerifiedHistory {
    /// Only strip provenance when every turn belongs to the same publication.
    pub fn echo_origin<'a>(
        thread: &str,
        mut info: crate::session::ThreadInfo,
        versions: &'a [objects::VersionRef],
    ) -> Option<(&'a objects::VersionRef, crate::session::ThreadInfo)> {
        let turns = info.turns.as_mut()?;
        let snapshot = &turns.first()?.inherited.as_ref()?.snapshot;
        let version = versions.iter().find(|v| &v.snapshot == snapshot)?;
        for t in turns {
            t.inherited
                .take()?
                .matches(version, thread, &t.id)
                .then_some(())?;
        }
        Some((version, info))
    }
    pub fn handoff_info(
        mut prior: crate::session::ThreadInfo,
        confirmed: Option<&str>,
    ) -> crate::session::ThreadInfo {
        if let Some(name) = confirmed {
            prior.name = Some(name.to_owned());
        }
        prior
    }

    pub fn from_records(
        mut info: crate::session::ThreadInfo,
        records: &[objects::Record],
        render: impl FnOnce() -> Option<(Vec<Value>, crate::assets::ReusedImages)>,
    ) -> Option<Self> {
        info.archived.take()?;
        let native = info.record_signature(records)?;
        let (inline, images) = if objects::Record::has_assets(records) {
            let (events, images) = render()?;
            if events.len() != records.len() {
                return None;
            }
            (signature(&info, events.iter().collect())?, images)
        } else {
            (native, Default::default())
        };
        Some(Self {
            native,
            inline,
            images,
        })
    }
    pub fn same(&self, other: &Self) -> bool {
        self.native == other.native && self.inline == other.inline
    }
    pub fn matches_echo(&self, peer: &Self) -> bool {
        peer.images.is_empty() && self.inline == peer.inline
    }
    pub fn into_images(self) -> crate::assets::ReusedImages {
        self.images
    }
    pub fn matches_native(&self, hash: Option<[u8; 32]>) -> bool {
        hash == Some(self.native)
    }
}
