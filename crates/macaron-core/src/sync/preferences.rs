//! Local project switches. Omitted settings retain their saved values.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub pins: bool,
    pub groups: bool,
}

/// Only enabled fields have a publication. A revision identifies a value change,
/// not a refresh of its snapshot or an acknowledgement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrganizationField {
    pub scope: String,
    pub snapshot: String,
    pub value: Option<String>,
    pub revision: uuid::Uuid,
    pub seen: Option<(String, uuid::Uuid)>,
}
impl OrganizationField {
    pub fn merge(
        scope: String,
        snapshot: String,
        local: Option<String>,
        prior: Option<&Self>,
        peer: Option<&Self>,
        fresh: fn() -> uuid::Uuid,
    ) -> Option<Self> {
        let mut value = local;
        let mut seen = prior.and_then(|p| p.seen.clone());
        if let Some(other) = peer {
            let remote_changed = seen.as_ref() != Some(&(other.scope.clone(), other.revision));
            let acknowledged =
                prior.is_some_and(|p| other.seen.as_ref() == Some(&(scope.clone(), p.revision)));
            if remote_changed && value != other.value {
                if prior.is_some_and(|p| p.value == value && acknowledged)
                    || (prior.is_none() && value.is_none())
                {
                    value = other.value.clone();
                } else if !prior.is_some_and(|p| p.value == other.value)
                    && !(other.value.is_none() && prior.is_none() && other.seen.is_none())
                {
                    return None;
                }
            }
            seen = Some((other.scope.clone(), other.revision));
        }
        let revision = prior
            .filter(|p| p.value == value)
            .map_or_else(fresh, |p| p.revision);
        Some(Self {
            scope,
            snapshot,
            value,
            revision,
            seen,
        })
    }
}
