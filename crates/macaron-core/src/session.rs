//! Captured turn metadata. OriginTurn locates a candidate and grants no authority.
use serde::{Deserialize, Serialize};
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
