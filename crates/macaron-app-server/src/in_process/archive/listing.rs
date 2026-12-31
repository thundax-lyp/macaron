use super::*;
pub(super) use macaron_runtime::query::{updated, utc};
pub(super) fn page(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
    macaron_runtime::query::list(&history::query(req), view, config, device)
}
