//! Full histories only. Caller pins the index digest and scope in trusted metadata.
//! No parent links (even acyclic ones), implicit prefixes or directory discovery.
use crate::{
    objects::{self, decode, Object, ObjectRef, Problem, Record, Segment},
    storage::ObjectStore,
    versions::{ENCODING, FORMAT},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub thread: String,
    pub revision: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub first: u64,
    pub count: u64,
    pub segment: ObjectRef,
    /// Opaque on input so even malformed query metadata can degrade independently.
    #[serde(default)]
    pub messages: Value,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub format: u32,
    pub encoding: u32,
    pub source: Source,
    pub records: u64,
    pub parts: Vec<Part>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    Index,
    Version,
    Range(usize),
    Segment(usize),
    Record(u64),
    Asset(u64, usize),
}

pub struct Archive {
    pub index: Index,
    pub segments: Vec<Vec<u8>>,
    pub messages: Vec<Vec<u8>>,
}

pub struct History {
    pub records: Vec<Record>,
    pub degraded: Vec<usize>,
}

// Sort recursively, including keys of struct envelopes and unknown RPC objects.
fn canonical(value: &impl Serialize) -> Result<Vec<u8>, Fault> {
    let mut json = serde_json::to_value(value).map_err(|_| Fault::Index)?;
    json.sort_all_objects();
    serde_json::to_vec(&json).map_err(|_| Fault::Index)
}

impl Index {
    pub fn bytes(&self) -> Result<Vec<u8>, Fault> {
        canonical(self)
    }
}

fn valid_source(source: &Source) -> bool {
    [&source.thread, &source.snapshot, &source.revision]
        .iter()
        .all(|s| !s.trim().is_empty())
}

fn validate_record(record: &Record, n: u64) -> Result<(), Fault> {
    if !record.event.is_object() {
        return Err(Fault::Record(n));
    }
    let mut seen = HashSet::new();
    for (slot, a) in record.assets.iter().enumerate() {
        if a.location.trim().is_empty() || !seen.insert(&a.location) {
            return Err(Fault::Asset(n, slot));
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line<T> {
    ordinal: u64,
    record: T,
}

pub fn encode(source: Source, records: &[Record], target_bytes: usize) -> Result<Archive, Fault> {
    encode_entries(source, records, target_bytes, None)
}

// serde_json accepts duplicate keys with last-value wins. Count structural
// colons outside strings against all parsed members to reject hidden values.
pub fn matches_entry(raw: &str, event: &Value) -> bool {
    fn members(v: &Value) -> usize {
        match v {
            Value::Object(m) => m.len() + m.values().map(members).sum::<usize>(),
            Value::Array(a) => a.iter().map(members).sum(),
            _ => 0,
        }
    }
    if !event.is_object() || !serde_json::from_str::<Value>(raw).is_ok_and(|v| &v == event) {
        return false;
    }
    let mut quoted = false;
    let mut count = 0;
    let mut bytes = raw.bytes();
    while let Some(b) = bytes.next() {
        match b {
            b'"' => quoted = !quoted,
            b'\\' if quoted => {
                bytes.next();
            }
            b':' if !quoted => count += 1,
            _ => {}
        }
    }
    count == members(event)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireLine<'a, A = Vec<crate::objects::AssetRef>> {
    ordinal: u64,
    #[serde(borrow)]
    record: WireRecord<'a, A>,
    rpc: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRecord<'a, A> {
    assets: A,
    #[serde(borrow)]
    event: &'a serde_json::value::RawValue,
}

pub fn encode_entries(
    source: Source,
    records: &[Record],
    target_bytes: usize,
    raw: Option<&crate::capture::Fragments>,
) -> Result<Archive, Fault> {
    if raw.is_some_and(|r| r.0.len() != records.len()) {
        return Err(Fault::Index);
    }
    if target_bytes == 0 || !valid_source(&source) {
        return Err(Fault::Index);
    }
    let mut messages = Vec::new();
    let mut parts = Vec::new();
    let mut segments = Vec::new();
    let mut buf = Vec::new();
    let mut first = 0;
    let mut flush = |first, end, buf: Vec<u8>| {
        let projection = project(&source.thread, &records[first as usize..end as usize]);
        let segment = ObjectRef::seal(&buf);
        parts.push(Part {
            first,
            count: end - first,
            messages: projection.descriptor(&segment),
            segment,
        });
        messages.push(projection.bytes);
        segments.push(buf);
    };
    for (i, record) in records.iter().enumerate() {
        let ordinal = i as u64;
        validate_record(record, ordinal)?;
        let bytes = if let Some(raw) = raw {
            let event = &raw.0[i];
            if !matches_entry(event, &record.event) || event.contains(['\n', '\r']) {
                return Err(Fault::Record(ordinal));
            }
            let raw = serde_json::from_str(event).map_err(|_| Fault::Record(ordinal))?;
            serde_json::to_vec(&WireLine {
                ordinal,
                record: WireRecord {
                    assets: &record.assets,
                    event: raw,
                },
                rpc: true,
            })
            .map_err(|_| Fault::Record(ordinal))?
        } else {
            canonical(&Line { ordinal, record })?
        };
        // Reject numbers or deeply nested values that cannot round-trip.
        parse(&bytes, ordinal)?;
        if !buf.is_empty() && (raw.is_some() || buf.len() + bytes.len() >= target_bytes) {
            flush(first, ordinal, std::mem::take(&mut buf));
            first = ordinal;
        }
        buf.extend(bytes);
        buf.push(b'\n');
    }
    let total = records.len() as u64;
    if !buf.is_empty() {
        flush(first, total, buf)
    }
    Ok(Archive {
        index: Index {
            format: FORMAT,
            encoding: ENCODING,
            source,
            records: total,
            parts,
        },
        segments,
        messages,
    })
}

fn parse(bytes: &[u8], ordinal: u64) -> Result<Record, Fault> {
    if bytes.ends_with(br#","rpc":true}"#) {
        let fail = || Fault::Record(ordinal);
        let line: WireLine = serde_json::from_slice(bytes).map_err(|_| fail())?;
        if !line.rpc
            || line.ordinal != ordinal
            || serde_json::to_vec(&line).map_err(|_| fail())? != bytes
        {
            return Err(fail());
        }
        let raw = line.record.event.get();
        let event = serde_json::from_str(raw).map_err(|_| fail())?;
        if !matches_entry(raw, &event) {
            return Err(fail());
        }
        let record = Record {
            event,
            assets: line.record.assets,
        };
        validate_record(&record, ordinal)?;
        return Ok(record);
    }
    let line: Line<Record> = decode(bytes).map_err(|_| Fault::Record(ordinal))?;
    if line.ordinal != ordinal || canonical(&line)? != bytes {
        return Err(Fault::Record(ordinal));
    }
    validate_record(&line.record, ordinal)?;
    Ok(line.record)
}

fn checked(store: &dyn ObjectStore, r: &ObjectRef) -> Option<Vec<u8>> {
    crate::objects::read(store, r).ok()
}

fn assets(store: &dyn ObjectStore, r: &Record, n: u64) -> Result<(), Fault> {
    for (slot, a) in r.assets.iter().enumerate() {
        checked(store, &a.blob).ok_or(Fault::Asset(n, slot))?;
    }
    Ok(())
}

pub fn read(
    store: &dyn ObjectStore,
    root: &ObjectRef,
    expected: &Source,
) -> Result<History, Fault> {
    read_reporting(store, root, expected, true, |_, _, _| false)
}

/// Returning true permits inspecting independent parts after a fault.
/// Never return a partial history as readable.
pub fn read_reporting(
    store: &dyn ObjectStore,
    root: &ObjectRef,
    expected: &Source,
    allow_assets: bool,
    issue: impl FnMut(Object, &ObjectRef, Problem) -> bool,
) -> Result<History, Fault> {
    load(
        store,
        root,
        expected,
        if allow_assets {
            Assets::Verify
        } else {
            Assets::Deny
        },
        issue,
    )
}

/// Verify the index, segments and projections only. Attachment references
/// are untrusted until separately authorized and checked against their bytes.
pub fn references(
    store: &dyn ObjectStore,
    root: &ObjectRef,
    expected: &Source,
) -> Result<Vec<Record>, Fault> {
    Ok(load(store, root, expected, Assets::References, |_, _, _| false)?.records)
}

enum Assets {
    Deny,
    References,
    Verify,
}

fn load(
    store: &dyn ObjectStore,
    root: &ObjectRef,
    expected: &Source,
    assets: Assets,
    mut issue: impl FnMut(Object, &ObjectRef, Problem) -> bool,
) -> Result<History, Fault> {
    let bytes = checked(store, root).ok_or(Fault::Index)?;
    let index: Index = decode(&bytes).map_err(|_| Fault::Index)?;
    if (index.format, index.encoding) != (FORMAT, ENCODING) {
        return Err(Fault::Version);
    }
    if !valid_source(expected)
        || index.source != *expected
        || canonical(&decode::<Value>(&bytes).map_err(|_| Fault::Index)?)? != bytes
    {
        return Err(Fault::Index);
    }
    let mut records = Vec::new();
    let mut degraded = Vec::new();
    let mut next = 0;
    let mut failure = None;
    for (i, p) in index.parts.iter().enumerate() {
        if p.first != next || p.count == 0 {
            return Err(Fault::Range(i));
        }
        next = next
            .checked_add(p.count)
            .filter(|end| *end <= index.records)
            .ok_or(Fault::Range(i))?;
        let data = match objects::read(store, &p.segment) {
            Ok(data) => data,
            Err(problem) => {
                if !issue(Object::Segment(i), &p.segment, problem) {
                    return Err(Fault::Segment(i));
                }
                failure.get_or_insert(Fault::Segment(i));
                continue;
            }
        };
        let begin = records.len();
        let body = data.strip_suffix(b"\n").ok_or_else(|| {
            issue(Object::Segment(i), &p.segment, Problem::Encoding);
            Fault::Segment(i)
        })?;
        for bytes in body.split(|b| *b == b'\n') {
            let n = p
                .first
                .checked_add((records.len() - begin) as u64)
                .ok_or(Fault::Range(i))?;
            let r = parse(bytes, n).inspect_err(|_| {
                issue(Object::Segment(i), &p.segment, Problem::Structure);
            })?;
            // Refuse before probing an unauthorized dependency, even after a prior fault.
            if matches!(assets, Assets::Deny) && !r.assets.is_empty() {
                return Err(Fault::Asset(n, 0));
            }
            if matches!(assets, Assets::Verify) {
                for (slot, a) in r.assets.iter().enumerate() {
                    if let Err(problem) = objects::read(store, &a.blob) {
                        if !issue(Object::Asset { record: n, slot }, &a.blob, problem) {
                            return Err(Fault::Asset(n, slot));
                        }
                        failure.get_or_insert(Fault::Asset(n, slot));
                    }
                }
            }
            records.push(r);
        }
        if (records.len() - begin) as u64 != p.count {
            return Err(Fault::Range(i));
        }
        let projection = project(&expected.thread, &records[begin..]);
        let reference = ObjectRef::seal(&projection.bytes);
        let problem = if p.messages != projection.descriptor(&p.segment) {
            Some(Problem::Structure)
        } else {
            objects::read(store, &reference)
                .err()
                .or_else(|| (!projection.complete).then_some(Problem::IncompleteProjection))
        };
        if let Some(problem) = problem {
            issue(Object::Messages(i), &reference, problem);
            degraded.push(i);
        }
    }
    if next != index.records {
        return Err(Fault::Index);
    }
    if let Some(fault) = failure {
        return Err(fault);
    }
    Ok(History { records, degraded })
}

/// Only for synthetic format 1 after objects::validate has checked the manifest.
/// Return original bytes without transcoding. Never try this as a v2 fallback.
pub fn legacy_segment(
    store: &dyn ObjectStore,
    reference: &ObjectRef,
    thread: &str,
    first: u64,
) -> Result<Vec<u8>, Fault> {
    let bytes = checked(store, reference).ok_or(Fault::Segment(0))?;
    let segment: Segment = decode(&bytes).map_err(|_| Fault::Segment(0))?;
    if segment.thread != thread || segment.first != first || segment.records.is_empty() {
        return Err(Fault::Index);
    }
    for (i, r) in segment.records.iter().enumerate() {
        assets(store, r, first.checked_add(i as u64).ok_or(Fault::Index)?)?;
    }
    Ok(bytes)
}

/// Synthetic wire fixtures for downstream assembly and interoperability tests.
pub mod vectors {
    pub const OLD: &[u8] =
        br#"{"first":0,"records":[{"assets":[],"event":{"id":0}}],"thread":"t"}"#;
    pub const FIRST_LINE: &[u8] =
        b"{\"ordinal\":0,\"record\":{\"assets\":[],\"event\":{\"a\":{\"x\":null},\"z\":[2,1]}}}\n";
}

use serde_json::{json, Value};

/// Projection 1 accepts UTC Z timestamps only, with optional fractional seconds.
/// Unsupported or invalid source times stay unknown. Never use a turn clock.
fn utc(value: &Value) -> Option<&str> {
    let s = value.as_str()?;
    let base = s.strip_suffix('Z')?;
    let (date, tail) = base.split_once('T')?;
    let time = if let Some((time, fraction)) = tail.split_once('.') {
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        time
    } else {
        tail
    };
    fn field(v: &str, len: usize) -> Option<u32> {
        if v.len() != len || !v.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        v.parse().ok()
    }
    let mut d = date.split('-');
    let y = field(d.next()?, 4)?;
    let m = field(d.next()?, 2)?;
    let day = field(d.next()?, 2)?;
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    let mut t = time.split(':');
    (day > 0
        && day <= days
        && d.next().is_none()
        && field(t.next()?, 2)? < 24
        && field(t.next()?, 2)? < 60
        && field(t.next()?, 2)? < 60
        && t.next().is_none())
    .then_some(s)
}

fn time_key(s: &str) -> &str {
    let base = s.trim_end_matches('Z');
    if base.contains('.') {
        base.trim_end_matches('0').trim_end_matches('.')
    } else {
        base
    }
}

/// Project capture::History.entries envelopes or individual items in source order.
/// Unknown item kinds require further context, never a definitive zero-hit result.
pub fn project(thread: &str, records: &[Record]) -> Projection {
    let mut bytes = Vec::new();
    let mut complete = true;
    let mut times = Vec::new();
    for (i, r) in records.iter().enumerate() {
        let event = &r.event;
        let item = event.get("item").unwrap_or(event);
        let (role, text) = match item["type"].as_str() {
            Some("userMessage") => {
                let Some(content) = item["content"].as_array() else {
                    complete = false;
                    continue;
                };
                let mut text = String::new();
                for part in content {
                    match part["type"].as_str() {
                        Some("text") => {
                            if let Some(t) = part["text"].as_str() {
                                text.push_str(t)
                            } else {
                                complete = false
                            }
                        }
                        Some("image" | "localImage" | "mention" | "skill") => {}
                        _ => complete = false,
                    }
                }
                ("user", text)
            }
            Some("agentMessage") => {
                let Some(text) = item["text"].as_str() else {
                    complete = false;
                    continue;
                };
                ("assistant", text.to_owned())
            }
            Some(
                "commandExecution"
                | "contextCompaction"
                | "functionCallOutput"
                | "reasoning"
                | "fileChange"
                | "mcpToolCall"
                | "webSearch"
                | "dynamicToolCall"
                | "imageView"
                | "imageGeneration"
                | "collabAgentToolCall",
            ) => continue,
            _ => {
                complete = false;
                continue;
            }
        };
        if text.is_empty() {
            continue;
        }
        let timestamp = utc(item.get("timestamp").unwrap_or(&event["timestamp"]));
        times.push(timestamp);
        let mut row = json!({"threadId":thread,"turnId":event["turnId"].as_str(),"itemId":item["id"].as_str(),"recordIndex":i,"role":role,"text":text,"timestamp":timestamp});
        row.sort_all_objects();
        bytes.extend(row.to_string().bytes());
        bytes.push(b'\n');
    }
    let count = times.len();
    let mut min = None;
    let mut max = None;
    if complete && times.iter().all(Option::is_some) {
        for t in times.into_iter().flatten() {
            if min.is_none_or(|s| time_key(t) < time_key(s)) {
                min = Some(t)
            }
            if max.is_none_or(|s| time_key(t) > time_key(s)) {
                max = Some(t)
            }
        }
    }
    Projection {
        bytes,
        count,
        complete,
        min: min.map(str::to_owned),
        max: max.map(str::to_owned),
    }
}

pub struct Projection {
    pub bytes: Vec<u8>,
    pub count: usize,
    pub complete: bool,
    pub min: Option<String>,
    pub max: Option<String>,
}

impl Projection {
    pub fn descriptor(&self, segment: &ObjectRef) -> Value {
        json!({"source":segment,"version":1,"object":ObjectRef::seal(&self.bytes),"count":self.count,
            "complete":self.complete,"minTimestamp":self.min,"maxTimestamp":self.max})
    }
}
