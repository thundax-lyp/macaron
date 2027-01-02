//! Authorization permits reading. Exclusion separately controls coordination.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
pub type Devices = BTreeSet<Uuid>;

#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Changes {
    pub authorize: Devices,
    pub revoke: Devices,
    pub exclude: Devices,
    pub include: Devices,
}
#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SourcePolicy<P> {
    name: String,
    authorized: Devices,
    epochs: BTreeMap<Uuid, Uuid>,
    excluded: Devices,
    pub pending: P,
    #[serde(skip)]
    own: Uuid,
}

impl<P> SourcePolicy<P> {
    pub fn open(own: Uuid, name: String, stored: Option<Self>) -> Option<Self>
    where
        P: Default,
    {
        let mut state = stored.unwrap_or_else(|| Self {
            name: name.clone(),
            ..Default::default()
        });
        if own.is_nil()
            || name.is_empty()
            || state.name != name
            || state
                .authorized
                .iter()
                .chain(&state.excluded)
                .chain(state.epochs.keys())
                .any(|id| id.is_nil() || *id == own)
            || state.epochs.values().any(Uuid::is_nil)
        {
            return None;
        }
        state.own = own;
        Some(state)
    }
    pub fn device(&self) -> Uuid {
        self.own
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn authorized(&self) -> &Devices {
        &self.authorized
    }
    pub fn excluded(&self) -> &Devices {
        &self.excluded
    }
    pub fn generation(&self, id: Uuid) -> Uuid {
        self.epochs.get(&id).copied().unwrap_or_default()
    }
    pub fn allows(&self, id: Uuid) -> bool {
        !self.own.is_nil() && (id == self.own || self.authorized.contains(&id))
    }
    /// An excluded peer may still be read. A generation alone is not a grant.
    pub fn peer_grant(&self, id: Uuid) -> Option<Uuid> {
        (id != self.own && self.allows(id)).then(|| self.generation(id))
    }
    pub fn participants(&self, include_local: bool) -> Devices {
        self.authorized
            .iter()
            .copied()
            .chain(include_local.then_some(self.own))
            .filter(|&id| self.participates(id))
            .collect()
    }
    pub fn participates(&self, id: Uuid) -> bool {
        self.allows(id) && !self.excluded.contains(&id)
    }
    pub fn devices(&self, known: &Devices) -> Devices {
        known
            .iter()
            .chain(&self.authorized)
            .chain(&self.excluded)
            .copied()
            .collect()
    }
    pub fn local_revocation(&self, c: &Changes) -> bool {
        !c.revoke.is_empty()
            && c.revoke.is_subset(&self.authorized)
            && c.authorize.is_empty()
            && c.exclude.is_empty()
            && c.include.is_empty()
    }
    pub fn apply(
        &mut self,
        c: &Changes,
        known: &Devices,
        mut epoch: impl FnMut() -> Uuid,
    ) -> Option<()> {
        if self.own.is_nil()
            || known.contains(&self.own)
            || known.contains(&Uuid::nil())
            || !c.authorize.is_disjoint(&c.revoke)
            || !c.include.is_disjoint(&c.exclude)
            || !c.authorize.is_subset(known)
        {
            return None;
        }
        let devices = self.devices(known);
        if ![&c.revoke, &c.include, &c.exclude]
            .iter()
            .all(|ids| ids.is_subset(&devices))
        {
            return None;
        }
        // Validate all rotations before changing any grant.
        let rotations = c
            .revoke
            .intersection(&self.authorized)
            .chain(
                c.authorize
                    .difference(&self.authorized)
                    .filter(|id| self.epochs.contains_key(id)),
            )
            .map(|&id| {
                let next = epoch();
                (!next.is_nil() && next != self.generation(id)).then_some((id, next))
            })
            .collect::<Option<Vec<_>>>()?;
        self.epochs.extend(rotations);
        self.authorized.extend(&c.authorize);
        self.authorized.retain(|id| !c.revoke.contains(id));
        self.excluded.extend(&c.exclude);
        self.excluded.retain(|id| !c.include.contains(id));
        Some(())
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    name: String,
    peers: BTreeMap<Uuid, (Uuid, String)>,
    #[serde(skip)]
    version: Option<u64>,
    #[serde(skip)]
    missing: BTreeMap<Uuid, Uuid>,
}
impl<P> SourcePolicy<P> {
    pub fn relation(
        &self,
        name: String,
        stored: Option<(u64, Relation)>,
        selected: &Devices,
    ) -> Option<Relation> {
        let (version, stored) = stored.unzip();
        let mut r = stored.unwrap_or_else(|| Relation {
            name: name.clone(),
            ..Default::default()
        });
        if r.name != name
            || name.is_empty()
            || self.own.is_nil()
            || version == Some(0)
            || selected
                .iter()
                .any(|&id| id == self.own || !self.participates(id))
            || r.peers
                .iter()
                .any(|(id, (_, p))| id.is_nil() || p.trim().is_empty())
        {
            return None;
        }
        r.version = version;
        r.peers
            .retain(|id, (saved, _)| self.peer_grant(*id) == Some(*saved));
        r.missing = selected
            .iter()
            .filter(|id| !r.peers.contains_key(id))
            .map(|&id| (id, self.generation(id)))
            .collect();
        Some(r)
    }
}
impl Relation {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn version(&self) -> Option<u64> {
        self.version
    }
    pub fn missing(&self) -> impl Iterator<Item = &Uuid> {
        self.missing.keys()
    }
    pub fn needs_review(&self, absent: &[String], source_review: bool) -> bool {
        (self.version.is_none() && !absent.is_empty()) || source_review
    }
    pub fn ready(&self) -> bool {
        self.version.is_some() && self.missing.is_empty()
    }
    /// An uninitialized preview can compare matching IDs. A saved choice
    /// always wins, even if the source later adds a same-ID project.
    pub fn preview_project<'a>(&'a self, id: Uuid, local: &'a str) -> &'a str {
        self.project(id).unwrap_or(local)
    }
    /// Historical projections may discover a different owner only before binding.
    pub fn allows_projection(&self, id: Uuid, owner: &str) -> bool {
        self.project(id).is_none_or(|selected| selected == owner)
    }
    pub fn project(&self, id: Uuid) -> Option<&str> {
        Some(&self.peers.get(&id)?.1)
    }
    // A plan never becomes ready until the persisted version is opened again.
    pub fn bind(mut self, choices: &Choices) -> Option<Self> {
        if self.name.is_empty() || self.ready() {
            return None;
        }
        for (&id, &epoch) in &self.missing {
            self.peers
                .insert(id, (epoch, choices.selected(id)?.to_owned()));
        }
        Some(self)
    }
    pub fn common_project(&self, devices: &BTreeSet<Uuid>) -> Option<&str> {
        let project = self.project(*devices.first()?)?;
        devices
            .iter()
            .all(|id| self.project(*id) == Some(project))
            .then_some(project)
    }
}

#[derive(Default)]
pub struct Choices(BTreeMap<Uuid, Vec<String>>);

impl Choices {
    /// A sole empty project is safe to select automatically. A missing
    /// catalog is not evidence of an empty project.
    pub fn offer(&mut self, id: Uuid, projects: Vec<(String, usize)>) -> Option<bool> {
        let review = projects.len() > 1 || projects.iter().any(|(_, count)| *count != 0);
        let ids: Vec<_> = projects.into_iter().map(|(id, _)| id).collect();
        if id.is_nil()
            || ids.is_empty()
            || ids.iter().any(|p| p.trim().is_empty())
            || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
        {
            return None;
        }
        (self.0.entry(id).or_insert_with(|| ids.clone()) == &ids).then_some(review)
    }
    fn selected(&self, id: Uuid) -> Option<&str> {
        let [only] = self.0.get(&id)?.as_slice() else {
            return None;
        };
        Some(only)
    }
    fn questions(&self) -> impl Iterator<Item = (&Uuid, &Vec<String>)> {
        self.0.iter().filter(|(_, p)| p.len() > 1)
    }
    pub fn requires_separate_init(&self) -> bool {
        self.questions().nth(1).is_some()
    }
    pub fn question(&self) -> Option<(&Uuid, &Vec<String>)> {
        self.questions().next()
    }
    pub fn choose(&mut self, device: Uuid, project: &str) -> Option<()> {
        if self.requires_separate_init() {
            return None;
        }
        let projects = self.0.get_mut(&device)?;
        if projects.len() < 2 || !projects.iter().any(|p| p == project) {
            return None;
        }
        projects.retain(|p| p == project);
        Some(())
    }
}
