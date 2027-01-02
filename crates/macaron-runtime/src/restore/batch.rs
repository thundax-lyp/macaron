//! Reuse parsed data only during one project apply. Neither membership nor
//! read permission is granted by a cache hit. Always read the current bytes.
use super::*;
use macaron_core::storage::local::Platform;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub(super) struct Batch {
    #[cfg(target_os = "macos")]
    guard: Option<Box<dyn macaron_core::storage::local::Watch>>,
    manifests: RefCell<Vec<Rc<Manifest>>>,
}

pub(super) struct Manifest {
    version: VersionRef,
    raw: Vec<u8>,
    pub snapshot: Snapshot,
    index: HashMap<String, usize>,
}

impl Manifest {
    pub(super) fn member(&self, id: &str) -> Option<&Member> {
        self.snapshot.members().get(*self.index.get(id)?)
    }
}

impl Batch {
    pub(super) fn new(platform: Platform, root: &Path) -> Self {
        #[cfg(not(target_os = "macos"))]
        let _ = (platform, root);
        Self {
            #[cfg(target_os = "macos")]
            guard: (platform.files.watch)(root),
            manifests: RefCell::default(),
        }
    }

    pub(super) fn scan(&self, platform: Platform, root: &Path) -> Option<RepositoryScan> {
        #[cfg(target_os = "macos")]
        if let Some(scan) = self.guard.as_ref().and_then(|guard| guard.current(root)) {
            return Some(scan);
        }
        (platform.files.scan)(root).ok()
    }

    pub(super) fn manifest(
        &self,
        store: &Local,
        scope: &Scope,
        version: &VersionRef,
    ) -> Option<Rc<Manifest>> {
        let raw = store.get(&version.manifest.key()).ok()?;
        if let Some(hit) = self.manifests.borrow().iter().find(|item| {
            let s = &item.snapshot;
            item.version == *version
                && s.dataset == scope.dataset
                && s.origin.id() == scope.device
                && s.sync_id == scope.sync_id
                && s.native_project == scope.native_project
                && item.raw == raw
        }) {
            return Some(Rc::clone(hit));
        }
        let snapshot = parse_snapshot(&raw, scope, version).ok()?;
        let index = snapshot
            .members()
            .iter()
            .enumerate()
            .map(|(i, m)| (m.thread.clone(), i))
            .collect();
        let item = Rc::new(Manifest {
            version: version.clone(),
            raw,
            snapshot,
            index,
        });
        // Keep only the selected version and one successor. Long histories
        // and unusually large manifests can always use the normal parser.
        let mut cache = self.manifests.borrow_mut();
        if cache.len() < 2 && item.raw.len() <= 8 * 1024 * 1024 {
            cache.push(Rc::clone(&item));
        }
        Some(item)
    }
}
