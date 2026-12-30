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
    let dataset = c["dataset"].as_str()?;
    let matches = |key, expected: &str| req.options.get(key).is_none_or(|ids| ids == &[expected]);
    if !matches("dataset", dataset)
        || !matches("project", sync)
        || req.options.get("from").is_some_and(
            |ids| !matches!(ids.as_slice(), [id] if Uuid::parse_str(id).ok() == Some(device)),
        )
    {
        return None;
    }
    let mut report = if req.command == "thread read" {
        let opened = history::open(view, thread, snapshot)?;
        detail(opened, thread, snapshot, sync, device)?
    } else {
        history::page(req, view, sync, &device.to_string(), epoch)?
    };
    if let Some(ids) = req.options.get("compare") {
        report["data"]["commonHistory"] = view.common_history(thread, snapshot, ids)?;
    }
    report["data"]["datasetId"] = json!(dataset);
    Some(report)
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
