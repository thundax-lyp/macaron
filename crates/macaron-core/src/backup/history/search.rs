//! Search the same visible message projection that segments::read verifies.
//! Never trust a stale index or use Thread.updatedAt to prune a message scan.
use super::*;

pub fn search_time(value: &str) -> Option<DateTime<Utc>> {
    if value.len() == 10 {
        let day = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
        (day.to_string() == value).then_some(())?;
        return day
            .and_hms_opt(0, 0, 0)?
            .and_local_timezone(chrono::Local)
            .single()
            .map(|t| t.to_utc());
    }
    matches!(value.as_bytes().get(10), Some(b'T' | b't')).then_some(())?;
    DateTime::parse_from_rfc3339(value).ok().map(|t| t.to_utc())
}

pub(super) fn jump(
    project: &str,
    device: &str,
    thread: &str,
    snapshot: &str,
    epoch: Option<Uuid>,
) -> Value {
    json!(["turn-jump-v1", project, device, thread, snapshot, epoch])
}

fn message_time(event: &Value) -> Option<DateTime<Utc>> {
    let item = &event["item"];
    instant(&item["timestamp"])
        .or_else(|| instant(&event["timestamp"]))
        .or_else(|| DateTime::from_timestamp_millis(item["startedAtMs"].as_i64()?))
        .or_else(|| DateTime::from_timestamp_millis(event["startedAtMs"].as_i64()?))
}

// Keep snippet boundaries in original UTF-8 even when lowercase expands a character.
fn hits<'a>(text: &str, term: &'a str) -> impl Iterator<Item = usize> + 'a {
    let mut folded = String::new();
    let mut offsets = Vec::new();
    for (i, c) in text.char_indices() {
        folded.extend(c.to_lowercase());
        offsets.resize(folded.len(), i);
    }
    offsets.push(text.len());
    let mut start = 0;
    std::iter::from_fn(move || {
        let i = start + folded[start..].find(term)?;
        start = i + term.len();
        Some(offsets[i])
    })
}
fn snippet(text: &str, start: usize) -> &str {
    let left = text.ceil_char_boundary(start.saturating_sub(48));
    &text[left..text.floor_char_boundary(start + 144)]
}

#[derive(Default)]
struct Results {
    items: Vec<Value>,
    bytes: usize,
    skip: usize,
    limit: usize,
    more: bool,
    unknown: bool,
    degraded: bool,
    unavailable: bool,
}
impl Results {
    fn push(&mut self, row: impl FnOnce() -> Value) {
        if self.skip > 0 {
            self.skip -= 1;
            return;
        }
        if self.items.len() >= self.limit {
            self.more = true;
            return;
        }
        let row = row();
        self.bytes += row.to_string().len();
        if self.bytes > 48000 {
            self.more = true;
            return;
        }
        self.items.push(row)
    }
}

pub fn search(
    req: &Request,
    view: &Published,
    config: &Value,
    device: Uuid,
    epoch: Option<Uuid>,
) -> Option<Value> {
    let arg = |key| req.options.get(key).and_then(|v| v.first().copied());
    let snapshot = arg("snapshot")?;
    let sync = config["syncId"].as_str()?;
    let (only, term) = match req.positional {
        [term] => (None, *term),
        [id, term] => (Some(*id), *term),
        _ => return None,
    };
    let limit: usize = arg("limit").unwrap_or("20").parse().ok()?;
    if term.trim().is_empty()
        || !(1..=100).contains(&limit)
        || arg("revision").is_some_and(|r| r != snapshot)
        || matches!((req.since,req.until),(Some(a),Some(b)) if a>=b)
        || req
            .options
            .get("project")
            .is_some_and(|ids| ids.iter().any(|id| *id != sync))
    {
        return None;
    }
    let mut members = Vec::new();
    let mut next = None;
    let mut out = Results {
        limit,
        ..Default::default()
    };
    if let Some(id) = only {
        members.push(id.to_owned());
    } else {
        loop {
            let q = Query {
                snapshot: Some(snapshot),
                projects: None,
                title: None,
                limit: 100,
                since: None,
                until: None,
            };
            let page = view.page(config["target"].as_str()?, q, next.as_deref())?;
            out.unavailable |= page.unavailable;
            for row in page.items {
                let Item::Thread(_, t) = row else { return None };
                members.push(t.thread);
            }
            next = page.next;
            if next.is_none() {
                break;
            }
        }
    }
    if members.is_empty() {
        return None;
    }
    let scope = json!([
        "search-v1",
        config,
        device,
        epoch,
        snapshot,
        only,
        term,
        req.options.get("project"),
        arg("revision"),
        limit,
        ([req.since, req.until].map(|t| t.map(utc))),
        members
    ]);
    let offset = if let Some(token) = arg("cursor") {
        let (i, 0) = position(&scope, token)? else {
            return None;
        };
        i
    } else {
        0
    };
    out.skip = offset;
    let needle: String = term.chars().flat_map(char::to_lowercase).collect();
    for id in members {
        let (_, raw) = view.open(&id, snapshot).ok()?;
        let records = &raw.reading.records;
        let times: Vec<_> = records.iter().map(|r| message_time(&r.event)).collect();
        let projection = crate::segments::project(&id, records);
        let Some(opened) = display(raw, &id) else {
            out.unavailable = true;
            continue;
        };
        out.degraded |= !opened.reading.degraded.is_empty();
        let mut order = HashMap::new();
        if let Some(turns) = &opened.info.turns {
            for t in turns {
                order.insert(t.id.as_str(), order.len());
            }
        } else {
            for r in &opened.reading.records {
                let n = order.len();
                order.entry(r.event["turnId"].as_str()?).or_insert(n);
            }
        }
        let jump_scope = jump(sync, &device.to_string(), &id, snapshot, epoch);
        let mut found = false;
        for line in projection
            .bytes
            .split(|b| *b == b'\n')
            .filter(|l| !l.is_empty())
        {
            let msg: Value = serde_json::from_slice(line).ok()?;
            let time = *times.get(msg["recordIndex"].as_u64()? as usize)?;
            if req.since.is_some() || req.until.is_some() {
                let Some(t) = time else {
                    out.unknown = true;
                    continue;
                };
                if req.since.is_some_and(|s| t < s) || req.until.is_some_and(|u| t >= u) {
                    continue;
                }
            }
            if found || out.more {
                continue;
            }
            let text = msg["text"].as_str()?;
            let index = order
                .len()
                .checked_sub(1 + *order.get(msg["turnId"].as_str()?)?)?;
            for (n, start) in hits(text, &needle).enumerate() {
                let excerpt = snippet(text, start);
                if only.is_none() {
                    out.push(||json!({"threadId":id,"projectId":sync,"title":opened.info.title.as_ref().or(opened.info.name.as_ref()),
                        "updatedAt":updated(opened.updated_at).map(utc),"snippet":excerpt,
                        "versions":[{"snapshotId":snapshot,"versionId":snapshot,"sources":[device],"redacted":opened.reading.masked,"snippet":excerpt}]}));
                    found = true;
                    break;
                }
                out.push(||json!({"turnId":msg["turnId"],"itemId":msg["itemId"],"timestamp":time.map(utc),
                    "recordIndex":msg["recordIndex"],"occurrence":n,"byteStart":start,"snippet":excerpt,
                    "turnCursor":format!("jump-{}",cursor(&jump_scope,index,0))}));
                if out.more {
                    break;
                }
            }
        }
    }
    if (out.more || offset != 0) && out.items.is_empty() {
        return None;
    }
    let next = out
        .more
        .then(|| cursor(&scope, offset + out.items.len(), 0));
    let mut gaps = vec![];
    if out.unknown {
        gaps.push(json!({"reason":"unknownTime"}))
    }
    if out.unavailable {
        gaps.push(json!({"reason":"unreadableHistory"}))
    }
    let mut report = json!({"success":gaps.is_empty(),"data":{"items":out.items,"nextCursor":next,
        "coverage":{"projectId":sync,"snapshotId":snapshot,"versionId":snapshot,"sources":[device],"scope":"authorized","threadId":only},
        "gaps":gaps,"timeCoverageIncomplete":out.unknown,"messageIndexDegraded":out.degraded}});
    if !gaps.is_empty() {
        report["error"] = json!("查询不完整，请核对归档及时间缺口，缺时间时可去掉时间条件重查。");
        report["results"] = json!([{"projectId":sync,"success":false,"error":report["error"]}]);
    }
    Some(report)
}
