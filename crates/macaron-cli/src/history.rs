use crate::Request;
pub(crate) use macaron_core::backup::history::open;
#[allow(unused_imports)]
pub(crate) use macaron_core::backup::history::{fragment, project_record};
use serde_json::{json, Value};
pub(crate) fn query<'a>(req: &'a Request<'_>) -> macaron_core::backup::history::Request<'a> {
    macaron_core::backup::history::Request {
        options: &req.options,
        positional: &req.positional,
        since: req.since,
        until: req.until,
    }
}
pub(crate) fn page(
    req: &Request,
    view: &macaron_core::backup::published::Published,
    project: &str,
    device: &str,
    epoch: Option<uuid::Uuid>,
) -> Option<Value> {
    macaron_core::backup::history::page(&query(req), view, project, device, epoch)
}
// Escape terminal controls and direction overrides even inside historical IDs.
pub(crate) fn safe(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_control()
            || matches!(c,'\u{061c}'|'\u{200e}'..='\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        {
            use std::fmt::Write;
            write!(out, "\\u{:04x}", c as u32).unwrap();
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn argument(id: &Value) -> String {
    let raw = id.as_str().unwrap_or_default();
    // POSIX printf restores exact UTF-8 bytes. Archive IDs exclude newlines.
    if safe(raw) != raw {
        let bytes: String = raw.bytes().map(|b| format!("\\{b:03o}")).collect();
        return format!(r#""$(printf '{bytes}')""#);
    }
    format!("'{}'", raw.replace('\'', "'\\''"))
}

pub(crate) fn navigation(thread: &Value, snapshot: &Value) -> String {
    safe(&format!(
        "逐轮阅读（从最近开始） macaron thread turns --snapshot {} -- {}",
        argument(snapshot),
        argument(thread)
    ))
}

pub(crate) fn terminal(data: &Value) -> String {
    let mut lines = vec![format!(
        "项目 {} 会话 {} 快照 {} 来源 {} 遮盖 {}",
        data["projectId"], data["threadId"], data["snapshotId"], data["sources"], data["redacted"]
    )];
    if data["degradedMessageIndexParts"] != json!([]) {
        lines.push("消息索引降级，按正文读取".into());
    }
    if data["timeCoverageIncomplete"] == true {
        lines.push("部分轮次缺少开始时间，时间筛选覆盖不完整".into());
    }
    if let Some(id) = data["turnId"].as_str() {
        lines.push(format!("轮次 {id}"));
    }
    for row in data["items"].as_array().into_iter().flatten() {
        if let Some(messages) = row["messages"].as_array() {
            lines.push(format!(
                "轮次 {} {} 工具 {} 附件 {}",
                row["turnId"], row["startedAt"], row["toolCount"], row["assetCount"]
            ));
            for message in messages {
                lines.push(format!("{} {}", message["role"], message["text"]));
            }
            if row["truncated"] == true {
                lines.push("问答已截断，请用 thread items 从本轮开头续读".into());
            }
            lines.push(format!(
                "展开操作和全文 macaron thread items --snapshot {} -- {} {}",
                argument(&data["snapshotId"]),
                argument(&data["threadId"]),
                argument(&row["turnId"])
            ));
        } else {
            lines.push(format!(
                "条目 {} {} {} 字节 [{}, {}) / {} {}",
                row["itemId"],
                row["type"],
                row["timestamp"],
                row["byteStart"],
                row["byteEnd"],
                row["totalBytes"],
                row["content"].as_str().unwrap_or_default()
            ));
            for asset in row["assets"].as_array().into_iter().flatten() {
                lines.push(format!("附件引用 {asset}"));
            }
            if row["truncated"] == true {
                lines.push("条目已截断，下一页从本段末尾续读".into());
            }
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        lines.push(format!(
            "保留原查询条件，在子命令后插入或替换 --cursor {next}"
        ));
    }
    lines.iter().map(|s| safe(s)).collect::<Vec<_>>().join("\n")
}
