//! Collect selected RPC history into immutable blobs. No filesystem discovery,
//! publication or baseline changes. Callers must retain every per-slot gap.
use crate::{
    capture::History,
    objects::{AssetRef, ObjectRef},
    storage::{Error, Key, ObjectStore},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageError, ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
};

pub const MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Inline,
    LocalImage,
    Generated,
    ToolImage,
    ToolBlob,
    Unknown,
}

/// Serialized as AssetRef.location. Pointer is relative to the original item.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub thread: String,
    pub turn: String,
    pub item: String,
    pub pointer: String,
    pub source_key: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    Eligible404,
    Denied,
    Corrupt,
    TooLarge,
    Unsupported,
    UnknownSource,
    Unavailable,
    Archive(Error),
    DigestMismatch,
}

pub struct Slot {
    pub position: Position,
    pub result: Result<AssetRef, Gap>,
}

pub enum ReadFailure {
    /// Positive evidence from source host, never inferred from RPC code alone.
    ConfirmedAbsent,
    Denied,
    TooLarge,
    Unavailable,
}

/// Trusted provider boundary. Check exact binding, source host, authorization
/// and exclusion of Codex internal data before allowing bounded fs/readFile.
/// Recheck at read time if access can change.
pub trait Uploads {
    fn authorized(&self, position: &Position, path: &str) -> bool;
    fn read(
        &mut self,
        position: &Position,
        path: &str,
        limit: usize,
    ) -> Result<Vec<u8>, ReadFailure>;
}

fn unpack(data: &str) -> Result<Vec<u8>, Gap> {
    if data.len() > MAX_BYTES.div_ceil(3) * 4 {
        return Err(Gap::TooLarge);
    }
    let bytes = STANDARD.decode(data).map_err(|_| Gap::Corrupt)?;
    bounded(bytes)
}

fn bounded(bytes: Vec<u8>) -> Result<Vec<u8>, Gap> {
    match bytes.len() {
        0 => Err(Gap::Corrupt),
        n if n > MAX_BYTES => Err(Gap::TooLarge),
        _ => Ok(bytes),
    }
}

fn check_image(bytes: &[u8], mime: Option<&str>) -> Result<(), Gap> {
    let format = image::guess_format(bytes).map_err(|_| Gap::Unsupported)?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) {
        return Err(Gap::Unsupported);
    }
    if mime.is_some_and(|m| !m.eq_ignore_ascii_case(format.to_mime_type())) {
        return Err(Gap::Corrupt);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    reader.decode().map_err(|e| match e {
        ImageError::Limits(_) => Gap::TooLarge,
        ImageError::Unsupported(_) => Gap::Unsupported,
        _ => Gap::Corrupt,
    })?;
    Ok(())
}

fn payload(
    pos: &Position,
    value: &Value,
    declared: Option<&str>,
    uploads: &mut dyn Uploads,
) -> Result<Vec<u8>, Gap> {
    let mut mime = declared;
    let bytes = match pos.kind {
        Kind::LocalImage => {
            let path = required(value)?;
            if !uploads.authorized(pos, path) {
                return Err(Gap::Denied);
            }
            bounded(uploads.read(pos, path, MAX_BYTES).map_err(|e| match e {
                ReadFailure::ConfirmedAbsent => Gap::Eligible404,
                ReadFailure::Denied => Gap::Denied,
                ReadFailure::Unavailable => Gap::Unavailable,
                ReadFailure::TooLarge => Gap::TooLarge,
            })?)?
        }
        Kind::ToolBlob if value.as_str() == Some("") => return Ok(Vec::new()),
        Kind::ToolBlob => return unpack(required(value)?),
        Kind::Unknown => return Err(Gap::UnknownSource),
        kind => {
            let raw = required(value)?;
            if let Some(url) = raw.strip_prefix("data:") {
                let (ty, data) = url.split_once(";base64,").ok_or(Gap::Unsupported)?;
                if !matches!(ty, "image/png" | "image/jpeg" | "image/webp") {
                    return Err(Gap::Unsupported);
                }
                if mime.is_some_and(|m| m != ty) {
                    return Err(Gap::Corrupt);
                }
                mime = Some(ty);
                unpack(data)?
            } else if kind == Kind::Inline || raw.contains(':') {
                return Err(Gap::Unsupported);
            } else {
                unpack(raw)?
            }
        }
    };
    check_image(&bytes, mime)?;
    Ok(bytes)
}

/// Read a trusted reference independently of the original library.
pub fn read(store: &dyn ObjectStore, asset: &AssetRef) -> Result<Vec<u8>, Gap> {
    if asset.blob.length > MAX_BYTES as u64 {
        return Err(Gap::TooLarge);
    }
    let bytes = store.get(&asset.blob.key()).map_err(Gap::Archive)?;
    if ObjectRef::seal(&bytes) != asset.blob {
        return Err(Gap::DigestMismatch);
    }
    Ok(bytes)
}

fn required(v: &Value) -> Result<&str, Gap> {
    v.as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Gap::UnknownSource)
}

fn source(levels: &[&Value]) -> Result<Option<String>, Gap> {
    let mut key = None;
    for level in levels {
        if let Some(value) = level.get("sourceKey") {
            let s = required(value)?;
            if key.replace(s).is_some_and(|old| old != s) {
                return Err(Gap::UnknownSource);
            }
        }
    }
    Ok(key.map(str::to_owned))
}

struct Candidate<'a> {
    position: Position,
    value: Result<&'a Value, Gap>,
    mime: Option<String>,
}

fn candidates(history: &History) -> Result<Vec<Candidate<'_>>, Gap> {
    let thread = required(&history.metadata["id"])?;
    if history.turns.len() != history.entries.len() {
        return Err(Gap::UnknownSource);
    }
    let mut turns = HashSet::new();
    let mut out = Vec::new();
    for (turn, entries) in history.turns.iter().zip(&history.entries) {
        let tid = required(&turn["id"])?;
        let items = turn["items"].as_array().ok_or(Gap::UnknownSource)?;
        if !turns.insert(tid) || items.len() != entries.len() {
            return Err(Gap::UnknownSource);
        }
        let mut ids = HashSet::new();
        for (item, entry) in items.iter().zip(entries) {
            let id = required(&item["id"])?;
            if !ids.insert(id)
                || entry["turnId"] != tid
                || entry["item"] != *item
                || entry.get("threadId").is_some_and(|v| v != thread)
                || entry.get("outputDeferred").is_some_and(|v| v != false)
            {
                return Err(Gap::UnknownSource);
            }
            let mut add = |kind, pointer: String, part: &'_ Value| {
                let resource = &part["resource"];
                let key = source(&[entry, item, part, resource]);
                let mime = if kind == Kind::ToolImage {
                    resource
                        .get("mimeType")
                        .or_else(|| part.get("mimeType"))
                        .map(required)
                        .transpose()
                } else {
                    Ok(None)
                };
                let value = key
                    .as_ref()
                    .map_err(|e| *e)
                    .and(mime.as_ref().map_err(|e| *e))
                    .and_then(|_| item.pointer(&pointer).ok_or(Gap::UnknownSource));
                let position = Position {
                    thread: thread.into(),
                    turn: tid.into(),
                    item: id.into(),
                    pointer,
                    kind,
                    source_key: key.unwrap_or_default(),
                };
                out.push(Candidate {
                    position,
                    value,
                    mime: mime.unwrap_or_default().map(str::to_owned),
                });
            };
            let ty = required(&item["type"])?;
            let prefix = match ty {
                "userMessage" => "/content",
                "dynamicToolCall" => "/contentItems",
                "mcpToolCall" => "/result/content",
                "imageGeneration" => {
                    add(Kind::Generated, "/result".into(), item);
                    continue;
                }
                _ if crate::capture::plain_history(item) => continue,
                "agentMessage" | "reasoning" | "plan" | "commandExecution" | "fileChange" => {
                    continue
                }
                _ => {
                    add(Kind::Unknown, String::new(), item);
                    continue;
                }
            };
            let Some(parts) = item.pointer(prefix).and_then(Value::as_array) else {
                add(Kind::Unknown, prefix.into(), item);
                continue;
            };
            for (i, part) in parts.iter().enumerate() {
                let (kind, field) = match (ty, part["type"].as_str()) {
                    (_, Some("text" | "inputText")) => continue,
                    ("userMessage", Some("skill" | "mention")) => continue,
                    ("userMessage", Some("image")) => (Kind::Inline, "/url"),
                    ("userMessage", Some("localImage")) => (Kind::LocalImage, "/path"),
                    ("dynamicToolCall", Some("inputImage")) => (Kind::ToolImage, "/imageUrl"),
                    ("mcpToolCall", Some("image")) => (Kind::ToolImage, "/data"),
                    ("mcpToolCall", Some("resource")) => {
                        let image = [&part["resource"], part].iter().any(|v| {
                            v.get("mimeType").is_some_and(|m| {
                                m.as_str().is_none_or(|ty| {
                                    ty.trim().to_ascii_lowercase().starts_with("image/")
                                })
                            })
                        });
                        (
                            if image {
                                Kind::ToolImage
                            } else {
                                Kind::ToolBlob
                            },
                            "/resource/blob",
                        )
                    }
                    _ => (Kind::Unknown, ""),
                };
                add(kind, format!("{prefix}/{i}{field}"), part);
            }
        }
    }
    Ok(out)
}

/// Structural ambiguity rejects the history before any I/O. Independent
/// resource failures stay attached to their record. Never retry a lost write.
pub fn collect(
    history: &History,
    uploads: &mut dyn Uploads,
    store: &mut dyn ObjectStore,
) -> Result<Vec<Slot>, Gap> {
    Writes::new(store).collect(history, uploads)
}

pub(crate) struct Writes<'a> {
    store: &'a mut dyn ObjectStore,
    results: HashMap<Key, Result<(), Gap>>,
}
impl<'a> Writes<'a> {
    pub(crate) fn new(store: &'a mut dyn ObjectStore) -> Self {
        Self {
            store,
            results: HashMap::new(),
        }
    }
    pub(crate) fn save(&mut self, location: String, bytes: &[u8]) -> Result<AssetRef, Gap> {
        let asset = AssetRef {
            location,
            blob: ObjectRef::seal(bytes),
        };
        let key = asset.blob.key();
        (*self.results.entry(key.clone()).or_insert_with(|| {
            self.store.put(&key, bytes).map_err(Gap::Archive)?;
            read(self.store, &asset).map(|_| ())
        }))?;
        Ok(asset)
    }
    pub(crate) fn collect(
        &mut self,
        history: &History,
        uploads: &mut dyn Uploads,
    ) -> Result<Vec<Slot>, Gap> {
        let mut slots = Vec::new();
        for Candidate {
            position,
            value,
            mime,
        } in candidates(history)?
        {
            let result = value.and_then(|v| {
                let bytes = payload(&position, v, mime.as_deref(), uploads)?;
                let location = serde_json::to_string(&position).map_err(|_| Gap::UnknownSource)?;
                self.save(location, &bytes)
            });
            slots.push(Slot { position, result });
        }
        Ok(slots)
    }
}
