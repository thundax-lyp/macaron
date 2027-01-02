//! Private local project settings. Supply a trusted dataset and a fresh list
//! of authorized native roots from the host. Never derive grants from snapshots.
//! No filesystem lookup, directory creation or native write is authorized here.
use crate::{
    identity::{Device, IdentityError},
    local::Local,
    objects::{decode, encode},
    preferences::Preferences,
    storage::{Error, ObjectStore},
};
use macaron_core::identity::valid;
use macaron_core::storage::local::{Platform, RecordError};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Unauthorized,
    Invalid,
    Occupied,
    Corrupt,
    Identity(IdentityError),
    Storage(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}
type Result<T> = std::result::Result<T, Failure>;

use macaron_core::project::ProjectBinding as Project;
pub use macaron_core::project::{Candidate, Root};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    ExplicitOnly,
    RecommendByName,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Choice<'a> {
    Bound(&'a Candidate),
    ExplicitRequired,
    Suggested(&'a Candidate),
    Ambiguous(Vec<&'a Candidate>),
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct State {
    scope: String,
    projects: BTreeMap<String, Project>,
}

impl State {
    fn validate(&self) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        for (id, project) in &self.projects {
            if !valid(id) || !project.valid() || project.native().is_some_and(|n| !seen.insert(n)) {
                return Err(Failure::Corrupt);
            }
        }
        Ok(())
    }
}

/// One configuration snapshot. Reopen after conflicts or uncertain writes.
/// Grants are supplied by the trusted caller for this operation only.
pub struct Settings<'a> {
    store: Local,
    version: Option<u64>,
    state: State,
    grants: &'a [Candidate],
}

impl<'a> Settings<'a> {
    pub fn open(
        platform: Platform,
        directory: &Path,
        dataset: &str,
        grants: &'a [Candidate],
    ) -> Result<Self> {
        let store = platform.open(directory)?;
        let device = Device::open(platform.open(directory)?).map_err(Failure::Identity)?;
        let scope = format!(
            "projects:{}",
            device
                .namespace(dataset)
                .map_err(Failure::Identity)?
                .state()
        );
        let (version, state) = match store.read_record(&scope) {
            Err(RecordError::Storage(Error::Missing)) => (
                None,
                State {
                    scope,
                    projects: BTreeMap::new(),
                },
            ),
            Err(RecordError::Corrupt) => return Err(Failure::Corrupt),
            Err(RecordError::Storage(e)) => return Err(e.into()),
            Ok((r, bytes)) => {
                let state: State = decode(&bytes).map_err(|_| Failure::Corrupt)?;
                if state.scope != scope {
                    return Err(Failure::Corrupt);
                }
                state.validate()?;
                (Some(r.version), state)
            }
        };
        Ok(Self {
            store,
            version,
            state,
            grants,
        })
    }

    fn update(&mut self, id: &str, project: Project) -> Result<()> {
        if !valid(id) {
            return Err(Failure::Invalid);
        }
        let mut next = self.state.clone();
        next.projects.insert(id.into(), project);
        if next == self.state {
            return match self.store.read_ref(&next.scope) {
                Ok(r) if Some(r.version) == self.version => Ok(()),
                Ok(_) => Err(Error::Conflict.into()),
                Err(e) => Err(e.into()),
            };
        }
        next.validate()?;
        let bytes = encode(&next).map_err(|_| Failure::Invalid)?;
        self.version = Some(
            self.store
                .commit_record(&next.scope, self.version, &bytes)?,
        );
        self.state = next;
        Ok(())
    }

    pub fn preferences(&self, id: &str) -> Result<Preferences> {
        if !valid(id) {
            return Err(Failure::Invalid);
        }
        Ok(self.project(id).map(|p| p.preferences).unwrap_or_default())
    }

    /// Omitted fields keep the last saved value.
    pub fn configure(
        &mut self,
        id: &str,
        pins: Option<bool>,
        groups: Option<bool>,
    ) -> Result<Preferences> {
        if pins.is_none() && groups.is_none() {
            return self.preferences(id);
        }
        let mut project = self.project(id).cloned().unwrap_or_default();
        let saved = project.preferences;
        let result = Preferences {
            pins: pins.unwrap_or(saved.pins),
            groups: groups.unwrap_or(saved.groups),
        };
        project.preferences = result;
        self.update(id, project)?;
        Ok(result)
    }

    pub(crate) fn bound(&self) -> impl Iterator<Item = (&str, &str, &Project)> {
        self.state
            .projects
            .iter()
            .filter_map(|(id, p)| Some((id.as_str(), p.native()?, p)))
    }
    pub(crate) fn occupied(&self, id: &str, native: &str) -> bool {
        self.bound().any(|(other, n, _)| other != id && n == native)
    }
    fn check(&self, root: Root<'_>) -> Result<()> {
        if !valid(root.sync_id) || root.source.is_nil() || !valid(root.path) {
            return Err(Failure::Invalid);
        }
        if self.grants.is_empty() {
            return Err(Failure::Unauthorized);
        }
        if self.grants.iter().any(|c| !c.valid()) {
            return Err(Failure::Invalid);
        }
        Ok(())
    }

    pub fn resolve(&self, root: Root<'_>, name: &str, policy: Policy) -> Result<Choice<'a>> {
        self.check(root)?;
        let current = self.project(root.sync_id);
        if let Some((project, target)) =
            current.and_then(|p| Some((p, p.target(root.source, root.path)?)))
        {
            return self
                .grants
                .iter()
                .find(|c| Some(c.native_id.as_str()) == project.native() && c.target == *target)
                .map(Choice::Bound)
                .ok_or(Failure::Unauthorized);
        }
        if policy == Policy::ExplicitOnly || !valid(name) {
            return Ok(Choice::ExplicitRequired);
        }
        let native = current.and_then(Project::native);
        let matches: Vec<_> = self
            .grants
            .iter()
            .filter(|c| {
                c.name == name
                    && native.is_none_or(|n| n == c.native_id)
                    && !self.occupied(root.sync_id, &c.native_id)
            })
            .collect();
        Ok(match matches.as_slice() {
            [] => Choice::ExplicitRequired,
            [one] => Choice::Suggested(one),
            _ => Choice::Ambiguous(matches),
        })
    }

    /// Only call with the user's explicit choice. None cancels without writing.
    pub fn confirm(&mut self, root: Root<'_>, selected: Option<&Candidate>) -> Result<()> {
        let Some(c) = selected else {
            return Ok(());
        };
        self.check(root)?;
        if !self.grants.contains(c) {
            return Err(Failure::Unauthorized);
        }
        if self.occupied(root.sync_id, &c.native_id) {
            return Err(Failure::Occupied);
        }
        let project = self.project(root.sync_id).cloned().unwrap_or_default();
        let project = project
            .bind(root.source, root.path, c)
            .ok_or(Failure::Invalid)?;
        self.update(root.sync_id, project)
    }

    pub(crate) fn project(&self, id: &str) -> Option<&Project> {
        self.state.projects.get(id)
    }
    pub(crate) fn local_roots(
        &mut self,
        sync: &str,
        device: Uuid,
        aliases: BTreeMap<String, String>,
    ) -> Result<()> {
        let p = self
            .project(sync)
            .cloned()
            .unwrap_or_default()
            .local(device, self.grants, aliases)
            .ok_or(Failure::Invalid)?;
        self.update(sync, p)
    }
    pub(crate) fn unique(
        &self,
        mut accepts: impl FnMut(&str, &Project) -> bool,
    ) -> Option<serde_json::Value> {
        let mut matches = self.bound().filter(|(id, _, p)| accepts(id, p));
        let one = matches.next()?;
        matches.next().is_none().then(|| row(one))
    }
    pub(crate) fn bindings(&self) -> Vec<serde_json::Value> {
        self.bound().map(row).collect()
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn revision(&self) -> Option<u64> {
        self.version
    }
}

fn row((id, native, p): (&str, &str, &Project)) -> serde_json::Value {
    let paths: Vec<_> = p.paths().collect();
    serde_json::json!({"syncId":id,"nativeProject":native,"roots":paths})
}
