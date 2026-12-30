//! Session metadata and validation of captured turn order.
use crate::{
    capture::History,
    snapshot::model::{clean, field, Error, Result, Skip},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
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
    pub(crate) dataset: String,
    pub(crate) device: String,
    pub(crate) snapshot: String,
    pub(crate) thread: String,
    pub(crate) turn: String,
}
fn turns(history: &History) -> Result<Vec<TurnInfo>> {
    let mut seen = HashSet::new();
    history
        .turns
        .iter()
        .map(|turn| {
            let id = turn["id"].as_str().ok_or(Error::Invalid)?;
            // IDs join records to pages. Masking one would break that association.
            if !clean(id) || !seen.insert(id) {
                return Err(Error::Invalid);
            }
            let Some(status @ ("completed" | "failed" | "interrupted")) = turn["status"].as_str()
            else {
                return Err(Error::Invalid);
            };
            Ok(TurnInfo {
                inherited: field(turn, "macaronInherited")?,
                id: id.into(),
                status: status.into(),
                started_at: field(turn, "startedAt")?,
                completed_at: field(turn, "completedAt")?,
                duration_ms: field(turn, "durationMs")?,
            })
        })
        .collect()
}

pub(crate) fn thread_info(h: &History) -> std::result::Result<ThreadInfo, Skip> {
    Ok(ThreadInfo {
        name: field(&h.metadata, "name").map_err(|_| Skip::InvalidMetadata)?,
        title: field(&h.metadata, "title").map_err(|_| Skip::InvalidMetadata)?,
        archived: h.archived,
        turns: Some(turns(h).map_err(|_| Skip::InvalidTurns)?),
    })
}
