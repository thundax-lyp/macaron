//! Reuse parsed data only during one project apply. Neither membership nor
//! read permission is granted by a cache hit. Always read the current bytes.
use super::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub(super) struct Batch {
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
        self.snapshot.members.get(*self.index.get(id)?)
    }
}

impl Batch {
    pub(super) fn new(_root: &Path) -> Self {
        Self {
            manifests: RefCell::default(),
        }
    }
    pub(super) fn scan(&self, root: &Path) -> Option<RepositoryScan> {
        RepositoryScan::new(root).ok()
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
            .members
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
