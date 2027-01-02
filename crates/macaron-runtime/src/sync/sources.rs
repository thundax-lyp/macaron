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
    fn known_change_targets(&self, changes: &Changes, known: &Devices) -> bool {
        changes
            .authorize
            .union(&changes.include)
            .chain(changes.revoke.union(&changes.exclude))
            .all(|id| {
                known.contains(id)
                    || self.state.authorized.contains(id)
                    || self.state.excluded.contains(id)
            })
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
    if !policy.known_change_targets(changes, &known) {
        return None;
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
                    let s = load(
                        store,
                        &crate::repository::Scope::project(&c, policy.dataset(), id),
                        c.versions.last()?,
                    )
                    .ok()?;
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
mod planning;
use observation::*;
pub use planning::{diff, preview};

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
