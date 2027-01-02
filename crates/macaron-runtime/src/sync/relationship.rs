//! Lock the selected source scope for a sync operation.
use super::sources::{resolve, Devices, Policy};
use crate::{
    capture::Project,
    repository::{load, Scope},
    snapshot::model::Catalog,
};
use crate::{local::Local, query::offline, snapshot::model::bytes};
use macaron_core::storage::local::Platform;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::{fs::File, path::Path};

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub home: &'a Path,
    pub source: &'a Path,
    pub project: Option<&'a str>,
    pub second: Option<&'a str>,
    pub recover_thread: Option<&'a str>,
    pub from: Option<&'a [&'a str]>,
    pub channel: &'a str,
    pub binding: Option<&'a offline::Binding>,
}
pub struct Locked<'a> {
    pub(super) request: Request<'a>,
    pub(super) platform: Platform,
    pub(super) policy: Policy,
    pub(super) selected: Devices,
    pub(super) store: Local,
    pub(super) guards: [File; 3],
    pub(super) scopes: offline::Scopes,
}
impl<'a> Request<'a> {
    pub fn open(self, platform: Platform) -> Option<Locked<'a>> {
        if let Some(other) = self.second {
            if self.project? == other
                || self.binding.is_some()
                || self.channel != "cli"
                || self.recover_thread.is_some()
            {
                return None;
            }
        } else if self.recover_thread.is_some() && self.project.is_none() {
            return None;
        }
        let dir = self.home.join(".macaron");
        let home = (platform.files.lock)(self.home).ok()?;
        let config = (platform.files.lock)(&dir).ok()?;
        let (policy, scopes) = Policy::with_projects(platform, &dir)?;
        let root = policy.checked_sync_root(platform, &dir, self.source)?;
        let repo = (platform.files.lock)(root).ok()?;
        let store = platform.repository(root, &dir)?;
        let selected = resolve(&policy, &store, self.from, false)?;
        Some(Locked {
            request: self,
            platform,
            policy,
            selected,
            store,
            guards: [repo, config, home],
            scopes,
        })
    }
}
impl Locked<'_> {
    pub fn selected(&self) -> &Devices {
        &self.selected
    }
    pub fn project(&self) -> Option<&str> {
        self.request
            .project
            .or_else(|| self.scopes.single_project())
    }
    pub(super) fn binding(&self, id: &str) -> Option<Value> {
        let value = self.scopes.get(id)?;
        self.request
            .binding
            .is_none_or(|pin| pin.matches(&value))
            .then_some(value)
    }
    // Foreign IDs refer only to an existing restore mapping, never a local write.
    pub fn verify_only(&self) -> bool {
        self.selected.len() == 1
            && self.request.second.is_some()
            && self
                .request
                .project
                .into_iter()
                .chain(self.request.second)
                .any(|id| !self.scopes.projects.contains_key(id))
    }
}
pub(super) fn digest(value: &impl Serialize) -> Option<String> {
    Some(format!("{:x}", Sha256::digest(bytes(value).ok()?)))
}
pub(super) fn missing(
    store: &Local,
    policy: &Policy,
    c: &Catalog,
    data: &Project,
) -> Option<BTreeSet<String>> {
    let snap = load(
        store,
        &Scope::project(c, policy.dataset(), policy.device()),
        c.versions.last()?,
    )
    .ok()?;
    let ids = data
        .threads
        .iter()
        .map(|h| h.metadata["id"].as_str())
        .collect::<Option<BTreeSet<_>>>()?;
    snap.missing(|id| ids.contains(id))
}
