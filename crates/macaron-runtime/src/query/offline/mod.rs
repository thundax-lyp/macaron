//! Local personal reading only. Callers hold the configuration lock through
//! output. Neither the publication journal nor a saved binding conveys consent.
use crate::{
    identity::Device,
    objects::VersionRef,
    query as history,
    repository::*,
    snapshot::model::*,
    storage::{Error as Storage, ObjectStore},
    sync::sources,
};
use macaron_core::storage::local::Platform;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use uuid::Uuid;

mod query;
pub use query::{fixed, projects, search};
type Peers = std::collections::BTreeMap<Uuid, Uuid>;
use crate::{
    binding::Settings,
    local::{checks::*, Local},
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::fs::File;
use std::{
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Pending {
    id: Uuid,
    action: String,
    publication: Option<String>,
    issued: u64,
    #[serde(default, skip_serializing_if = "Peers::is_empty")]
    peers: Peers,
}
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct State {
    scope: Value,
    epoch: Uuid,
    granted: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rpc: bool,
    pending: Option<Pending>,
    #[serde(default, skip_serializing_if = "Peers::is_empty")]
    peers: Peers,
    #[serde(default, skip_serializing_if = "Peers::is_empty")]
    rpc_peers: Peers,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    others: Vec<State>,
}

fn now() -> Option<u64> {
    Some(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs())
}
pub(crate) fn scope(platform: Platform, dir: &Path, sync: &str) -> Option<Value> {
    checked_scopes(platform, dir)?.get(sync)
}
pub(crate) fn restore_scope(
    platform: Platform,
    dir: &Path,
    sync: &str,
    scan: Option<&RepositoryScan>,
) -> Option<Value> {
    scopes_with_scan(platform, dir, scan)?.get(sync)
}
pub(crate) fn revoke_scope(platform: Platform, dir: &Path, sync: &str) -> Option<Value> {
    checked_scopes(platform, dir)?.get(sync)
}
pub(crate) fn checked_scopes(platform: Platform, dir: &Path) -> Option<Scopes> {
    scopes_with_scan(platform, dir, None)
}
fn scopes_with_scan(
    platform: Platform,
    dir: &Path,
    scan: Option<&RepositoryScan>,
) -> Option<Scopes> {
    for path in [dir.parent()?, dir] {
        (platform.files.private)(path).ok()?;
        #[cfg(unix)]
        (platform.files.no_extended_acl)(std::os::fd::AsRawFd::as_raw_fd(&File::open(path).ok()?))
            .ok()?;
    }
    (platform.files.absent)(&dir.join("local.json"))
        .ok()?
        .then_some(())?;
    let setup = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
    let root = Path::new(setup["target"].as_str()?);
    let identity = dir.join("identity");
    if (platform.files.overlap)(root, dir) {
        return None;
    }
    for path in [root, identity.as_path()] {
        (platform.files.private)(path).ok()?;
        #[cfg(unix)]
        (platform.files.no_extended_acl)(std::os::fd::AsRawFd::as_raw_fd(&File::open(path).ok()?))
            .ok()?;
        if let Some(checked) = scan.filter(|_| path == root) {
            checked.check(path).ok()?;
        } else {
            (platform.files.ensure_files)(path).ok()?;
        }
    }
    let dataset = setup["dataset"].as_str()?;
    let uuid = Uuid::parse_str(dataset).ok()?;
    let device = Device::open(platform.open(&identity).ok()?).ok()?;
    let id = device.source().id();
    let root_id = (platform.files.directory_id)(root).ok()?;
    if setup != crate::setup::expected(&setup, root, root_id, uuid, id)? {
        return None;
    }
    let (key, data) = crate::local::checks::metadata(uuid);
    let store = platform.open(root).ok()?.check_restore_reads(scan)?;
    let r = store.read_ref("repository").ok()?;
    if r.version != 1 || r.object != key || store.get(&key).ok()? != data {
        return None;
    }
    let bindings = Settings::open(platform, &identity, dataset, &[])
        .ok()?
        .bindings();
    let default = json!({"syncId":directory::DEFAULT,"nativeProject":crate::capture::UNASSIGNED,"roots":["default"]});
    let owner = (platform.files.owner_field)(&dir.metadata().ok()?);
    let base = json!({"version":1,"uid":owner,"local":(platform.files.fingerprint)(dir).ok()?,"identity":(platform.files.fingerprint)(&identity).ok()?,"repository":(platform.files.fingerprint)(root).ok()?,"setup":setup});
    let mut projects = std::collections::BTreeMap::new();
    for binding in bindings.into_iter().chain([default]) {
        projects.insert(binding["syncId"].as_str()?.to_owned(), binding);
    }
    Some(Scopes { base, projects })
}

pub(crate) struct Scopes {
    base: Value,
    pub projects: std::collections::BTreeMap<String, Value>,
}
impl Scopes {
    pub fn single_project(&self) -> Option<&str> {
        let mut ids = self
            .projects
            .keys()
            .filter(|id| id.as_str() != directory::DEFAULT);
        let id = ids.next()?;
        ids.next().is_none().then_some(id)
    }
    pub fn get(&self, sync: &str) -> Option<Value> {
        let binding = self.projects.get(sync)?;
        if json!(crate::setup::sorted(
            serde_json::from_value(binding["roots"].clone()).ok()?
        )?) != binding["roots"]
        {
            return None;
        }
        let mut value = self.base.clone();
        value["project"] = binding.clone();
        Some(value)
    }
}

fn offline_path(platform: Platform, dir: &Path) -> Option<std::path::PathBuf> {
    let c = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
    crate::setup::state_path(dir, &c, "offline.json")
}
impl State {
    fn load(platform: Platform, dir: &Path, sync: Option<&str>) -> Option<Self> {
        Self::load_with(platform, dir, sync, |id| scope(platform, dir, id))
    }
    fn load_with(
        platform: Platform,
        dir: &Path,
        sync: Option<&str>,
        project: impl Fn(&str) -> Option<Value>,
    ) -> Option<Self> {
        let path = offline_path(platform, dir)?;
        if (platform.files.absent)(&path).ok()? {
            return Some(Self {
                scope: project(sync?)?,
                epoch: Uuid::new_v4(),
                granted: false,
                rpc: false,
                pending: None,
                peers: Peers::new(),
                rpc_peers: Peers::new(),
                others: vec![],
            });
        }
        let raw = (platform.files.read_setup)(&path).ok()?;
        let mut state: Self = serde_json::from_value(raw["state"].clone()).ok()?;
        if state.encoded()? != raw {
            return None;
        }
        let mut ids = HashSet::new();
        for item in std::iter::once(&state).chain(&state.others) {
            if !ids.insert(item.sync()?) {
                return None;
            }
        }
        if state.others.iter().any(|x| !x.others.is_empty()) {
            return None;
        }
        if let Some(id) = sync.filter(|s| Some(*s) != state.sync()) {
            let mut others = std::mem::take(&mut state.others);
            let mut selected = if let Some(i) = others.iter().position(|x| x.sync() == Some(id)) {
                others.remove(i)
            } else {
                Self {
                    scope: project(id)?,
                    epoch: Uuid::new_v4(),
                    granted: false,
                    rpc: false,
                    pending: None,
                    peers: Peers::new(),
                    rpc_peers: Peers::new(),
                    others: vec![],
                }
            };
            if state.granted || state.pending.is_some() {
                others.push(state)
            }
            selected.others = others;
            state = selected;
        }
        (state.scope == project(state.sync()?)?).then_some(state)
    }
    fn sync(&self) -> Option<&str> {
        self.scope["project"]["syncId"].as_str()
    }
    fn encoded(&self) -> Option<Value> {
        let data = serde_json::to_value(self).ok()?;
        Some(json!({"state":data,"checksum":format!("{:x}",Sha256::digest(data.to_string()))}))
    }
    fn save(&self, platform: Platform, dir: &Path) -> Option<()> {
        let setup = &self.scope["setup"];
        if (platform.files.read_setup)(&dir.join("setup.json"))
            .ok()?
            .ne(setup)
        {
            return None;
        }
        let destination = crate::setup::state_path(dir, setup, "offline.json")?;
        let tmp = dir.join(format!(".offline-{}", Uuid::new_v4()));
        let mut f = (platform.files.create_file)(&tmp).ok()?;
        f.write_all(self.encoded()?.to_string().as_bytes()).ok()?;
        f.sync_all().ok()?;
        (platform.files.ensure_file)(&tmp).ok()?;
        (platform.files.publish_record)(&tmp, &destination).ok()?;
        (Self::load(platform, dir, None)?.eq(self)).then_some(())
    }
    fn ask(
        &mut self,
        platform: Platform,
        dir: &Path,
        action: &str,
        publication: Option<&str>,
        requested: Option<&[String]>,
    ) -> Option<Value> {
        let id = Uuid::new_v4();
        let peers = if publication.is_none() && action != "revoke" {
            let policy = sources::Policy::load(platform, dir)?;
            let access = policy.access();
            if action == "rpc" {
                requested
                    .unwrap_or_default()
                    .iter()
                    .map(|source| {
                        let id = Uuid::parse_str(source).ok()?;
                        Some((id, access.peer_grant(id)?))
                    })
                    .collect::<Option<Peers>>()?
            } else {
                access
                    .authorized()
                    .iter()
                    .map(|&id| (id, access.generation(id)))
                    .collect()
            }
        } else {
            Peers::new()
        };
        let extra = if peers.is_empty() {
            String::new()
        } else {
            format!(
                " 另允许检索以下来源的该项目并按快照阅读，逐页复核来源授权 {:?}。",
                peers.keys().collect::<Vec<_>>()
            )
        };
        self.pending = Some(Pending {
            peers,
            id,
            action: action.into(),
            publication: publication.map(String::from),
            issued: now()?,
        });
        let c = &self.scope;
        let (action, channel) = match action {
            "rpc" => ("grant", "CLI 和获授权的本机数据 RPC"),
            "revoke" => ("revoke", "CLI 和本机数据 RPC"),
            _ => ("grant", "仅 CLI，不含 RPC"),
        };
        let verb = if action == "grant" {
            "授权"
        } else {
            "撤销"
        };
        let question=format!("{}本机离线阅读（{channel}）？用户 {} 本机设备 {} 仓库 {} 数据集 {} 来源设备 {} 绑定项目 {}。覆盖已发布和后续全部默认遮盖版本的标题、问答、操作、工具结果和附件引用。不含原始附件、未遮盖原文、模型或远程接口。默认不变，五分钟有效。{extra}",verb,c["uid"],c["setup"]["device"],c["setup"]["target"],c["setup"]["dataset"],c["setup"]["device"],c["project"]);
        Some(
            json!({"id":id,"subject":"offlineRead","question":question,"options":[{"value":"cancel","label":"取消"},{"value":"defer","label":"暂缓"},{"value":action,"label":verb}]}),
        )
    }
    fn consume(
        &mut self,
        platform: Platform,
        dir: &Path,
        action: &str,
        publication: Option<&str>,
        answer: (&str, &str),
    ) -> Option<Option<Peers>> {
        let p = self.pending.take()?;
        if p.id.to_string() != answer.0
            || p.action != action
            || p.publication.as_deref() != publication
        {
            return None;
        }
        self.save(platform, dir)?;
        if now()?.checked_sub(p.issued)? >= 300 {
            return None;
        }
        let choice = if action == "rpc" { "grant" } else { action };
        match answer.1 {
            "cancel" | "defer" => Some(None),
            v if v == choice => {
                if !p.peers.is_empty() {
                    let policy = sources::Policy::load(platform, dir)?;
                    if p.peers
                        .iter()
                        .any(|(&id, &epoch)| policy.access().peer_grant(id) != Some(epoch))
                    {
                        return None;
                    }
                }
                Some(Some(p.peers))
            }
            _ => None,
        }
    }
    fn set(
        &mut self,
        platform: Platform,
        dir: &Path,
        grant: bool,
        rpc: bool,
        peers: Peers,
    ) -> Option<()> {
        if Self::load(platform, dir, None)? != *self {
            return None;
        }
        self.epoch = Uuid::new_v4();
        self.granted = grant;
        self.rpc = grant && (rpc || self.rpc);
        if grant {
            if rpc {
                self.rpc_peers.extend(&peers);
            }
            self.peers.extend(peers);
        } else {
            self.rpc_peers.clear();
            self.peers.clear();
        }
        self.save(platform, dir)
    }
}

fn result(status: &str) -> Value {
    json!({"success":matches!(status,"granted"|"revoked"),"data":{"published":false,"offlineRead":status}})
}

pub fn manage(
    platform: Platform,
    home: &Path,
    sync: &str,
    action: &str,
    answers: &[(&str, &str)],
) -> Option<Value> {
    if !matches!(action, "grant" | "revoke") {
        return None;
    }
    let dir = home.join(".macaron");
    let _home = (platform.files.lock)(home).ok()?;
    let _guard = (platform.files.lock)(&dir).ok()?;
    let mut s = State::load(platform, &dir, Some(sync))?;
    let mut report = result("unchanged");
    match answers {
        [] => {
            report["confirmations"] = json!([s.ask(platform, &dir, action, None, None)?]);
            s.save(platform, &dir)?;
            report["error"] = json!("请确认本机阅读范围。");
        }
        [answer] => match s.consume(platform, &dir, action, None, *answer) {
            Some(Some(ref peers))
                if s.set(platform, &dir, action == "grant", false, peers.clone())
                    .is_some() =>
            {
                return Some(result(if action == "grant" {
                    "granted"
                } else {
                    "revoked"
                }))
            }
            Some(None) => report["error"] = json!("已取消或暂缓。"),
            _ => {
                report = result("failed");
                report["error"] = json!("许可操作失败，请重新核对。");
            }
        },
        _ => return None,
    }
    Some(report)
}

pub(crate) fn pending_ids(platform: Platform, dir: &Path, sync: &str) -> Option<(String, String)> {
    let pending = State::load(platform, dir, Some(sync))?.pending?;
    Some((pending.publication?, pending.id.to_string()))
}

pub(crate) fn discard(platform: Platform, dir: &Path, sync: &str, token: &str) -> Option<()> {
    if (platform.files.absent)(&offline_path(platform, dir)?).ok()? {
        return Some(());
    }
    let mut state = State::load(platform, dir, Some(sync))?;
    if state
        .pending
        .as_ref()
        .and_then(|p| p.publication.as_deref())
        == Some(token)
    {
        state.pending = None;
        state.save(platform, dir)?;
    }
    Some(())
}
pub(crate) fn offer(
    platform: Platform,
    dir: &Path,
    sync: &str,
    token: &str,
    rpc: bool,
) -> Option<Value> {
    let mut s = State::load(platform, dir, Some(sync))?;
    if s.others.iter().any(|other| other.pending.is_some()) || s.granted && (!rpc || s.rpc) {
        return None;
    }
    let question = s.ask(
        platform,
        dir,
        if rpc { "rpc" } else { "grant" },
        Some(token),
        None,
    )?;
    s.save(platform, dir)?;
    Some(question)
}
pub(crate) fn approve(
    platform: Platform,
    dir: &Path,
    sync: &str,
    token: &str,
    rpc: bool,
    answer: (&str, &str),
) -> Option<impl FnOnce() -> bool + use<>> {
    let mut s = State::load(platform, dir, Some(sync))?;
    let peers = s.consume(
        platform,
        dir,
        if rpc { "rpc" } else { "grant" },
        Some(token),
        answer,
    )??;
    let path = dir.to_owned();
    Some(move || s.set(platform, &path, true, rpc, peers).is_some())
}

/// Resolve an authorized project against the published catalog, never the live source.
pub fn read(
    platform: Platform,
    dir: &Path,
    render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
) -> Option<Value> {
    read_project(platform, dir, None, render)
}
pub fn read_project(
    platform: Platform,
    dir: &Path,
    project: Option<&str>,
    render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
) -> Option<Value> {
    let mut s = State::load(platform, dir, project)?;
    if project.is_none() && !s.others.is_empty() {
        let mut allowed = std::iter::once(&s).chain(&s.others).filter(|g| g.granted);
        let only = allowed.next()?.sync()?;
        if allowed.next().is_some() {
            return None;
        }
        s = State::load(platform, dir, Some(only))?;
    }
    if !s.granted {
        return None;
    }
    let c = &s.scope["setup"];
    let project = &s.scope["project"];
    let sync = project["syncId"].as_str()?;
    let device = Uuid::parse_str(c["device"].as_str()?).ok()?;
    let store = platform.repository(Path::new(c["target"].as_str()?), dir)?;
    let dataset = c["dataset"].as_str()?;
    let (name, head, catalogs) = query::branch(&store, dataset, device).ok()?;
    let catalog = catalogs
        .into_iter()
        .find(|(c, _)| c.sync_id == sync && project["nativeProject"] == c.native_project)?;
    let readable = query::Readable::open(&store, dataset, device, catalog, |_| true)?;
    let threads = readable.threads();
    let current = || {
        State::load(platform, dir, Some(sync)).as_ref() == Some(&s)
            && store.read_ref(&name).ok().as_ref() == Some(&head)
    };
    let view = readable
        .view(&store, dataset, &threads, &current)
        .with_origins(platform, dir);
    let config =
        json!({"dataset":dataset,"target":format!("{}:{}",c["target"],s.epoch),"syncId":sync});
    let report = render(&view, &config, device, s.epoch)?;
    current().then_some(report)
}

/// Native launcher pin. This conveys neither consent nor a reading grant.
#[derive(Clone)]
pub struct Binding(Value);
impl Binding {
    pub(crate) fn matches(&self, value: &Value) -> bool {
        self.0 == *value
    }
    pub fn pin(platform: Platform, dir: &Path, sync: &str, target: &Path) -> Option<Self> {
        if sync == directory::DEFAULT {
            return None;
        }
        let value = scope(platform, dir, sync)?;
        (value["setup"]["target"].as_str()? == target.to_str()?).then_some(Self(value))
    }
    pub fn check(&self, platform: Platform, dir: &Path, sync: &str) -> Option<()> {
        self.matches(&scope(platform, dir, sync)?).then_some(())
    }
    pub fn consent(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        answer: Option<(&str, &str)>,
    ) -> Option<Value> {
        self.consent_sources(platform, dir, sync, answer, None, |_| true)
    }
    pub fn consent_sources(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        answer: Option<(&str, &str)>,
        requested: Option<&[String]>,
        fits: impl FnOnce(&Value) -> bool,
    ) -> Option<Value> {
        let _home = (platform.files.lock)(dir.parent()?).ok()?;
        let _guard = (platform.files.lock)(dir).ok()?;
        self.check(platform, dir, sync)?;
        let mut state = State::load(platform, dir, Some(sync))?;
        if let Some(a) = answer {
            let Some(peers) = state.consume(platform, dir, "rpc", None, a)? else {
                return Some(result("unchanged"));
            };
            state.set(platform, dir, true, true, peers)?;
            return Some(result("granted"));
        }
        let mut report = result("unchanged");
        report["confirmations"] = json!([state.ask(platform, dir, "rpc", None, requested)?]);
        if !fits(&report) {
            return Some(json!({"success":false,"error":"确认响应超出帧限制，请缩小来源范围。"}));
        }
        state.save(platform, dir)?;
        Some(report)
    }
    pub fn read_page(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        req: &history::Request,
        render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
    ) -> Option<Value> {
        if !req.options.contains_key("snapshot") {
            return self.read(platform, dir, sync, render);
        }
        self.check(platform, dir, sync)?;
        let issued = std::collections::BTreeMap::from([(sync.to_owned(), self.clone())]);
        query::fixed_for(platform, dir, Some(&issued), req, render)
    }
    pub fn read(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
    ) -> Option<Value> {
        self.check(platform, dir, sync)?;
        let state = State::load(platform, dir, Some(sync))?;
        if !state.granted || !state.rpc {
            return None;
        }
        read_project(platform, dir, Some(sync), |view, c, device, epoch| {
            if epoch != state.epoch {
                return None;
            }
            render(view, c, device, epoch)
        })
    }
    /// Caller holds the directory lock. No source, task dispatch or confirmation.
    pub fn batch(
        &self,
        platform: Platform,
        log: crate::journal::Journal,
        dir: &Path,
        sync: &str,
        id: &str,
    ) -> Option<Value> {
        self.check(platform, dir, sync)?;
        let c = &self.0["setup"];
        let device = Device::open(platform.open(dir.join("identity")).ok()?).ok()?;
        let store = platform.repository(Path::new(c["target"].as_str()?), dir)?;
        let scope = Scope {
            dataset: c["dataset"].as_str()?,
            device: device.source().id(),
            sync_id: sync,
            native_project: self.0["project"]["nativeProject"].as_str()?,
            threads: &[],
        };
        let name = device.namespace(scope.dataset).ok()?.device_ref();
        let head = store.read_ref(&name).ok()?;
        let versions = catalog_at(&store, &scope, &head).ok()?.versions;
        let journal = crate::setup::state_path(dir, c, "publication.journal")?;
        (platform.files.ensure_file)(&journal).ok()?;
        let snapshot = log.reconcile(&journal, &versions, Some(id)).ok()?.receipt?;
        let version = versions.iter().find(|v| v.snapshot == snapshot)?;
        let skipped = verification::verify(&store, &scope, version)?.skipped;
        self.check(platform, dir, sync)?;
        (store.read_ref(&name).ok()?==head).then(||json!({"success":skipped==0,"data":{"projectId":sync,"published":true,"snapshotId":snapshot,"manifest":version.manifest,"skipped":skipped}}))
    }
}

pub(crate) fn project_readable(store: &dyn ObjectStore, snapshot: &Snapshot, id: &str) -> bool {
    // Old, mask-only writers had neither an original proof nor a
    // completion marker. Fail closed for unlabelled mixed-format data.
    match snapshot.publication {
        Some(Publication::Mask) => true,
        Some(Publication::Original) => false,
        None => {
            snapshot.members().iter().all(|m| m.original.is_none())
                && matches!(store.get(&publication::marker(id)), Err(Storage::Missing))
        }
    }
}
