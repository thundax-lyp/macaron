//! Local installation policy. Repository references are discovery hints only.
//! Callers hold the configuration directory lock through result delivery.
use macaron_core::storage::local::{Platform, RecordError};
use macaron_core::sync::sources::SourcePolicy;
pub mod candidates;
use crate::{
    backup::formal,
    capture::Project,
    objects::{decode, ObjectRef, VersionRef},
    project::ProjectInfo,
    query::offline,
    repository::*,
    restore,
    session::thread_info,
    snapshot::model::*,
    storage::{Error as Storage, ObjectStore},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{local::Local, provider::Native};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub use macaron_core::sync::sources::{Changes, Devices};
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Ticket {
    id: Uuid,
    issued: u64,
    changes: Changes,
    scope: Value,
    channel: String,
}
type State = SourcePolicy<Option<Ticket>>;
#[derive(Clone, PartialEq, Eq)]
pub struct Policy {
    pub(super) scope: Value,
    pub(super) version: Option<u64>,
    state: State,
}
// Both authorization and initialization use versioned records in local identity.
pub(super) fn read_state<T: Serialize + serde::de::DeserializeOwned>(
    platform: Platform,
    dir: &Path,
    name: &str,
) -> Option<Option<(u64, T)>> {
    let store = platform.open(dir.join("identity")).ok()?;
    let (head, raw) = match store.read_record(name) {
        Err(RecordError::Storage(Storage::Missing)) => return Some(None),
        Err(_) => return None,
        Ok(r) => r,
    };
    let state: T = decode(&raw).ok()?;
    (bytes(&state).ok()? == raw).then_some(Some((head.version, state)))
}

pub(super) fn write_state(
    platform: Platform,
    dir: &Path,
    name: &str,
    version: Option<u64>,
    state: &impl Serialize,
) -> Option<()> {
    let mut identity = platform.open(dir.join("identity")).ok()?;
    let raw = bytes(state).ok()?;
    identity.commit_record(name, version, &raw).ok()?;
    Some(())
}
impl Policy {
    /// dir is the private .macaron directory. Missing policy grants no peers.
    pub fn load(platform: Platform, dir: &Path) -> Option<Self> {
        Some(Self::with_projects(platform, dir)?.0)
    }
    pub(super) fn with_projects(platform: Platform, dir: &Path) -> Option<(Self, offline::Scopes)> {
        let scopes = offline::checked_scopes(platform, dir)?;
        Some((
            Self::load_checked(platform, dir, scopes.get(directory::DEFAULT)?)?,
            scopes,
        ))
    }
    pub(crate) fn load_checked(platform: Platform, dir: &Path, scope: Value) -> Option<Self> {
        let setup = &scope["setup"];
        if setup.get("git").is_some() || setup.get("s3").is_some() {
            return None;
        }
        let own = Uuid::parse_str(setup["device"].as_str()?).ok()?;
        let name = format!("sources:v1:{own}:{}", setup["dataset"].as_str()?);
        let (version, state) = read_state::<State>(platform, dir, &name)?.unzip();
        let state = State::open(own, name, state)?;
        Some(Self {
            scope,
            version,
            state,
        })
    }
    pub(crate) fn reading_sources(&self) -> (&Devices, Option<u64>) {
        (self.state.authorized(), self.version)
    }
    /// Borrow the domain policy without exposing the pending confirmation ticket.
    pub fn access(&self) -> &SourcePolicy<impl Sized> {
        &self.state
    }
    pub(super) fn check_projects(
        &self,
        platform: Platform,
        dir: &Path,
        projects: &BTreeMap<String, Value>,
    ) -> Option<()> {
        let (current, scopes) = Self::with_projects(platform, dir)?;
        (current == *self && scopes.projects == *projects).then_some(())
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
        self.state.device()
    }
    pub fn pin_default_preview(platform: Platform, dir: &Path, target: &Path) -> Option<Self> {
        let policy = Self::load(platform, dir)?;
        (policy.root()? == target).then_some(policy)
    }
    pub(super) fn root(&self) -> Option<&Path> {
        Some(Path::new(self.scope["setup"]["target"].as_str()?))
    }
    fn save(&self, platform: Platform, dir: &Path, next: State) -> Option<Self> {
        if !self.current(platform, dir) {
            return None;
        }
        write_state(platform, dir, next.name(), self.version, &next)?;
        let after = Self::load(platform, dir)?;
        (after.state == next
            && after.scope == self.scope
            && after.version == self.version.unwrap_or(0).checked_add(1))
        .then_some(after)
    }
    pub(super) fn source_matches(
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
        Some(saved == formal::source_tag(&key, self.dataset(), self.device(), &stamp)?)
    }
    pub(super) fn discovered(&self, store: &Local) -> Option<Devices> {
        let mut ids = Devices::new();
        for name in store.device_refs().ok()? {
            if organization_ref(&name)? {
                continue;
            }
            let id = Uuid::parse_str(name.strip_prefix("device:")?.split_once(':')?.0).ok()?;
            if id.is_nil() || name != reference(self.dataset(), id) {
                return None;
            }
            if id != self.device() {
                ids.insert(id);
            }
        }
        Some(ids)
    }
    fn summary(&self, known: &Devices) -> Value {
        let items: Vec<_> = self
            .state
            .devices(known)
            .into_iter()
            .map(|id| {
                json!({
                    "id":id, "available":known.contains(&id),
                    "authorized":self.state.allows(id),"excluded":self.state.excluded().contains(&id)
                })
            })
            .collect();
        json!({"dataset":self.dataset(),"device":self.device(),"items":items,"authorized":self.state.authorized(),"excluded":self.state.excluded(),"nextCursor":null})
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
    let local_only = policy.state.local_revocation(changes);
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
    next.apply(changes, &known, Uuid::new_v4)?;
    for &id in &changes.authorize {
        // Do not open a previously unauthorized catalog for discovery.
        store.read_ref(&reference(policy.dataset(), id)).ok()?;
    }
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
        policy.device(),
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

pub(super) type Branches = BTreeMap<Uuid, directory::Directory>;
pub(super) fn branch(store: &Local, policy: &Policy, id: Uuid) -> Option<directory::Directory> {
    let head = store.read_ref(&reference(policy.dataset(), id)).ok()?;
    directory::preview(store, policy.dataset(), id, &head).ok()
}
pub(super) fn resolve(
    policy: &Policy,
    store: &Local,
    from: Option<&[&str]>,
    own: bool,
) -> Option<Devices> {
    let eligible = policy.state.participants(own);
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
                if id == policy.device()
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
                        &Scope::project(&c, policy.dataset(), id),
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

pub(super) fn own(
    platform: Platform,
    store: &Local,
    p: &Policy,
    dir: &Path,
    host: &Path,
) -> Option<Option<directory::Directory>> {
    let head = match store.read_ref(&reference(p.dataset(), p.device())) {
        Err(Storage::Missing) => return Some(None),
        r => r.ok()?,
    };
    let d = directory::read(store, p.dataset(), p.device(), &head).ok()?;
    if let Some(tag) = d.source_tag {
        p.source_matches(platform, dir, host, tag)?.then_some(())?;
    }
    if !d.moves_settled() {
        return None;
    }
    Some(Some(d))
}

impl Policy {
    pub(super) fn checked_sync_root(
        &self,
        platform: Platform,
        dir: &Path,
        source: &Path,
    ) -> Option<&Path> {
        let root = self.root()?;
        if (platform.files.overlap)(root, source) || (platform.files.overlap)(dir, source) {
            return None;
        }
        Some(root)
    }
}

mod observation;
mod planning;
mod projection;
pub(super) use observation::*;
pub use planning::{diff, preview};

struct Plan<'a> {
    platform: Platform,
    store: &'a Local,
    policy: &'a Policy,
    selected: &'a Devices,
    branches: Branches,
    dependencies: Option<restore::dependencies::Index>,
    ownership: macaron_core::sync::coordination::Ownership,
    ownership_failed: bool,
    bindings: BTreeMap<String, Value>,
    diff: bool,
    initialization: BTreeMap<String, &'static str>,
    actions: Vec<Value>,
    failures: Vec<Value>,
}

pub(super) fn describe_sources(
    data: &mut Value,
    policy: &Policy,
    selected: &Devices,
    known: Option<&Devices>,
) {
    let pending: Vec<_> = known
        .iter()
        .flat_map(|ids| ids.difference(policy.state.authorized()))
        .collect();
    let reason = if known.is_none() {
        Some("discoveryIncomplete")
    } else if !selected.is_empty() {
        None
    } else if !policy.state.authorized().is_empty() {
        Some("allExcluded")
    } else if !pending.is_empty() {
        Some("authorizationRequired")
    } else {
        Some("noOtherDevices")
    };
    data["sourceDeviceIds"] = json!(selected);
    data["excluded"] = json!(policy.state.excluded());
    data["pendingAuthorization"] = json!(pending);
    data["sourceReason"] = json!(reason);
}

/// Caller holds the configuration lock. A scope must already be bound.
pub fn preferences(
    platform: Platform,
    dir: &Path,
    project: Option<&str>,
    pins: Option<bool>,
    groups: Option<bool>,
    dry: bool,
) -> Option<Value> {
    let (policy, scopes) = Policy::with_projects(platform, dir)?;
    let id = project.or_else(|| scopes.single_project())?;
    scopes.get(id)?;
    let open = || {
        crate::binding::Settings::open(platform, &dir.join("identity"), policy.dataset(), &[]).ok()
    };
    let mut saved = open()?.preferences(id).ok()?;
    if dry {
        saved.pins = pins.unwrap_or(saved.pins);
        saved.groups = groups.unwrap_or(saved.groups);
    } else {
        saved = open()?.configure(id, pins, groups).ok()?;
        (open()?.preferences(id).ok()? == saved).then_some(())?;
    }
    Some(
        json!({"success":true,"data":{"project":id,"includePins":saved.pins,"includeGroups":saved.groups,"preview":dry}}),
    )
}
