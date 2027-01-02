//! Session metadata and validation of captured turn order.
pub(crate) mod origin;
use crate::{
    capture::History,
    snapshot::model::{bytes, clean, field, Error, Result, Skip},
};

pub use macaron_core::session::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
pub(crate) fn stamp(h: &History) -> Option<String> {
    Some(format!(
        "{:x}",
        Sha256::digest(
            bytes(&json!([
                h.metadata["id"],
                h.metadata["projectId"],
                h.metadata["cwd"],
                h.metadata["forkedFromId"],
                thread_info(h).ok()?,
                h.entries
            ]))
            .ok()?
        )
    ))
}

pub(crate) fn check_stamp(h: &History, expected: &str) -> Option<()> {
    (stamp(h)? == expected).then_some(())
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
            let status = crate::capture::terminal_status(turn).ok_or(Error::Invalid)?;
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

pub fn source_label(origin: Option<uuid::Uuid>) -> String {
    origin.map_or_else(|| "unknown".to_owned(), |id| id.to_string())
}
