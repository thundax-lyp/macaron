//! Local project switches. Omitted settings retain their saved values.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub pins: bool,
    pub groups: bool,
}
