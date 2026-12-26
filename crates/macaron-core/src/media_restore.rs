//! Restore from an authorized effective history, never from local paths.
//! Turn order is supplied by history resolution (including inherited turns).
use crate::{
    assets::{self, Gap, Kind, Position, Slot},
    objects::ObjectRef,
    storage::ObjectStore,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageFormat, ImageReader, Limits};
use std::{collections::HashSet, io::Cursor};

/// Trusted archive manifest, independent of the available blob inventory.
/// missing means a confirmed and already archived local-image 404 PNG.
#[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    pub position: Position,
    pub blob: ObjectRef,
    pub missing: bool,
}

/// Include turns without pictures. Preserve original identities across hops.
#[derive(Clone, PartialEq, Eq)]
pub struct Turn {
    pub thread: String,
    pub turn: String,
    pub images: Vec<Expected>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Mapping,
    Missing,
    Archive(Gap),
    Conversion,
    Denied,
    Unavailable,
    Readback,
    PublishUnknown,
}

#[derive(Clone, PartialEq, Eq)]
pub struct InputImage {
    pub origin: Position,
    pub missing: bool,
    /// Value for input_image.image_url.
    pub image_url: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Batch {
    pub thread: String,
    pub turn: String,
    pub images: Vec<InputImage>,
}

/// Bind one destination for the whole operation. Implementations must isolate
/// writes until atomic publication, discard unpublished staging on drop and
/// recheck destination revision at publish. Never retry an unknown outcome.
/// Session adapters must use negotiated official RPCs only.
pub trait Target {
    /// Check authorization, capacity and representability without writing.
    fn check(&self, batches: &[Batch]) -> Result<(), Error>;
    fn inject(&mut self, batches: &[Batch]) -> Result<(), Error>;
    /// Independently reopen staging and enumerate actual positions, provenance
    /// and canonical data URLs in history order, without using request caches.
    fn reopen(&self) -> Result<Vec<Batch>, Error>;
    fn publish(self) -> Result<(), Error>;
}

fn valid_pointer(kind: Kind, pointer: &str) -> bool {
    let patterns: &[(&str, &str)] = match kind {
        Kind::Generated => return pointer == "/result",
        Kind::Inline => &[("/content/", "/url")],
        Kind::LocalImage => &[("/content/", "/path")],
        Kind::ToolImage => &[
            ("/contentItems/", "/imageUrl"),
            ("/result/content/", "/data"),
            ("/result/content/", "/resource/blob"),
        ],
        _ => return false,
    };
    patterns.iter().any(|&(prefix, suffix)| {
        pointer
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .is_some_and(|s| s.parse::<usize>().is_ok_and(|n| n.to_string() == s))
    })
}

pub(crate) fn convert(bytes: &[u8], missing: bool) -> Result<String, Error> {
    let format = image::guess_format(bytes).map_err(|_| Error::Conversion)?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) || (missing && format != ImageFormat::Png)
    {
        return Err(Error::Conversion);
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    reader.decode().map_err(|_| Error::Conversion)?;
    Ok(format!(
        "data:{};base64,{}",
        format.to_mime_type(),
        STANDARD.encode(bytes)
    ))
}

/// Inventory may contain discarded branches. Resolve only exact effective
/// slots, rejecting ambiguous positions even when their source keys differ.
pub fn prepare(
    store: &dyn ObjectStore,
    effective: &[Turn],
    inventory: &[Slot],
) -> Result<Vec<Batch>, Error> {
    let mut turns = HashSet::new();
    let mut batches = Vec::new();
    for t in effective {
        if t.thread.trim().is_empty()
            || t.turn.trim().is_empty()
            || !turns.insert((&t.thread, &t.turn))
        {
            return Err(Error::Mapping);
        }
        let mut positions = HashSet::new();
        let mut images = Vec::new();
        for expected in &t.images {
            let p = &expected.position;
            if p.thread != t.thread
                || p.turn != t.turn
                || p.item.trim().is_empty()
                || p.source_key.as_ref().is_some_and(|s| s.trim().is_empty())
                || !valid_pointer(p.kind, &p.pointer)
                || (expected.missing && p.kind != Kind::LocalImage)
                || !positions.insert((&p.item, &p.pointer))
            {
                return Err(Error::Mapping);
            }
            let mut candidates = inventory.iter().filter(|slot| {
                let q = &slot.position;
                q.thread == p.thread
                    && q.turn == p.turn
                    && q.item == p.item
                    && q.pointer == p.pointer
            });
            let slot = candidates.next().ok_or(Error::Missing)?;
            if candidates.next().is_some() || slot.position != *p {
                return Err(Error::Mapping);
            }
            let asset = slot.result.as_ref().map_err(|gap| Error::Archive(*gap))?;
            if serde_json::from_str::<Position>(&asset.location)
                .as_ref()
                .ok()
                != Some(p)
            {
                return Err(Error::Mapping);
            }
            if asset.blob != expected.blob {
                return Err(Error::Archive(Gap::DigestMismatch));
            }
            let bytes = assets::read(store, asset).map_err(Error::Archive)?;
            images.push(InputImage {
                origin: p.clone(),
                missing: expected.missing,
                image_url: convert(&bytes, expected.missing)?,
            });
        }
        batches.push(Batch {
            thread: t.thread.clone(),
            turn: t.turn.clone(),
            images,
        });
    }
    Ok(batches)
}

/// Exact canonical bytes also enforce the verified archive digest on reopen.
pub fn restore(
    store: &dyn ObjectStore,
    effective: &[Turn],
    inventory: &[Slot],
    mut target: impl Target,
) -> Result<(), Error> {
    let batches = prepare(store, effective, inventory)?;
    target.check(&batches)?;
    target.inject(&batches)?;
    if target.reopen()? != batches {
        return Err(Error::Readback);
    }
    target.publish()
}
