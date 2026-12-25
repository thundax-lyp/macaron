use super::*;
use backup::published::{Item, Query};
use chrono::{DateTime, SecondsFormat, Utc};

pub(super) fn updated(seconds: Option<i64>) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(seconds?, 0)
}

pub(super) fn utc(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

pub(super) fn page(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
    let arg = |key| req.options.get(key).map(|v| v[0]);
    let instant = |t: DateTime<Utc>| (t.timestamp(), t.timestamp_subsec_nanos());
    let query = Query {
        snapshot: arg("snapshot"),
        projects: req.options.get("project").map(Vec::as_slice),
        title: arg("title"),
        limit: arg("limit").unwrap_or("20").parse().ok()?,
        since: req.since.map(instant),
        until: req.until.map(instant),
    };
    let page = view.page(config["target"].as_str()?, query, arg("cursor"))?;
    let sync = config["syncId"].as_str()?;
    let items: Vec<_> = page.items.into_iter().map(|item| match item {
        Item::Snapshot(e) => json!({
            "id":e.snapshot,"createdAt":e.created_at_ms.and_then(DateTime::from_timestamp_millis).map(utc),"device":device,
            "coverage":{"projectId":sync,"scope":"authorized"},"projectCount":1,
            "threadCount":e.count(),"redacted":e.masked(),"complete":null
        }),
        Item::Thread(id, t) => json!({
            "threadId":t.thread,"title":t.title,"projectId":sync,"updatedAt":updated(t.updated_at).map(utc),
            "versions":[{"snapshotId":id,"versionId":id,"sources":[device],"redacted":t.masked}]
        }),
    }).collect();
    let mut gaps: Vec<_> = page
        .unknown_time
        .iter()
        .map(|id| json!({"id":id,"reason":"unknownTime"}))
        .collect();
    if page.unavailable {
        gaps.push(json!({"reason":"unavailable"}));
    }
    let next = page.next;
    let partial = page.unavailable || page.has_unknown_time;
    let mut report =
        json!({"success":!partial,"data":{"items":items,"nextCursor":next,"gaps":gaps}});
    if partial {
        report["error"] = if page.unavailable {
            json!("部分结果：请核对授权与归档完整性。")
        } else {
            json!("部分结果：时间未知的记录无法判断，请去掉时间条件重查。")
        };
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
                "{}  项目 {}  授权内会话 {}  设备 {}  {}  {}  thread list --snapshot {id}",
                time(&item["createdAt"]),
                item["coverage"]["projectId"],
                item["threadCount"],
                item["device"].as_str().unwrap(),
                if item["redacted"] == true {
                    "已遮盖"
                } else {
                    "未遮盖"
                },
                match item["complete"].as_bool() {
                    Some(true) => "完整",
                    Some(false) => "不完整",
                    None => "完整性未知",
                }
            );
        } else {
            let v = &item["versions"][0];
            let id = item["threadId"].as_str().unwrap();
            let snapshot = v["snapshotId"].as_str().unwrap();
            let revision = v["versionId"].as_str().unwrap();
            let options = format!("--snapshot {snapshot} --revision {revision}");
            let args = if id.starts_with('-') {
                format!("{options} -- {id}")
            } else {
                format!("{id} {options}")
            };
            println!(
                "{}  标题 {}  thread read {args}",
                time(&item["updatedAt"]),
                item["title"]
            );
        }
    }
    if let Some(error) = report["error"].as_str() {
        if data["gaps"] == json!([]) {
            eprintln!("{error} 时间缺口见后续页。");
        } else {
            eprintln!("{error} {}", data["gaps"]);
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        println!("下一页保留原条件并加 --cursor {next}");
    }
}
