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

pub(super) fn print_matches(req: &Request, data: &Value) {
    use history::argument as quote;
    let mut range = String::new();
    for key in ["since", "until"] {
        if let Some(values) = req.options.get(key) {
            range.push_str(&format!(" --{key} {}", values[0]));
        }
    }
    let coverage = &data["coverage"];
    let snapshot = quote(&coverage["snapshotId"]);
    let emit = |line: String| println!("{}", history::safe(&line));
    if coverage.is_array() {
        emit(format!("已授权范围 {coverage}"))
    } else {
        emit(format!(
            "项目 {}  快照 {}  来源 {}（仅已授权的归档）",
            coverage["projectId"], snapshot, coverage["sources"]
        ));
    }
    if data["messageIndexDegraded"] == true {
        println!("消息索引降级，已回查归档正文。");
    }
    if data["items"] == json!([]) && data["gaps"] == json!([]) {
        println!("本次查询范围内无匹配。");
    }
    for hit in data["items"].as_array().into_iter().flatten() {
        if let Some(cursor) = hit["turnCursor"].as_str() {
            emit(format!(
                "轮次 {} 条目 {} 时间 {} 字节位置 {}  {}",
                hit["turnId"], hit["itemId"], hit["timestamp"], hit["byteStart"], hit["snippet"]
            ));
            emit(format!(
                "展开轮次 macaron thread turns --snapshot {snapshot} --cursor {cursor} -- {}",
                quote(&coverage["threadId"])
            ));
        } else {
            emit(format!(
                "会话 {} {}  {}",
                hit["threadId"], hit["title"], hit["snippet"]
            ));
            if hit["titleTruncated"] == true {
                println!("标题已截断，完整标题请用 thread read 查阅。");
            }
            for version in hit["versions"].as_array().into_iter().flatten() {
                let snapshot = quote(&version["snapshotId"]);
                if coverage.is_array() {
                    emit(format!(
                        "版本 {} 来源 {}  {} {}",
                        version["snapshotId"],
                        version["locations"],
                        version["snippet"],
                        if version["equivalence"] == "unknown" {
                            "同版关系未知"
                        } else {
                            ""
                        }
                    ));
                }
                let command = format!(
                    "macaron thread occurrences --snapshot {snapshot}{range} -- {}",
                    quote(&hit["threadId"])
                );
                emit(format!(
                    "逐次定位 {}",
                    with_term(&command, req.positional[0])
                ));
            }
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        emit(format!("保留原查询条件，续页使用 --cursor {next}"));
    }
}

// Command substitution strips final LFs. Protect them with a sentinel
// removed inside a subshell, without mutating the caller's parameters.
pub(super) fn with_term(command: &str, term: &str) -> String {
    if term.ends_with('\n') {
        let protected = history::argument(&json!(format!("{term}x")));
        format!(r#"( set -- {protected} && {command} "${{1%x}}" )"#)
    } else {
        format!("{command} {}", history::argument(&json!(term)))
    }
}
