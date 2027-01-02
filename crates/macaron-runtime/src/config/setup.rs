use macaron_core::storage::local::Platform;
pub const STORAGE_WARNING: &str = "明文存储不加密，有文件访问权的人可直接读取已保存的会话及附件。遮盖仅处理检测命中的内容，请自行保护目录和副本。";

use crate::identity::Device;
use crate::{
    local::{checks::*, Local},
    storage::ObjectStore,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    path::Path,
};
use std::{
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

fn stamp(platform: Platform, path: &Path) -> Result<Value> {
    if (platform.files.absent)(path)? {
        return Ok(Value::Null);
    }
    let m = path.symlink_metadata().map_err(|_| ACCESS)?;
    #[cfg(windows)]
    {
        Ok(json!([
            (platform.files.directory_id)(path)?,
            m.created().map_err(|_| ACCESS)?,
            m.modified().map_err(|_| ACCESS)?
        ]))
    }
    #[cfg(unix)]
    Ok((platform.files.change_stamp)(&m))
}
fn mkdir(platform: Platform, path: &Path) -> Result<()> {
    (platform.files.create_dir)(path).map_err(|_| STATE)?;
    (platform.files.private)(path)
}
fn sync(file: &File) -> Result<()> {
    #[cfg(windows)]
    if file.metadata().map_err(|_| STATE)?.is_dir() {
        return Ok(());
    }
    file.sync_all().map_err(|_| STATE)
}

pub(super) fn uuid(v: &Value) -> Option<Uuid> {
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
    let mut c = json!({"version":2,"target":target,"directory":directory,"dataset":dataset,"device":device,"bound":false,"redaction":"mask"});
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
    if let Some(v) = c.get("git") {
        let endpoint = crate::git::Endpoint::parse(v).ok()?;
        if endpoint.anchor(target.parent()?) != target {
            return None;
        }
        result["git"] = v.clone();
    }
    if let Some(v) = c.get("s3") {
        let endpoint = crate::s3::Endpoint::parse(v).ok()?;
        if c.get("git").is_some() || endpoint.anchor(target.parent()?) != target {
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

#[derive(Clone, Copy)]
pub struct Access<'a> {
    pub platform: Platform,
    pub connection: Option<&'a crate::remote::Connection>,
}

#[derive(Default)]
pub struct Preview {
    pub remote: Option<crate::remote::Endpoint>,
    pub existing: Option<Uuid>,
    pub previous: Option<Uuid>,
}
/// Only the CLI can explicitly request a join or a switch.
pub fn configure_local(
    access: Access<'_>,
    home: &Path,
    source: &Path,
    target: &Path,
    answer: Option<&str>,
    key: Comparison,
    preview: &mut Preview,
) -> Result<Outcome> {
    configure_inner(
        access,
        (home, source),
        Some(target),
        answer,
        key,
        None,
        Some(preview),
    )
}
pub enum Outcome {
    Empty,
    Candidate(String),
    Saved(Value),
    Legacy,
}
pub fn configure(
    access: Access<'_>,
    home: &Path,
    source: &Path,
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
) -> Result<Outcome> {
    configure_inner(access, (home, source), requested, answer, key, None, None)
}

/// Supply a freshly enumerated native candidate. With sync set, only verify
/// the saved mapping. This never grants access to threads or attachments.
/// Recheck before capture and publication, since locks end on return.
pub struct Selection<'a> {
    pub project: &'a crate::capture::Candidate,
    pub sync: Option<&'a str>,
    pub answer: Option<&'a str>,
}

fn lock_config(platform: Platform, dir: &Path) -> Result<File> {
    (platform.files.lock)(dir).map_err(|error| match error {
        UNSAFE => "HOME 下的 .macaron 配置目录须归当前用户所有，Unix 权限为 0700，Windows 须有私有且可继承的 NTFS ACL。",
        other => other,
    })
}

// Hold the same configuration lock across token consumption, native
// enumeration and save. An unavailable source cannot resurrect a reply.
fn begin(
    platform: Platform,
    home: &Path,
    answer: Option<&str>,
    requested: Option<&Path>,
) -> Result<(File, Option<String>)> {
    let mut previous = None;
    let dir = home.join(".macaron");
    let guard = lock_config(platform, &dir)?;
    // Never invalidate another launcher's prompt before checking its target.
    if let Some(target) = requested {
        let saved = (platform.files.read_setup)(&dir.join("setup.json"))?;
        if saved["target"].as_str().map(Path::new).map(Path::as_os_str) != Some(target.as_os_str())
        {
            return Err(STALE);
        }
    }
    let pending = dir.join("bind.pending");
    if let Some(answer) = answer {
        let (id, action) = answer.split_once('=').ok_or(STALE)?;
        verify_pending(platform, &pending, id)?;
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
        if action == "cancel" {
            return Err("已暂缓绑定，原确认项已失效。");
        }
        if !matches!(action, "bind" | "create") {
            return Err(STALE);
        }
    } else if !(platform.files.absent)(&pending)? {
        (platform.files.ensure_file)(&pending)?;
        previous = Some(fs::read_to_string(&pending).map_err(|_| STATE)?);
        fs::remove_file(pending).map_err(|_| STATE)?;
        sync(&guard)?;
    }
    Ok((guard, previous))
}

pub fn bind_project(
    access: Access<'_>,
    home: &Path,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    bind_project_at(access, home, None, key, answer, enumerate)
}
/// Native services pin the launch target for proposals, replies and cancellation.
pub fn bind_project_at(
    access: Access<'_>,
    home: &Path,
    requested: Option<&Path>,
    key: Comparison,
    answer: Option<&str>,
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<Outcome> {
    bind_pairs(access, home, requested, key, answer, &[], enumerate).map(|v| v.0)
}
pub fn bind_pairs(
    access: Access<'_>,
    home: &Path,
    requested: Option<&Path>,
    key: Comparison,
    answer: Option<&str>,
    pairs: &[(&str, &str)],
    enumerate: impl FnOnce() -> Result<(std::path::PathBuf, crate::capture::Candidate)>,
) -> Result<(Outcome, Value)> {
    let review = std::cell::Cell::new(Value::Null);
    let (guard, previous) = begin(access.platform, home, answer, requested)?;
    let (source, project) = enumerate()?;
    let choice = Selection {
        project: &project,
        sync: None,
        answer,
    };
    match configure_inner(
        access,
        (home, &source),
        None,
        None,
        key,
        Some((choice, guard, pairs, Some((&review, previous.as_deref())))),
        None,
    )? {
        Outcome::Empty | Outcome::Legacy => Err("请先用 setup 初始化本机 Local 仓库。"),
        result => Ok((result, review.into_inner())),
    }
}

fn verify_pending(platform: Platform, path: &Path, id: &str) -> Result<()> {
    (platform.files.ensure_file)(path).map_err(|_| STALE)?;
    if fs::read_to_string(path).map_err(|_| STALE)? != id {
        return Err(STALE);
    }
    Ok(())
}

pub fn select(
    access: Access<'_>,
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
) -> Result<Outcome> {
    if choice.sync.is_some() && choice.answer.is_some() {
        return Err(STALE);
    }
    let platform = access.platform;
    let guard = if choice.sync.is_some() {
        lock_config(platform, &home.join(".macaron"))?
    } else {
        begin(platform, home, choice.answer, None)?.0
    };
    selected(access, home, source, key, choice, guard)
}

fn selected(
    access: Access<'_>,
    home: &Path,
    source: &Path,
    key: Comparison,
    choice: Selection<'_>,
    guard: File,
) -> Result<Outcome> {
    match configure_inner(
        access,
        (home, source),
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

type BindingReview<'a> = (&'a std::cell::Cell<Value>, Option<&'a str>);
type LockedSelection<'a> = (
    Selection<'a>,
    File,
    &'a [(&'a str, &'a str)],
    Option<BindingReview<'a>>,
);
mod capacity;
pub use capacity::capacity;
mod configuration;
use configuration::configure_inner;
mod projects;
use projects::Context;
pub(crate) use projects::{live_roots, project_id, sorted};
/// Pin the configuration lock through the last observation. Recheck directory
/// identities and the saved grant before every history request.
pub fn preview<T: crate::provider::Native>(
    access: Access<'_>,
    home: &Path,
    source: &Path,
    key: Comparison,
    sync: &str,
    client: &T,
) -> std::result::Result<Value, crate::capture::Gap> {
    use crate::capture::{Candidate, Gap};
    let platform = access.platform;
    let Outcome::Saved(config) =
        configure(access, home, source, None, None, key).map_err(|_| Gap::InvalidScope)?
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
    let guard = (platform.files.lock)(&dir).map_err(|_| Gap::InvalidScope)?;
    let project = client.preview_project(id, &|row| {
        let roots = live_roots(row).ok_or(Gap::Changed)?;
        if json!(roots) != binding["roots"] {
            return Err(Gap::Changed);
        }
        let project = Candidate {
            id: id.into(),
            name: row["name"].as_str().ok_or(Gap::Changed)?.into(),
            roots,
        };
        if (platform.files.directory_id)(&dir).map_err(|_| Gap::Changed)?
            != (platform.files.handle_id)(&guard).map_err(|_| Gap::Changed)?
        {
            return Err(Gap::Changed);
        }
        let selected = selected(
            access,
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
pub fn matches_root(platform: Platform, roots: &[String], requested: &str) -> bool {
    let [root] = roots else { return false };
    (platform.files.same_root)(Path::new(root), Path::new(requested))
}

pub fn comparison_key(
    platform: Platform,
    dir: &Path,
    uid: u32,
    new: bool,
    binding: &Value,
) -> Option<[u8; 32]> {
    let path = comparison_path(dir, binding)?;
    let checksum = |k: &[u8]| {
        crate::objects::ObjectRef::seal(&[binding.to_string().as_bytes(), k].concat()).sha256
    };
    if new {
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).ok()?;
        let mut file = (platform.files.create_file)(&path).ok()?;
        file.write_all(&secret).ok()?;
        file.write_all(&checksum(&secret)).ok()?;
        file.sync_all().ok()?;
        #[cfg(unix)]
        fs::File::open(dir).ok()?.sync_all().ok()?;
    }
    (platform.files.private_path)(&path, uid, false)?;
    let bytes: [u8; 64] = fs::read(path).ok()?.try_into().ok()?;
    let (secret, check) = bytes.split_at(32);
    (checksum(secret) == check).then_some(secret.try_into().ok()?)
}
pub mod writer;
