//! The user authenticates a receipt digest separately from the archive.
//! Only the initial completed turn establishes the logical conversation origin.
use crate::objects::VersionRef;
use crate::session::TurnInfo;
use macaron_core::storage::local::Platform;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Receipt {
    pub(crate) dataset: Uuid,
    pub(crate) device: Uuid,
    pub(crate) thread: Uuid,
    pub(crate) turn: Uuid,
    pub(crate) content: String,
}

pub(crate) fn content(
    mut t: TurnInfo,
    thread: &str,
    events: impl Iterator<Item = Value>,
) -> Option<String> {
    t.inherited = None;
    let mut rows = vec![];
    for mut e in events {
        if e["turnId"] != t.id {
            return None;
        }
        crate::objects::Record::retarget(&mut e, thread, None)?;
        rows.push(e);
    }
    (t.status == "completed" && !rows.is_empty()).then(|| {
        format!(
            "{:x}",
            Sha256::digest(json!(["first-turn-v1", t, rows]).to_string())
        )
    })
}

pub(crate) fn path(dir: &Path, thread: Uuid, turn: Uuid) -> PathBuf {
    dir.join(format!("origin-{thread}-{turn}.json"))
}

pub(crate) fn resolve(
    platform: Platform,
    dir: &Path,
    v: &VersionRef,
    thread: &str,
    info: &crate::session::ThreadInfo,
    records: &[crate::objects::Record],
) -> Option<Uuid> {
    let t = info.turns.as_ref()?.first()?;
    let origin = t.origin(v, thread);
    if origin.turn != t.id {
        return None;
    }
    let key = path(dir, origin.thread.parse().ok()?, origin.turn.parse().ok()?);
    let stored = (platform.files.read_setup)(&key).ok()?;
    let r: Receipt = serde_json::from_value(stored["receipt"].clone()).ok()?;
    if stored["sha256"] != format!("{:x}", Sha256::digest(json!(r).to_string()))
        || r.thread.to_string() != origin.thread
        || r.turn.to_string() != origin.turn
    {
        return None;
    }
    if !(platform.files.absent)(&key.with_extension("conflict")).ok()?
        || r.device.to_string() != origin.device
        || r.dataset.to_string() != origin.dataset
    {
        return None;
    }
    let mut matched = false;
    info.groups(records, |turn, offset, group| {
        if offset == 0 {
            matched = content(
                turn.clone(),
                thread,
                group.iter().map(|row| row.event.clone()),
            )? == r.content;
        }
        Some(())
    })?;
    matched.then_some(r.device)
}
