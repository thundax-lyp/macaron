//! Read-only history planning. The caller supplies authenticated coordination
//! metadata for one logical thread and stable captures under writer exclusion.
//! Never derive provenance from archive contents or a matching display digest.
//! Plans confer no native write authority. Revalidate pins before applying.
use crate::{
    objects::{self, ObjectRef},
    segments::{self, History, Source},
    storage::ObjectStore,
};
use std::cmp::Ordering;

#[derive(Clone, PartialEq, Eq)]
pub struct Pin {
    pub source: Source,
    pub root: ObjectRef,
}

pub struct Comparison {
    /// Known common original, pinned independently of both candidates.
    pub base: Pin,
    pub local: Head,
    pub remote: Head,
}
pub struct Head {
    /// Original acknowledged when this branch was established.
    pub base: Pin,
    pub view: Pin,
    pub basis: Basis,
}
pub enum Basis {
    /// Trusted complete original capture, including all resource references.
    Original,
    /// Trusted full-coverage conversion receipt, bound to both immutable
    /// indexes. Only the reopened original can supply continuation records.
    Converted(Box<Receipt>),
    /// A redacted copy is query-only, even when the source revision is known.
    Masked,
    Missing,
}
pub struct Receipt {
    pub view: Pin,
    pub original: Pin,
}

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
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Side {
    Base,
    Local,
    Remote,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Pause {
    BaseMismatch(Side),
    WrongThread(Side),
    MissingBasis(Side),
    Masked(Side),
    InvalidReceipt(Side),
    Unreadable(Side, segments::Fault),
    ChangedPrefix(Side),
    ConflictingRevision,
    Encoding,
}
fn open(store: &dyn ObjectStore, pin: &Pin, side: Side) -> Result<History, Pause> {
    segments::read(store, &pin.root, &pin.source).map_err(|fault| Pause::Unreadable(side, fault))
}
fn candidate(
    store: &dyn ObjectStore,
    base: &Pin,
    head: &Head,
    side: Side,
) -> Result<History, Pause> {
    if head.base != *base {
        return Err(Pause::BaseMismatch(side));
    }
    if head.view.source.thread != base.source.thread {
        return Err(Pause::WrongThread(side));
    }
    match &head.basis {
        Basis::Missing => Err(Pause::MissingBasis(side)),
        Basis::Masked => Err(Pause::Masked(side)),
        Basis::Original => open(store, &head.view, side),
        Basis::Converted(receipt) => {
            if receipt.view != head.view || receipt.original.source != head.view.source {
                return Err(Pause::InvalidReceipt(side));
            }
            let view = open(store, &head.view, side)?;
            let original = open(store, &receipt.original, side)?;
            if view.records.len() != original.records.len() {
                return Err(Pause::InvalidReceipt(side));
            }
            Ok(original)
        }
    }
}
// Compare the entire ordered record, including unknown event fields and
// asset locations and identities. Segment boundaries and projections vary.
fn common(a: &History, b: &History, skip: usize) -> Result<usize, Pause> {
    let mut n = skip;
    for (x, y) in a.records[skip..].iter().zip(&b.records[skip..]) {
        if objects::encode(x).map_err(|_| Pause::Encoding)?
            != objects::encode(y).map_err(|_| Pause::Encoding)?
        {
            break;
        }
        n += 1;
    }
    Ok(n)
}
/// Every error pauses this item without an append or coordination update.
pub fn decide(store: &dyn ObjectStore, c: &Comparison) -> Result<Decision, Pause> {
    let base = open(store, &c.base, Side::Base)?;
    let local = candidate(store, &c.base, &c.local, Side::Local)?;
    let remote = candidate(store, &c.base, &c.remote, Side::Remote)?;
    let n = base.records.len();
    for (side, head, h) in [
        (Side::Local, &c.local, &local),
        (Side::Remote, &c.remote, &remote),
    ] {
        if common(&base, h, 0)? != n {
            return Err(Pause::ChangedPrefix(side));
        }
        if h.records.len() != n && head.view.source.revision == c.base.source.revision {
            return Err(Pause::ConflictingRevision);
        }
    }
    let (l, r) = (local.records.len(), remote.records.len());
    let from = common(&local, &remote, n)?;
    if c.local.view.source.revision == c.remote.view.source.revision && (from != l || from != r) {
        return Err(Pause::ConflictingRevision);
    }
    classify(n, l, r, from)
}

pub fn classify(n: usize, l: usize, r: usize, from: usize) -> Result<Decision, Pause> {
    if from < l.min(r) {
        return Ok(Decision::KeepLocalAndRemoteSide);
    }
    Ok(match l.cmp(&r) {
        Ordering::Greater => Decision::KeepLocal { from },
        Ordering::Less => Decision::ExtendLocal { from },
        Ordering::Equal if l == n => Decision::AtBase,
        Ordering::Equal => Decision::SameContinuation,
    })
}

use crate::session::TurnInfo;
use serde_json::Value;
pub fn extension(
    old: &[TurnInfo],
    new: &[TurnInfo],
    base: &[Value],
    events: &[Value],
) -> Option<bool> {
    let n = old.len();
    if n == 0 || !events.starts_with(base) || new.len() < n {
        return None;
    }
    let shared = old
        .iter()
        .zip(new)
        .take_while(|(a, b)| {
            let mut t = (*b).clone();
            t.inherited = a.inherited.clone();
            **a == t
        })
        .count();
    match classify(n, n, new.len(), shared).ok()? {
        Decision::AtBase if events.len() == base.len() => Some(false),
        Decision::ExtendLocal { from } if from == n => {
            let mut rest = &events[base.len()..];
            for t in &new[n..] {
                let count = rest.iter().take_while(|e| e["turnId"] == t.id).count();
                if t.status != "completed"
                    || t.inherited.is_some()
                    || count < 2
                    || rest[0]["item"]["type"] != "userMessage"
                    || rest[count - 1]["item"]["type"] != "agentMessage"
                {
                    return None;
                }
                rest = &rest[count..];
            }
            rest.is_empty().then_some(true)
        }
        _ => None,
    }
}
