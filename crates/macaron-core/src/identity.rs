use serde::{Deserialize, Serialize};
use uuid::Uuid;
/// Embedded in a snapshot or tombstone. None on a legacy record means
/// unknown. A deserialized source never becomes a local Device.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    device_id: Uuid,
    device_name: String,
}

impl Source {
    pub fn new(device_id: Uuid, device_name: String) -> Self {
        Self {
            device_id,
            device_name,
        }
    }
    pub fn id(&self) -> Uuid {
        self.device_id
    }

    pub fn name(&self) -> &str {
        &self.device_name
    }
}

pub fn valid(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains(char::is_control)
}
