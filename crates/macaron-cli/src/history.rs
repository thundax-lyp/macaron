//! Fixed Local snapshots. Call under the archive configuration lock and keep
//! that lock through output. No grant or history survives a page request.
use crate::Request;
use chrono::{DateTime, Utc};
use macaron_core::{
    backup::published::{History, Published},
    objects::{ObjectRef, Record},
    reader::Tool,
};
use serde_json::{json, Value};
use std::collections::HashMap;

const CHUNK: usize = 4096;
// Consume only LA09's disposable display copy. Match every native slot in
// order, independently of the stored pointer. Never dereference a blob.
pub(crate) fn project_record(thread: &str, record: &mut Record) -> Option<()> {
    use macaron_core::assets::{Kind, Kind::*, Position};
    let event = &mut record.event;
    let turn = event["turnId"].as_str()?.to_owned();
    let item = event.get_mut("item")?;
    let id = item["id"].as_str()?.to_owned();
    let mut refs = record.assets.iter_mut().enumerate();
    let mut replace = |part: &mut Value, path: String, field: &str, kinds: &[Kind]| {
        let (slot, asset) = refs.next()?;
        let mut pos: Position = serde_json::from_str(&asset.location).ok()?;
        if pos.thread != thread
            || pos.turn != turn
            || pos.item != id
            || pos.pointer != format!("{path}{field}")
            || !kinds.contains(&pos.kind)
        {
            return None;
        }
        part.pointer(field)?.as_str()?;
        pos.source_key = None;
        asset.location = serde_json::to_string(&pos).ok()?;
        *part = json!({"type":"assetRef","slot":slot});
        Some(())
    };
    let prefix = match item["type"].as_str()? {
        "userMessage" => "/content",
        "dynamicToolCall" => "/contentItems",
        "mcpToolCall" => "/result/content",
        "imageGeneration" => {
            let result = item.get_mut("result")?;
            replace(result, "/result".into(), "", &[Generated])?;
            ""
        }
        "plan" | "reasoning" => "",
        "agentMessage" if item["text"].is_string() => "",
        "commandExecution"
            if item["command"].is_string() && item["aggregatedOutput"].is_string() =>
        {
            item.as_object_mut()?.remove("cwd");
            ""
        }
        _ => return None,
    };
    if !prefix.is_empty() {
        let parts = item.pointer_mut(prefix)?.as_array_mut()?;
        for (i, part) in parts.iter_mut().enumerate() {
            let path = format!("{prefix}/{i}");
            match (prefix, part["type"].as_str()?) {
                (_, "text") | ("/contentItems", "inputText") => {
                    part["text"].as_str()?;
                }
                ("/content", "image") => replace(part, path, "/url", &[Inline])?,
                ("/content", "localImage") => replace(part, path, "/path", &[LocalImage])?,
                ("/contentItems", "inputImage") => replace(part, path, "/imageUrl", &[ToolImage])?,
                ("/result/content", "image") => replace(part, path, "/data", &[ToolImage])?,
                ("/result/content", "resource") => {
                    replace(part, path, "/resource/blob", &[ToolImage, ToolBlob])?
                }
                _ => return None,
            }
        }
    }
    if prefix == "/content" && item["content"].as_array()?.len() > 1 {
        let mut joined = String::new();
        let mut starts = Vec::new();
        for text in user_text(item) {
            starts.push(joined.len());
            joined.push_str(text);
        }
        check_text(&joined, &starts).then_some(())?;
    }
    (refs.next().is_none() && displayable(event)).then_some(())
}

fn user_text(item: &Value) -> impl Iterator<Item = &str> {
    item["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p["text"].as_str())
}

// Refuse residual or ambiguous media, including nested tool payloads.
fn displayable(value: &mut Value) -> bool {
    match value {
        Value::Object(fields) => {
            fields.remove("sourceKey");
            const KNOWN: &str = "threadId turnId item outputDeferred id timestamp type status slot
                summary text text_elements textElements byteRange start end placeholder phase content
                command output aggregatedOutput exitCode durationMs processId commandActions source
                server tool arguments query input result contentItems success error message";
            fields.iter_mut().all(|(key, v)| {
                if v.is_null() {
                    safe_text(key)
                } else {
                    KNOWN.split_ascii_whitespace().any(|k| k == key) && displayable(v)
                }
            })
        }
        Value::Array(rows) => rows.iter_mut().all(displayable),
        Value::String(s) => safe_text(s),
        _ => true,
    }
}

fn safe_text(s: &str) -> bool {
    check_text(s, &[])
}

fn check_text(mut s: &str, starts: &[usize]) -> bool {
    if !no_payload(s, starts) {
        return false;
    }
    if s.contains('\\') {
        // Decode each JSON string token before duplicate keys can hide values.
        while let Some(start) = s.find('"') {
            let mut tokens = serde_json::Deserializer::from_str(&s[start..]).into_iter::<String>();
            if let Some(Ok(token)) = tokens.next() {
                if !no_payload(&token, &[]) {
                    return false;
                }
                s = &s[start + tokens.byte_offset()..];
            } else {
                break; // Malformed string, not a complete JSON document.
            }
        }
    }
    true
}

fn data_scheme(header: &str, offset: usize, starts: &[usize]) -> bool {
    // Walk backwards from the marker through contiguous parameters. A quoted
    // parameter can itself mention the scheme. Keep offsets in original bytes.
    let mut end = offset + header.len();
    for part in header.rsplit(';') {
        let start = end - part.len();
        if let Some((at, mime)) = part.rmatch_indices('d').find_map(|(at, _)| {
            let mut tail = part[at + 1..]
                .chars()
                .filter(|c| !matches!(c, '\t' | '\r' | '\n'));
            tail.by_ref()
                .take(4)
                .eq("ata:".chars())
                .then(|| (at, tail.collect::<String>()))
        }) {
            let typed = mime.contains('/');
            if !mime.contains(['"', '\'', '#', ':', '<', '>', '`'])
                && (typed || mime.trim().is_empty() || !mime.contains(char::is_whitespace))
                && (typed
                    || starts.binary_search(&(start + at)).is_ok()
                    || !part[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
            {
                return true;
            }
        }
        let param = part.replace(['\t', '\r', '\n'], "");
        let (key, value) = param.split_once('=').unwrap_or((&param, ""));
        let value = value.trim();
        if key.trim().contains(char::is_whitespace)
            || key.contains(['"', '\'', '#'])
            || value.contains('#')
            || (value.contains([' ', '"']) && !(value.starts_with('"') && value.ends_with('"')))
        {
            break;
        }
        end = start.saturating_sub(1);
    }
    false
}

fn no_payload(s: &str, starts: &[usize]) -> bool {
    // Check decoded strings before JSON escaping or pagination. URL parsing
    // removes ASCII tabs and newlines even inside the scheme and marker.
    let text = s.to_ascii_lowercase();
    let mut rest = text.as_str();
    while let Some((header, body)) = rest.split_once(',') {
        let offset = text.len() - rest.len();
        rest = body;
        let Some((media, marker)) = header.rsplit_once(';') else {
            continue;
        };
        if marker.replace(['\t', '\r', '\n'], "").trim_matches(' ') == "base64"
            && data_scheme(media, offset, starts)
            && body.trim_start().starts_with(|c: char| {
                c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '%' | '-' | '_')
            })
        {
            return false;
        }
    }
    true
}

pub(crate) fn open(view: &Published, thread: &str, snapshot: &str) -> Option<History> {
    let (_, mut opened) = view.open(thread, snapshot).ok()?;
    let info = &opened.info;
    let title = info.title.as_ref().or(info.name.as_ref());
    if !safe_text(thread) || title.is_some_and(|s| !safe_text(s)) {
        return None;
    }
    for turn in info.turns.iter().flatten() {
        if !safe_text(&turn.id) || !safe_text(&turn.status) {
            return None;
        }
        for time in [&turn.started_at, &turn.completed_at].into_iter().flatten() {
            if let macaron_core::backup::TurnTime::Text(s) = time {
                safe_text(s).then_some(())?;
            }
        }
    }
    for record in &mut opened.reading.records {
        project_record(thread, record)?;
    }
    Some(opened)
}

fn instant(value: &Value) -> Option<DateTime<Utc>> {
    if let Some(seconds) = value.as_i64() {
        DateTime::from_timestamp(seconds, 0)
    } else {
        value.as_str()?.parse().ok()
    }
}

// A checksum detects misplaced cursors. Positions are untrusted even on match.
fn cursor(scope: &Value, index: usize, offset: usize) -> String {
    let bytes = json!([scope, index, offset]).to_string();
    let hash = ObjectRef::seal(bytes.as_bytes()).sha256;
    let tag = u128::from_be_bytes(hash[..16].try_into().unwrap());
    format!("{index}.{offset}.{tag:032x}")
}

fn position(scope: &Value, token: &str) -> Option<(usize, usize)> {
    let mut fields = token.split('.');
    let i = fields.next()?.parse().ok()?;
    let offset = fields.next()?.parse().ok()?;
    (cursor(scope, i, offset) == token).then_some((i, offset))
}

type Row<'a> = (usize, &'a Record);

fn summary(rows: &[Row], tools: &[bool]) -> Value {
    let mut messages = vec![];
    let (mut calls, mut assets, mut remaining) = (0, 0, CHUNK);
    let mut truncated = false;
    for &(n, record) in rows {
        calls += usize::from(tools[n]);
        assets += record.assets.len();
        let item = &record.event["item"];
        let (role, text) = match item["type"].as_str() {
            Some("userMessage") => ("user", user_text(item).collect::<String>()),
            Some("agentMessage") => (
                "assistant",
                item["text"].as_str().unwrap_or_default().into(),
            ),
            _ => continue,
        };
        if remaining == 0 || messages.len() >= 20 {
            truncated = true;
            continue;
        }
        let end = text.floor_char_boundary(remaining);
        truncated |= end < text.len();
        messages.push(json!({"role":role,"text":&text[..end],"recordIndex":n}));
        remaining -= end;
    }
    json!({"messages":messages,"toolCount":calls,"assetCount":assets,"truncated":truncated})
}

pub(crate) fn fragment((n, record): Row, offset: usize) -> Option<(Value, usize)> {
    let event = &record.event;
    let item = &event["item"];
    // Concatenate UTF-8 fragments before parsing the masked JSON item.
    let text = item.to_string();
    if offset >= text.len() || !text.is_char_boundary(offset) {
        return None;
    }
    let end = text.floor_char_boundary(offset + CHUNK);
    let more = end < text.len();
    let mut row = json!({
        "recordIndex":n,"itemId":item["id"],"type":item["type"],
        "timestamp":instant(item.get("timestamp").unwrap_or(&event["timestamp"])).map(|t|t.to_rfc3339()),
        "byteStart":offset,"byteEnd":end,"totalBytes":text.len(),
        "content":&text[offset..end],"truncated":more
    });
    if offset == 0 {
        row["assets"] = json!(record.assets);
    }
    Some((row, if more { end } else { 0 }))
}

pub(crate) fn page(req: &Request, view: &Published, project: &str, device: &str) -> Option<Value> {
    let thread = *req.positional.first()?;
    let snapshot = *req.options.get("snapshot")?.first()?;
    let turn = req.positional.get(1).copied();
    let opts = &req.options;

    // Request has already checked command arity and the 1..=100 limit.
    let limit = opts.get("limit").map_or("20", |v| v[0]).parse().ok()?;
    let range = [req.since, req.until].map(|t| t.map(|x| x.to_rfc3339()));
    let scope = json!(["local-v1", project, device, thread, snapshot, turn, range]);
    let token = req.options.get("cursor");
    let (mut i, mut offset) = match token {
        Some(v) => position(&scope, v[0])?,
        None => (0, 0),
    };
    let opened = open(view, thread, snapshot)?;
    let history = opened.reading;
    let mut groups = HashMap::<&str, Vec<Row>>::new();
    let mut order = vec![];
    if let Some(turns) = &opened.info.turns {
        for t in turns {
            let time = instant(&json!(t.started_at));
            order.push((t.id.as_str(), time));
            groups.insert(t.id.as_str(), vec![]);
        }
    }
    for (n, record) in history.records.iter().enumerate() {
        let id = record.event["turnId"].as_str()?;
        if opened.info.turns.is_none() && !groups.contains_key(id) {
            order.push((id, None));
        } else if !groups.contains_key(id) {
            return None;
        }
        groups.entry(id).or_default().push((n, record));
    }
    let time_incomplete = (req.since.is_some() || req.until.is_some())
        && order.iter().any(|(_, time)| time.is_none());
    let mut items = vec![];
    let len = if let Some(id) = turn {
        let rows = groups.get(id)?;
        while i < rows.len() && items.len() < limit {
            let (row, next) = fragment(rows[i], offset)?;
            items.push(row);
            offset = next;
            if offset != 0 {
                break;
            }
            i += 1;
        }
        rows.len()
    } else {
        if offset != 0 {
            return None;
        }
        let mut tools = vec![false; history.records.len()];
        for tool in history.tools {
            let (Tool::Pair(n, _) | Tool::MissingCall(n) | Tool::MissingResult(n)) = tool;
            tools[n] = true;
        }
        order.reverse();
        order.retain(|(_, time)| {
            req.since.is_none_or(|s| time.is_some_and(|t| t >= s))
                && req.until.is_none_or(|u| time.is_some_and(|t| t < u))
        });
        for &(id, time) in order.iter().skip(i).take(limit) {
            let mut row = summary(groups.get(id)?, &tools);
            row["turnId"] = json!(id);
            row["startedAt"] = json!(time.map(|t| t.to_rfc3339()));
            items.push(row);
            i += 1;
        }
        order.len()
    };
    if token.is_some() && items.is_empty() {
        return None;
    }
    let next = (i < len).then(|| cursor(&scope, i, offset));
    Some(json!({"success":true,"data":{
        "projectId":project,"threadId":thread,"turnId":turn,"sources":[device],
        "snapshotId":snapshot,"versionId":snapshot,"redacted":history.masked,
        "timeCoverageIncomplete":time_incomplete,"degradedMessageIndexParts":history.degraded,"items":items,"nextCursor":next
    }}))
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

fn argument(id: &Value) -> String {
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
