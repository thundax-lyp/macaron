//! Shared scope and durable project correspondence. Only Init writes a relation.
use super::sources::{archived, observed, read_state, resolve, Branches, Devices, Policy};
use crate::{
    capture::Project,
    provider::Native,
    repository::{load, Scope},
    snapshot::model::Catalog,
};
use crate::{local::Local, query::offline, snapshot::model::bytes};
use macaron_core::storage::local::Platform;
pub(super) use macaron_core::sync::sources::{Choices, Relation};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::{fs::File, path::Path};

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub home: &'a Path,
    pub source: &'a Path,
    pub project: Option<&'a str>,
    pub second: Option<&'a str>,
    pub run_id: Option<&'a str>,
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
    /// Diagnose only a currently observable access failure. Never replay a sync.
    pub fn storage_denied(self, platform: Platform) -> Option<bool> {
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let setup = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let root = Path::new(setup["target"].as_str()?);
        if (platform.files.private)(root).is_err() {
            return Some(true);
        }
        // Contention alone cannot establish an access denial.
        let guard = (platform.files.try_directory_lock)(root, crate::local::LockMode::Shared)?;
        Some((platform.files.writable_local)(&guard, root).is_err())
    }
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
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    ProjectRequired,
    Unbound,
    Unavailable,
    InvalidState,
    Cancelled,
    Stale,
    InvalidChoice,
}
pub struct Pending<'a> {
    pub(super) locked: &'a Locked<'a>,
    pub(super) items: Vec<(Value, Relation)>,
}
impl Pending<'_> {
    pub fn ready(&self) -> bool {
        self.items.is_empty()
    }
}
impl Locked<'_> {
    pub fn save_preferences(&self, flags: (Option<bool>, Option<bool>)) -> Option<()> {
        let id = self.project()?;
        self.binding(id)?;
        super::sources::preferences(
            self.platform,
            &self.request.home.join(".macaron"),
            Some(id),
            flags.0,
            flags.1,
            false,
        )?;
        Some(())
    }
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
    pub fn pending(&self) -> Result<Pending<'_>, Problem> {
        let project = self.project().ok_or(Problem::ProjectRequired)?;
        let mut items = vec![];
        for id in [Some(project), self.request.second].into_iter().flatten() {
            if !self.scopes.projects.contains_key(id) {
                return Err(Problem::Unbound);
            }
            let b = self.binding(id).ok_or(Problem::Unavailable)?["project"].take();
            let relation = self.relation(&b).ok_or(Problem::InvalidState)?;
            if !relation.ready() {
                items.push((b, relation))
            }
        }
        Ok(Pending {
            locked: self,
            items,
        })
    }
    pub(super) fn relation(&self, b: &Value) -> Option<Relation> {
        read(
            self.platform,
            &self.request.home.join(".macaron"),
            self.request.source,
            &self.policy,
            b,
            &self.selected,
        )
    }
}

pub(super) fn digest(value: &impl Serialize) -> Option<String> {
    Some(format!("{:x}", Sha256::digest(bytes(value).ok()?)))
}
pub(super) fn read(
    platform: Platform,
    dir: &Path,
    source: &Path,
    policy: &Policy,
    binding: &Value,
    selected: &Devices,
) -> Option<Relation> {
    let scope = digest(&(
        policy.dataset(),
        policy.device(),
        binding,
        (platform.files.fingerprint)(source).ok()?,
    ))?;
    let name = format!("init:v1:{scope}");
    let stored = read_state(platform, dir, &name)?;
    policy.access().relation(name, stored, selected)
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

pub(super) fn inspect(
    relation: &Relation,
    store: &Local,
    policy: &Policy,
    branches: &Branches,
    (b, data): (&Value, &Project),
    client: &impl Native,
    options: &mut Choices,
) -> Option<Option<Value>> {
    let project = b["syncId"].as_str()?;
    let mut absent = vec![];
    let mut previous = None;
    if relation.version().is_none() {
        if let Some(c) = branches
            .get(&policy.device())
            .and_then(|d| d.project(project))
        {
            for id in missing(store, policy, c, data)? {
                let moved = client.moved_from(&id, b["nativeProject"].as_str()?).ok()?;
                if !macaron_core::sync::coordination::Ownership::confirmed_move(moved) {
                    absent.push(id);
                }
            }
            previous = c.versions.last();
        }
    }
    let mut peers = vec![];
    let mut review = false;
    for &id in relation.missing() {
        let d = branches.get(&id)?;
        let mut projects = Vec::new();
        for c in &d.projects {
            let (v, s) = archived(store, policy, id, c)?;
            projects.push((c.sync_id.clone(), s.members().len()));
            peers.push(
                json!({"device":id,"project":c.sync_id,"version":v,"members":s.members().len()}),
            );
        }
        review |= options.offer(id, projects)?;
    }
    if !relation.needs_review(&absent, review) {
        return Some(None);
    }
    Some(Some(
        json!({"project":project,"sources":peers,"missing":absent,"review":true,
            "stamp":digest(&(relation.name(),relation.version(),previous,observed(data)?))?}),
    ))
}
