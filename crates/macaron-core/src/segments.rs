//! Full histories only. Caller pins the index digest and scope in trusted metadata.
//! No parent links (even acyclic ones), implicit prefixes or directory discovery.
use crate::{
    objects::{decode, ObjectRef, Record, Segment},
    storage::ObjectStore,
    versions_a::{ENCODING, FORMAT},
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
    /// Supplied by a separate projector. Absent or unverifiable means degraded.
    pub messages: Option<ObjectRef>,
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
    if target_bytes == 0 || !valid_source(&source) {
        return Err(Fault::Index);
    }
    let mut parts = Vec::new();
    let mut segments = Vec::new();
    let mut buf = Vec::new();
    let mut first = 0;
    let mut flush = |first, end, buf: Vec<u8>| {
        parts.push(Part {
            first,
            count: end - first,
            segment: ObjectRef::seal(&buf),
            messages: None,
        });
        segments.push(buf);
    };
    for (i, record) in records.iter().enumerate() {
        let ordinal = i as u64;
        validate_record(record, ordinal)?;
        let bytes = canonical(&Line { ordinal, record })?;
        // Reject numbers or deeply nested values that cannot round-trip.
        parse(&bytes, ordinal)?;
        if !buf.is_empty() && buf.len() + bytes.len() >= target_bytes {
            flush(first, ordinal, std::mem::take(&mut buf));
            first = ordinal;
        }
        buf.extend(bytes);
        buf.push(b'\n');
    }
    let records = records.len() as u64;
    if !buf.is_empty() {
        flush(first, records, buf)
    }
    Ok(Archive {
        index: Index {
            format: FORMAT,
            encoding: ENCODING,
            source,
            records,
            parts,
        },
        segments,
    })
}

fn parse(bytes: &[u8], ordinal: u64) -> Result<Record, Fault> {
    let line: Line<Record> = decode(bytes).map_err(|_| Fault::Record(ordinal))?;
    if line.ordinal != ordinal || canonical(&line)? != bytes {
        return Err(Fault::Record(ordinal));
    }
    validate_record(&line.record, ordinal)?;
    Ok(line.record)
}

fn checked(store: &dyn ObjectStore, r: &ObjectRef) -> Option<Vec<u8>> {
    let bytes = store.get(&r.key()).ok()?;
    (ObjectRef::seal(&bytes) == *r).then_some(bytes)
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
    let bytes = checked(store, root).ok_or(Fault::Index)?;
    let index: Index = decode(&bytes).map_err(|_| Fault::Index)?;
    if (index.format, index.encoding) != (FORMAT, ENCODING) {
        return Err(Fault::Version);
    }
    if !valid_source(expected) || index.source != *expected || index.bytes()? != bytes {
        return Err(Fault::Index);
    }
    let mut records = Vec::new();
    let mut degraded = Vec::new();
    for (i, p) in index.parts.iter().enumerate() {
        if p.first != records.len() as u64 || p.count == 0 {
            return Err(Fault::Range(i));
        }
        let data = checked(store, &p.segment).ok_or(Fault::Segment(i))?;
        let body = data.strip_suffix(b"\n").ok_or(Fault::Segment(i))?;
        for bytes in body.split(|b| *b == b'\n') {
            let n = records.len() as u64;
            let r = parse(bytes, n)?;
            assets(store, &r, n)?;
            records.push(r);
        }
        if records.len() as u64 - p.first != p.count {
            return Err(Fault::Range(i));
        }
        if p.messages
            .as_ref()
            .and_then(|r| checked(store, r))
            .is_none()
        {
            degraded.push(i)
        }
    }
    if records.len() as u64 != index.records {
        return Err(Fault::Index);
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
