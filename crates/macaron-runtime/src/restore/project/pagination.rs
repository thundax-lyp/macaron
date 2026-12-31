use super::*;
// Leave room for the JSON-RPC envelope, the longest u64 id and LF.
pub(super) fn preview_page(
    mut report: Value,
    query: Value,
    limit: u8,
    cursor: Option<&str>,
) -> Option<Value> {
    const MAX_RESULT: usize = 65536 - 80;
    if !(1..=100).contains(&limit) {
        return None;
    }
    let pin = digest(json!([query, limit, report]));
    let encode = |offset: usize| format!("{offset}.{}", digest(json!([pin, offset])));
    let start = match cursor {
        None => 0,
        Some(token) => {
            let offset: usize = token.split_once('.')?.0.parse().ok()?;
            if offset == 0 || token != encode(offset) {
                return None;
            }
            offset
        }
    };
    let rows = report.as_object_mut()?.remove("results");
    let items = match &rows {
        Some(v) => v.as_array()?.as_slice(),
        None => &[],
    };
    if start != 0 && start >= items.len() {
        return None;
    }
    let mut end = items.len().min(start.checked_add(limit.into())?);
    loop {
        if rows.is_some() {
            report["results"] = json!(&items[start..end]);
        }
        report["data"]["nextCursor"] = json!((end < items.len()).then(|| encode(end)));
        if serde_json::to_vec(&report).ok()?.len() <= MAX_RESULT {
            return Some(report);
        }
        if end <= start + 1 {
            return None;
        }
        end = start + (end - start) / 2;
    }
}

impl ProjectRestore<'_> {
    /// Only the device and mask representation covered by the current RPC
    /// grant may be inspected. Pin the resolved version before host inventory.
    pub fn rpc_preview<T: Native>(
        &self,

        binding: &offline::Binding,
        limit: u8,
        cursor: Option<&str>,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let platform = self.platform;
        let sync = self.project?;
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        if !self.from_default
            || self.root != configured_root(platform, self.home)?
            || (platform.files.overlap)(self.host, self.root)
            || (platform.files.overlap)(&dir, self.root)
            || self.snapshot.is_some() && self.device.is_some()
            || self.source_scope.is_some()
        {
            return None;
        }
        binding.read(platform, &dir, sync, |_, c, device, epoch| {
            let device = device.to_string();
            if c["syncId"] != sync || self.device.is_some_and(|id| id != device) {
                return None;
            }
            let scope = offline::scope(platform, &dir, sync)?;
            let row = &scope["project"];
            let roots = row["roots"].as_array()?;
            if self
                .map
                .iter()
                .any(|(id, _, to)| *id != sync || !roots.iter().any(|r| r == to))
            {
                return None;
            }
            let request = ProjectRestore {
                connection: self.connection.clone(),
                device: Some(&device),
                ..*self
            };
            let selected = request.select(platform, &scope["setup"])?;
            let snapshot = &selected.snapshot;
            let version = &selected.catalog.versions[selected.index];
            if snapshot.publication != Some(Publication::Mask)
                || snapshot.native_project != row["nativeProject"].as_str()?
                || self.snapshot.is_some_and(|id| id != version.snapshot)
            {
                return None;
            }
            let sources = snapshot.project.roots.as_ref()?;
            let mut seen = HashSet::new();
            for (_, from, _) in self.map {
                let source = (*from)?;
                if !sources.iter().any(|root| root == source) || !seen.insert(source) {
                    return None;
                }
            }
            let pinned = ProjectRestore {
                connection: self.connection.clone(),
                snapshot: Some(&version.snapshot),
                ..request
            };
            let mut report = pinned.locked(&[], true, false, connect)?;
            let data = &report["data"];
            if data["snapshotId"] != version.snapshot
                || data["sourceDevice"] != device
                || data
                    .get("targetProject")
                    .is_some_and(|id| *id != row["nativeProject"])
                || data.get("targetRoots").is_some_and(|r| *r != row["roots"])
            {
                return None;
            }
            // Never expose history, prior mappings or execution payloads on this method.
            report["data"].as_object_mut()?.remove("previousMappings");
            if let Some(items) = report.get_mut("results") {
                for item in items.as_array_mut()? {
                    item.as_object_mut()?
                        .retain(|k, _| matches!(k.as_str(), "threadId" | "decision" | "prepared"));
                }
            }
            let query = json!([epoch, sync, self.device, self.snapshot, self.map]);
            preview_page(report, query, limit, cursor)
        })
    }
}
