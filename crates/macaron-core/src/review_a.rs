//! One-shot review of a frozen save plan. No storage or RPC access.
//! Callers supply immutable snapshots and must publish only the returned
//! payloads to the bound destination. A plan is not evidence of persistence.
use crate::{
    capture::History,
    objects::ObjectRef,
    risk::{scan, Input, Source, Summary},
};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Interactive,
    Automatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    Plain,
    Encrypted,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Content<'a> {
    Text(&'a [u8]),
    History(&'a History),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Representation<'a> {
    Original,
    /// The trusted transformer must verify replacement ranges, structure,
    /// references and dependency boundaries against this exact snapshot.
    VerifiedMask(&'a [u8]),
    UnverifiedMask,
}

#[derive(PartialEq)]
pub struct Item<'a> {
    /// Stable within the destination. Include revision data absent from Content.
    pub identity: &'a str,
    pub content: Content<'a>,
    pub display: bool,
    pub representation: Representation<'a>,
    /// Positions of all required items, including indirect resources via edges.
    pub requires: &'a [usize],
}

#[derive(PartialEq)]
pub struct Plan<'a> {
    /// Canonical target including account, operation and policy scope.
    pub destination: &'a str,
    pub protection: Protection,
    pub mode: Mode,
    pub items: &'a [Item<'a>],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyScope,
    InvalidIdentity,
    Changed,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EmptyScope => "missing destination or items",
            Self::InvalidIdentity => "missing or duplicate item identity",
            Self::Changed => "save plan changed; review required",
        })
    }
}
impl std::error::Error for Error {}

#[derive(Debug)]
pub struct Notice {
    pub mode: Mode,
    pub protection: Protection,
    pub risks: Summary,
}

pub struct Pending<'a> {
    frozen: Plan<'a>,
    notice: Notice,
}

fn inspect(items: &[Item<'_>]) -> Summary {
    let seals: Vec<_> = items
        .iter()
        .map(|item| match item.content {
            Content::Text(bytes) => Some(ObjectRef::seal(bytes)),
            Content::History(_) => None,
        })
        .collect();
    let inputs: Vec<_> = items
        .iter()
        .zip(&seals)
        .map(|(item, seal)| {
            let source = match item.content {
                Content::History(history) => Source::History(history),
                Content::Text(bytes) => Source::Text(seal.as_ref().expect("text seal"), bytes),
            };
            Input::Authorized {
                display: item.display,
                source,
            }
        })
        .collect();
    scan(&inputs)
}

/// Only pass sources authorized for scanning. Present the notice before
/// requesting a decision. Absence of confirmation always pauses publication.
pub fn review(plan: Plan<'_>) -> Result<Pending<'_>, Error> {
    if plan.destination.trim().is_empty() || plan.items.is_empty() {
        return Err(Error::EmptyScope);
    }
    let mut seen = std::collections::HashSet::new();
    if plan
        .items
        .iter()
        .any(|item| item.identity.trim().is_empty() || !seen.insert(item.identity))
    {
        return Err(Error::InvalidIdentity);
    }
    let notice = Notice {
        mode: plan.mode,
        protection: plan.protection,
        risks: inspect(plan.items),
    };
    Ok(Pending {
        frozen: plan,
        notice,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Cancel,
    Defer,
    Confirm,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Cancelled,
    Paused,
    Partial,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    UnverifiedMask,
    ResidualRisk,
    Dependency,
    Unchecked,
}

pub struct Publication<'a> {
    destination: &'a str,
    protection: Protection,
    writes: Vec<(usize, Content<'a>)>,
    skipped: Vec<(usize, Skip)>,
    status: Status,
}

impl<'a> Publication<'a> {
    pub fn target(&self) -> (&'a str, Protection) {
        (self.destination, self.protection)
    }
    pub fn status(&self) -> &Status {
        &self.status
    }
    pub fn writes(&self) -> &[(usize, Content<'a>)] {
        &self.writes
    }
    pub fn skipped(&self) -> &[(usize, Skip)] {
        &self.skipped
    }
}

impl Pending<'_> {
    pub fn notice(&self) -> &Notice {
        &self.notice
    }

    /// Consume even on mismatch. Obtain a new notice and decision after Changed.
    /// Confirm must cover every original in the plan, including automatic saves.
    pub fn decide<'a>(
        self,
        decision: Decision,
        current: Plan<'a>,
    ) -> Result<Publication<'a>, Error> {
        let mut result = Publication {
            destination: current.destination,
            protection: current.protection,
            writes: Vec::new(),
            skipped: Vec::new(),
            status: Status::Paused,
        };
        match decision {
            Decision::Cancel => {
                result.status = Status::Cancelled;
                return Ok(result);
            }
            Decision::Defer => return Ok(result),
            Decision::Confirm if self.frozen != current => return Err(Error::Changed),
            Decision::Confirm => {}
        }
        let items = current.items;
        let mut dependents = vec![Vec::new(); items.len()];

        let mut remaining = vec![0; items.len()];
        let mut queue = VecDeque::new();
        let mut blocked = vec![Some(Skip::Dependency); items.len()];
        for (i, item) in items.iter().enumerate() {
            if let Some(reason) = check(item) {
                blocked[i] = Some(reason);
                continue;
            }
            remaining[i] = item.requires.len();
            for &dep in item.requires {
                if let Some(edges) = dependents.get_mut(dep) {
                    edges.push(i);
                }
            }
            if remaining[i] == 0 {
                queue.push_back(i);
            }
        }
        // Missing, skipped and cyclic prerequisites never release their dependents.
        while let Some(i) = queue.pop_front() {
            blocked[i] = None;
            for &parent in &dependents[i] {
                remaining[parent] -= 1;
                if remaining[parent] == 0 {
                    queue.push_back(parent);
                }
            }
            let item = &items[i];
            let payload = match item.representation {
                Representation::Original => item.content,
                Representation::VerifiedMask(bytes) => Content::Text(bytes),
                Representation::UnverifiedMask => unreachable!("excluded during preflight"),
            };
            result.writes.push((i, payload));
        }
        result.skipped = blocked
            .into_iter()
            .enumerate()
            .filter_map(|(i, reason)| reason.map(|r| (i, r)))
            .collect();
        if !result.writes.is_empty() {
            result.status = if result.skipped.is_empty() {
                Status::Ready
            } else {
                Status::Partial
            };
        }
        Ok(result)
    }
}

fn check(item: &Item<'_>) -> Option<Skip> {
    if item.representation == Representation::UnverifiedMask {
        return Some(Skip::UnverifiedMask);
    }
    if !inspect(std::slice::from_ref(item)).unchecked.is_empty() {
        return Some(Skip::Unchecked);
    }
    if let Representation::VerifiedMask(bytes) = item.representation {
        let seal = ObjectRef::seal(bytes);
        let summary = scan(&[Input::Authorized {
            display: false,
            source: Source::Text(&seal, bytes),
        }]);
        if bytes.is_empty() || !summary.unchecked.is_empty() {
            return Some(Skip::UnverifiedMask);
        }
        if !summary.counts.is_empty() {
            return Some(Skip::ResidualRisk);
        }
    }
    None
}
