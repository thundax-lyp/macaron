//! Local personal reading only. Callers hold the configuration lock through
//! output. Neither the publication journal nor a saved binding conveys consent.
use super::*;
use crate::{
    binding::Settings,
    local::{checks::*, Local},
};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
#[cfg(unix)]
use std::{
    fs::File,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
};

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Pending {
    id: Uuid,
    action: String,
    publication: Option<String>,
    issued: u64,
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
}

fn now() -> Option<u64> {
    Some(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs())
}
pub(super) fn scope(dir: &Path, sync: &str) -> Option<Value> {
    checked_scope(dir, sync, false)
}
pub(super) fn revoke_scope(dir: &Path, sync: &str) -> Option<Value> {
    checked_scope(dir, sync, true)
}
fn checked_scope(dir: &Path, sync: &str, revoke: bool) -> Option<Value> {
    for path in [dir.parent()?, dir] {
        private(path).ok()?;
        #[cfg(unix)]
        no_extended_acl(std::os::fd::AsRawFd::as_raw_fd(&File::open(path).ok()?)).ok()?;
    }
    absent(&dir.join("local.json")).ok()?.then_some(())?;
    let setup = read_setup(&dir.join("setup.json")).ok()?;
    let root = Path::new(setup["target"].as_str()?);
    let identity = dir.join("identity");
    if crate::local::overlap(root, dir) {
        return None;
    }
    for path in [root, identity.as_path()] {
        private(path).ok()?;
        #[cfg(unix)]
        no_extended_acl(std::os::fd::AsRawFd::as_raw_fd(&File::open(path).ok()?)).ok()?;
        ensure_files(path).ok()?;
    }
    let dataset = setup["dataset"].as_str()?;
    let uuid = Uuid::parse_str(dataset).ok()?;
    let device = Device::open(Local::open(&identity).ok()?).ok()?;
    let id = device.source().id();
    let root_id = directory_id(root).ok()?;
    if setup != crate::setup::expected(&setup, root, root_id, uuid, id)? {
        return None;
    }
    let (key, data) = crate::local::checks::metadata(uuid);
    let mut store = Local::open(root).ok()?;
    let public_only = revoke && setup["encrypted"] == true;
    if public_only {
        crate::vault::Header::read(&store, uuid).ok()?;
    } else {
        store.attach(dir, &setup).ok()?;
    }
    let r = store.read_ref("repository").ok()?;
    if r.version != 1 || r.object != key || !public_only && store.get(&key).ok()? != data {
        return None;
    }
    let bindings = Settings::open(&identity, dataset, &[]).ok()?.bindings();
    let default = json!({"syncId":directory::DEFAULT,"nativeProject":crate::capture::UNASSIGNED,"roots":["default"]});
    let binding = if sync == directory::DEFAULT {
        &default
    } else {
        bindings.iter().find(|b| b["syncId"] == sync)?
    };
    if json!(crate::setup::sorted(
        serde_json::from_value(binding["roots"].clone()).ok()?
    )?) != binding["roots"]
    {
        return None;
    }
    #[cfg(windows)]
    let owner = 0;
    #[cfg(unix)]
    let owner = dir.metadata().ok()?.uid();
    Some(
        json!({"version":1,"uid":owner,"local":fingerprint(dir).ok()?,"identity":fingerprint(&identity).ok()?,"repository":fingerprint(root).ok()?,"setup":setup,"project":binding}),
    )
}

fn offline_path(dir: &Path) -> Option<std::path::PathBuf> {
    let c = read_setup(&dir.join("setup.json")).ok()?;
    crate::setup::state_path(dir, &c, "offline.json")
}
impl State {
    fn load(dir: &Path, sync: Option<&str>) -> Option<Self> {
        let path = offline_path(dir)?;
        if absent(&path).ok()? {
            return Some(Self {
                scope: scope(dir, sync?)?,
                epoch: Uuid::new_v4(),
                granted: false,
                rpc: false,
                pending: None,
            });
        }
        let raw = read_setup(&path).ok()?;
        let state: Self = serde_json::from_value(raw["state"].clone()).ok()?;
        let project = state.scope["project"]["syncId"].as_str()?;
        if state.scope != scope(dir, project)? || state.encoded()? != raw {
            return None;
        }
        if let Some(id) = sync.filter(|s| *s != project) {
            if state.granted || state.pending.is_some() {
                return None;
            }
            return Some(Self {
                scope: scope(dir, id)?,
                epoch: Uuid::new_v4(),
                granted: false,
                rpc: false,
                pending: None,
            });
        }
        Some(state)
    }
    fn encoded(&self) -> Option<Value> {
        let data = serde_json::to_value(self).ok()?;
        Some(json!({"state":data,"checksum":format!("{:x}",Sha256::digest(data.to_string()))}))
    }
    fn save(&self, dir: &Path) -> Option<()> {
        let setup = &self.scope["setup"];
        if read_setup(&dir.join("setup.json")).ok()?.ne(setup) {
            return None;
        }
        let destination = crate::setup::state_path(dir, setup, "offline.json")?;
        let tmp = dir.join(format!(".offline-{}", Uuid::new_v4()));
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        options.mode(0o600);
        let mut f = options.write(true).create_new(true).open(&tmp).ok()?;
        f.write_all(self.encoded()?.to_string().as_bytes()).ok()?;
        f.sync_all().ok()?;
        ensure_file(&tmp).ok()?;
        #[cfg(windows)]
        crate::local::ntfs::replace(&tmp, &destination).ok()?;
        #[cfg(unix)]
        fs::rename(tmp, destination).ok()?;
        #[cfg(unix)]
        File::open(dir).ok()?.sync_all().ok()?;
        (Self::load(dir, None)?.eq(self)).then_some(())
    }
    fn ask(&mut self, dir: &Path, action: &str, publication: Option<&str>) -> Option<Value> {
        let id = Uuid::new_v4();
        self.pending = Some(Pending {
            id,
            action: action.into(),
            publication: publication.map(String::from),
            issued: now()?,
        });
        self.save(dir)?;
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
        let question=format!("{}本机离线阅读（{channel}）？用户 {} 本机设备 {} 仓库 {} 数据集 {} 来源设备 {} 绑定项目 {}。覆盖已发布和后续全部默认遮盖版本的标题、问答、操作、工具结果和附件引用。不含原始附件、未遮盖原文、模型或远程接口。默认不变，五分钟有效。",verb,c["uid"],c["setup"]["device"],c["setup"]["target"],c["setup"]["dataset"],c["setup"]["device"],c["project"]);
        Some(
            json!({"id":id,"subject":"offlineRead","question":question,"options":[{"value":"cancel","label":"取消"},{"value":"defer","label":"暂缓"},{"value":action,"label":verb}]}),
        )
    }
    fn consume(
        &mut self,
        dir: &Path,
        action: &str,
        publication: Option<&str>,
        answer: (&str, &str),
    ) -> Option<bool> {
        let p = self.pending.take()?;
        if p.id.to_string() != answer.0
            || p.action != action
            || p.publication.as_deref() != publication
        {
            return None;
        }
        self.save(dir)?;
        if now()?.checked_sub(p.issued)? >= 300 {
            return None;
        }
        let choice = if action == "rpc" { "grant" } else { action };
        match answer.1 {
            "cancel" | "defer" => Some(false),
            v if v == choice => Some(true),
            _ => None,
        }
    }
    fn set(&mut self, dir: &Path, grant: bool, rpc: bool) -> Option<()> {
        if Self::load(dir, None)? != *self {
            return None;
        }
        self.epoch = Uuid::new_v4();
        self.granted = grant;
        self.rpc = grant && rpc;
        self.save(dir)
    }
}

fn result(status: &str) -> Value {
    json!({"success":matches!(status,"granted"|"revoked"),"data":{"published":false,"offlineRead":status}})
}

pub fn manage(home: &Path, sync: &str, action: &str, answers: &[(&str, &str)]) -> Option<Value> {
    if !matches!(action, "grant" | "revoke") {
        return None;
    }
    let dir = home.join(".macaron");
    let _home = lock(home).ok()?;
    let _guard = lock(&dir).ok()?;
    let mut s = State::load(&dir, Some(sync))?;
    let mut report = result("unchanged");
    match answers {
        [] => {
            report["confirmations"] = json!([s.ask(&dir, action, None)?]);
            report["error"] = json!("请确认本机阅读范围。");
        }
        [answer] => match s.consume(&dir, action, None, *answer) {
            Some(true) if s.set(&dir, action == "grant", s.rpc).is_some() => {
                return Some(result(if action == "grant" {
                    "granted"
                } else {
                    "revoked"
                }))
            }
            Some(false) => report["error"] = json!("已取消或暂缓。"),
            _ => {
                report = result("failed");
                report["error"] = json!("许可操作失败，请重新核对。");
            }
        },
        _ => return None,
    }
    Some(report)
}

pub(super) fn pending_ids(dir: &Path, sync: &str) -> Option<(String, String)> {
    let pending = State::load(dir, Some(sync))?.pending?;
    Some((pending.publication?, pending.id.to_string()))
}

pub(super) fn discard(dir: &Path, sync: &str, token: &str) -> Option<()> {
    if absent(&offline_path(dir)?).ok()? {
        return Some(());
    }
    // A different project can own the single pending reading question.
    // Its request is independent of this publication decision.
    let mut state = State::load(dir, None)?;
    if state.scope["project"]["syncId"] != sync {
        return Some(());
    }
    if state
        .pending
        .as_ref()
        .and_then(|p| p.publication.as_deref())
        == Some(token)
    {
        state.pending = None;
        state.save(dir)?;
    }
    Some(())
}
pub(super) fn offer(dir: &Path, sync: &str, token: &str, rpc: bool) -> Option<Value> {
    let mut s = State::load(dir, Some(sync))?;
    if s.granted && (!rpc || s.rpc) {
        return None;
    }
    s.ask(dir, if rpc { "rpc" } else { "grant" }, Some(token))
}
pub(super) fn approve(
    dir: &Path,
    sync: &str,
    token: &str,
    rpc: bool,
    answer: (&str, &str),
) -> Option<impl FnOnce() -> bool + use<>> {
    let mut s = State::load(dir, Some(sync))?;
    if !s.consume(dir, if rpc { "rpc" } else { "grant" }, Some(token), answer)? {
        return None;
    }
    let path = dir.to_owned();
    Some(move || s.set(&path, true, rpc).is_some())
}

/// Resolve an authorized project against the published catalog, never the live source.
pub fn read(
    dir: &Path,
    render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
) -> Option<Value> {
    let s = State::load(dir, None)?;
    if !s.granted {
        return None;
    }
    let c = &s.scope["setup"];
    let project = &s.scope["project"];
    let sync = project["syncId"].as_str()?;
    let device = Uuid::parse_str(c["device"].as_str()?).ok()?;
    let store = Local::repository(Path::new(c["target"].as_str()?), dir)?;
    let mut scope = Scope {
        dataset: c["dataset"].as_str()?,
        device,
        sync_id: sync,
        native_project: project["nativeProject"].as_str()?,
        threads: &[],
    };
    let mut ids = std::collections::BTreeSet::new();
    let local = Device::open(Local::open(dir.join("identity")).ok()?).ok()?;
    let name = local.namespace(scope.dataset).ok()?.device_ref();
    let head = store.read_ref(&name).ok()?;
    let mut allowed = Vec::new();
    for version in catalog_at(&store, &scope, &head).ok()?.versions {
        let snapshot = load(&store, &scope, &version).ok()?;
        let permitted = project_readable(&store, &snapshot, &version.snapshot);
        if permitted {
            ids.extend(snapshot.members.into_iter().map(|m| m.thread));
            allowed.push(version);
        }
    }
    let threads: Vec<_> = ids.iter().map(String::as_str).collect();
    scope.threads = &threads;
    let current = || {
        State::load(dir, None).as_ref() == Some(&s)
            && store.read_ref(&name).ok().as_ref() == Some(&head)
    };
    let view = published::Published::new(&store, scope, &threads, &current).restricted(&allowed);
    let config = json!({"target":format!("{}:{}",c["target"],s.epoch),"syncId":sync});
    let report = render(&view, &config, device, s.epoch)?;
    current().then_some(report)
}

/// Native launcher pin. This conveys neither consent nor a reading grant.
pub struct Binding(Value);
impl Binding {
    pub fn pin(dir: &Path, sync: &str, target: &Path) -> Option<Self> {
        if sync == directory::DEFAULT {
            return None;
        }
        let value = scope(dir, sync)?;
        (value["setup"]["target"].as_str()? == target.to_str()?).then_some(Self(value))
    }
    pub fn check(&self, dir: &Path, sync: &str) -> Option<()> {
        (scope(dir, sync)? == self.0).then_some(())
    }
    pub fn consent(&self, dir: &Path, sync: &str, answer: Option<(&str, &str)>) -> Option<Value> {
        let _home = lock(dir.parent()?).ok()?;
        let _guard = lock(dir).ok()?;
        self.check(dir, sync)?;
        let mut state = State::load(dir, Some(sync))?;
        if let Some(a) = answer {
            if !state.consume(dir, "rpc", None, a)? {
                return Some(result("unchanged"));
            }
            state.set(dir, true, true)?;
            return Some(result("granted"));
        }
        let mut report = result("unchanged");
        report["confirmations"] = json!([state.ask(dir, "rpc", None)?]);
        Some(report)
    }
    pub fn read(
        &self,
        dir: &Path,
        sync: &str,
        render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
    ) -> Option<Value> {
        self.check(dir, sync)?;
        let state = State::load(dir, Some(sync))?;
        if !state.granted || !state.rpc {
            return None;
        }
        read(dir, |view, c, device, epoch| {
            if epoch != state.epoch {
                return None;
            }
            render(view, c, device, epoch)
        })
    }
    /// Caller holds the directory lock. No source, task dispatch or confirmation.
    pub fn batch(&self, dir: &Path, sync: &str, id: &str) -> Option<Value> {
        self.check(dir, sync)?;
        let c = &self.0["setup"];
        let device = Device::open(Local::open(dir.join("identity")).ok()?).ok()?;
        let store = Local::repository(Path::new(c["target"].as_str()?), dir)?;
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
        ensure_file(&journal).ok()?;
        let snapshot = crate::journal::Journal::reconcile(&journal, &versions, Some(id))
            .ok()?
            .receipt?;
        let version = versions.iter().find(|v| v.snapshot == snapshot)?;
        formal::verify(&store, &scope, version)?;
        let skipped = load(&store, &scope, version).ok()?.skipped;
        self.check(dir, sync)?;
        (store.read_ref(&name).ok()?==head).then(||json!({"success":skipped==0,"data":{"projectId":sync,"published":true,"snapshotId":snapshot,"manifest":version.manifest,"skipped":skipped}}))
    }
}

pub(super) fn project_readable(store: &dyn ObjectStore, snapshot: &Snapshot, id: &str) -> bool {
    // Old, mask-only writers had neither an original proof nor a
    // completion marker. Fail closed for unlabelled mixed-format data.
    match snapshot.publication {
        Some(Publication::Mask) => true,
        Some(Publication::Original) => false,
        None => {
            snapshot.members.iter().all(|m| m.original.is_none())
                && matches!(store.get(&restore::marker(id)), Err(Storage::Missing))
        }
    }
}
