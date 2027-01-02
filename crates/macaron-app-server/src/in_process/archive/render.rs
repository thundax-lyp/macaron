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
        return macaron_runtime::query::search(&history::query(req), view, c, device, epoch);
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
    let mut report = if let Some(ids) = req.options.get("compare") {
        let (common, histories) = macaron_runtime::query::compare(view, thread, snapshot, ids)?;
        let versions = histories
            .into_iter()
            .zip(std::iter::once(snapshot).chain(ids.iter().copied()))
            .map(|(opened, id)| version(opened, id, device))
            .collect::<Vec<_>>();
        json!({"success":true,"data":{
            "threadId":thread,"projectId":sync,"title":versions.first()?["title"],
            "updatedAt":versions[0]["updatedAt"],"commonHistory":common,"versions":versions
        }})
    } else if req.command == "thread read" {
        let opened = history::open(view, thread, snapshot)?;
        detail(opened, thread, snapshot, sync, device)?
    } else {
        return history::page(req, view, sync, &device.to_string(), epoch);
    };
    report["data"]["datasetId"] = json!(dataset);
    Some(report)
}
pub(super) fn detail(
    opened: macaron_runtime::repository::published::History,
    thread: &str,
    snapshot: &str,
    sync: &str,
    device: Uuid,
) -> Option<Value> {
    let mut entry = version(opened, snapshot, device);
    let title = entry.as_object_mut()?.remove("title")?;
    let updated = entry.as_object_mut()?.remove("updatedAt")?;
    Some(json!({"success":true,"data":{
        "threadId":thread,"title":title,"projectId":sync,"updatedAt":updated,
        "versions":[entry]
    }}))
}
fn version(
    opened: macaron_runtime::repository::published::History,
    snapshot: &str,
    device: Uuid,
) -> Value {
    let info = opened.info;
    let history = opened.reading;
    json!({"title":info.title.or(info.name),"updatedAt":listing::updated(opened.updated_at).map(listing::utc),"snapshotId":snapshot,"versionId":snapshot,"originalSource":macaron_runtime::session::source_label(opened.origin),"sources":[device.to_string()],
                     "turns":info.turns,"tools":history.tools,
                     "degradedMessageIndexParts":history.degraded,
                     "redacted":history.masked,"queryOnly":history.masked,"records":history.records})
}
