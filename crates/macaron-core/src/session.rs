//! Captured turn metadata. OriginTurn locates a candidate and grants no authority.
use serde::{Deserialize, Serialize};

pub(crate) fn unique_ids<'a>(mut ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = std::collections::HashSet::new();
    ids.all(|id| !id.is_empty() && seen.insert(id))
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ThreadInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub archived: Option<bool>,
    /// Native order, including empty pages. Older snapshots lack this information.
    pub turns: Option<Vec<TurnInfo>>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TurnInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherited: Option<OriginTurn>,
    pub id: String,
    pub status: String,
    pub started_at: Option<TurnTime>,
    pub completed_at: Option<TurnTime>,
    pub duration_ms: Option<i64>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(untagged)]
pub enum TurnTime {
    Integer(i64),
    Text(String),
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginTurn {
    pub dataset: String,
    pub device: String,
    pub snapshot: String,
    pub thread: String,
    pub turn: String,
}

use crate::objects::{Record, VersionRef};
impl OriginTurn {
    /// A native capture cannot attest its own archive provenance.
    pub fn discard_unverified(turns: &mut [Value]) -> Option<()> {
        for turn in turns {
            turn.as_object_mut()?.remove("macaronInherited");
        }
        Some(())
    }
    pub fn identifies(&self, v: &VersionRef, thread: &str, turn: &str) -> bool {
        self.dataset == v.dataset
            && self.device == v.device
            && self.thread == thread
            && self.turn == turn
    }
    pub fn matches(&self, v: &VersionRef, thread: &str, turn: &str) -> bool {
        self.snapshot == v.snapshot && self.identifies(v, thread, turn)
    }
}
use serde_json::Value;

impl TurnInfo {
    pub fn origin(&self, source: &VersionRef, thread: &str) -> OriginTurn {
        self.inherited.clone().unwrap_or_else(|| OriginTurn {
            dataset: source.dataset.clone(),
            device: source.device.clone(),
            snapshot: source.snapshot.clone(),
            thread: thread.into(),
            turn: self.id.clone(),
        })
    }

    /// Visit nonempty contiguous groups in native order, preserving global record offsets.
    pub(crate) fn groups<'a, T>(
        previous: &[Self],
        turns: &[Self],
        records: &'a [T],
        event: impl Fn(&T) -> &Value,
        mut visit: impl FnMut(&Self, usize, &'a [T]) -> Option<()>,
    ) -> Option<()> {
        unique_ids(previous.iter().chain(turns).map(|t| t.id.as_str())).then_some(())?;
        let mut start = 0;
        for turn in turns {
            let rest = &records[start..];
            let len = rest
                .iter()
                .take_while(|r| event(r)["turnId"] == turn.id)
                .count();
            if len == 0 {
                return None;
            }
            visit(turn, start, &rest[..len])?;
            start += len;
        }
        (start == records.len()).then_some(())
    }
    pub fn complete(&self, first: &Value, last: &Value) -> bool {
        self.status == "completed"
            && first["item"]["type"] == "userMessage"
            && last["item"]["type"] == "agentMessage"
    }
}
impl ThreadInfo {
    pub fn groups<'a>(
        &self,
        records: &'a [Record],
        visit: impl FnMut(&TurnInfo, usize, &'a [Record]) -> Option<()>,
    ) -> Option<()> {
        TurnInfo::groups(&[], self.turns.as_ref()?, records, |r| &r.event, visit)
    }
}
