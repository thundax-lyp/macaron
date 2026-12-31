use crate::in_process::Request;
pub(crate) use macaron_runtime::query::open;
use serde_json::Value;
pub(crate) fn query<'a>(req: &'a Request<'_>) -> macaron_runtime::query::Request<'a> {
    macaron_runtime::query::Request {
        options: &req.options,
        positional: &req.positional,
        since: req.since,
        until: req.until,
    }
}
pub(crate) fn page(
    req: &Request,
    view: &macaron_runtime::repository::published::Published,
    project: &str,
    device: &str,
    epoch: Option<uuid::Uuid>,
) -> Option<Value> {
    macaron_runtime::query::page(&query(req), view, project, device, epoch)
}
