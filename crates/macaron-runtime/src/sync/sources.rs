//! Local installation policy. Repository references are discovery hints only.
//! Callers hold the configuration directory lock through result delivery.
use macaron_core::storage::local::Platform;
pub mod candidates;
use crate::{
    backup::formal,
    capture::Project,
    objects::{decode, ObjectRef, VersionRef},
    project::ProjectInfo,
    query::offline,
    repository::*,
    restore,
    session::{thread_info, ThreadInfo},
    snapshot::model::*,
    storage::{Error as Storage, ObjectStore},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{binding::Settings, local::Local, provider::Native};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) mod first;
pub(crate) use first::Check;

type Devices = BTreeSet<Uuid>;

#[derive(Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Changes {
    pub authorize: Devices,
    pub revoke: Devices,
    pub exclude: Devices,
    pub include: Devices,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Ticket {
    id: Uuid,
    issued: u64,
    changes: Changes,
    scope: Value,
    channel: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct State {
    name: String,
    authorized: Devices,
    epochs: BTreeMap<Uuid, Uuid>,
    excluded: Devices,
    pending: Option<Ticket>,
}
#[derive(Clone, PartialEq, Eq)]
pub struct Policy {
    scope: Value,
    version: Option<u64>,
    state: State,
    own: Uuid,
}
impl Policy {
    /// dir is the private .macaron directory. Missing policy grants no peers.
    pub fn load(platform: Platform, dir: &Path) -> Option<Self> {
        Self::load_checked(
            platform,
            dir,
            offline::scope(platform, dir, directory::DEFAULT)?,
        )
    }
    pub(crate) fn load_checked(platform: Platform, dir: &Path, scope: Value) -> Option<Self> {
        let setup = &scope["setup"];
        if setup.get("git").is_some() || setup.get("s3").is_some() {
            return None;
        }
        let own = Uuid::parse_str(setup["device"].as_str()?).ok()?;
        let name = format!("sources:v1:{own}:{}", setup["dataset"].as_str()?);
        let store = platform.open(dir.join("identity")).ok()?;
        let (version, state) = match store.read_ref(&name) {
            Err(Storage::Missing) => (
                None,
                State {
                    name,
                    authorized: Devices::new(),
                    epochs: BTreeMap::new(),
                    excluded: Devices::new(),
                    pending: None,
                },
            ),
            Ok(r) => {
                let data = store.get(&r.object).ok()?;
                let s: State = decode(&data).ok()?;
                if s.name != name
                    || ObjectRef::seal(&data).key() != r.object
                    || bytes(&s).ok()? != data
                    || s.authorized
                        .union(&s.excluded)
                        .any(|i| i.is_nil() || *i == own)
                {
                    return None;
                }
                (Some(r.version), s)
            }
            _ => return None,
        };
        Some(Self {
            scope,
            version,
            state,
            own,
        })
    }
    pub(crate) fn reading_sources(&self) -> (&Devices, Option<u64>) {
        (&self.state.authorized, self.version)
    }
    pub(crate) fn generation(&self, id: Uuid) -> Uuid {
        self.state.epochs.get(&id).copied().unwrap_or_default()
    }
    pub fn allows(&self, id: Uuid) -> bool {
        id == self.own || self.state.authorized.contains(&id)
    }
    pub fn participates(&self, id: Uuid) -> bool {
        self.allows(id) && !self.state.excluded.contains(&id)
    }
    pub fn current(&self, platform: Platform, dir: &Path) -> bool {
        Self::load(platform, dir).as_ref() == Some(self)
    }
    pub fn dataset(&self) -> &str {
        self.scope["setup"]["dataset"]
            .as_str()
            .expect("checked dataset")
    }
    pub fn device(&self) -> Uuid {
        self.own
    }
    pub fn pin_default_preview(platform: Platform, dir: &Path, target: &Path) -> Option<Self> {
        let policy = Self::load(platform, dir)?;
        (policy.root()? == target).then_some(policy)
    }
    fn root(&self) -> Option<&Path> {
        Some(Path::new(self.scope["setup"]["target"].as_str()?))
    }
    fn save(&self, platform: Platform, dir: &Path, next: State) -> Option<Self> {
        let mut identity = platform.open(dir.join("identity")).ok()?;
        let raw = bytes(&next).ok()?;
        let key = ObjectRef::seal(&raw).key();
        if !self.current(platform, dir) {
            return None;
        }
        identity.put(&key, &raw).ok()?;
        identity
            .compare_exchange(&next.name, self.version, &key)
            .ok()?;
        let after = Self::load(platform, dir)?;
        (after.state == next
            && after.scope == self.scope
            && after.version == self.version.unwrap_or(0).checked_add(1))
        .then_some(after)
    }
    fn source_matches(
        &self,
        platform: Platform,
        dir: &Path,
        source: &Path,
        saved: [u8; 32],
    ) -> Option<bool> {
        let key = crate::setup::comparison_key(
            platform,
            dir,
            (platform.files.effective_uid)(),
            false,
            &self.scope["setup"],
        )?;
        let stamp = (platform.files.fingerprint)(source).ok()?;
        Some(saved == formal::source_tag(&key, self.dataset(), self.own, &stamp)?)
    }
    fn discovered(&self, store: &Local) -> Option<Devices> {
        let mut ids = Devices::new();
        for name in store.device_refs().ok()? {
            let id = Uuid::parse_str(name.strip_prefix("device:")?.split_once(':')?.0).ok()?;
            if id.is_nil() || name != reference(self.dataset(), id) {
                return None;
            }
            if id != self.own {
                ids.insert(id);
            }
        }
        Some(ids)
    }
    fn summary(&self, known: &Devices) -> Value {
        let mut ids = known.clone();
        ids.extend(&self.state.authorized);
        ids.extend(&self.state.excluded);
        let items: Vec<_> = ids
            .into_iter()
            .map(|id| {
                json!({
                    "id":id, "available":known.contains(&id),
                    "authorized":self.allows(id),"excluded":self.state.excluded.contains(&id)
                })
            })
            .collect();
        json!({"dataset":self.dataset(),"device":self.own,"items":items,"authorized":self.state.authorized,"excluded":self.state.excluded,"nextCursor":null})
    }
}
/// RPC selectors must use IDs, while CLI can also resolve a display name.
pub fn valid_device_id(value: &str) -> bool {
    Uuid::parse_str(value)
        .is_ok_and(|id| !id.is_nil() && id.to_string().eq_ignore_ascii_case(value))
}
fn now() -> Option<u64> {
    Some(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs())
}

/// Exclusive lock for changes, shared lock for listing and dry runs.
/// A native issuer pins the repository and a private confirmation channel.
pub fn manage(
    platform: Platform,
    dir: &Path,
    target: Option<(&Path, &str)>,
    changes: &Changes,
    dry: bool,
    answer: Option<(&str, &str)>,
) -> Option<Value> {
    let policy = Policy::load(platform, dir)?;
    if target.is_some_and(|(root, _)| Some(root) != policy.root()) {
        return None;
    }
    let channel = target.map_or("cli", |(_, c)| c);
    let store = platform.repository(policy.root()?, dir)?;
    let mut next = policy.state.clone();
    if let Some((id, choice)) = answer {
        let pending = next.pending.take()?;
        if dry
            || pending.channel != channel
            || id != pending.id.to_string()
            || pending.changes != *changes
            || pending.scope != policy.scope
        {
            return None;
        }
        if choice == "cancel" {
            policy.save(platform, dir, next)?;
            return Some(json!({"success":false,"data":{"cancelled":true,"saved":false}}));
        }
        if choice != "save" || now()?.checked_sub(pending.issued)? >= 300 {
            return None;
        }
    }
    let _guard =
        (platform.files.try_directory_lock)(policy.root()?, crate::local::LockMode::Shared)?;
    // A damaged device reference must not prevent withdrawal of an
    // existing local grant. Mixed changes still require complete discovery.
    let local_only = !changes.revoke.is_empty()
        && changes.revoke.is_subset(&policy.state.authorized)
        && changes.authorize.is_empty()
        && changes.exclude.is_empty()
        && changes.include.is_empty();
    let known = if local_only {
        Devices::new()
    } else {
        policy.discovered(&store)?
    };
    let summary = |p: &Policy| {
        let mut report = p.summary(&known);
        if local_only {
            report["localPolicyOnly"] = json!(true);
            for row in report["items"].as_array_mut()?.iter_mut() {
                row["available"] = Value::Null;
            }
        }
        Some(report)
    };
    let mut data = summary(&policy)?;
    // Reserve space before issuing or consuming a ticket. Each changed UUID
    // already has an item row. It can add at most one entry per dimension;
    // the question also echoes the normalized change set. Allow for both.
    if target.is_some()
        && data.to_string().len() + 2 * serde_json::to_vec(changes).ok()?.len() + 2048 > 65536 - 80
    {
        return None;
    }
    if changes == &Changes::default() {
        return (answer.is_none() && policy.current(platform, dir))
            .then(|| json!({"success":true,"data":data}));
    }
    if !changes.authorize.is_disjoint(&changes.revoke)
        || !changes.include.is_disjoint(&changes.exclude)
    {
        return None;
    }
    for id in changes
        .authorize
        .union(&changes.include)
        .chain(changes.revoke.union(&changes.exclude))
    {
        if !known.contains(id)
            && !policy.state.authorized.contains(id)
            && !policy.state.excluded.contains(id)
        {
            return None;
        }
    }
    // A stale grant can be revoked while the branch is unavailable.
    for &id in &changes.authorize {
        if !known.contains(&id) {
            return None;
        }
        // Do not open a previously unauthorized catalog for discovery.
        store.read_ref(&reference(policy.dataset(), id)).ok()?;
    }
    for id in changes.revoke.intersection(&policy.state.authorized) {
        next.epochs.insert(*id, Uuid::new_v4());
    }
    // A decision made while revoked cannot be carried into a new grant.
    for id in changes.authorize.difference(&policy.state.authorized) {
        if let Some(epoch) = next.epochs.get_mut(id) {
            *epoch = Uuid::new_v4();
        }
    }
    next.authorized.extend(&changes.authorize);
    next.authorized.retain(|id| !changes.revoke.contains(id));
    next.excluded.extend(&changes.exclude);
    next.excluded.retain(|id| !changes.include.contains(id));
    if answer.is_some() {
        let after = policy.save(platform, dir, next)?;
        let mut data = summary(&after)?;
        data["saved"] = json!(true);
        return Some(json!({"success":true,"data":data}));
    }
    data["changes"] = json!(changes);
    data["saved"] = json!(false);
    data["preview"] = json!(true);
    if dry {
        return policy
            .current(platform, dir)
            .then(|| json!({"success":true,"data":data}));
    }
    let id = Uuid::new_v4();
    let question = format!(
        "保存本机 {} 在数据集 {} 的来源变更 {}？授权允许读取，重新授权后须另行确认项目和单快照阅读范围。排除仅停止按设备协调。",
        policy.own,
        policy.dataset(),
        data["changes"]
    );
    let mut pending = policy.state.clone();
    pending.pending = Some(Ticket {
        id,
        issued: now()?,
        changes: changes.clone(),
        scope: policy.scope.clone(),
        channel: channel.into(),
    });
    policy.save(platform, dir, pending)?;
    Some(
        json!({"success":false,"data":data,"confirmations":[{"id":id,"subject":"sources","question":question,"options":[{"value":"save","label":"保存"},{"value":"cancel","label":"取消"}]}]}),
    )
}

type Branches = BTreeMap<Uuid, directory::Directory>;
fn branch(store: &Local, policy: &Policy, id: Uuid) -> Option<directory::Directory> {
    let head = store.read_ref(&reference(policy.dataset(), id)).ok()?;
    directory::preview(store, policy.dataset(), id, &head).ok()
}
fn resolve(policy: &Policy, store: &Local, from: Option<&[&str]>) -> Option<Devices> {
    resolve_devices(policy, store, from, false)
}
fn resolve_devices(
    policy: &Policy,
    store: &Local,
    from: Option<&[&str]>,
    own: bool,
) -> Option<Devices> {
    let mut eligible: Devices = policy
        .state
        .authorized
        .difference(&policy.state.excluded)
        .copied()
        .collect();
    if own {
        eligible.insert(policy.own);
    }
    let Some(list) = from else {
        return Some(eligible);
    };
    if list.is_empty() {
        return None;
    }
    let mut chosen = Devices::new();
    for selector in list {
        let id = if let Ok(id) = Uuid::parse_str(selector) {
            id
        } else {
            let mut matches = Devices::new();
            for &id in &eligible {
                if id == policy.own
                    && matches!(
                        store.read_ref(&reference(policy.dataset(), id)),
                        Err(Storage::Missing)
                    )
                {
                    continue;
                }
                let d = branch(store, policy, id)?;
                for c in d.projects {
                    let s = load(store, &c.scope(policy.dataset(), id), c.versions.last()?).ok()?;
                    if s.origin.name() == *selector {
                        matches.insert(id);
                    }
                }
            }
            if matches.len() != 1 {
                return None;
            }
            *matches.first()?
        };
        if !eligible.contains(&id) {
            return None;
        }
        chosen.insert(id);
    }
    Some(chosen)
}

mod observation;
use observation::*;
struct Plan<'a> {
    platform: Platform,
    store: &'a Local,
    policy: &'a Policy,
    branches: Branches,
    dependencies: Option<restore::dependencies::Index>,
    unknown_owner: bool,
    ownership_failed: bool,
    prior: BTreeMap<String, String>,
    moves: BTreeMap<String, String>,
    observed_owners: BTreeMap<String, Option<String>>,
    bindings: BTreeMap<String, Value>,
    diff: bool,
    actions: Vec<Value>,
    failures: Vec<Value>,
}
impl Plan<'_> {
    fn by_name<T: Native>(
        &self,
        client: &T,
        source: &Path,
        all: &BTreeSet<String>,
        list: &[&str],
    ) -> Option<BTreeSet<String>> {
        let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut cursor = None;
        loop {
            let page = client
                .projects(source.to_str()?, 100, cursor.as_deref())
                .ok()?;
            for candidate in page.items {
                for (id, b) in &self.bindings {
                    if b["nativeProject"] == candidate.id {
                        names
                            .entry(candidate.name.clone())
                            .or_default()
                            .insert(id.clone());
                    }
                }
            }
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
        }
        for (&id, branch) in &self.branches {
            for c in &branch.projects {
                if self.bindings.contains_key(&c.sync_id) {
                    continue;
                }
                let snap = load(
                    self.store,
                    &c.scope(self.policy.dataset(), id),
                    c.versions.last()?,
                )
                .ok()?;
                if let Some(name) = snap.project.name {
                    names.entry(name).or_default().insert(c.sync_id.clone());
                }
            }
        }
        list.iter()
            .map(|name| {
                if all.contains(*name) {
                    return Some(name.to_string());
                }
                let matches = names.get(*name)?;
                if matches.len() != 1 {
                    return None;
                }
                matches.first().cloned()
            })
            .collect()
    }

    // Read only the prior local ownership index outside a fixed selection.
    // Never collect live histories in unselected projects.
    fn owners(&mut self) {
        if let Some(d) = self.branches.get_mut(&self.policy.own) {
            self.prior = std::mem::take(&mut d.owners);
            self.unknown_owner = d.unknown_owner;
        }
    }
    fn project<T: Native>(
        &mut self,
        platform: Platform,
        sync: &str,
        client: &T,
        dir: &Path,
        source: &Path,
    ) -> Option<()> {
        let mut versions: BTreeMap<String, Vec<Seen>> = BTreeMap::new();
        let binding = self.bindings.get(sync);
        let bound = binding.is_some();
        let mut paused = self
            .failures
            .iter()
            .any(|r| r["reason"] == "sourceUnavailable");
        let mut prior_info = None;
        for (&id, d) in &self.branches {
            let Some(c) = d.projects.iter().find(|c| c.sync_id == sync) else {
                continue;
            };
            let checked = archived(self.store, self.policy, id, c).and_then(|(_, snapshot)| {
                let entries = index(self.store, &snapshot)?;
                let partial = snapshot.skipped != 0 || snapshot.project.archived == Some(true);
                if id == self.policy.own {
                    prior_info = Some(snapshot.project);
                }
                Some((partial, entries))
            });
            let Some((partial, entries)) = checked else {
                self.failures.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"observationFailed"}));
                paused = true;
                continue;
            };
            if partial
                || id != self.policy.own && d.pending_moves.values().any(|old| old.contains(sync))
            {
                self.actions.push(json!({"projectId":sync,"device":id,"action":"pause","reason":"incompleteOrArchived"}));
                paused = true;
                continue;
            }
            for (thread, seen) in entries {
                versions.entry(thread).or_default().push(seen);
            }
        }
        let dependencies = self.dependencies.as_ref()?;
        if paused {
            return Some(());
        }
        let mut mapped = BTreeSet::new();
        let (local, blocked) = if let Some(b) = binding {
            let mut p = live(platform, client, dir, source, self.policy, b)?;
            let blocked = attachments(client, &p)?;
            mapped = self.projected(dir, source, sync, client, &mut p, &mut versions)?;
            let rows = observed(&p)?;
            for thread in rows.keys().filter(|id| !mapped.contains(*id)) {
                self.observed_owners
                    .entry(thread.clone())
                    .and_modify(|owner| *owner = None)
                    .or_insert_with(|| Some(sync.into()));
            }

            if let Some(old) = prior_info {
                let current = ProjectInfo {
                    name: field(&p.metadata, "name").ok()?,
                    title: field(&p.metadata, "title").ok()?,
                    archived: old.archived,
                    roots: None,
                };
                if !rows.is_empty() && old.business() != current.business() {
                    self.actions.push(json!({"projectId":sync,"action":"publish","reason":"projectMetadataChanged"}));
                }
            }
            (rows, blocked)
        } else {
            (BTreeMap::new(), BTreeSet::new())
        };
        if let Some(d) = self.branches.get(&self.policy.own) {
            let key = crate::setup::comparison_key(
                platform,
                dir,
                (platform.files.effective_uid)(),
                false,
                &self.policy.scope["setup"],
            )?;
            for thread in local.keys() {
                let pending = d.pending_moves.get(&formal::move_key(&key, thread));
                if self.prior.get(thread).is_some_and(|old| old != sync)
                    || pending.is_some_and(|old| old.iter().any(|p| p != sync))
                {
                    self.moves.insert(thread.clone(), sync.into());
                }
            }
        }
        for id in local.keys() {
            versions.entry(id.clone()).or_default();
        }
        if versions.is_empty() {
            let (action, reason) = if bound {
                ("none", "empty")
            } else {
                ("pause", "mappingRequired")
            };
            self.actions
                .push(json!({"projectId":sync,"action":action,"reason":reason}));
        }
        for (thread, seen) in versions {
            let Some(dependent) = dependencies.check(self.policy.dataset(), &thread) else {
                self.failures
                    .push(json!({"projectId":sync,"action":"pause","reason":"observationFailed"}));
                continue;
            };
            let (action, reason) =
                if (dependent && !mapped.contains(&thread)) || blocked.contains(&thread) {
                    ("pause", "dependencyReview")
                } else if bound
                    && !local.contains_key(&thread)
                    && self.prior.get(&thread).is_some_and(|p| p == sync)
                {
                    let native = binding?["nativeProject"].as_str()?;
                    (
                        "pause",
                        match client.moved_from(&thread, native) {
                            Ok(Some(true)) => "moveNeedsBoth",
                            Err(_) => {
                                self.ownership_failed = true;
                                "ownershipUnknown"
                            }
                            _ => "ownershipUnknown",
                        },
                    )
                } else if self.unknown_owner
                    && local.contains_key(&thread)
                    && !self.prior.contains_key(&thread)
                {
                    ("pause", "ownershipUnknown")
                } else {
                    decision(self.policy.own, local.get(&thread), &seen, bound)
                };
            let sources: Vec<_> = seen
                .iter()
                .map(|v| v.id)
                .filter(|id| *id != self.policy.own)
                .collect();
            let mut row = json!({"projectId":sync,"threadId":thread,"sources":sources,"action":action,"reason":reason});
            if self.diff {
                row["localObserved"] = json!(local.contains_key(&thread));
                row["versions"] = json!(seen
                    .iter()
                    .map(|v| json!({"device":v.id,"snapshotId":v.snapshot}))
                    .collect::<Vec<_>>());
            }
            self.actions.push(row);
        }
        Some(())
    }
}
fn describe_sources(
    data: &mut Value,
    policy: &Policy,
    selected: &Devices,
    known: Option<&Devices>,
) {
    let pending: Vec<_> = known
        .iter()
        .flat_map(|ids| ids.difference(&policy.state.authorized))
        .collect();
    let reason = if known.is_none() {
        Some("discoveryIncomplete")
    } else if !selected.is_empty() {
        None
    } else if !policy.state.authorized.is_empty() {
        Some("allExcluded")
    } else if !pending.is_empty() {
        Some("authorizationRequired")
    } else {
        Some("noOtherDevices")
    };
    data["sourceDeviceIds"] = json!(selected);
    data["excluded"] = json!(policy.state.excluded);
    data["pendingAuthorization"] = json!(pending);
    data["sourceReason"] = json!(reason);
}

/// Pure preview. Both entry points pin the configuration through output.
/// No receipt or identifier returned here can authorize a future write.
pub fn preview<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    observe(platform, dir, source, projects, from, None, connect)
}
pub fn diff<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    project: &str,
    from: Option<&[&str]>,
    (limit, cursor): (usize, Option<&str>),
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    if !(1..=100).contains(&limit) {
        return None;
    }
    observe(
        platform,
        dir,
        source,
        Some(&[project]),
        from,
        Some((limit, cursor)),
        connect,
    )
}
fn observe<T: Native>(
    platform: Platform,
    dir: &Path,
    source: &Path,
    projects: Option<&[&str]>,
    from: Option<&[&str]>,
    page: Option<(usize, Option<&str>)>,
    connect: impl FnOnce() -> Option<T>,
) -> Option<Value> {
    let policy = Policy::load(platform, dir)?;
    if (platform.files.overlap)(policy.root()?, source) || (platform.files.overlap)(dir, source) {
        return None;
    }
    let _guard =
        (platform.files.try_directory_lock)(policy.root()?, crate::local::LockMode::Shared)?;
    let store = platform.repository(policy.root()?, dir)?;
    // Discovery only populates pending candidates. Check every selected UUID independently.
    let known = policy.discovered(&store);
    let selected = resolve(&policy, &store, from)?;
    let mut plan = Plan {
        platform,
        store: &store,
        policy: &policy,
        branches: BTreeMap::new(),
        dependencies: restore::dependencies::Index::load(platform, dir),
        unknown_owner: false,
        ownership_failed: false,
        prior: BTreeMap::new(),
        moves: BTreeMap::new(),
        observed_owners: BTreeMap::new(),
        bindings: BTreeMap::new(),
        diff: page.is_some(),
        actions: vec![],
        failures: vec![],
    };
    let settings = Settings::open(platform, &dir.join("identity"), policy.dataset(), &[])
        .ok()?
        .bindings();
    for b in &settings {
        plan.bindings
            .insert(b["syncId"].as_str()?.into(), b.clone());
    }
    plan.bindings
        .insert(directory::DEFAULT.into(), policy.scope["project"].clone());
    let mut all: BTreeSet<_> = plan.bindings.keys().cloned().collect();

    for id in selected.iter().copied().chain([policy.own]) {
        let directory = match store.read_ref(&reference(policy.dataset(), id)) {
            Ok(head) => directory::preview(&store, policy.dataset(), id, &head).ok(),
            Err(Storage::Missing) if id == policy.own => continue,
            Err(_) => None,
        };
        if let Some(d) = directory {
            all.extend(d.projects.iter().map(|c| c.sync_id.clone()));
            plan.branches.insert(id, d);
        } else {
            plan.failures
                .push(json!({"device":id,"reason":"sourceUnavailable","action":"pause"}))
        }
    }
    if let Some(saved) = plan.branches.get(&policy.own).and_then(|d| d.source_tag) {
        if !policy.source_matches(platform, dir, source, saved)? {
            plan.failures
                .insert(0, json!({"action":"pause","reason":"sourceMismatch"}));
            let mut report = json!({"success":false,"data":{"preview":true,"published":false,"changed":0,"skipped":plan.failures.len(),"requiresRecheck":true,"complete":false,"enumeration":"unknown","actions":plan.failures}});
            if let Some((limit, cursor)) = page {
                diff_page(&mut report["data"], limit, cursor)?;
            }
            return Some(report);
        }
    }
    let client = connect()?;
    let ids = match projects {
        None => all,
        Some(list) if !list.is_empty() && list.iter().all(|s| all.contains(*s)) => {
            list.iter().map(|s| s.to_string()).collect()
        }
        Some(list) if !list.is_empty() => match plan.by_name(&client, source, &all, list) {
            Some(ids) => ids,
            None if !plan.failures.is_empty() => list
                .iter()
                .filter(|s| all.contains(**s))
                .map(|s| s.to_string())
                .collect(),
            None => return None,
        },
        _ => return None,
    };
    if page.is_some() && ids.len() != 1 {
        return None;
    }
    plan.owners();
    for id in &ids {
        if plan.project(platform, id, &client, dir, source).is_none() {
            plan.failures
                .push(json!({"projectId":id,"action":"pause","reason":"observationFailed"}));
        }
    }
    // A move between two individually consistent captures can make a
    // first-time member appear twice. Never disclose a newly observed target.
    let mut unstable = BTreeSet::new();
    for (thread, owner) in &plan.observed_owners {
        let moved = match owner {
            None => true,
            Some(id) => {
                match client.moved_from(thread, plan.bindings.get(id)?["nativeProject"].as_str()?) {
                    Ok(result) => result != Some(false),
                    Err(_) => {
                        plan.ownership_failed = true;
                        true
                    }
                }
            }
        };
        if moved {
            unstable.insert(thread.clone());
        }
    }
    if !policy.current(platform, dir)
        || settings
            != Settings::open(platform, &dir.join("identity"), policy.dataset(), &[])
                .ok()?
                .bindings()
    {
        return None;
    }
    // One decision per moved logical thread. Do not expose unselected
    // project IDs, and never suggest independent remove/add operations.
    plan.actions.retain_mut(|row| {
        let Some(thread) = row["threadId"].as_str() else {
            return true;
        };
        if plan.diff && unstable.remove(thread) {
            row["action"] = json!("pause");
            row["reason"] = json!("ownershipUnknown");
            return true;
        }
        if unstable.contains(thread) {
            return false;
        }
        let Some(target) = plan.moves.get(thread) else {
            return true;
        };
        if row["projectId"] != *target {
            return false;
        }
        let both = plan.prior.get(thread).is_some_and(|old| ids.contains(old));
        row["action"] = json!("pause");
        row["reason"] = json!(if both { "moveReview" } else { "moveNeedsBoth" });
        true
    });
    for thread in unstable {
        plan.actions
            .push(json!({"threadId":thread,"action":"pause","reason":"ownershipUnknown"}));
    }
    let ok = !plan.ownership_failed && plan.failures.is_empty();
    plan.actions.extend(plan.failures);
    let count = |kind: &str| plan.actions.iter().filter(|a| a["action"] == kind).count();
    let mut report = json!({"success":ok,"data":{
        "complete":false,"enumeration":"unknown","preview":true,"published":false,
        "requiresRecheck":true,"dataset":policy.dataset(),"device":policy.own,
        "projects":ids,
        "threads":plan.actions.iter().filter(|a|a.get("threadId").is_some()).count(),
        "changed":count("publish")+count("restore"),"unchanged":count("unchanged"),
        "skipped":count("pause"),"actions":plan.actions
    }});
    describe_sources(&mut report["data"], &policy, &selected, known.as_ref());
    if let Some((limit, cursor)) = page {
        diff_page(&mut report["data"], limit, cursor)?;
    }
    Some(report)
}
fn diff_page(data: &mut Value, limit: usize, cursor: Option<&str>) -> Option<()> {
    let stamp = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(limit, &*data)).ok()?)
    );
    let project = data["projects"][0].clone();
    let mut items = vec![];
    let mut notices = vec![];
    for mut row in data["actions"].take().as_array()?.iter().cloned() {
        if row.get("threadId").is_none() {
            notices.push(row);
            continue;
        }
        row["projectId"] = project.clone();
        row["direction"] = match row["action"].as_str()? {
            "publish" => "outgoing",
            "restore" => "incoming",
            "unchanged" => "none",
            _ => "blocked",
        }
        .into();
        row["change"] = match row["reason"].as_str()? {
            "localOnly" | "remoteOnly" => "added",
            "localChanged" => "modified",
            "sameObservedHistory" => "unchanged",
            "dependencyReview" => "unknown",
            _ if row["localObserved"] == false
                && row["versions"]
                    .as_array()?
                    .iter()
                    .any(|v| v["device"] == data["device"]) =>
            {
                "missing"
            }
            "moveNeedsBoth" | "moveReview" => "moved",
            "divergentSources" => "conflict",
            _ => "unknown",
        }
        .into();
        items.push(row);
    }
    let total = items.len();
    if let Some(token) = cursor {
        let (hash, n) = token.split_once('.')?;
        let offset = n.parse::<usize>().ok()?;
        if hash != stamp || offset == 0 || offset >= items.len() || !offset.is_multiple_of(limit) {
            return None;
        }
        items.drain(..offset);
    }
    data["nextCursor"] = if items.len() > limit {
        let next = total - items.len() + limit;
        items.truncate(limit);
        json!(format!("{stamp}.{next}"))
    } else {
        Value::Null
    };
    data["items"] = json!(items);
    data["notices"] = json!(notices);
    data.as_object_mut()?.remove("actions");
    Some(())
}
