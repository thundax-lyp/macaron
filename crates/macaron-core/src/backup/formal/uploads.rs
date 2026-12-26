use super::*;
use crate::assets::{Kind, Position, ReadFailure};

pub(super) struct Selected<'a, T> {
    pub paths: &'a [&'a str],
    pub client: &'a Client<T>,
    pub excluded: [&'a Path; 4],
    pub live: &'a dyn Fn() -> Option<()>,
}

impl<T: Transport> Selected<'_, T> {
    // Inspect only the explicitly named file's identity. All bytes come
    // from the bound source RPC. Never follow a link to another upload.
    fn stamp(&self, p: &Position, name: &str) -> Option<(Value, Option<Value>)> {
        let path = Path::new(name);
        if p.kind != Kind::LocalImage
            || !self.paths.contains(&name)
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
                .any(|root| crate::local::overlap(root, path))
        {
            return None;
        }
        (self.live)()?;
        let parent = path.parent()?;
        private(parent).ok()?;
        let dir = fingerprint(parent).ok()?;
        if parent.join(path.file_name()?).as_os_str() != path.as_os_str() {
            return None;
        }
        let m = match path.symlink_metadata() {
            Ok(m) if m.is_file() => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some((dir, None)),
            _ => return None,
        };
        #[cfg(unix)]
        let id = {
            if m.nlink() != 1 || m.uid() != parent.metadata().ok()?.uid() {
                return None;
            }
            json!([m.dev(), m.ino(), m.ctime(), m.ctime_nsec()])
        };
        #[cfg(windows)]
        let id = {
            ensure_file(path).ok()?;
            json!(m.created().ok()?)
        };
        Some((dir, Some(json!([m.len(), id, m.modified().ok()?]))))
    }
}
impl<T: Transport> Uploads for Selected<'_, T> {
    fn authorized(&self, p: &Position, path: &str) -> bool {
        self.stamp(p, path).is_some()
    }
    fn read(
        &mut self,
        p: &Position,
        path: &str,
        limit: usize,
    ) -> std::result::Result<Vec<u8>, ReadFailure> {
        use ReadFailure::*;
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
            Ok(bytes) if size == Some(bytes.len() as u64) => Ok(bytes),
            Err(ConfirmedAbsent) if size.is_none() => Err(ConfirmedAbsent),
            Err(Denied) => Err(Denied),
            Err(TooLarge) => Err(TooLarge),
            _ => Err(Unavailable),
        }
    }
}
