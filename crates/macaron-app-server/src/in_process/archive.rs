//! Local M1. Pre-provisioned private directories, stable ancestors and cooperative
//! writers as required by Local. Formal Local original publication requires separate confirmation.
use macaron_core::storage::local::Platform;
mod listing;
use crate::in_process::{history, Request};

use macaron_runtime::local::LockMode;
use macaron_runtime::{
    assets::{Kind, Position, ReadFailure, Uploads},
    backup, capture,
    identity::Device,
    reader,
    repository::published::Published,
    storage,
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use uuid::Uuid;

struct NoFiles;
impl Uploads for NoFiles {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        false
    }
    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        Err(ReadFailure::Denied)
    }
}

#[cfg(windows)]
fn empty(platform: Platform, path: &Path, uid: u32) -> Option<bool> {
    let mut empty = true;
    for entry in fs::read_dir(path).ok()? {
        let p = entry.ok()?.path();
        (platform.files.private_path)(&p, uid, false)?;
        if p.file_name()? != ".macaron.lock" || fs::metadata(p).ok()?.len() != 0 {
            empty = false
        }
    }
    Some(empty)
}
#[cfg(unix)]
fn empty(_platform: Platform, path: &Path, uid: u32) -> Option<bool> {
    let mut empty = true;
    for f in fs::read_dir(path).ok()? {
        let m = f.ok()?.metadata().ok()?;
        if !m.is_file() || m.uid() != uid || m.nlink() != 1 || m.mode() & 0o022 != 0 {
            return None;
        }
        empty = false;
    }
    Some(empty)
}
pub(crate) use macaron_runtime::setup::comparison_key as key;
fn ids(list: &Value) -> Option<Vec<&str>> {
    let mut out = vec![];
    for v in list.as_array()? {
        let id = v.as_str()?;
        if !valid(id) || out.contains(&id) {
            return None;
        }
        out.push(id);
    }
    Some(out)
}
fn valid(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn legacy_only(dir: &Path) -> Option<()> {
    // As in setup, conflicting configuration must never imply a legacy grant.
    for file in ["setup.json", "offline.json"] {
        if dir.join(file).symlink_metadata().err()?.kind() != io::ErrorKind::NotFound {
            return None;
        }
    }
    Some(())
}
fn validate_config(c: &Value, raw: &[u8]) -> Option<()> {
    // Canonical encoding rejects duplicate keys as well as ambiguous settings.
    let canonical = c.to_string();
    if canonical != std::str::from_utf8(raw).ok()?.trim()
        || c.as_object()?.len() != 8
        || c["version"] != 1
        || c["confirmMasked"] != true
    {
        return None;
    }
    let dataset = c["dataset"].as_str()?;
    let sync = c["syncId"].as_str()?;
    let project = c["nativeProject"].as_str()?;
    let _target = c["target"].as_str()?;
    let threads = ids(&c["threads"])?;
    let images = ids(&c["inlineImages"])?;
    if ![dataset, sync, project].into_iter().all(valid)
        || threads.is_empty()
        || images.iter().any(|t| !threads.contains(t))
    {
        return None;
    }
    Some(())
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn configured(req: &Request, home: &Path) -> Option<Value> {
    let platform = req.platform?;
    let ids = req
        .options
        .get("project")
        .map(Vec::as_slice)
        .unwrap_or_default();
    let archive = match req.command {
        "project archive" => Some(true),
        "project unarchive" => Some(false),
        _ => None,
    };
    let ids = if archive.is_some() {
        req.positional.as_slice()
    } else {
        ids
    };
    let sync = ids.first().copied().unwrap_or("");
    let answers = req
        .options
        .get("confirm")
        .into_iter()
        .flatten()
        .map(|v| v.split_once('='))
        .collect::<Option<Vec<_>>>()?;
    if let Some(action) = req.options.get("offline-read") {
        return macaron_runtime::query::offline::manage(platform, home, sync, action[0], &answers);
    }
    let source = crate::in_process::codex_home(home);
    let selection = backup::formal::Selection {
        platform,
        log: req.log?,
        connection: req.connection.clone(),
        home,
        source: &source,
        key,
        sync,
    };
    let mut report = selection.projects(
        ids,
        (archive, req.options.contains_key("dry-run")),
        req.options
            .get("allow-image")
            .map(Vec::as_slice)
            .unwrap_or_default(),
        || {
            let (actual, client) = crate::in_process::projects::connect(req)?;
            (actual == source).then_some(client)
        },
        &answers,
        req.options.get("redaction").map(|v| v[0]),
    )?;
    if report["data"]["storage"].is_null() && report["data"]["offlineRead"].is_null() {
        report["data"]["offlineRead"] = json!("unchanged");
    }
    Some(report)
}

mod execution;
use execution::execute;
mod render;
use render::*;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod preview;
pub use macaron_runtime::review::{Decision, Notice};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use preview::preview;
mod legacy;
pub(super) use legacy::legacy_summary;
/// Keep the shared lock until the caller finishes delivering authorized content.
pub fn run<T>(
    req: &Request,
    decide: impl FnOnce(&Notice) -> Decision,
    warn: impl Fn(&str),
    deliver: impl FnOnce(Value) -> T,
) -> Result<T, &'static str> {
    let mut guard = None;
    let report = execute(req, &mut guard, decide, warn).ok_or(
        if req.command.ends_with(" list") && req.options.contains_key("cursor") {
            "游标失效或列表不可读，请核对授权与查询条件并从首页重试。"
        } else if req.command == "verify" {
            "影响范围未知，请核对授权、来源及指定版本完整性。"
        } else if req.command == "backup" {
            "备份未完成，请核对本机项目范围、授权、归属与历史完整性。结果不明时先核对仓库。"
        } else {
            "操作未完成，请核对本机配置、授权、来源及指定版本完整性。结果不明时先核对仓库。"
        },
    )?;

    Ok(deliver(report))
}
pub fn restore(req: &Request) -> Result<Value, &'static str> {
    let platform = req.platform.ok_or("缺少本机服务。")?;
    let execute = || {
        if req.options.keys().any(|k| {
            !matches!(
                *k,
                "json"
                    | "snapshot"
                    | "continuation"
                    | "project"
                    | "from"
                    | "thread"
                    | "confirm"
                    | "dry-run"
                    | "replica"
                    | "include-archived"
                    | "non-interactive"
            )
        }) {
            return None;
        }
        let home = crate::in_process::home_dir()?;
        let host = crate::in_process::codex_home(&home);
        let root = req.options.get("replica").map(|v| PathBuf::from(v[0]));
        let answers = req
            .options
            .get("confirm")
            .into_iter()
            .flatten()
            .map(|v| v.split_once('='))
            .collect::<Option<Vec<_>>>()?;
        let pairs: Vec<_> = req
            .mappings
            .iter()
            .map(|(&(sync, from), &to)| (sync, from, to))
            .collect();
        let map = pairs.as_slice();
        let local = macaron_runtime::restore::configured_root(platform, &home)?;
        if !req.options.contains_key("thread") {
            if ["from"]
                .iter()
                .any(|k| req.options.get(k).is_some_and(|v| v.len() != 1))
            {
                return None;
            }
            let ids = req
                .options
                .get("project")
                .map(Vec::as_slice)
                .unwrap_or_default();
            let group = ids.len() > 1 || map.iter().any(|m| m.0 != map[0].0);
            return macaron_runtime::restore::ProjectRestore {
                platform,
                connection: req.connection.clone(),
                source_scope: None,
                home: &home,
                host: &host,
                from_default: root.is_none(),
                root: root.as_deref().unwrap_or(&local),
                map: if group { &[] } else { map },
                snapshot: req.options.get("snapshot").map(|v| v[0]),
                project: if group { None } else { ids.first().copied() },
                device: req.options.get("from").map(|v| v[0]),
            }
            .projects(
                if group { ids } else { &[] },
                if group { map } else { &[] },
                &answers,
                req.options.contains_key("dry-run"),
                req.options.contains_key("include-archived"),
                || {
                    let path = crate::in_process::projects::host()?;
                    if path != host {
                        return None;
                    }
                    crate::in_process::projects::launch(
                        req,
                        &path,
                        macaron_core::provider::Access::Restore,
                    )
                },
            );
        }
        let snapshot = req.options.get("snapshot")?[0];
        let thread = req.options.get("thread")?[0];
        let restore = macaron_runtime::restore::Restore {
            from_default: root.is_none(),
            home: &home,
            host: &host,
            map,
            replica: macaron_runtime::restore::Replica {
                connection: req.connection.clone(),
                root: root.as_deref().unwrap_or(&local),
                snapshot,
                thread,
            },
        };
        let connect = || {
            let path = crate::in_process::projects::host()?;
            if path != host {
                return None;
            }
            crate::in_process::projects::launch(req, &path, macaron_core::provider::Access::Restore)
        };
        let include = req.options.contains_key("include-archived");
        if let Some(query) = req.options.get("continuation") {
            let [pair] = query.as_slice() else {
                return None;
            };
            let (target, turn) = pair.split_once('/')?;
            return restore.continuation(platform, include, target, turn, connect);
        }
        restore.with_archived(
            platform,
            &answers,
            req.options.contains_key("dry-run"),
            include,
            connect,
        )
    };
    let report = execute().ok_or(
        "恢复暂停，请核对项目或单会话、正式原文、目标绑定、目录和确认。结果未知时请核对原目标。",
    )?;

    Ok(report)
}
