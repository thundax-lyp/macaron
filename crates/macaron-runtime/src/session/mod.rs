//! Session metadata and validation of captured turn order.
use crate::{
    capture::History,
    snapshot::model::{clean, field, Error, Result, Skip},
};

pub use macaron_core::session::*;
use std::collections::HashSet;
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
