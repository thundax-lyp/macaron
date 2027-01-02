use super::*;
use macaron_core::storage::local::Platform;
impl ProjectRestore<'_> {
    pub(super) fn select(&self, platform: Platform, config: &Value) -> Option<Selection> {
        let mut rows = self.discover(platform, config)?;
        (rows.len() == 1).then(|| rows.remove(0))
    }
    pub(super) fn discover(&self, platform: Platform, config: &Value) -> Option<Vec<Selection>> {
        (platform.files.private)(self.root).ok()?;
        (platform.files.ensure_files)(self.root).ok()?;
        let dir = self.home.join(".macaron");
        let remote = if config["target"].as_str().map(Path::new) == Some(self.root) {
            crate::remote::configured(config, self.connection.as_ref()).ok()?
        } else {
            None
        };
        let (store, root) = if let Some(g) = &remote {
            if !crate::remote::identical(
                &platform.open(self.root).ok()?,
                &platform.open(g.view()).ok()?,
            ) {
                return None;
            }
            let store = if let Some(id) = self.snapshot {
                g.snapshot(id)?
            } else {
                let (local, _guard) = g.device(Uuid::parse_str(self.device?).ok()?).ok()?;
                local
            };
            (store, g.view())
        } else {
            (platform.repository(self.root, &dir)?, self.root)
        };
        let dataset = config["dataset"].as_str()?;
        let (key, bytes_expected) = metadata_key(dataset)?;
        let r = store.read_ref("repository").ok()?;
        if r.version != 1 || r.object != key || store.get(&key).ok()? != bytes_expected {
            return None;
        }
        let project = self.project.or(self.map.first().map(|m| m.0));
        if self.map.iter().any(|m| Some(m.0) != project) {
            return None;
        }
        let mut selection = Vec::new();
        // Local has no index of devices. Names are only discovery hints.
        // Reopen the hashed reference and validate its entire catalog.
        for entry in std::fs::read_dir(root).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let name = name.to_str()?;
            if !name.starts_with("ref-") {
                continue;
            }
            (platform.files.ensure_file)(&entry.path()).ok()?;
            if name == format!("ref-{:x}", Sha256::digest("repository")) {
                continue;
            }
            let raw = std::fs::read(entry.path()).ok()?;
            let data = raw;
            let hint: Value = serde_json::from_slice(&data).ok()?;
            let reference = hint["name"].as_str()?;
            let file = format!("ref-{:x}", Sha256::digest(reference));
            let expected = file;
            if name != expected {
                return None;
            }
            if crate::repository::organization_ref(reference)? {
                continue;
            }
            let id = reference.strip_prefix("device:")?.split_once(':')?.0;
            if self.device.is_some_and(|s| s != id) {
                continue;
            }
            let device = Uuid::parse_str(id).ok()?;
            let head = store.read_ref(reference).ok()?;
            let directory = directory::read(&store, dataset, device, &head).ok()?;
            if !clean(dataset) || crate::repository::reference(dataset, device) != reference {
                return None;
            }
            for (mut catalog, index, _) in directory.select(self.snapshot) {
                if project.is_some_and(|p| p != catalog.sync_id) {
                    continue;
                }
                let (selected_index, snapshot, _) = representation(
                    &store,
                    (dataset, device),
                    &mut catalog,
                    index,
                    self.snapshot.is_none(),
                )?;
                if snapshot
                    .members()
                    .iter()
                    .any(|m| Uuid::parse_str(&m.thread).is_err())
                {
                    return None;
                }
                snapshot.publication?;
                selection.push(Selection {
                    catalog,
                    snapshot,
                    index: selected_index,
                });
            }
        }
        if remote.is_some_and(|g| !g.still_current()) {
            return None;
        }
        Some(selection)
    }
}
