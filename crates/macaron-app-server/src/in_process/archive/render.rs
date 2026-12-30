use super::*;
pub(super) fn render(
    req: &Request,
    view: &Published,
    c: &Value,
    device: Uuid,
    epoch: Option<Uuid>,
) -> Option<Value> {
    let list = req.command.ends_with(" list");
    if list {
        return listing::page(req, view, c, device);
    }
    let sync = c["syncId"].as_str()?;
    let thread = *req.positional.first()?;
    let snapshot = *req.options.get("snapshot")?.first()?;
    if req
        .options
        .get("revision")
        .is_some_and(|v| v != &[snapshot])
    {
        return None;
    }
    if matches!(req.command, "thread search" | "thread occurrences") {
        return macaron_core::query::search(&history::query(req), view, c, device, epoch);
    }
    if req.command != "thread read" {
        return history::page(req, view, sync, &device.to_string(), epoch);
    }
    let opened = history::open(view, thread, snapshot)?;
    detail(opened, thread, snapshot, sync, device)
}
pub(super) fn detail(
    opened: macaron_core::repository::published::History,
    thread: &str,
    snapshot: &str,
    sync: &str,
    device: Uuid,
) -> Option<Value> {
    let info = opened.info;
    let history = opened.reading;
    Some(json!({"success":true,"data":{
        "threadId":thread,"title":info.title.or(info.name),"projectId":sync,"updatedAt":listing::updated(opened.updated_at).map(listing::utc),
        "versions":[{"snapshotId":snapshot,"versionId":snapshot,"sources":[device.to_string()],
                     "turns":info.turns,"tools":history.tools,
                     "degradedMessageIndexParts":history.degraded,
                     "redacted":history.masked,"queryOnly":history.masked,"records":history.records}]
    }}))
}
