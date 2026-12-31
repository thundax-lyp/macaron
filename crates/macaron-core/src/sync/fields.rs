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
