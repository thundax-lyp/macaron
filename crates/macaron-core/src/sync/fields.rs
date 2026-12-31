use serde_json::{json, Value};
use sha2::{Digest, Sha256};
pub fn title_key(name: &Option<String>) -> Value {
    json!(format!("{:x}", Sha256::digest(json!(name).to_string())))
}
pub enum TitleError {
    Unknown,
    Conflict,
}
pub fn title<'a>(
    local: &'a Option<String>,
    incoming: &'a Option<String>,
    base: &Value,
    same_title: bool,
    archived: Option<bool>,
    latest: bool,
) -> Result<&'a Option<String>, TitleError> {
    if !same_title || archived != Some(false) || (local != incoming && !latest) {
        return Err(TitleError::Unknown);
    }
    if local == incoming || title_key(local) == *base {
        Ok(incoming)
    } else if title_key(incoming) == *base {
        Ok(local)
    } else {
        Err(TitleError::Conflict)
    }
}
pub struct Archive {
    pub apply: bool,
    pub expected: bool,
    pub common: bool,
}
pub fn archive(local: bool, remote: bool, base: Option<bool>) -> Option<Archive> {
    let apply = local != remote && local == base?;
    let expected = if apply { remote } else { local };
    let common = if expected == remote { remote } else { base? };
    Some(Archive {
        apply,
        expected,
        common,
    })
}

/// A repaired publication covers a shorter peer history only when its metadata
/// agrees. The local copy must still match the published state exactly.
#[derive(PartialEq, Eq)]
pub struct PublishedFields<'a> {
    turns: usize,
    archived: bool,
    name: Option<&'a str>,
    title: Option<&'a str>,
}
impl<'a> PublishedFields<'a> {
    pub fn from_info(info: &'a crate::session::ThreadInfo) -> Option<Self> {
        Some(Self {
            turns: info.turns.as_ref()?.len(),
            archived: info.archived?,
            name: info.name.as_deref(),
            title: info.title.as_deref(),
        })
    }
    pub fn covers(&self, peer: &Self) -> bool {
        self.turns >= peer.turns
            && self.archived == peer.archived
            && self.name == peer.name
            && self.title == peer.title
    }
}
