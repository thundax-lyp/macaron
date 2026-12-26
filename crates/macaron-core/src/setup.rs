use crate::identity::Device;
use crate::{
    local::{checks::*, Local},
    storage::ObjectStore,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::{
    fs::{self, File},
    path::Path,
};
use std::{
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

fn stamp(path: &Path) -> Result<Value> {
    if absent(path)? {
        return Ok(Value::Null);
    }
    let m = path.symlink_metadata().map_err(|_| ACCESS)?;
    #[cfg(windows)]
    {
        Ok(json!([
            directory_id(path)?,
            m.created().map_err(|_| ACCESS)?,
            m.modified().map_err(|_| ACCESS)?
        ]))
    }
    #[cfg(unix)]
    Ok(json!([m.dev(), m.ino(), m.ctime(), m.ctime_nsec()]))
}
fn mkdir(path: &Path) -> Result<()> {
    let builder = &mut fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(path).map_err(|_| STATE)?;
    private(path)
}
fn sync(file: &File) -> Result<()> {
    #[cfg(windows)]
    if file.metadata().map_err(|_| STATE)?.is_dir() {
        return Ok(());
    }
    file.sync_all().map_err(|_| STATE)
}

fn uuid(v: &Value) -> Option<Uuid> {
    Uuid::parse_str(v.as_str()?).ok().filter(|id| !id.is_nil())
}
fn primary(c: &Value) -> Option<Uuid> {
    match c["version"].as_u64()? {
        2 => uuid(&c["dataset"]),
        3 => uuid(&c["primary"]),
        _ => None,
    }
}
fn config(first: Uuid, target: &Path, directory: [u64; 2], dataset: Uuid, device: Uuid) -> Value {
    let mut c = json!({"version":2,"target":target,"directory":directory,"dataset":dataset,"encrypted":false,"device":device,"bound":false,"redaction":"mask"});
    if first != dataset {
        c["version"] = json!(3);
        c["primary"] = json!(first);
    }
    c
}
pub(crate) fn expected(
    c: &Value,
    target: &Path,
    directory: [u64; 2],
    dataset: Uuid,
    device: Uuid,
) -> Option<Value> {
    let mut result = config(primary(c)?, target, directory, dataset, device);
    result["encrypted"] = json!(c["encrypted"].as_bool()?);
    if let Some(v) = c.get("git") {
        let endpoint = crate::git::Endpoint::parse(v).ok()?;
        if endpoint.anchor(target.parent()?) != target || result["encrypted"] != false {
            return None;
        }
        result["git"] = v.clone();
    }
    if let Some(v) = c.get("s3") {
        let endpoint = crate::s3::Endpoint::parse(v).ok()?;
        if c.get("git").is_some()
            || endpoint.anchor(target.parent()?) != target
            || result["encrypted"] != false
        {
            return None;
        }
        result["s3"] = v.clone();
    }
    Some(result)
}
pub(crate) fn state_path(dir: &Path, c: &Value, name: &str) -> Option<std::path::PathBuf> {
    let id = uuid(&c["dataset"])?;
    Some(if primary(c)? == id {
        dir.join(name)
    } else {
        dir.join(format!("{name}-{id}"))
    })
}
pub fn comparison_path(dir: &Path, c: &Value) -> Option<std::path::PathBuf> {
    if c["version"] == 3 {
        state_path(dir, c, "comparison")
    } else {
        Some(dir.join("comparison"))
    }
}

pub const INPUT_REQUIRED: &str = "请通过本机凭证页面解锁或创建加密仓库。";
#[derive(Default)]
pub struct Preview {
    pub remote: Option<crate::remote::Endpoint>,
    pub encrypted: bool,
    pub input: Option<crate::vault::Input>,
    pub existing: Option<Uuid>,
    pub previous: Option<Uuid>,
}
/// Only the CLI can explicitly request a join or a switch.
pub fn configure_local(
    home: &Path,
    source: &Path,
    target: &Path,
    answer: Option<&str>,
    key: Comparison,
    preview: &mut Preview,
) -> Result<Outcome> {
    configure_inner(home, source, Some(target), answer, key, None, Some(preview))
}
pub enum Outcome {
    Empty,
    Candidate(String),
    Saved(Value),
    Legacy,
}
pub fn configure(
    home: &Path,
    source: &Path,
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
) -> Result<Outcome> {
    configure_inner(home, source, requested, answer, key, None, None)
}

/// Supply a freshly enumerated native candidate. With sync set, only verify
/// the saved mapping. This never grants access to threads or attachments.
/// Recheck before capture and publication, since locks end on return.
pub struct Selection<'a> {
    pub project: &'a crate::capture::Candidate,
    pub sync: Option<&'a str>,
    pub answer: Option<&'a str>,
}

fn lock_config(dir: &Path) -> Result<File> {
    lock(dir).map_err(|error| match error {
        UNSAFE => "HOME 下的 .macaron 配置目录须归当前用户所有，Unix 权限为 0700，Windows 须有私有且可继承的 NTFS ACL。",
        other => other,
    })
}

// Hold the same configuration lock across token consumption, native
// enumeration and save. An unavailable source cannot resurrect a reply.
fn begin(home: &Path, answer: Option<&str>, requested: Option<&Path>) -> Result<File> {
    let dir = home.join(".macaron");
    let guard = lock_config(&dir)?;
    // Never invalidate another launcher's prompt before checking its target.
    if let Some(target) = requested {
        let saved = read_setup(&dir.join("setup.json"))?;
        if saved["target"].as_str().map(Path::new).map(Path::as_os_str) != Some(target.as_os_str())
        {
            return Err(STALE);
        }
    }
    let pending = dir.join("bind.pending");
    if let Some(answer) = answer {
        let (id, action) = answer.split_once('=').ok_or(STALE)?;
        verify_pending(&pending, id)?;
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
        if action == "cancel" {
            return Err("已暂缓绑定，原确认项已失效。");
        }
        if action != "bind" {
            return Err(STALE);
        }
    } else if !absent(&pending)? {
        ensure_file(&pending)?;
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
    }
    Ok(guard)
}

pub fn bind_project(
    home: &Path,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    bind_project_at(home, None, key, answer, enumerate)
}
/// Native services pin the launch target for proposals, replies and cancellation.
pub fn bind_project_at(
    home: &Path,
    requested: Option<&Path>,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    bind_pairs(home, requested, key, answer, &[], enumerate).map(|v| v.0)
}
pub fn bind_pairs(
    home: &Path,
    requested: Option<&Path>,
    key: Comparison,
    answer: Option<&str>,
    pairs: &[(&str, &str)],
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<(Outcome, Value)> {
    let review = std::cell::Cell::new(Value::Null);
    let guard = begin(home, answer, requested)?;
    let (source, project) = enumerate()?;
    let choice = Selection {
        project: &project,
        sync: None,
        answer,
    };
    match configure_inner(
        home,
        &source,
        None,
        None,
        key,
        Some((choice, guard, pairs, Some(&review))),
        None,
    )? {
        Outcome::Empty | Outcome::Legacy => Err("请先用 setup 初始化本机 Local 仓库。"),
        result => Ok((result, review.into_inner())),
    }
}

fn verify_pending(path: &Path, id: &str) -> Result<()> {
    ensure_file(path).map_err(|_| STALE)?;
    if fs::read_to_string(path).map_err(|_| STALE)? != id {
        return Err(STALE);
    }
    Ok(())
}

pub fn select(
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
) -> Result<Outcome> {
    if choice.sync.is_some() && choice.answer.is_some() {
        return Err(STALE);
    }
    let guard = if choice.sync.is_some() {
        lock_config(&home.join(".macaron"))?
    } else {
        begin(home, choice.answer, None)?
    };
    selected(home, source, key, choice, guard)
}

fn selected(
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
    guard: File,
) -> Result<Outcome> {
    match configure_inner(
        home,
        source,
        None,
        None,
        key,
        Some((choice, guard, &[], None)),
        None,
    )? {
        Outcome::Empty | Outcome::Legacy => Err("请先用 setup 初始化本机 Local 仓库。"),
        result => Ok(result),
    }
}

type LockedSelection<'a> = (
    Selection<'a>,
    File,
    &'a [(&'a str, &'a str)],
    Option<&'a std::cell::Cell<Value>>,
);
fn configure_inner(
    home: &Path,
    source: &Path,
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
    selection: Option<LockedSelection<'_>>,
    preview: Option<&mut Preview>,
) -> Result<Outcome> {
    let home_lock = lock(home).map_err(|error| match error {
        UNSAFE => "HOME 须为当前用户所有的规范绝对目录，Unix 权限为 0700，Windows 须有私有且可继承的 NTFS ACL。请使用独立的私有 HOME。",
        other => other,
    })?;
    let dir = home.join(".macaron");
    if !source.is_absolute() || crate::local::overlap(source, &dir) || home.to_str().is_none() {
        return Err(UNSAFE);
    }
    // A missing leaf cannot be canonicalized. Under HOME reserve all
    // ASCII case variants and fail closed on unknown Unicode equivalences.
    if source.parent() == Some(home) {
        let leaf = source.file_name().and_then(|n| n.to_str()).ok_or(UNSAFE)?;
        if leaf.eq_ignore_ascii_case(".macaron") || (!leaf.is_ascii() && absent(source)?) {
            return Err(UNSAFE);
        }
    }
    let mut config_lock = if let Some((_, guard, _, _)) = &selection {
        Some(guard.try_clone().map_err(|_| STATE)?)
    } else if absent(&dir)? {
        None
    } else {
        Some(lock_config(&dir)?)
    };
    let path = dir.join("setup.json");
    let identity = dir.join("identity");
    #[cfg(windows)]
    let owner = 0;
    #[cfg(unix)]
    let owner = home_lock.metadata().map_err(|_| ACCESS)?.uid();
    let open = |p: &Path| Local::open(p).map_err(|_| STATE);
    if config_lock.is_some() && !absent(&dir.join("local.json"))? {
        if requested.is_some() || !absent(&path)? {
            return Err(STATE);
        }
        return Ok(Outcome::Legacy);
    }
    let saved = if config_lock.is_some() && !absent(&path)? {
        Some(read_setup(&path)?)
    } else {
        if config_lock.is_some() && !open(&dir)?.is_empty().map_err(|_| STATE)? {
            return Err(STATE);
        }
        None
    };
    let previous = if let Some(c) = &saved {
        let p = Path::new(c["target"].as_str().ok_or(STATE)?);
        let dataset = uuid(&c["dataset"]).ok_or(STATE)?;
        let device = uuid(&c["device"]).ok_or(STATE)?;
        let recorded: [u64; 2] =
            serde_json::from_value(c["directory"].clone()).map_err(|_| STATE)?;
        if expected(c, p, recorded, dataset, device).as_ref() != Some(c) {
            return Err(STATE);
        }
        Some((p, dataset, device))
    } else {
        None
    };
    let Some(target) = requested.or_else(|| previous.map(|v| v.0)) else {
        return Ok(Outcome::Empty);
    };
    let switching = previous.is_some_and(|v| v.0.as_os_str() != target.as_os_str());
    if switching && preview.is_none() {
        return Err(STALE);
    }
    let endpoint = preview.as_ref().and_then(|p| p.remote.as_ref()).cloned();
    if requested.is_some()
        && target.parent() == Some(home)
        && endpoint.is_none()
        && target.file_name().is_some_and(|n| {
            let name = n.to_string_lossy();
            name.strip_prefix(".macaron-git-")
                .or_else(|| name.strip_prefix(".macaron-s3-"))
                .is_some_and(|suffix| {
                    suffix.len() == 64 && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
    {
        return Err(STATE);
    }
    if let Some(e) = &endpoint {
        if !e.separate(source)
            || !e.separate(&dir)
            || !e.separate(target)
            || e.anchor(home) != target
            || preview.as_ref().is_some_and(|p| p.encrypted)
        {
            return Err(STATE);
        }
    }
    let incoming = endpoint.is_some() && (previous.is_none() || switching);
    let git = if incoming {
        if crate::local::overlap(target, source) {
            return Err(STATE);
        }
        let g = crate::remote::Store::connect(endpoint.as_ref().ok_or(STATE)?)?;
        if !absent(target)? {
            let (anchor, _) = checked_target(home, source, target)?;
            if !matches!(crate::storage::probe(&anchor).map_err(|_|STATE)?,crate::storage::Repository::Plain(id) if Some(id)==g.dataset())
            {
                return Err(STATE);
            }
        }
        Some(g)
    } else {
        None
    };
    let probe_root = git.as_ref().map_or(target, |g| g.view());
    let (mut local, guard) = checked_target(home, source, probe_root)?;

    target.to_str().ok_or(UNSAFE)?;
    let target_id = handle_id(&guard)?;
    let encrypted = preview.as_ref().is_some_and(|p| p.encrypted);
    let verify = |store: &Local, dataset: Uuid, id: Uuid, c: &Value| -> Result<Outcome> {
        ensure_files(target)?;
        let _identity_lock = lock(&identity)?;
        ensure_file(&comparison_path(&dir, c).ok_or(STATE)?)?;
        ensure_files(&identity)?;
        let device = Device::open(open(&identity)?).map_err(|_| STATE)?;
        let (object, bytes) = metadata(dataset);
        let reference = store.read_ref("repository").map_err(|_| STATE)?;
        if reference.version != 1
            || reference.object != object
            || if c["encrypted"] == true {
                crate::vault::Header::read(store, dataset).is_err()
            } else {
                store.get(&object).map_err(|_| STATE)? != bytes
            }
            || device.source().id() != id
        {
            return Err(STATE);
        }
        key(&dir, owner, false, c).ok_or(STATE)?;
        drop(_identity_lock);
        let dataset_name = dataset.to_string();
        if let Some((choice, _, pairs, review)) = &selection {
            if c["encrypted"] == true {
                let mut check = open(target)?;
                check.attach(&dir, c)?;
            }
            let context = Context {
                home,
                source,
                target,
                dataset: &dataset_name,
                device: id,
            };
            return context.apply(choice, pairs, *review);
        }
        let bindings = crate::binding::Settings::open(&identity, &dataset_name, &[])
            .map_err(|_| STATE)?
            .bindings();
        Ok(Outcome::Saved(
            json!({"configured":true,"storage":if c.get("s3").is_some(){"s3"}else if c.get("git").is_some(){"git"}else{"local"},"repository":dataset,"encrypted":c["encrypted"],"device":id,"bound":!bindings.is_empty(),"bindings":bindings,"redaction":"mask"}),
        ))
    };
    if let (Some(c), Some((_, dataset, id))) = (&saved, previous) {
        if !switching {
            if requested.is_some()
                && c.get("git").or_else(|| c.get("s3")).cloned()
                    != endpoint.as_ref().map(|e| json!(e))
            {
                return Err(STATE);
            }
            if c.get("git").is_some() || c.get("s3").is_some() {
                crate::remote::Store::configured(c)?;
            }
            if requested.is_some() && c["encrypted"] != encrypted
                || answer.is_some()
                || c["directory"] != json!(target_id)
            {
                return Err(STALE);
            }
            return verify(&local, dataset, id, c);
        }
        ensure_file(&comparison_path(&dir, c).ok_or(STATE)?)?;
        key(&dir, owner, false, c).ok_or(STATE)?;
        let _lock = lock(&identity)?;
        ensure_files(&identity)?;
        if Device::open(open(&identity)?)
            .map_err(|_| STATE)?
            .source()
            .id()
            != id
        {
            return Err(STATE);
        }
    }
    use crate::storage::{probe, Repository};
    let existing = match probe(&local).map_err(|_| ACCESS)? {
        Repository::Empty => None,
        Repository::Plain(id) if preview.is_some() && !encrypted => {
            ensure_files(probe_root)?;
            if previous.is_some_and(|v| v.1 == id) {
                return Err(STALE);
            }
            Some(id)
        }
        Repository::Locked if encrypted => {
            ensure_files(target)?;
            let r = local.read_ref("repository").map_err(|_| STATE)?;
            let crate::storage::Key::Named(name) = r.object else {
                return Err(STATE);
            };
            let id = Uuid::parse_str(&name).map_err(|_| STATE)?;
            crate::vault::Header::read(&local, id)?;
            if previous.is_some_and(|v| v.1 == id) {
                return Err(STALE);
            }
            Some(id)
        }
        Repository::Locked => return Err("已有加密仓库处于锁定状态，无法以明文加入。"),
        _ => return Err("目录非空，无法确认已有仓库，禁止初始化。"),
    };
    let mut input = None;
    if let Some(p) = preview {
        input = p.input.take();
        p.existing = existing;
        p.previous = previous.map(|v| v.1);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| STALE)?
        .as_secs();
    let token = |time: u64| -> Result<String> {
        let mut plan = json!([
            "local-mask-v3",
            encrypted,
            saved,
            existing,
            time,
            home,
            stamp(home)?,
            stamp(&dir)?,
            source.to_str().ok_or(UNSAFE)?,
            stamp(source)?,
            target,
            stamp(target)?
        ]);
        if let Some(g) = &git {
            plan = json!(["git-v1", plan, g.base(), endpoint]);
        }
        Ok(format!("{time}-{:x}", Sha256::digest(plan.to_string())))
    };
    let Some(answer) = answer else {
        return Ok(Outcome::Candidate(token(now)?));
    };
    let id = answer.strip_suffix("=save").ok_or(STALE)?;
    let (issued, digest) = id.split_once('-').ok_or(STALE)?;
    let time = issued.parse::<u64>().map_err(|_| STALE)?;
    if !(now.saturating_sub(300)..=now).contains(&time)
        || issued != time.to_string()
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(STALE);
    }
    if id != token(time)? {
        return Ok(Outcome::Candidate(token(now)?));
    }
    let dataset = existing.unwrap_or_else(Uuid::new_v4);
    let (object, mut bytes) = metadata(dataset);
    if encrypted {
        let input = input.ok_or(INPUT_REQUIRED)?;
        if existing.is_some() {
            input.check(&local, dataset)?
        } else {
            bytes = input.enroll(dataset)?
        }
    }
    let (mut local, guard, target_id, existing) = if let Some(g) = git.as_ref() {
        if existing.is_none() {
            local
                .initialize_empty(&guard, &object, &bytes)
                .map_err(|_| STATE)?;
            g.initialize()?;
        }
        let new = absent(target)?;
        if new {
            mkdir(target)?;
        }
        let (mut anchor, file) = checked_target(home, source, target)?;
        let stamp = handle_id(&file)?;
        if new {
            anchor
                .initialize_empty(&file, &object, &bytes)
                .map_err(|_| STATE)?;
        }
        (anchor, file, stamp, Some(dataset))
    } else {
        (local, guard, target_id, existing)
    };
    if config_lock.is_none() {
        mkdir(&dir)?;
        config_lock = Some(lock_config(&dir)?);
        sync(&home_lock)?;
    }
    let config_lock = config_lock.ok_or(STATE)?;
    let (first, id) = if let Some(c) = &saved {
        (primary(c).ok_or(STATE)?, uuid(&c["device"]).ok_or(STATE)?)
    } else {
        mkdir(&identity)?;
        let device = Device::initialize(open(&identity)?).map_err(|_| STATE)?;
        (dataset, device.source().id())
    };
    let mut c = config(first, target, target_id, dataset, id);
    c["encrypted"] = json!(encrypted);
    if let Some(e) = endpoint {
        c[e.name()] = json!(e);
    }
    // Only the original dataset uses the unsuffixed v2 files.
    let comparison = comparison_path(&dir, &c).ok_or(STATE)?;
    let new = absent(&comparison)?;
    if new
        && switching
        && (dataset == first
            || !absent(&state_path(&dir, &c, "publication.journal").ok_or(STATE)?)?
            || !absent(&state_path(&dir, &c, "offline.json").ok_or(STATE)?)?)
    {
        return Err(STATE);
    }
    key(&dir, owner, new, &c).ok_or(STATE)?;
    let pending = if switching {
        dir.join(format!("pending-{}", Uuid::new_v4()))
    } else {
        dir.join("pending")
    };
    let mut options = File::options();
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options
        .create_new(true)
        .write(true)
        .open(&pending)
        .map_err(|_| STATE)?;
    file.write_all(c.to_string().as_bytes())
        .map_err(|_| STATE)?;
    sync(&file)?;
    sync(&config_lock)?;
    if directory_id(target)? != target_id {
        return Err(STALE);
    }
    private(target)?;
    writable_local(&guard, target)?;
    if existing.is_none() {
        local
            .initialize_empty(&guard, &object, &bytes)
            .map_err(|_| STATE)?;
    }
    let result = verify(&local, dataset, id, &c)?;
    drop(file);
    if read_setup(&pending)? != c || directory_id(target)? != target_id {
        return Err(STALE);
    }
    // Readers hold the configuration lock and resolve all files through this pointer.
    if let Some(old) = saved {
        if read_setup(&path)? != old {
            return Err(STALE);
        }
        #[cfg(unix)]
        fs::rename(&pending, &path).map_err(|_| STATE)?;
        #[cfg(windows)]
        crate::local::ntfs::replace(&pending, &path).map_err(|_| STATE)?;
    } else {
        rename_exclusive(&pending, &path).map_err(|_| STATE)?;
    }
    sync(&config_lock).map_err(|_| "配置已提交，持久化未确认，请用 setup --json 核对。")?;
    Ok(result)
}

struct Context<'a> {
    home: &'a Path,
    source: &'a Path,
    target: &'a Path,
    dataset: &'a str,
    device: Uuid,
}

pub(crate) fn sorted(mut roots: Vec<String>) -> Option<Vec<String>> {
    roots.sort();
    (!roots.is_empty() && !roots.windows(2).any(|w| w[0] == w[1])).then_some(roots)
}
pub(crate) fn live_roots(row: &Value) -> Option<Vec<String>> {
    sorted(
        row["roots"]
            .as_array()?
            .iter()
            .map(|r| Some(r["path"].as_str()?.to_owned()))
            .collect::<Option<_>>()?,
    )
}
pub(crate) fn project_id(
    dataset: &str,
    device: Uuid,
    id: &str,
    host: &Path,
    roots: &[String],
) -> Result<String> {
    let mut ids = roots
        .iter()
        .map(|p| fingerprint(Path::new(p)).map_err(|_| "项目目录不可用，请核对挂载和路径。"))
        .collect::<Result<Vec<_>>>()?;
    let scope = if ids.len() == 1 {
        json!([
            "local-project-v1",
            dataset,
            device,
            id,
            fingerprint(host)?,
            ids.remove(0)
        ])
    } else {
        json!([
            "local-project-v2",
            dataset,
            device,
            id,
            fingerprint(host)?,
            ids
        ])
    };
    Ok(format!("{:x}", Sha256::digest(scope.to_string())))
}
impl Context<'_> {
    fn apply(
        &self,
        selection: &Selection<'_>,
        pairs: &[(&str, &str)],
        review: Option<&std::cell::Cell<Value>>,
    ) -> Result<Outcome> {
        use crate::binding::{Candidate, Choice, Policy, Root, Settings};
        let p = selection.project;
        let roots = sorted(p.roots.clone()).ok_or(STALE)?;
        let dir = self.home.join(".macaron");
        private(self.source)?;
        let identity = dir.join("identity");
        let pending = dir.join("bind.pending");
        if roots.iter().any(|root| {
            [&dir, self.source, self.target]
                .iter()
                .any(|other| crate::local::overlap(Path::new(root), other))
        }) {
            return Err(UNSAFE);
        }
        let digest = |v: Value| format!("{:x}", Sha256::digest(v.to_string()));
        let scope = || project_id(self.dataset, self.device, &p.id, self.source, &roots);
        let sync = scope()?;
        let grants: Vec<_> = roots
            .iter()
            .map(|path| Candidate {
                native_id: p.id.clone(),
                name: p.name.clone(),
                target: path.into(),
            })
            .collect();
        let open = || Settings::open(&identity, self.dataset, &grants).map_err(|_| STATE);
        let mut settings = open()?;
        let previous = settings.aliases(&sync);
        let mut aliases = previous.clone();
        for &(from, to) in pairs {
            if !roots.iter().any(|p| p == to) || !crate::backup::restore::source_valid(from) {
                return Err(STALE);
            }
            aliases.insert(from.into(), to.into());
        }
        if !pairs.is_empty()
            && !settings.bindings().iter().any(|b| b["syncId"] == sync)
            && sorted(pairs.iter().map(|p| p.1.to_owned()).collect()).as_ref() != Some(&roots)
        {
            return Err(STALE);
        }
        if let Some(review) = review {
            review.set(json!({"previous":previous,"mappings":aliases,"roots":roots}));
        }
        let bound = |s: &Settings<'_>| -> Result<bool> {
            for path in &roots {
                let key = Root {
                    sync_id: &sync,
                    source: self.device,
                    path,
                };
                if !matches!(s.resolve(key,"",Policy::ExplicitOnly).map_err(|_|STATE)?,Choice::Bound(c) if c.target==Path::new(path))
                {
                    return Ok(false);
                }
            }
            Ok(s.aliases(&sync) == aliases)
        };
        let mut data = json!({"syncId":sync,"nativeProject":p.id,"roots":roots,"redaction":"mask","collectionAuthorized":false});
        if !aliases.is_empty() {
            data["mappings"] = json!(aliases);
        }
        if let Some(id) = selection.sync {
            if id != sync || !bound(&settings)? || selection.answer.is_some() {
                return Err(STALE);
            }
            return Ok(Outcome::Saved(data));
        }
        if bound(&settings)? {
            return if selection.answer.is_none() {
                Ok(Outcome::Saved(data))
            } else {
                Err(STALE)
            };
        }
        if settings
            .bindings()
            .iter()
            .any(|b| b["nativeProject"] == p.id && b["syncId"] != sync)
        {
            return Err(STALE);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| STALE)?
            .as_secs();
        let token = |time: u64, nonce: &str| -> Result<String> {
            let hash = digest(json!([
                "bind-mask-v1",
                nonce,
                time,
                data,
                p.name,
                settings.revision(),
                fingerprint(self.target)?,
                fingerprint(&identity)?
            ]));
            Ok(format!("{time}-{nonce}-{hash}"))
        };
        let Some(answer) = selection.answer else {
            let id = token(now, &Uuid::new_v4().simple().to_string())?;
            let mut options = File::options();
            #[cfg(unix)]
            options.mode(0o600);
            let mut file = options
                .create_new(true)
                .write(true)
                .open(&pending)
                .map_err(|_| STATE)?;
            file.write_all(id.as_bytes()).map_err(|_| STATE)?;
            file.sync_all().map_err(|_| STATE)?;
            #[cfg(unix)]
            File::open(&dir)
                .and_then(|d| d.sync_all())
                .map_err(|_| STATE)?;
            return Ok(Outcome::Candidate(id));
        };
        let id = answer.strip_suffix("=bind").ok_or(STALE)?;
        let time = id
            .split_once('-')
            .ok_or(STALE)?
            .0
            .parse()
            .map_err(|_| STALE)?;
        if !(now.saturating_sub(300)..=now).contains(&time)
            || token(time, id.split('-').nth(1).ok_or(STALE)?)? != id
            || scope()? != sync
        {
            return Err(STALE);
        }
        settings
            .local_roots(&sync, self.device, aliases.clone())
            .map_err(|_| STATE)?;
        if !bound(&open()?)? || scope()? != sync {
            return Err(STATE);
        }
        Ok(Outcome::Saved(data))
    }
}

/// Pin the configuration lock through the last observation. Recheck directory
/// identities and the saved grant before every history request.
pub fn preview<T: crate::provider::Transport>(
    home: &Path,
    source: &Path,
    key: Comparison,
    sync: &str,
    client: &crate::provider::Client<T>,
) -> std::result::Result<Value, crate::capture::Gap> {
    use crate::capture::{Candidate, Gap};
    let Outcome::Saved(config) =
        configure(home, source, None, None, key).map_err(|_| Gap::InvalidScope)?
    else {
        return Err(Gap::InvalidScope);
    };
    let mut matches = config["bindings"]
        .as_array()
        .ok_or(Gap::InvalidScope)?
        .iter()
        .filter(|b| b["syncId"] == sync);
    let binding = matches.next().ok_or(Gap::InvalidScope)?;
    if matches.next().is_some() {
        return Err(Gap::InvalidScope);
    }
    let id = binding["nativeProject"].as_str().ok_or(Gap::InvalidScope)?;
    let dir = home.join(".macaron");
    let guard = lock(&dir).map_err(|_| Gap::InvalidScope)?;
    let project = client.preview_project(id, |row| {
        let roots = live_roots(row).ok_or(Gap::Changed)?;
        if json!(roots) != binding["roots"] {
            return Err(Gap::Changed);
        }
        let project = Candidate {
            id: id.into(),
            name: row["name"].as_str().ok_or(Gap::Changed)?.into(),
            roots,
        };
        if directory_id(&dir).map_err(|_| Gap::Changed)?
            != handle_id(&guard).map_err(|_| Gap::Changed)?
        {
            return Err(Gap::Changed);
        }
        let selected = selected(
            home,
            source,
            key,
            Selection {
                project: &project,
                sync: Some(sync),
                answer: None,
            },
            guard.try_clone().map_err(|_| Gap::Changed)?,
        )
        .map_err(|_| Gap::InvalidScope)?;
        if !matches!(selected, Outcome::Saved(_)) {
            return Err(Gap::InvalidScope);
        }
        Ok(())
    })?;
    let mut counts = [0usize; 4];
    let mut turns = 0;
    let mut archived = 0;
    for h in &project.threads {
        archived += usize::from(h.archived == Some(true));
        turns += h.turns.len();
        for entry in h.entries.iter().flatten() {
            counts[match entry["item"]["type"].as_str() {
                Some("userMessage") => 0,
                Some("agentMessage") => 1,
                Some(
                    "commandExecution" | "mcpToolCall" | "dynamicToolCall" | "webSearch"
                    | "fileChange",
                ) => 2,
                _ => 3,
            }] += 1;
        }
    }
    Ok(
        json!({"active":project.threads.len()-archived,"archived":archived,"turns":turns,"users":counts[0],"answers":counts[1],"tools":counts[2],"other":counts[3],"items":counts.iter().sum::<usize>()}),
    )
}

/// Codex project/list returns drive paths even if project/create received a
/// verbatim path. Accept that spelling only for the same canonical directory.
pub fn matches_root(roots: &[String], requested: &str) -> bool {
    let [root] = roots else { return false };
    if root == requested {
        return true;
    }
    #[cfg(windows)]
    {
        use crate::local::ntfs;
        let (a, b) = (Path::new(root), Path::new(requested));
        ntfs::canonical(a)
            && ntfs::canonical(b)
            && a.canonicalize()
                .is_ok_and(|full| b.canonicalize().is_ok_and(|other| full == other))
    }
    #[cfg(not(windows))]
    false
}
