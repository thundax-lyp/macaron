//! Search the same visible message projection that segments::read verifies.
//! Never trust a stale index or use Thread.updatedAt to prune a message scan.
use super::*;
use caseless::Caseless;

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

// Keep snippet boundaries in original UTF-8 even when case folding expands a character.
fn hits<'a>(text: &str, term: &'a str) -> impl Iterator<Item = usize> + 'a {
    let mut folded = String::new();
    let mut offsets = Vec::new();
    for (i, c) in text.char_indices() {
        folded.extend(std::iter::once(c).default_case_fold());
        offsets.resize(folded.len(), i);
    }
    offsets.push(text.len());
    let mut start = 0;
    std::iter::from_fn(move || loop {
        let i = start + folded[start..].find(term)?;
        let end = i + term.len();
        // A literal source substring must contain the whole expanded scalar.
        // Otherwise a single ligature could produce two hits at the same byte.
        if (i == 0 || offsets[i - 1] != offsets[i]) && offsets[end - 1] != offsets[end] {
            start = end;
            return Some(offsets[i]);
        }
        start = folded.ceil_char_boundary(i + 1);
    })
}
fn snippet(text: &str, start: usize) -> &str {
    let left = text.ceil_char_boundary(start.saturating_sub(48));
    &text[left..text.floor_char_boundary(start + 144)]
}

#[derive(Default)]
pub(super) struct Results {
    pub(super) items: Vec<Value>,
    pub(super) bytes: usize,
    pub(super) budget: usize,
    pub(super) skip: usize,
    pub(super) limit: usize,
    pub(super) more: bool,
    pub(super) unknown: bool,
    pub(super) degraded: bool,
    pub(super) unavailable: bool,
    pub(super) origin: Option<Uuid>,
    pub(super) oversized: bool,
}
pub(super) fn validate(req: &Request, term: &str) -> Option<usize> {
    let limit = req
        .options
        .get("limit")
        .and_then(|v| v.first().copied())
        .unwrap_or("20")
        .parse()
        .ok()?;
    (!term.trim().is_empty()
        && (1..=100).contains(&limit)
        && !matches!((req.since,req.until),(Some(a),Some(b)) if a>=b))
    .then_some(limit)
}

impl Results {
    pub(super) fn too_large() -> Value {
        json!({"success":false,"error":"检索结果超出单页限制，请缩小范围或指定快照。"})
    }

    // Account for the complete encoded response including coverage, errors,
    // escaped IDs and the actual continuation suffix. Never split a version group.
    pub(super) fn finish(
        self,
        coverage: Value,
        scope: &Value,
        offset: usize,
        sync: Option<&str>,
        suffix: &str,
    ) -> Option<Value> {
        let mut more = self.more;
        let mut gaps = vec![];
        let partial = |c: &Value| c["captureIncomplete"] == true;
        let incomplete = coverage
            .as_array()
            .map_or_else(|| partial(&coverage), |pins| pins.iter().any(partial));
        if incomplete {
            gaps.push(json!({"reason":"incompleteCapture"}))
        }
        if self.unknown {
            gaps.push(json!({"reason":"unknownTime"}))
        }
        if self.oversized {
            gaps.push(json!({"reason":"locatorTooLarge"}))
        }
        if self.unavailable {
            gaps.push(json!({"reason":"unreadableHistory"}))
        }
        let mut report = json!({"success":gaps.is_empty(),"data":{"items":self.items,"nextCursor":null,
        "coverage":coverage,
        "gaps":gaps,"timeCoverageIncomplete":self.unknown,"messageIndexDegraded":self.degraded}});
        if !gaps.is_empty() {
            report["error"] = if self.oversized {
                json!("查询不完整，部分定位标识过长，已跳过这些命中。请查阅固定版本原文。")
            } else if incomplete && gaps.len() == 1 {
                json!("部分快照采集不完整，结果仅限本次可查范围。请补采后查询新快照。")
            } else {
                json!("查询不完整，请核对归档及时间缺口，缺时间时可去掉时间条件重查。")
            };
            if let Some(sync) = sync {
                report["results"] =
                    json!([{"projectId":sync,"success":false,"error":report["error"]}]);
            }
        }

        loop {
            let n = report["data"]["items"].as_array()?.len();
            if n == 0 && (more || offset != 0) {
                return None;
            }
            if more {
                report["data"]["nextCursor"] = json!(format!(
                    "{}{suffix}",
                    cursor(scope, offset.checked_add(n)?, 0)
                ));
            }
            if serde_json::to_vec(&report).ok()?.len() < 65000 {
                return Some(report);
            }
            if n <= 1 && !suffix.is_empty() {
                return Some(Self::too_large());
            }
            report["data"]["items"].as_array_mut()?.pop()?;
            more = true;
        }
    }

    pub(super) fn push(&mut self, row: impl FnOnce() -> Value) {
        if self.skip > 0 {
            self.skip -= 1;
            return;
        }
        if self.items.len() >= self.limit {
            self.more = true;
            return;
        }
        let row = row();
        let size = row.to_string().len();
        if size > self.budget {
            self.oversized = true;
            return;
        }
        self.bytes += size + usize::from(!self.items.is_empty());
        if self.bytes > self.budget {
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
    let limit = validate(req, term)?;
    if arg("revision").is_some_and(|r| r != snapshot)
        || req
            .options
            .get("project")
            .is_some_and(|ids| ids.iter().any(|id| *id != sync))
    {
        return None;
    }
    // An offset only skips buffered hits. Verify the complete token against
    // the observed readable membership before releasing any results.
    let offset = match arg("cursor") {
        Some(t) => t.split_once('.')?.0.parse::<usize>().ok()?,
        None => 0,
    };
    let mut coverage = json!({"projectId":sync,"snapshotId":snapshot,"versionId":snapshot,"sources":[device],"scope":"authorized","threadId":only});
    // The RPC report must be shorter than 65,000 bytes. Reserve the escaped
    // coverage and repeated project ID, plus 1 KiB for fixed keys, flags,
    // all four gaps, both error strings and the longest offset cursor.
    let budget = 64999usize
        .saturating_sub(coverage.to_string().len() + json!(sync).to_string().len() + 1024)
        .min(48000);
    if budget == 0 {
        coverage["threadId"] = Value::Null;
    }
    let mut out = Results {
        budget,
        limit,
        skip: offset,
        ..Default::default()
    };
    let (members, incomplete) = Scan {
        req,
        view,
        sync,
        device,
        epoch,
        snapshot,
        only,
        term,
    }
    .run(&mut out, None)?;
    if only.is_some() {
        coverage["originalSource"] = json!(crate::session::source_label(out.origin));
    }
    if incomplete {
        coverage["captureIncomplete"] = json!(true);
    }
    let scope = json!([
        "search-v5",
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
    if let Some(token) = arg("cursor") {
        if offset == 0 || position(&scope, token)? != (offset, 0) {
            return None;
        }
    }
    out.finish(coverage, &scope, offset, Some(sync), "")
}

pub(super) struct Scan<'a> {
    pub req: &'a Request<'a>,
    pub view: &'a Published<'a>,
    pub sync: &'a str,
    pub device: Uuid,
    pub epoch: Option<Uuid>,
    pub snapshot: &'a str,
    pub only: Option<&'a str>,
    pub term: &'a str,
}
impl Scan<'_> {
    pub(super) fn run(
        self,
        out: &mut Results,
        mut groups: Option<&mut super::aggregate::Groups>,
    ) -> Option<(String, bool)> {
        let Self {
            req,
            view,
            sync,
            device,
            epoch,
            snapshot,
            only,
            term,
        } = self;
        let budget = out.budget;
        let needle: String = term.chars().default_case_fold().collect();
        let (members, unavailable, incomplete) = view.search_members(snapshot, only, groups.is_some(), |id, identity, raw| {
            let records = &raw.reading.records;
            let times: Vec<_> = records.iter().map(|r| message_time(&r.event)).collect();
            let projection = crate::segments::project(id, records);
            let Some(opened) = display(raw, id) else {
                out.unavailable = true;
                return Some(());
            };
            if only.is_some(){out.origin=opened.origin;}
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
            let jump_scope = jump(sync, &device.to_string(), id, snapshot, epoch);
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
                if found {
                    continue;
                }
                let text = msg["text"].as_str()?;
                let index = order
                    .len()
                    .checked_sub(1 + *order.get(msg["turnId"].as_str()?)?)?;
                // Reserve room for the escaped snippet and cursor. A partial
                // locator cannot be used to navigate, so never truncate it or
                // count it toward the offset, even when resuming a later page.
                let locator_size=if only.is_some(){
                    msg["turnId"].to_string().len()+msg["itemId"].to_string().len()
                }else{json!(id).to_string().len()};
                // An occurrence has at most 192 snippet bytes (6x escaped),
                // fixed keys, numeric fields, timestamp and a bounded jump token.
                if locator_size>40000 || (only.is_some() && locator_size + 1600 > budget) {
                    out.oversized |= hits(text,&needle).next().is_some();
                    continue;
                }
                if out.more{continue}
                for (n, start) in hits(text, &needle).enumerate() {
                    let excerpt = snippet(text, start);
                    if only.is_none() {
                        let full=opened.info.title.as_deref().or(opened.info.name.as_deref());
                        let title=full.map(|s| &s[..s.floor_char_boundary(512)]);
                        let row = ||json!({"threadId":id,"projectId":sync,"title":title,"titleTruncated":title!=full,
                            "updatedAt":updated(opened.updated_at).map(utc),"snippet":excerpt,
                            "versions":[{"snapshotId":snapshot,"versionId":snapshot,"originalSource":crate::session::source_label(opened.origin),"sources":[device],"redacted":opened.reading.masked,"snippet":excerpt}]});
                        if let Some(g) = groups.as_deref_mut() {
                            g.add(id, identity, row(), device);
                        } else {
                            out.push(row);
                        }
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
            Some(())
        })?;
        out.unavailable |= unavailable;
        Some((members, incomplete))
    }
}
