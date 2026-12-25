//! Read-only, single-project Local view. Neither a snapshot ID nor a cursor
//! confers authority. Keep the trusted binding locked through response delivery.
use super::{load, locate, metadata, source, versions, Scope, ThreadInfo};
use crate::{
    objects::{AssetRef, Record, VersionRef},
    reader::{self, Access, Reading},
    storage::ObjectStore,
};
use std::num::NonZeroUsize;

pub struct Published<'a> {
    store: &'a dyn ObjectStore,
    scope: Scope<'a>,
    images: &'a [&'a str],
    current: &'a dyn Fn() -> bool,
}

/// Bound to this view and the exact published manifest, never a cached grant.
pub struct Handle<'a> {
    view: &'a Published<'a>,
    thread: String,
    version: VersionRef,
}

pub struct History {
    pub info: ThreadInfo,
    pub reading: Reading,
}

pub struct Page<'a> {
    pub records: Vec<Record>,
    pub degraded: Vec<usize>,
    pub next: Option<Cursor<'a>>,
}

pub struct Cursor<'a> {
    handle: &'a Handle<'a>,
    offset: usize,
}

impl<'a> Published<'a> {
    /// Supply local policy independently of store contents. current must
    /// confirm this exact principal, target, device, project, thread and image
    /// selection, invalidating the view when its authorization epoch changes.
    pub fn new(
        store: &'a dyn ObjectStore,
        scope: Scope<'a>,
        images: &'a [&'a str],
        current: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            store,
            scope,
            images,
            current,
        }
    }

    fn check(&self, thread: &str) -> Result<(), Access> {
        if (self.current)() && self.scope.threads.contains(&thread) {
            Ok(())
        } else {
            Err(Access::Denied)
        }
    }

    fn catalog(&self, thread: &str) -> Result<Vec<VersionRef>, Access> {
        self.check(thread)?;
        versions(self.store, &self.scope).map_err(|_| Access::Denied)
    }

    /// Oldest first. Never expose project-wide counts or skipped members.
    /// Validate content before revealing even the existence of a version.
    pub fn list(&self, thread: &str) -> Result<Vec<String>, Access> {
        let mut ids = Vec::new();
        for version in self.catalog(thread)? {
            self.check(thread)?;
            let snapshot = load(self.store, &self.scope, &version).map_err(|_| Access::Denied)?;
            if snapshot.members.iter().any(|m| m.thread == thread) {
                let handle = Handle {
                    view: self,
                    thread: thread.into(),
                    version,
                };
                handle.read()?;
                ids.push(handle.version.snapshot);
            }
        }
        self.check(thread)?;
        Ok(ids)
    }

    /// Resolve and read in one operation for the CLI. The returned handle
    /// is only a locator for subsequent independent reads.
    pub fn open(&self, thread: &str, snapshot: &str) -> Result<(Handle<'_>, History), Access> {
        let version = self
            .catalog(thread)?
            .into_iter()
            .find(|v| v.snapshot == snapshot)
            .ok_or(Access::Denied)?;
        let handle = Handle {
            view: self,
            thread: thread.into(),
            version,
        };
        let history = handle.read()?;
        Ok((handle, history))
    }
}

impl Handle<'_> {
    pub fn read(&self) -> Result<History, Access> {
        let view = self.view;
        let thread = self.thread.as_str();
        view.check(thread)?;
        let (_, info) =
            metadata(view.store, &view.scope, &self.version, thread).map_err(|_| Access::Denied)?;
        let requested = source(thread, &self.version.snapshot);
        let reading = reader::read(view.store, &requested, |_| {
            view.check(thread)?;
            locate(view.store, &view.scope, &self.version, thread).map_err(|_| Access::Denied)
        })
        .map_err(|_| Access::Denied)?;
        if !reading.gaps.is_empty()
            || (!view.images.contains(&thread)
                && reading.records.iter().any(|r| !r.assets.is_empty()))
        {
            return Err(Access::Denied);
        }
        view.check(thread)?;
        Ok(History { info, reading })
    }

    /// Only by position in the pinned history, never by shared blob ID.
    pub fn attachment(&self, record: usize, slot: usize) -> Result<AssetRef, Access> {
        self.read()?
            .reading
            .records
            .into_iter()
            .nth(record)
            .and_then(|r| r.assets.into_iter().nth(slot))
            .ok_or(Access::Denied)
    }

    pub fn first(&self, size: NonZeroUsize) -> Result<Page<'_>, Access> {
        Cursor {
            handle: self,
            offset: 0,
        }
        .resume(size)
    }
}

impl<'a> Cursor<'a> {
    /// Revalidate the entire version, including dependencies outside this page.
    pub fn resume(self, size: NonZeroUsize) -> Result<Page<'a>, Access> {
        let reading = self.handle.read()?.reading;
        let end = self.offset.saturating_add(size.get());
        let next = (end < reading.records.len()).then_some(Self {
            offset: end,
            ..self
        });
        Ok(Page {
            records: reading
                .records
                .into_iter()
                .skip(self.offset)
                .take(size.get())
                .collect(),
            degraded: reading.degraded,
            next,
        })
    }
}
