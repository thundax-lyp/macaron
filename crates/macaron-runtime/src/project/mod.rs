//! Project metadata and local binding policy.
pub mod binding;
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProjectInfo {
    pub name: Option<String>,
    pub title: Option<String>,
    pub roots: Option<Vec<String>>,
    pub archived: Option<bool>,
}

impl ProjectInfo {
    // Roots describe the captured binding, not the project version.
    pub(crate) fn business(&self) -> (Option<&str>, Option<&str>, Option<bool>) {
        (self.name.as_deref(), self.title.as_deref(), self.archived)
    }
}
