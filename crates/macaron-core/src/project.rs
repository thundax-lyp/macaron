//! Device-scoped source paths map into a single native project.
use crate::{identity::valid, preferences::Preferences};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};
use uuid::Uuid;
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

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProjectBinding {
    pub preferences: Preferences,
    native: Option<String>,
    roots: BTreeMap<Uuid, BTreeMap<String, PathBuf>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    aliases: BTreeMap<String, String>,
}

fn absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.to_str().is_some_and(valid)
        && !path.components().any(|c| c == Component::ParentDir)
}

impl Candidate {
    pub fn valid(&self) -> bool {
        valid(&self.native_id) && absolute(&self.target)
    }
}
impl ProjectBinding {
    pub fn valid(&self) -> bool {
        self.native.is_none() == self.roots.is_empty()
            && self.native().is_none_or(valid)
            && self
                .aliases
                .iter()
                .all(|(from, to)| valid(from) && self.paths().any(|p| p == Path::new(to)))
            && self.roots.iter().all(|(id, roots)| {
                !id.is_nil()
                    && !roots.is_empty()
                    && roots.iter().all(|(p, t)| valid(p) && absolute(t))
            })
    }
    pub fn native(&self) -> Option<&str> {
        self.native.as_deref()
    }
    pub fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.roots.values().flat_map(|r| r.values())
    }
    pub fn aliases(&self) -> &BTreeMap<String, String> {
        &self.aliases
    }
    pub fn target(&self, source: Uuid, path: &str) -> Option<&PathBuf> {
        self.roots.get(&source)?.get(path)
    }
    pub fn bind(mut self, source: Uuid, path: &str, c: &Candidate) -> Option<Self> {
        if source.is_nil() || !valid(path) || !c.valid() {
            return None;
        }
        if self.native() != Some(&c.native_id) {
            self.roots.clear();
            self.aliases.clear();
            self.native = Some(c.native_id.clone());
        }
        let roots = self.roots.entry(source).or_default();
        let old = roots.insert(path.into(), c.target.clone());
        (old.is_none() || self.aliases.is_empty() || self.valid()).then_some(self)
    }
    pub fn local(
        mut self,
        device: Uuid,
        grants: &[Candidate],
        aliases: BTreeMap<String, String>,
    ) -> Option<Self> {
        let first = grants.first()?;
        if self.native().is_some_and(|id| id != first.native_id) {
            return None;
        }
        self.aliases.clear();
        for c in grants {
            let path = c.target.to_str()?;
            if c.native_id != first.native_id
                || self
                    .target(device, path)
                    .is_some_and(|t| t != &c.target && !grants.iter().any(|g| &g.target == t))
            {
                return None;
            }
            self = self.bind(device, path, c)?;
        }
        self.aliases = aliases;
        self.valid().then_some(self)
    }
    pub fn matching(
        pairs: &BTreeMap<String, String>,
        own: bool,
    ) -> Option<impl Fn(&Self) -> bool + '_> {
        let targets: BTreeSet<_> = pairs.values().map(String::as_str).collect();
        if pairs.is_empty()
            || pairs.len() != targets.len()
            || own && pairs.iter().any(|(from, to)| from != to)
        {
            return None;
        }
        Some(move |project: &Self| {
            let Some(paths) = project
                .paths()
                .map(|p| p.to_str())
                .collect::<Option<BTreeSet<_>>>()
            else {
                return false;
            };
            let exact = paths == targets;
            if own {
                return exact;
            }
            pairs.iter().all(|(from, to)| {
                project.aliases.get(from).map_or(exact, |p| p == to) && paths.contains(to.as_str())
            })
        })
    }
}
