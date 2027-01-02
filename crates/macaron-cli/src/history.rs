use serde_json::{json, Value};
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

pub(crate) fn origin(v: &Value) -> String {
    match v["originalSource"].as_str() {
        Some(s) if s != "unknown" => format!("原始来源 {}", safe(s)),
        _ => "原始来源未知".into(),
    }
}
pub(crate) fn terminal(data: &Value) -> String {
    let mut lines = vec![format!(
        "数据集 {} 项目 {} 会话 {} 快照 {} 保存设备 {} {} 遮盖 {}",
        data["datasetId"],
        data["projectId"],
        data["threadId"],
        data["snapshotId"],
        data["sources"],
        origin(data),
        data["redacted"]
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
                lines.push(format!(
                    "记录 {} {} {}",
                    message["recordIndex"], message["role"], message["text"]
                ));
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
                "轮次 {} 记录 {} 条目 {} {} {} 字节 [{}, {}) / {} {}",
                data["turnId"],
                row["recordIndex"],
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
