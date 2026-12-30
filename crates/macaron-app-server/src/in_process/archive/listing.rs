use super::*;
pub(super) use macaron_core::query::{updated, utc};
pub(super) fn page(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
    macaron_core::query::list(&history::query(req), view, config, device)
}
