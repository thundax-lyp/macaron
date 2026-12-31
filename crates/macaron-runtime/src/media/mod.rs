//! Capture selected RPC entries. Only publish complete records and pin grants
//! independently of the blob inventory. Gaps are diagnostics, never deletions.
use crate::{
    assets::{Gap, Kind, Position, Uploads},
    capture::History,
    media_restore::Expected,
    objects::{ObjectRef, Record},
    storage::ObjectStore,
};
use serde_json::Value;
use std::io::Cursor;

// Public callers cannot deserialize arbitrary JSON into a read capability.
#[derive(Clone, PartialEq)]
pub struct Grant {
    expected: Expected,
    reference: ObjectRef,
}
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ArchivedGrant(#[serde(with = "GrantFields")] pub Grant);
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(remote = "Grant", deny_unknown_fields)]
struct GrantFields {
    expected: Expected,
    reference: ObjectRef,
}
impl Grant {
    pub fn expected(&self) -> &Expected {
        &self.expected
    }
}
fn reference(entry: &Value, p: &Position) -> Result<ObjectRef, Gap> {
    let s = entry["item"]
        .pointer(&p.pointer)
        .and_then(Value::as_str)
        .ok_or(Gap::UnknownSource)?;
    Ok(ObjectRef::seal(s.as_bytes()))
}

pub struct Report {
    pub permit: Option<Permit>,
    pub records: Vec<Record>,
    pub grants: Vec<Grant>,
    pub gaps: Vec<(Position, Gap)>,
}

// Keep location compatible with media_restore. The separately pinned
// Expected binds the missing flag to both the position and marker digest.
fn location(p: &Position) -> Result<String, Gap> {
    serde_json::to_string(p).map_err(|_| Gap::Corrupt)
}

fn marker() -> Result<Vec<u8>, Gap> {
    let mut png = image::GrayImage::from_pixel(52, 28, image::Luma([255]));
    for (i, rows) in [[5, 5, 7, 1, 1], [7, 5, 5, 5, 7], [5, 5, 7, 1, 1]]
        .iter()
        .enumerate()
    {
        for (y, row) in rows.iter().enumerate() {
            for x in 0..3 {
                if row & (4 >> x) != 0 {
                    for dy in 0..4 {
                        for dx in 0..4 {
                            png.put_pixel(
                                4 + i as u32 * 16 + x * 4 + dx,
                                4 + y as u32 * 4 + dy,
                                image::Luma([0]),
                            );
                        }
                    }
                }
            }
        }
    }
    let mut buf = Cursor::new(Vec::new());
    png.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|_| Gap::Corrupt)?;
    Ok(buf.into_inner())
}

fn bound(entry: &Value, p: &Position) -> Result<(), Gap> {
    let item = &entry["item"];
    let (ty, prefix, suffix) = match p.kind {
        Kind::Generated if p.pointer == "/result" => ("imageGeneration", "", ""),
        Kind::Inline => ("userMessage", "/content/", "/url"),
        Kind::LocalImage => ("userMessage", "/content/", "/path"),
        Kind::ToolImage if item["type"] == "dynamicToolCall" => {
            ("dynamicToolCall", "/contentItems/", "/imageUrl")
        }
        Kind::ToolImage if p.pointer.ends_with("/data") => {
            ("mcpToolCall", "/result/content/", "/data")
        }
        Kind::ToolImage | Kind::ToolBlob => ("mcpToolCall", "/result/content/", "/resource/blob"),
        _ => return Err(Gap::UnknownSource),
    };
    let part = if prefix.is_empty() {
        item
    } else {
        let n = p
            .pointer
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .filter(|s| s.parse::<usize>().is_ok_and(|i| i.to_string() == *s))
            .ok_or(Gap::UnknownSource)?;
        item.pointer(&format!("{prefix}{n}"))
            .ok_or(Gap::UnknownSource)?
    };
    let expected = match suffix {
        "/url" => "image",
        "/path" => "localImage",
        "/imageUrl" => "inputImage",
        "/data" => "image",
        "/resource/blob" => "resource",
        _ => ty,
    };
    if entry["turnId"] != p.turn
        || entry.get("threadId").is_some_and(|s| s != &p.thread)
        || item["id"] != p.item
        || item["type"] != ty
        || part["type"] != expected
        || item.pointer(&p.pointer).and_then(Value::as_str).is_none()
        || entry.get("outputDeferred").is_some_and(|v| v != false)
    {
        return Err(Gap::UnknownSource);
    }
    let mut key = None;
    for level in [entry, item, part, &part["resource"]] {
        if [
            "missing",
            "placeholder",
            "isPlaceholder",
            "fileId",
            "file_id",
        ]
        .iter()
        .any(|k| level.get(k).is_some())
        {
            return Err(Gap::UnknownSource);
        }
        if let Some(k) = level.get("sourceKey") {
            let s = k
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or(Gap::UnknownSource)?;
            if Some(s) != p.source_key.as_deref() {
                return Err(Gap::Denied);
            }
            key = Some(s);
        }
    }
    if key != p.source_key.as_deref() {
        return Err(Gap::Denied);
    }
    Ok(())
}

/// Caller supplies a trusted grant from the authorized snapshot, never from
/// the submitted record. The grant includes the digest AND exact position.
pub fn read(
    store: &dyn ObjectStore,
    record: &Record,
    slot: usize,
    authorization: &Grant,
) -> Result<Vec<u8>, Gap> {
    let a = record.assets.get(slot).ok_or(Gap::UnknownSource)?;
    let grant = &authorization.expected;
    let p = &grant.position;
    if a.location != location(p)?
        || a.blob != grant.blob
        || grant.missing && p.kind != Kind::LocalImage
    {
        return Err(Gap::Denied);
    }
    bound(&record.event, p)?;
    if reference(&record.event, p)? != authorization.reference {
        return Err(Gap::DigestMismatch);
    }
    let bytes = assets::read(store, a)?;
    if (bytes == marker()?) != grant.missing {
        return Err(Gap::Corrupt);
    }
    Ok(bytes)
}

/// Synthetic Compacted and ReplaySource envelopes carry references in
/// references arrays. No permission to follow these links is implied.
fn unresolved(gaps: &mut Vec<(Position, Gap)>, p: Position, item: &Value, gap: Gap) {
    if matches!(
        item["type"].as_str(),
        Some("Compacted" | "ReplaySource" | "compacted" | "replaySource")
    ) {
        if let Some(refs) = item["references"].as_array().filter(|a| !a.is_empty()) {
            for i in 0..refs.len() {
                gaps.push((
                    Position {
                        pointer: format!("/references/{i}"),
                        ..p.clone()
                    },
                    gap,
                ));
            }
            return;
        }
    }
    gaps.push((p, gap));
}

// Reject unverified source annotations before even asking to open a path.
struct Checked<'a> {
    entries: std::collections::HashMap<(&'a str, &'a str), &'a Value>,
    source: &'a mut dyn Uploads,
}
impl Uploads for Checked<'_> {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        self.entries
            .get(&(p.turn.as_str(), p.item.as_str()))
            .is_some_and(|entry| bound(entry, p).is_ok())
            && self.source.authorized(p, path)
    }
    fn read(
        &mut self,
        p: &Position,
        path: &str,
        limit: usize,
    ) -> Result<Vec<u8>, assets::ReadFailure> {
        self.source.read(p, path, limit)
    }
}

pub fn collect(
    history: &History,
    uploads: &mut dyn Uploads,
    store: &mut dyn ObjectStore,
) -> Result<Report, Gap> {
    let mut report = Report {
        permit: None,
        records: history
            .entries
            .iter()
            .flatten()
            .map(|event| Record {
                event: event.clone(),
                assets: vec![],
            })
            .collect(),
        grants: vec![],
        gaps: vec![],
    };
    let entries = history
        .entries
        .iter()
        .flatten()
        .filter_map(|e| Some(((e["turnId"].as_str()?, e["item"]["id"].as_str()?), e)))
        .collect();
    let mut writes = assets::Writes::new(store);
    let mut slots = writes
        .collect(
            history,
            &mut Checked {
                entries,
                source: uploads,
            },
        )?
        .into_iter()
        .peekable();
    let placeholder = ObjectRef::seal(&marker()?);
    for i in 0..report.records.len() {
        let record = &mut report.records[i];
        let entry = &record.event;
        let item = &entry["item"];
        while let Some(slot) =
            slots.next_if(|s| entry["turnId"] == s.position.turn && item["id"] == s.position.item)
        {
            let p = slot.position;
            let missing = matches!(slot.result, Err(Gap::Eligible404));
            let result = match slot.result {
                Ok(a) if a.blob == placeholder => Err(Gap::Corrupt),
                Ok(a) => bound(entry, &p).map(|_| a),
                Err(Gap::Eligible404) if p.kind == Kind::LocalImage => {
                    bound(entry, &p).and_then(|_| writes.save(location(&p)?, &marker()?))
                }
                Err(Gap::Denied) => bound(entry, &p).and(Err(Gap::Denied)),
                Err(g) => Err(g),
            };
            match result {
                Ok(a) => {
                    report.grants.push(Grant {
                        reference: reference(entry, &p)?,
                        expected: Expected {
                            position: p,
                            blob: a.blob.clone(),
                            missing,
                        },
                    });
                    record.assets.push(a);
                }
                Err(g) => unresolved(&mut report.gaps, p, item, g),
            }
        }
    }
    if slots.next().is_some() {
        return Err(Gap::UnknownSource);
    }
    if report.gaps.is_empty() {
        report.permit = Some(Permit {
            digest: digest(&report.records)?,
            grants: report.grants.clone(),
        });
    }
    Ok(report)
}

/// An in-process capability for one complete, verified collection. Do not
/// reconstruct from untrusted segment metadata. No image OCR is performed.
pub struct Permit {
    digest: ObjectRef,
    grants: Vec<Grant>,
}

fn digest(records: &[Record]) -> Result<ObjectRef, Gap> {
    let mut v = serde_json::to_value(records).map_err(|_| Gap::Corrupt)?;
    v.sort_all_objects();
    Ok(ObjectRef::seal(
        &serde_json::to_vec(&v).map_err(|_| Gap::Corrupt)?,
    ))
}

pub(crate) fn safe_copy(
    store: &dyn ObjectStore,
    thread: &str,
    records: &[Record],
    permit: Option<&Permit>,
    original: bool,
) -> Result<Vec<Vec<u8>>, Gap> {
    let Some(permit) = permit else {
        for r in records {
            let item = r.event.get("item").unwrap_or(&r.event);
            if !r.assets.is_empty()
                || matches!(
                    item["type"].as_str(),
                    Some(
                        "imageGeneration"
                            | "dynamicToolCall"
                            | "mcpToolCall"
                            | "Compacted"
                            | "ReplaySource"
                            | "compacted"
                            | "replaySource"
                    )
                )
                || item["type"] == "userMessage"
                    && item["content"].as_array().is_none_or(|parts| {
                        parts.iter().any(|p| {
                            !matches!(p["type"].as_str(), Some("text" | "skill" | "mention"))
                        })
                    })
            {
                return Err(Gap::Unsupported);
            }
        }
        return Ok(vec![]);
    };
    if digest(records)? != permit.digest {
        return Err(Gap::Denied);
    }
    let mut grants = permit.grants.iter();
    let mut seen = std::collections::HashSet::new();
    let mut images = vec![];
    for r in records {
        for i in 0..r.assets.len() {
            let g = grants.next().ok_or(Gap::Denied)?;
            if g.expected.position.thread != thread
                || !original && g.expected.position.kind == Kind::ToolBlob
            {
                return Err(Gap::Unsupported);
            }
            let bytes = read(store, r, i, g)?;
            if seen.insert(g.expected.blob.key()) {
                images.push(bytes);
            }
        }
    }
    if grants.next().is_some() {
        return Err(Gap::Denied);
    }
    Ok(images)
}

pub(crate) fn unchanged(
    before: &[Record],
    after: &[Record],
    permit: Option<&Permit>,
) -> Result<(), Gap> {
    let Some(permit) = permit else { return Ok(()) };
    let mut grants = permit.grants.iter();
    for (a, b) in before.iter().zip(after) {
        for (i, asset) in a.assets.iter().enumerate() {
            let p = &grants.next().ok_or(Gap::Denied)?.expected.position;
            bound(&b.event, p)?;
            if asset.location != b.assets[i].location
                || asset.blob != b.assets[i].blob
                || a.event["item"].pointer(&p.pointer) != b.event["item"].pointer(&p.pointer)
            {
                return Err(Gap::Corrupt);
            }
        }
    }
    Ok(())
}

pub mod assets;

pub mod preview;

pub mod restore;
