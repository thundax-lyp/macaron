//! Fixed Local snapshots. Call under the archive configuration lock and keep
//! that lock through output. No grant or history survives a page request.
pub struct Request<'a> {
    pub positional: &'a [&'a str],
    pub options: &'a std::collections::BTreeMap<&'a str, Vec<&'a str>>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
}
use crate::{
    objects::{ObjectRef, Record},
    reader::Tool,
    repository::published::{History, Published},
};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;

mod aggregate;
pub use aggregate::{search_snapshots, SearchSnapshot};
mod search;
pub use search::{search, search_time};
const CHUNK: usize = 4096;
// Consume only LA09's disposable display copy. Match every native slot in
// order, independently of the stored pointer. Never dereference a blob.
pub fn project_record(thread: &str, record: &mut Record) -> Option<()> {
    use crate::assets::{Kind, Kind::*, Position};
    let event = &mut record.event;
    let turn = event["turnId"].as_str()?.to_owned();
    for key in ["completedAtMs", "startedAtMs"] {
        if event[key].is_i64() {
            event.as_object_mut()?.remove(key);
        }
    }
    let item = event.get_mut("item")?;
    for key in ["completedAtMs", "startedAtMs"] {
        if item[key].is_i64() {
            item.as_object_mut()?.remove(key);
        }
    }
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
    let mut metadata = serde_json::Map::new();
    let prefix = match item["type"].as_str()? {
        "userMessage" => "/content",
        "dynamicToolCall" => "/contentItems",
        "mcpToolCall" => "/result/content",
        "imageGeneration" => {
            let result = item.get_mut("result")?;
            replace(result, "/result".into(), "", &[Generated])?;
            ""
        }
        _ if crate::capture::plain_history(item) => {
            if let Some(parts) = item["output"].as_array() {
                let mut joined = String::new();
                let mut starts = Vec::new();
                for part in parts {
                    starts.push(joined.len());
                    joined.push_str(part["text"].as_str()?);
                }
                check_text(&joined, &starts).then_some(())?;
            }
            for key in ["name", "namespace", "isSteer", "kind"] {
                if let Some(mut value) = item.as_object_mut()?.remove(key) {
                    displayable(&mut value).then_some(())?;
                    metadata.insert(key.into(), value);
                }
            }
            ""
        }
        "plan" | "reasoning" => "",
        "agentMessage" if item["text"].is_string() => "",
        "commandExecution"
            if item["command"].is_string()
                && (item["aggregatedOutput"].is_null() || item["aggregatedOutput"].is_string()) =>
        {
            let fields = item.as_object_mut()?;
            for key in ["cwd", "scriptPath"] {
                if let Some(path) = fields.remove(key).filter(|v| !v.is_null()) {
                    path.as_str()?;
                }
            }
            for key in ["pluginId", "commandActions"] {
                if let Some(mut value) = fields.remove(key) {
                    if key == "commandActions" {
                        for action in value.as_array_mut()? {
                            project_action(action)?;
                        }
                    } else if !value.is_null() && !value.as_str().is_some_and(safe_text) {
                        return None;
                    }
                    metadata.insert(key.into(), value);
                }
            }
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
        if parts.len() > 1 {
            let mut joined = String::new();
            let mut starts = Vec::new();
            for text in parts.iter().filter_map(|part| part["text"].as_str()) {
                starts.push(joined.len());
                joined.push_str(text);
            }
            check_text(&joined, &starts).then_some(())?;
        }
    }
    (refs.next().is_none() && displayable(event)).then_some(())?;
    event["item"].as_object_mut()?.extend(metadata);
    Some(())
}

// Validate only native command action fields. Never allow name/path globally.
fn project_action(action: &mut Value) -> Option<()> {
    let fields = action.as_object_mut()?;
    let kind = fields.get("type")?.as_str()?;
    fields.get("command")?.as_str()?;
    match kind {
        "read" => {
            fields.get("name")?.as_str()?;
            fields.get("path")?.as_str()?;
        }
        "listFiles" | "search" | "unknown" => {}
        _ => return None,
    }
    for (key, value) in fields.iter() {
        match (kind, key.as_str()) {
            ("read" | "listFiles" | "search", "path") if value.is_null() || value.is_string() => {}
            ("search", "query") if value.is_null() => {}
            (_, "type" | "command") | ("read", "name") | ("search", "query")
                if value.as_str().is_some_and(safe_text) => {}
            _ => return None,
        }
    }
    fields.remove("path");
    if fields
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|s| s.contains(['/', '\\']))
    {
        fields.remove("name");
    }
    Some(())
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
                command output aggregatedOutput exitCode durationMs processId source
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

fn check_text(s: &str, starts: &[usize]) -> bool {
    use std::borrow::Cow;
    if !no_payload(s, starts) {
        return false;
    }
    if !s.contains('\\') {
        return true;
    }
    // Inspect strings before duplicate keys can hide values. Only escapes
    // can introduce new bytes. Process nested JSON without recursion.
    // Charge nested passes by decoded bytes. Fail closed on pathological
    // nesting so even repeated Unicode escapes cannot cause quadratic work.
    let mut budget = s.len().saturating_mul(32);
    let mut pending = vec![Cow::Borrowed(s)];
    while let Some(input) = pending.pop() {
        let mut start = None;
        let mut escaped = false;
        for (i, byte) in input.bytes().enumerate() {
            let delimiter = byte == b'"' && (!escaped || start.is_none());
            escaped = byte == b'\\' && !escaped;
            if !delimiter {
                continue;
            }
            // A closing quote can also start a string embedded in prose.
            // Adjacent spans share only that delimiter, even on parse errors.
            let Some(left) = start.replace(i) else {
                continue;
            };
            let span = &input[left..=i];
            if !span.contains('\\') {
                continue;
            }
            let Ok(token) = serde_json::from_str::<String>(span) else {
                continue;
            };
            if token.len() > budget || !no_payload(&token, &[]) {
                return false;
            }
            budget -= token.len();
            if token.contains('\\') {
                pending.push(Cow::Owned(token));
            }
        }
    }
    true
}

// Only a complete image MIME from core/assets followed by separate words
// and the marker itself is a prose example. Never exempt a parameter list.
// Lookahead stops at the first non-word separator (including the next ':').
fn image_example(before: &str, after: &str) -> bool {
    let Some((_, mime)) = before.rsplit_once([':', ' ']) else {
        return false;
    };
    if !["image/png", "image/jpeg", "image/webp"]
        .iter()
        .any(|ty| mime.eq_ignore_ascii_case(ty))
    {
        return false;
    }
    let Some(end) = after.find(|c: char| !c.is_ascii_alphabetic() && !c.is_ascii_whitespace())
    else {
        return false;
    };
    let (words, marker) = after.split_at(end);
    !words.trim().is_empty()
        && words.split_ascii_whitespace().all(|word| word.len() >= 2)
        && marker.strip_prefix(';').is_some_and(|tail| {
            tail.trim_ascii_start()
                .get(..7)
                .is_some_and(|m| m.eq_ignore_ascii_case("base64,"))
        })
}

// Run all candidate URLs in parallel so a nested scheme cannot hide the
// enclosing URL. Equal states have identical futures, independent of length.
fn no_payload(s: &str, starts: &[usize]) -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        // A word or block boundary permits omitted or opaque media. An
        // attached prefix requires an immediate type/subtype pair.
        Scheme(usize, bool),
        Media(bool),
        Type(bool),
        Subtype,
        Typed,
        Param,
        // Matched marker bytes, zero for other attribute names.
        Key(usize),
        BeforeValue,
        Bare,
        Quoted,
        Escape,
        End,
        Payload,
    }
    use State::*;
    const MARKER: &[u8] = b"base64";
    let mut blocks = starts.iter().copied().peekable();
    let mut active = Vec::new();
    let mut next = Vec::new();
    for (i, c) in s.char_indices() {
        let b = u8::try_from(c).unwrap_or(0xff).to_ascii_lowercase();
        let b = if c.is_whitespace() { b' ' } else { b };
        let token = b.is_ascii_alphanumeric() || b"!$%&'*+-.^_~|".contains(&b);
        for state in active.drain(..) {
            let to = match (state, b) {
                // A quoted pair consumes exactly one character, even a line break.
                (Escape, _) => Quoted,
                _ if matches!(c, '\r' | '\n' | '\t') => state,
                (Scheme(4, boundary), b':') => Media(boundary),
                (Scheme(n, boundary), _) if b"data:".get(n) == Some(&b) => Scheme(n + 1, boundary),
                (Media(true) | Type(true), b';') => Param,
                (Media(true) | Type(_), b' ') => state,
                (Media(boundary), _) if token => Type(boundary),
                (Type(_), b'/') => Subtype,
                (Type(_), _) if token => state,
                (Typed, b' ') if c == ' ' && image_example(&s[..i], &s[i..]) => continue,
                (Subtype | Typed, b' ') => state,
                (Subtype | Typed, _) if token => Typed,
                (Typed | End | Bare | BeforeValue | Param | Key(_), b';') => Param,
                (End, b' ') => End,
                (Param | BeforeValue, b' ') => state,
                (Param, _) if token => Key(if b == b'b' { 1 } else { 0 }),
                (Key(n), _) if token => Key(if n > 0 && MARKER.get(n) == Some(&b) {
                    n + 1
                } else {
                    0
                }),
                (Key(_), b' ') => state,
                (Key(_), b'=') => BeforeValue,
                (Key(6), b',') => Payload,
                (BeforeValue, b'"') => Quoted,
                (Quoted, b'\\') => Escape,
                (Quoted, b'"') => End,
                (Quoted, _) => Quoted,
                // Whitespace inside an unquoted filename does not end the value.
                (BeforeValue | Bare, _) if !b",\"#<>".contains(&b) => Bare,
                (Payload, _) if c.is_whitespace() => Payload,
                (Payload, _) if b.is_ascii_alphanumeric() || b"+/%-_".contains(&b) => return false,
                _ => continue,
            };
            if !next.contains(&to) {
                next.push(to);
            }
        }
        if b == b'd' {
            while blocks.next_if(|&start| start < i).is_some() {}
            let boundary = i == 0
                || !matches!(s.as_bytes()[i-1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
                || blocks.peek() == Some(&i);
            next.push(Scheme(1, boundary));
        }
        std::mem::swap(&mut active, &mut next);
    }
    true
}

pub fn open(view: &Published, thread: &str, snapshot: &str) -> Option<History> {
    let (_, opened) = view.open(thread, snapshot).ok()?;
    display(opened, thread)
}
/// Project the exact readings used for comparison, including unproven ones.
pub fn compare(
    view: &Published,
    thread: &str,
    base: &str,
    others: &[&str],
) -> Option<(Value, Vec<History>)> {
    let (common, histories) = view.common_history(thread, base, others)?;
    let versions = histories
        .into_iter()
        .map(|h| display(h, thread))
        .collect::<Option<_>>()?;
    Some((common, versions))
}
pub(super) fn display(mut opened: History, thread: &str) -> Option<History> {
    display_records(&opened.info, &mut opened.reading.records, thread)?;
    Some(opened)
}

fn display_records(
    info: &crate::session::ThreadInfo,
    records: &mut [Record],
    thread: &str,
) -> Option<()> {
    let title = info.title.as_ref().or(info.name.as_ref());
    if !safe_text(thread) || title.is_some_and(|s| !safe_text(s)) {
        return None;
    }
    for turn in info.turns.iter().flatten() {
        if !safe_text(&turn.id) || !safe_text(&turn.status) {
            return None;
        }
        for time in [&turn.started_at, &turn.completed_at].into_iter().flatten() {
            if let crate::session::TurnTime::Text(s) = time {
                safe_text(s).then_some(())?;
            }
        }
    }
    for record in records {
        project_record(thread, record)?;
    }
    Some(())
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

pub fn fragment((n, record): Row, offset: usize) -> Option<(Value, usize)> {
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

pub fn page(
    req: &Request,
    view: &Published,
    project: &str,
    device: &str,
    epoch: Option<uuid::Uuid>,
) -> Option<Value> {
    let thread = *req.positional.first()?;
    let snapshot = *req.options.get("snapshot")?.first()?;
    let turn = req.positional.get(1).copied();
    let opts = req.options;

    // Request has already checked command arity and the 1..=100 limit.
    let limit = opts.get("limit").map_or("20", |v| v[0]).parse().ok()?;
    let range = [req.since, req.until].map(|t| t.map(|x| x.to_rfc3339()));
    let mut scope = json!([
        "local-v1",
        view.search_source().0,
        project,
        device,
        thread,
        snapshot,
        turn,
        range,
        limit
    ]);
    if let Some(id) = epoch {
        scope.as_array_mut()?.push(json!(id));
    }
    let token = req.options.get("cursor");
    let (mut i, mut offset) = match token {
        Some(v) if turn.is_none() && range == [None, None] && v[0].starts_with("jump-") => {
            position(
                &search::jump(project, device, thread, snapshot, epoch),
                &v[0][5..],
            )?
        }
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
        "datasetId":view.search_source().0,"projectId":project,"threadId":thread,"turnId":turn,"originalSource":crate::session::source_label(opened.origin),"sources":[device],
        "snapshotId":snapshot,"versionId":snapshot,"redacted":history.masked,
        "timeCoverageIncomplete":time_incomplete,"degradedMessageIndexParts":history.degraded,"items":items,"nextCursor":next
    }}))
}

use crate::repository::published::{Item, Query};
use chrono::SecondsFormat;
use uuid::Uuid;

pub fn updated(seconds: Option<i64>) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(seconds?, 0)
}

pub fn utc(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

pub fn list(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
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
            "id":e.snapshot,"createdAt":e.created_at_ms.and_then(DateTime::from_timestamp_millis).map(utc),"device":device,"originalSource":crate::session::source_label(e.origin()),
            "coverage":{"projectId":sync,"scope":"authorized"},"projectCount":1,
            "threadCount":e.count(),"redacted":e.masked(),"complete":null
        }),
        Item::Thread(id, t) => json!({
            "threadId":t.thread,"title":t.title,"projectId":sync,"updatedAt":updated(t.updated_at).map(utc),
            "versions":[{"snapshotId":id,"versionId":id,"originalSource":crate::session::source_label(t.origin),"sources":[device],"redacted":t.masked}]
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

pub mod reader;

pub mod model;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod offline;
