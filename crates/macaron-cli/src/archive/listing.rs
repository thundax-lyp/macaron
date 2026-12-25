use super::*;
use chrono::{DateTime, SecondsFormat, Utc};
use std::cmp::Reverse;

pub(super) fn updated(seconds: Option<i64>) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(seconds?, 0)
}

pub(super) fn utc(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

pub(super) fn page(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
    let arg = |key| req.options.get(key).map(|v| v[0]);
    let fixed = arg("snapshot");
    let limit: usize = arg("limit").unwrap_or("20").parse().ok()?;
    let cursor = arg("cursor");
    let (through, offset) = match cursor {
        None => (None, 0),
        Some(token) => {
            let (end, rest) = token.split_once('.')?;
            let start: usize = rest.split_once('.')?.0.parse().ok()?;
            if start == 0 || !start.is_multiple_of(limit) {
                return None;
            }
            (Some(end), start)
        }
    };
    let directory = view.directory(fixed, through).ok()?;
    let sync = config["syncId"].as_str()?;
    let project = req.options.get("project");
    let matches_project = project.is_none_or(|ids| ids.contains(&sync));
    let title = arg("title");
    // Bind the exact authorized prefix, including immutable manifest pins.
    // This checksum detects stale navigation, never acts as a capability.
    let binding = json!([
        config,
        device,
        req.command,
        project,
        title,
        limit,
        fixed,
        req.since.map(utc),
        req.until.map(utc),
        directory
    ]);
    let digest = ObjectRef::seal(&serde_json::to_vec(&binding).ok()?).sha256;
    let token = |n| {
        let end = &directory.last()?.snapshot;
        let hash = ObjectRef::seal(&serde_json::to_vec(&(digest, n)).ok()?).sha256;
        Some(format!(
            "{end}.{n}.{}",
            hash.map(|b| format!("{b:02x}")).concat()
        ))
    };
    if cursor.is_some() && token(offset).as_deref() != cursor {
        return None;
    }
    let mut gaps = Vec::new();
    let mut include = |time: Option<DateTime<Utc>>, id: &str| {
        if let Some(t) = time {
            req.since.is_none_or(|s| t >= s) && req.until.is_none_or(|u| t < u)
        } else if req.since.is_some() || req.until.is_some() {
            gaps.push(json!({"id":id,"reason":"unknownTime"}));
            false
        } else {
            true
        }
    };
    let mut rows = Vec::new();
    for entry in directory.iter().filter(|_| matches_project) {
        let id = &entry.snapshot;
        if fixed.is_none() {
            let time = entry
                .created_at_ms
                .and_then(DateTime::from_timestamp_millis);
            if include(time, id) {
                rows.push((Reverse(time),id,json!({
                    "id":id,"createdAt":time.map(utc),"device":device,
                    "coverage":{"projectId":sync,"scope":"authorized"},"projectCount":1,
                    "threadCount":entry.threads.len(),"redacted":entry.threads.iter().any(|t|t.masked),
                    "complete":null
                })));
            }
        } else {
            for t in &entry.threads {
                let time = updated(t.updated_at);
                if title.is_none_or(|q| t.title.as_ref().is_some_and(|s| s.contains(q)))
                    && include(time, &t.thread)
                {
                    rows.push((Reverse(time),&t.thread,json!({
                        "threadId":t.thread,"title":t.title,"projectId":sync,"updatedAt":time.map(utc),
                        "versions":[{"snapshotId":id,"versionId":id,"sources":[device],"redacted":t.masked}]
                    })));
                }
            }
        }
    }
    rows.sort_by_key(|r| (r.0, r.1));
    if cursor.is_some() && offset >= rows.len() {
        return None;
    }
    let next = if offset + limit < rows.len() {
        Some(token(offset + limit)?)
    } else {
        None
    };
    let items: Vec<_> = rows
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|r| r.2)
        .collect();
    let mut report =
        json!({"success":gaps.is_empty(),"data":{"items":items,"nextCursor":next,"gaps":gaps}});
    if !gaps.is_empty() {
        report["error"] = json!("部分结果：时间未知的记录无法判断，请去掉时间条件重查。");
        report["results"] = json!([{"projectId":sync,"success":false,"error":report["error"]}]);
    }
    Some(report)
}

pub(super) fn print(report: &Value) {
    let data = &report["data"];
    let time = |v: &Value| v.as_str().unwrap_or("时间未知").to_owned();
    if data["items"] == json!([]) && report["success"] == true {
        println!("无命中");
    }
    for item in data["items"].as_array().unwrap() {
        if let Some(id) = item["id"].as_str() {
            println!(
                "{}  项目 {}  会话 {}  thread list --snapshot {id}",
                time(&item["createdAt"]),
                item["coverage"]["projectId"],
                item["threadCount"]
            );
        } else {
            let v = &item["versions"][0];
            println!(
                "{}  标题 {}  thread read {} --snapshot {} --revision {}",
                time(&item["updatedAt"]),
                item["title"],
                item["threadId"].as_str().unwrap(),
                v["snapshotId"].as_str().unwrap(),
                v["versionId"].as_str().unwrap()
            );
        }
    }
    if let Some(error) = report["error"].as_str() {
        eprintln!("{error} {}", data["gaps"]);
    }
    if let Some(next) = data["nextCursor"].as_str() {
        println!("下一页保留原条件并加 --cursor {next}");
    }
}
