//! Field-level three-way decisions. Only pins and group membership participate.
//! Read status and recency are never inputs or outputs of synchronization.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub pins: bool,
    pub groups: bool,
}

/// None means incomplete capture or no known baseline. Use Some(empty)
/// for an authoritative empty collection.
pub struct Comparison<'a, T> {
    pub local: Option<&'a T>,
    pub remote: Option<&'a T>,
    pub baseline: Option<&'a T>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Disabled,
    Incomplete,
    Equal,
    Publish,
    Restore,
    Conflict,
}

impl<T: Eq> Comparison<'_, T> {
    fn decide(self, enabled: bool) -> Decision {
        if !enabled {
            return Decision::Disabled;
        }
        let (Some(local), Some(remote)) = (self.local, self.remote) else {
            return Decision::Incomplete;
        };
        if local == remote {
            Decision::Equal
        } else if self.baseline == Some(local) {
            Decision::Restore
        } else if self.baseline == Some(remote) {
            Decision::Publish
        } else {
            Decision::Conflict
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub pins: Decision,
    pub groups: Decision,
}

impl Preferences {
    /// Compare fresh captures on every invocation. Preserve both copies and
    /// baseline for Disabled, Incomplete or Conflict. Advance other baselines
    /// only after independently verifying convergence.
    pub fn plan<P: Eq, G: Eq>(self, pins: Comparison<'_, P>, groups: Comparison<'_, G>) -> Plan {
        Plan {
            pins: pins.decide(self.pins),
            groups: groups.decide(self.groups),
        }
    }
}
