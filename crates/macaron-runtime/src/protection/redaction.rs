//! Stage only trusted original, uncompressed full histories. A copied index
//! alone is never provenance. Pin the receipt digest in trusted metadata.
use crate::{
    objects::{decode, encode, ObjectRef, Record},
    risk::{self, Category},
    segments::{self, Archive, Index, Source},
    storage::{Memory, ObjectStore},
};
use macaron_core::storage::local::Platform;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, PartialEq, Eq)]
pub enum Skip {
    Integrity,
    Unsupported,
    UnsafeRange,
    QueryOnly,
}

pub enum Operation {
    Backup,
    Export,
}
pub struct Defaults {
    pub operation: Operation,
    pub interactive: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Receipt {
    pub(crate) index: ObjectRef,
    masked: usize,
}

pub struct Copy {
    pub archive: Archive,
    /// Persist alongside the archive before publishing the receipt.
    pub images: Vec<Vec<u8>>,
    pub receipt: Vec<u8>,
    pub masked: usize,
}
pub struct Batch {
    pub items: Vec<Result<Copy, Skip>>,
}
impl Batch {
    pub fn exit_code(&self) -> i32 {
        i32::from(self.items.iter().any(Result::is_err))
    }
}

impl Defaults {
    pub fn prepare_media(
        &self,
        platform: Platform,
        store: &dyn ObjectStore,
        root: &ObjectRef,
        source: &Source,
        permit: &crate::media::Permit,
    ) -> Result<Copy, Skip> {
        stage(platform, store, root, source, Some(permit), false)
    }

    pub fn notice(&self) -> &'static str {
        "命中值按字节遮盖，长度可见。遮盖不可逆，遮盖副本仅供查询。未做图片 OCR 或语义识别。"
    }
    /// No transport or interaction mode grants disclosure permission.
    pub fn prepare(
        &self,
        platform: Platform,
        store: &dyn ObjectStore,
        selected: &[(ObjectRef, Source)],
    ) -> Batch {
        Batch {
            items: selected
                .iter()
                .map(|(root, source)| stage(platform, store, root, source, None, false))
                .collect(),
        }
    }
}

pub struct Opened {
    history: segments::History,
    masked: usize,
}
impl Opened {
    /// Total recorded by the pinned receipt, including masked metadata.
    pub fn masked_count(&self) -> usize {
        self.masked
    }
    pub fn query(&self) -> &[Record] {
        &self.history.records
    }
    /// Zero-based parts whose visible-message index cannot be trusted.
    pub fn degraded(&self) -> &[usize] {
        &self.history.degraded
    }
    /// Passing this check alone does not authorize native writes.
    pub fn native_candidate(&self) -> Result<&[Record], Skip> {
        if self.masked != 0 {
            return Err(Skip::QueryOnly);
        }
        Ok(self.query())
    }
}

fn checked(store: &dyn ObjectStore, r: &ObjectRef) -> Result<Vec<u8>, Skip> {
    crate::objects::read(store, r).map_err(|_| Skip::Integrity)
}

pub(crate) fn read_receipt(store: &dyn ObjectStore, pinned: &ObjectRef) -> Result<Receipt, Skip> {
    decode(&checked(store, pinned)?).map_err(|_| Skip::Integrity)
}

pub fn reopen(
    store: &dyn ObjectStore,
    pinned: &ObjectRef,
    source: &Source,
) -> Result<Opened, Skip> {
    reopen_scoped(store, pinned, source, true)
}

pub(crate) fn references(
    store: &dyn ObjectStore,
    pinned: &ObjectRef,
    source: &Source,
) -> Option<Vec<Record>> {
    let receipt = read_receipt(store, pinned).ok()?;
    segments::references(store, &receipt.index, source).ok()
}

pub(crate) fn reopen_scoped(
    store: &dyn ObjectStore,
    pinned: &ObjectRef,
    source: &Source,
    images: bool,
) -> Result<Opened, Skip> {
    let receipt = read_receipt(store, pinned)?;
    let history = segments::read_reporting(store, &receipt.index, source, images, |_, _, _| false)
        .map_err(|_| Skip::Integrity)?;
    Ok(Opened {
        history,
        masked: receipt.masked,
    })
}

// Check the unmodified projection before a masked prefix can hide a suffix.
// A hit spanning independently serialized fields has no single raw interval.
fn check_fragments(record: &Record) -> Result<(), Skip> {
    let item = record.event.get("item").unwrap_or(&record.event);
    let (parts, kind) = match item["type"].as_str() {
        Some("userMessage") => (&item["content"], "text"),
        Some("functionCallOutput") if !item["output"].is_string() => {
            (&item["output"], "input_text")
        }
        _ => return Ok(()),
    };
    let parts = parts.as_array().ok_or(Skip::Unsupported)?;
    if parts.len() < 2 {
        return Ok(());
    }
    let mut text = String::new();
    let mut covered = Vec::new();
    for part in parts.iter().filter(|p| p["type"] == kind) {
        let fragment = part["text"].as_str().ok_or(Skip::Unsupported)?;
        let base = text.len();
        covered.extend(
            ranges("", fragment)?
                .into_iter()
                .map(|r| base + r.start..base + r.end),
        );
        text.push_str(fragment);
    }
    let mut local = covered.into_iter();
    for span in ranges("", &text)? {
        let Some(hit) = local.find(|r| r.end > span.start) else {
            return Err(Skip::UnsafeRange);
        };
        if hit.start > span.start || hit.end < span.end {
            return Err(Skip::UnsafeRange);
        }
    }
    Ok(())
}

pub(crate) fn stage(
    platform: Platform,
    store: &dyn ObjectStore,
    root: &ObjectRef,
    source: &Source,
    permit: Option<&crate::media::Permit>,
    preserve: bool,
) -> Result<Copy, Skip> {
    let original = segments::read(store, root, source).map_err(|_| Skip::Integrity)?;
    if !original.degraded.is_empty() {
        return Err(Skip::Unsupported);
    }
    if !preserve {
        original.records.iter().try_for_each(check_fragments)?;
    }
    let mut index: Index = decode(&checked(store, root)?).map_err(|_| Skip::Integrity)?;
    for s in [&source.thread, &source.snapshot, &source.revision] {
        if !ranges("", s)?.is_empty() {
            return Err(Skip::UnsafeRange);
        }
    }
    let images = crate::media::safe_copy(
        platform,
        store,
        &source.thread,
        &original.records,
        permit,
        preserve,
    )
    .map_err(|_| Skip::Unsupported)?;
    let mut scratch = Memory::default();
    let mut save = |bytes: &[u8]| {
        let r = ObjectRef::seal(bytes);
        scratch.put(&r.key(), bytes).map_err(|_| Skip::Integrity)?;
        Ok::<_, Skip>(r)
    };
    for bytes in &images {
        save(bytes)?;
    }
    let mut segments = Vec::new();
    let mut messages = Vec::new();
    let mut masked = 0;
    for part in &mut index.parts {
        let mut bytes = checked(store, &part.segment)?;
        let mut records = Vec::new();
        for line in bytes.split_inclusive_mut(|b| *b == b'\n') {
            if !preserve {
                masked += mask_line(line)?;
            }
            let mut v: Value = decode(line).map_err(|_| Skip::UnsafeRange)?;
            records.push(serde_json::from_value(v["record"].take()).map_err(|_| Skip::Integrity)?);
        }
        let projection = segments::project(&source.thread, &records);
        // Joining user text fragments may expose a new, unmappable hit.
        for row in projection.bytes.split_inclusive(|b| *b == b'\n') {
            if !preserve && mask_line(&mut row.to_vec())? != 0 {
                return Err(Skip::UnsafeRange);
            }
        }
        part.segment = save(&bytes)?;
        part.messages = projection.descriptor(&part.segment);
        save(&projection.bytes)?;
        segments.push(bytes);
        messages.push(projection.bytes);
    }
    let receipt = encode(&Receipt {
        index: save(&index.bytes().map_err(|_| Skip::Integrity)?)?,
        masked,
    })
    .map_err(|_| Skip::Integrity)?;
    let pin = save(&receipt)?;
    let opened = reopen(&scratch, &pin, source)?;
    crate::media::unchanged(&original.records, opened.query(), permit)
        .map_err(|_| Skip::UnsafeRange)?;
    if !opened.degraded().is_empty()
        || (masked == 0
            && encode(&opened.query()).ok()
                != Some(encode(&original.records).map_err(|_| Skip::Integrity)?))
    {
        return Err(Skip::Integrity);
    }
    Ok(Copy {
        images,
        archive: Archive {
            index,
            segments,
            messages,
        },
        receipt,
        masked,
    })
}

fn ranges(name: &str, s: &str) -> Result<Vec<std::ops::Range<usize>>, Skip> {
    let mut spans: Vec<std::ops::Range<usize>> = Vec::new();
    let mut unsafe_hit = false;
    risk::locate(name, s, |kind, part| {
        let start = part.as_ptr() as usize - s.as_ptr() as usize;
        let mut end = start + part.len();
        if let Some(previous) = spans.last().filter(|r| start < r.end) {
            // Only a fully contained literal is already covered. A nested
            // header has no verified end, even when its marker fits.
            unsafe_hit |=
                kind == Category::PrivateKey || end > previous.end || part.contains("-----BEGIN ");
            return;
        }
        if kind == Category::PrivateKey {
            let footer = part.replacen("BEGIN ", "END ", 1);
            let Some(offset) = s[end..].find(&footer) else {
                unsafe_hit = true;
                return;
            };
            end += offset + footer.len();
        } else if part.contains("-----BEGIN ") {
            unsafe_hit = true;
        }
        spans.push(start..end);
    });
    if unsafe_hit {
        return Err(Skip::UnsafeRange);
    }
    Ok(spans)
}

// Input structure and unique keys already checked by the canonical segment reader.
// Walk original tokens in order. Never search globally for a decoded substring.
fn mask_line(line: &mut [u8]) -> Result<usize, Skip> {
    decode::<Value>(line).map_err(|_| Skip::Integrity)?;
    let mut i = 0;
    let mut name = String::new();
    let mut count = 0;
    while i < line.len() {
        if line[i] != b'"' {
            if !line[i].is_ascii_whitespace() && line[i] != b':' {
                name.clear();
            }
            i += 1;
            continue;
        }
        let begin = i + 1;
        let mut stream = serde_json::Deserializer::from_slice(&line[i..]).into_iter::<String>();
        let s = stream
            .next()
            .and_then(Result::ok)
            .ok_or(Skip::UnsafeRange)?;
        i += stream.byte_offset();
        let key = line[i..].iter().find(|b| !b.is_ascii_whitespace()) == Some(&b':');
        let spans = ranges(&name, &s)?;
        if key {
            if !spans.is_empty() {
                return Err(Skip::UnsafeRange);
            }
            name = s;
            continue;
        }
        if !spans.is_empty()
            && matches!(
                name.as_str(),
                "type" | "turnId" | "id" | "itemId" | "threadId"
            )
        {
            return Err(Skip::UnsafeRange);
        }
        name.clear();
        if spans.is_empty() {
            continue;
        }
        let mut raw = begin;
        let mut decoded = 0;
        for span in spans {
            let mut start = raw;
            for boundary in [span.start, span.end] {
                start = raw;
                while decoded < boundary {
                    let ch = s[decoded..].chars().next().ok_or(Skip::UnsafeRange)?;
                    raw += match line.get(raw..raw + 2) {
                        Some(b"\\u") => 6 * ch.len_utf16(),
                        Some([b'\\', _]) => 2,
                        _ => ch.len_utf8(),
                    };
                    decoded += ch.len_utf8();
                }
                if decoded != boundary || raw >= i {
                    return Err(Skip::UnsafeRange);
                }
            }
            line[start..raw].fill(b'*');
            count += 1;
        }
    }
    Ok(count)
}

/// Never excerpt before checking the entire value, especially PEM blocks.
pub fn model_text(text: &str) -> Option<String> {
    let mut result = text.to_owned();
    for range in ranges("", text).ok()?.into_iter().rev() {
        result.replace_range(range, "[masked]");
    }
    ranges("", &result).ok()?.is_empty().then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_escapes() {
        let mut single = br#"{"password":"\u0041"}"#.to_vec();
        assert_eq!(mask_line(&mut single), Ok(1));
        assert_eq!(single, br#"{"password":"******"}"#);
        let mut line = br#"{"password":"\u0041\ud83d\ude00","tail":"x"}"#.to_vec();
        assert_eq!(mask_line(&mut line), Ok(1));
        assert_eq!(line, br#"{"password":"******************","tail":"x"}"#);
        assert!(mask_line(&mut br#"{"password":"\ud800"}"#.to_vec()).is_err());
    }
}
