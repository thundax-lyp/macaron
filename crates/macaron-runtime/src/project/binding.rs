//! Private local project settings. Supply a trusted dataset and a fresh list
//! of authorized native roots from the host. Never derive grants from snapshots.
//! No filesystem lookup, directory creation or native write is authorized here.
use crate::{
    identity::{Device, IdentityError},
    local::Local,
    objects::{decode, encode, ObjectRef},
    preferences::Preferences,
    storage::{Error, ObjectStore},
};
use macaron_core::storage::local::Platform;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};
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

/// The source UUID scopes opaque source paths, never the project identity.
#[derive(Clone, Copy)]
pub struct Root<'a> {
    pub sync_id: &'a str,
    pub source: Uuid,
    pub path: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub native_id: String,
    pub name: String,
    pub target: PathBuf,
}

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

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Project {
    preferences: Preferences,
    native: Option<String>,
    roots: BTreeMap<Uuid, BTreeMap<String, PathBuf>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    aliases: BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct State {
    scope: String,
    projects: BTreeMap<String, Project>,
}

fn valid(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains(char::is_control)
}

fn absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.to_str().is_some_and(valid)
        && !path.components().any(|c| c == Component::ParentDir)
}

impl State {
    fn validate(&self) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        for (id, project) in &self.projects {
            if !valid(id)
                || project.native.is_none() != project.roots.is_empty()
                || project
                    .native
                    .as_ref()
                    .is_some_and(|n| !valid(n) || !seen.insert(n))
                || project.aliases.iter().any(|(from, to)| {
                    !valid(from)
                        || !project
                            .roots
                            .values()
                            .any(|roots| roots.values().any(|v| v == Path::new(to)))
                })
                || project.roots.iter().any(|(source, roots)| {
                    source.is_nil()
                        || roots.is_empty()
                        || roots.iter().any(|(p, t)| !valid(p) || !absolute(t))
                })
            {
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
        let (version, state) = match store.read_ref(&scope) {
            Err(Error::Missing) => (
                None,
                State {
                    scope,
                    projects: BTreeMap::new(),
                },
            ),
            Err(e) => return Err(e.into()),
            Ok(r) => {
                let bytes = store.get(&r.object)?;
                let state: State = decode(&bytes).map_err(|_| Failure::Corrupt)?;
                if state.scope != scope || ObjectRef::seal(&bytes).key() != r.object {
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
        let key = ObjectRef::seal(&bytes).key();
        self.store.put(&key, &bytes)?;
        self.store
            .compare_exchange(&next.scope, self.version, &key)?;
        self.version = Some(self.version.unwrap_or_default() + 1);
        self.state = next;
        Ok(())
    }

    pub fn preferences(&self, id: &str) -> Result<Preferences> {
        if !valid(id) {
            return Err(Failure::Invalid);
        }
        Ok(self
            .state
            .projects
            .get(id)
            .map(|p| p.preferences)
            .unwrap_or_default())
    }

    /// Omitted fields keep the last saved value.
    pub fn configure(
        &mut self,
        id: &str,
        pins: Option<bool>,
        groups: Option<bool>,
    ) -> Result<Preferences> {
        let mut project = self.state.projects.get(id).cloned().unwrap_or_default();
        let prefs = &mut project.preferences;
        if let Some(value) = pins {
            prefs.pins = value;
        }
        if let Some(value) = groups {
            prefs.groups = value;
        }
        let result = *prefs;
        if pins.is_some() || groups.is_some() {
            self.update(id, project)?;
        } else {
            return self.preferences(id);
        }
        Ok(result)
    }

    fn eligible(&self, id: &str, candidate: &Candidate) -> bool {
        self.state.projects.iter().all(|(other, project)| {
            let native = project.native.as_ref();
            native.is_none() || (other == id) == (native == Some(&candidate.native_id))
        })
    }

    fn check(&self, root: Root<'_>) -> Result<()> {
        if !valid(root.sync_id) || root.source.is_nil() || !valid(root.path) {
            return Err(Failure::Invalid);
        }
        if self.grants.is_empty() {
            return Err(Failure::Unauthorized);
        }
        if self
            .grants
            .iter()
            .any(|c| !valid(&c.native_id) || !absolute(&c.target))
        {
            return Err(Failure::Invalid);
        }
        Ok(())
    }

    pub fn resolve(&self, root: Root<'_>, name: &str, policy: Policy) -> Result<Choice<'a>> {
        self.check(root)?;
        if let Some((project, target)) = self
            .state
            .projects
            .get(root.sync_id)
            .and_then(|p| Some((p, p.roots.get(&root.source)?.get(root.path)?)))
        {
            return self
                .grants
                .iter()
                .find(|c| Some(&c.native_id) == project.native.as_ref() && c.target == *target)
                .map(Choice::Bound)
                .ok_or(Failure::Unauthorized);
        }
        if policy == Policy::ExplicitOnly || !valid(name) {
            return Ok(Choice::ExplicitRequired);
        }
        let matches: Vec<_> = self
            .grants
            .iter()
            .filter(|c| c.name == name && self.eligible(root.sync_id, c))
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
        if self
            .state
            .projects
            .iter()
            .any(|(other, p)| other != root.sync_id && p.native.as_ref() == Some(&c.native_id))
        {
            return Err(Failure::Occupied);
        }
        let mut project = self
            .state
            .projects
            .get(root.sync_id)
            .cloned()
            .unwrap_or_default();
        if project.native.as_ref() != Some(&c.native_id) {
            project.roots.clear();
            project.aliases.clear();
        }
        project.native = Some(c.native_id.clone());
        project
            .roots
            .entry(root.source)
            .or_default()
            .insert(root.path.into(), c.target.clone());
        self.update(root.sync_id, project)
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Settings<'_> {
    pub(crate) fn local_roots(
        &mut self,
        sync: &str,
        device: Uuid,
        aliases: BTreeMap<String, String>,
    ) -> Result<()> {
        let first = self.grants.first().ok_or(Failure::Invalid)?;
        let mut p = self.state.projects.get(sync).cloned().unwrap_or_default();
        p.native = Some(first.native_id.clone());
        for c in self.grants {
            let path = c.target.to_str().ok_or(Failure::Invalid)?;
            self.check(Root {
                sync_id: sync,
                source: device,
                path,
            })?;
            if c.native_id != first.native_id {
                return Err(Failure::Invalid);
            }
            p.roots
                .entry(device)
                .or_default()
                .insert(path.into(), c.target.clone());
        }
        p.aliases = aliases;
        self.update(sync, p)
    }
    pub(crate) fn aliases(&self, sync: &str) -> BTreeMap<String, String> {
        self.state
            .projects
            .get(sync)
            .map(|p| p.aliases.clone())
            .unwrap_or_default()
    }
    pub(crate) fn bindings(&self) -> Vec<serde_json::Value> {
        self.state
            .projects
            .iter()
            .filter_map(|(id, p)| {
                let native = p.native.as_ref()?;
                let paths: Vec<_> = p.roots.values().flat_map(|roots| roots.values()).collect();
                Some(serde_json::json!({"syncId":id,"nativeProject":native,"roots":paths}))
            })
            .collect()
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn revision(&self) -> Option<u64> {
        self.version
    }
}
