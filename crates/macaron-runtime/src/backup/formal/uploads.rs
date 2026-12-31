use super::*;
use crate::assets::{Kind, Position, ReadFailure};
use macaron_core::storage::local::Platform;

// A current path grant is necessary even when an authenticated copy exists.
// Match the archived occurrence before inspecting the live path.
pub(super) type Index = std::collections::HashMap<Position, (String, ObjectRef)>;
pub(super) fn archive_index(
    platform: Platform,
    store: &Local,
    snapshot: &Snapshot,
    paths: &[&str],
) -> Option<Index> {
    if snapshot.publication != Some(Publication::Original) || snapshot.skipped != 0 {
        return None;
    }
    let mut index = Index::new();
    for m in &snapshot.members {
        let copy =
            crate::redaction::reopen(store, &m.receipt, &source(&m.thread, &snapshot.snapshot))
                .ok()?;
        let records = copy.native_candidate().ok()?;
        let grants = match m.original.as_ref()?.verified_media(records)? {
            MediaIndex::Absent if records.iter().all(|r| r.assets.is_empty()) => continue,
            MediaIndex::V1(g) => g,
            _ => return None,
        };
        let mut grants = grants.iter();
        for record in records {
            for slot in 0..record.assets.len() {
                let grant = &grants.next()?.0;
                let e = grant.expected();
                if e.missing || e.position.thread != m.thread {
                    return None;
                }
                media::read(platform, store, record, slot, grant).ok()?;
                if e.position.kind == Kind::LocalImage {
                    let path = record.event["item"]
                        .pointer(&e.position.pointer)?
                        .as_str()?;
                    if !paths.contains(&path)
                        || index
                            .insert(e.position.clone(), (path.into(), e.blob.clone()))
                            .is_some()
                    {
                        return None;
                    }
                }
            }
        }
        if grants.next().is_some() {
            return None;
        }
    }
    paths
        .iter()
        .all(|p| index.values().any(|(name, _)| name == p))
        .then_some(index)
}

pub(super) struct Selected<'a, T> {
    pub platform: Platform,
    pub sync: Option<(&'a Check<'a>, &'a Path)>,
    pub histories: &'a [History],
    pub archived: Option<&'a Index>,
    pub paths: &'a [&'a str],
    pub client: &'a T,
    pub excluded: [&'a Path; 4],
    pub live: &'a dyn Fn() -> Option<()>,
}

impl<T: Native> Selected<'_, T> {
    // prepend replaces every verified real image with inline bytes. Only a
    // verified absent slot remains localImage in its trusted prefix. Native
    // turns cannot opt in: extend removes the reserved field before joining.
    fn inherited_missing(&self, p: &Position) -> bool {
        p.kind == Kind::LocalImage
            && self.histories.iter().any(|h| {
                h.metadata["id"] == p.thread
                    && h.turns
                        .iter()
                        .any(|t| t["id"] == p.turn && t.get("macaronInherited").is_some())
            })
    }
    // Inspect only the explicitly named file's identity. All bytes come
    // from the bound source RPC. Never follow a link to another upload.
    fn stamp(&self, p: &Position, name: &str) -> Option<(Value, Option<Value>)> {
        let path = Path::new(name);
        if p.kind != Kind::LocalImage
            || !self.paths.contains(&name)
            || self
                .archived
                .is_some_and(|i| i.get(p).is_none_or(|(s, _)| s != name))
            || !path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            || path
                .iter()
                .any(|s| s.eq_ignore_ascii_case(".codex") || s.eq_ignore_ascii_case(".macaron"))
            || self
                .excluded
                .iter()
                .any(|root| (self.platform.files.overlap)(root, path))
        {
            return None;
        }
        (self.live)()?;
        let parent = path.parent()?;
        (self.platform.files.private)(parent).ok()?;
        let dir = (self.platform.files.fingerprint)(parent).ok()?;
        if parent.join(path.file_name()?).as_os_str() != path.as_os_str() {
            return None;
        }
        let m = match path.symlink_metadata() {
            Ok(m) if m.is_file() => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some((dir, None)),
            _ => return None,
        };
        let id = (self.platform.files.resource_stamp)(path, &m)?;
        Some((dir, Some(json!([m.len(), id, m.modified().ok()?]))))
    }
}
impl<T: Native> Uploads for Selected<'_, T> {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        self.sync
            .is_some_and(|(check, _)| check.existing_image(p, path).is_some())
            || self.inherited_missing(p)
            || self.stamp(p, path).is_some()
    }
    fn read(
        &mut self,
        p: &Position,
        path: &str,
        limit: usize,
    ) -> std::result::Result<Vec<u8>, ReadFailure> {
        use ReadFailure::*;
        if let Some((check, dir)) = self.sync {
            if let Some(blob) = check.existing_image(p, path) {
                (self.live)().ok_or(Denied)?;
                return check
                    .read_image(self.platform, dir, blob, limit)
                    .ok_or(Denied);
            }
        }
        if self.inherited_missing(p) {
            (self.live)().ok_or(Denied)?;
            return Err(ConfirmedAbsent);
        }
        let before = self.stamp(p, path).ok_or(Denied)?;
        let size = before.1.as_ref().and_then(|m| m[0].as_u64());
        if size.is_some_and(|s| s > limit as u64) {
            return Err(TooLarge);
        }
        let result = self.client.upload(path, limit);
        if self.stamp(p, path).as_ref() != Some(&before) {
            return Err(Denied);
        }
        match result {
            Ok(bytes)
                if size == Some(bytes.len() as u64)
                    && self.archived.is_none_or(|i| {
                        i.get(p)
                            .is_some_and(|(_, blob)| ObjectRef::seal(&bytes) == *blob)
                    }) =>
            {
                Ok(bytes)
            }
            Err(ConfirmedAbsent) if size.is_none() => Err(ConfirmedAbsent),
            Err(Denied) => Err(Denied),
            Err(TooLarge) => Err(TooLarge),
            _ => Err(Unavailable),
        }
    }
}
