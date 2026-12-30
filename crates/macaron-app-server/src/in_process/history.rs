use crate::in_process::Request;
pub(crate) use macaron_core::query::open;
use serde_json::Value;
pub(crate) fn query<'a>(req: &'a Request<'_>) -> macaron_core::query::Request<'a> {
    macaron_core::query::Request {
        options: &req.options,
        positional: &req.positional,
        since: req.since,
        until: req.until,
    }
}
pub(crate) fn page(
    req: &Request,
    view: &macaron_core::repository::published::Published,
    project: &str,
    device: &str,
    epoch: Option<uuid::Uuid>,
) -> Option<Value> {
    macaron_core::query::page(&query(req), view, project, device, epoch)
}
