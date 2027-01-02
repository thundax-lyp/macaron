//! Trusted native calls. No listener or RPC session is created here.
//! Parsed local options retain the CLI authorization channel. Never dispatch
//! untrusted browser or socket input through these entry points.
use chrono::{DateTime, Utc};
use macaron_core::storage::local::Platform;
use std::collections::BTreeMap;

pub use macaron_runtime::journal::Journal;
#[derive(Default)]
pub struct Request<'a> {
    pub platform: Option<Platform>,
    pub log: Option<macaron_runtime::journal::Journal>,
    pub connection: Option<macaron_runtime::remote::Connection>,
    pub connect: Option<macaron_core::provider::Connect>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub command: &'static str,
    pub positional: Vec<&'a str>,
    pub options: BTreeMap<&'a str, Vec<&'a str>>,
    pub mappings: BTreeMap<(&'a str, Option<&'a str>), &'a str>,
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod analysis;
#[cfg(any(unix, windows))]
pub mod archive;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod credentials;
pub mod doctor;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod setup;

#[cfg(any(unix, windows))]
pub mod projects;

#[cfg(any(unix, windows))]
mod history;

impl Request<'_> {
    fn setup_access(&self) -> Result<macaron_runtime::setup::Access<'_>, &'static str> {
        Ok(macaron_runtime::setup::Access {
            platform: self.platform.ok_or("缺少本机服务。")?,
            connection: self.connection.as_ref(),
        })
    }
}

/// Prefer an explicit HOME (including isolated test homes). A native Windows
/// shell commonly supplies only USERPROFILE.
pub fn home_dir() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME");
    #[cfg(windows)]
    let home = home.or_else(|| std::env::var_os("USERPROFILE"));
    home.filter(|s| !s.is_empty()).map(Into::into)
}
#[cfg(any(unix, windows))]
pub mod portable;

pub fn codex_home(home: &std::path::Path) -> std::path::PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(Into::into)
        .unwrap_or_else(|| home.join(".codex"))
}
fn candidates(
    path: &std::ffi::OsStr,
) -> impl Iterator<Item = std::io::Result<std::path::PathBuf>> + '_ {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .filter_map(|dir| {
            let file = dir.join(if cfg!(windows) { "codex.exe" } else { "codex" });
            let meta = match file.metadata() {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if !meta.is_file() {
                return None;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 == 0 {
                    return None;
                }
            }
            Some(Ok(file))
        })
}

#[cfg(any(unix, windows))]
pub mod sources;

// Resolve existing ancestors even when the requested archive does not exist.
// Inspect path metadata only. Core must recheck identity when opening the file.
fn resolved(path: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::path::Component;
    let mut result = std::path::PathBuf::new();
    for part in std::path::absolute(path).ok()?.components() {
        match part {
            Component::ParentDir => {
                result.pop();
            }
            Component::Normal(name) => {
                result.push(name);
                match result.symlink_metadata() {
                    Ok(_) => result = result.canonicalize().ok()?,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(_) => return None,
                }
            }
            _ => result.push(part),
        }
    }
    Some(result)
}

pub fn external_source(value: &str) -> Option<bool> {
    let path = std::path::Path::new(value);
    let internal = |p: &std::path::Path| p.components().any(|c| c.as_os_str() == ".codex");
    if internal(path) {
        return Some(false);
    }
    let source = resolved(path)?;
    if internal(&source) || source.is_dir() {
        return Some(false);
    }
    if let Some(home) = std::env::var_os("CODEX_HOME").filter(|h| !h.is_empty()) {
        if source.starts_with(resolved(std::path::Path::new(&home))?) {
            return Some(false);
        }
    }
    Some(true)
}

pub fn search_time(value: &str) -> Option<DateTime<Utc>> {
    macaron_runtime::query::search_time(value)
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn status(
    platform: Platform,
    limit: Option<usize>,
    cursor: Option<&str>,
) -> Result<serde_json::Value, &'static str> {
    home_dir()
        .and_then(|home| macaron_runtime::config::recent::status(platform, &home, limit, cursor))
        .ok_or("无法核实本机最近任务，请核对配置和记录。")
}

pub struct Host {
    pub platform: Platform,
    pub log: macaron_runtime::journal::Journal,
    pub connection: Option<macaron_runtime::remote::Connection>,
    pub connect: macaron_core::provider::Connect,
    pub diagnose: macaron_core::provider::Diagnose,
}

pub use macaron_runtime::remote::Connection;

pub use macaron_runtime::setup::writer::{BUSY, LOCK_UNAVAILABLE};
pub fn writer_error(error: &str) -> serde_json::Value {
    let mut report = writer_result(error);
    report["schemaVersion"] = 1.into();
    report
}

pub(crate) fn writer_result(error: &str) -> serde_json::Value {
    serde_json::json!({"success":false,"error":error,"data":{"code":if error==BUSY{"BUSY"}else{"LOCK_UNAVAILABLE"},"published":false,"baselineAdvanced":false}})
}

impl Request<'_> {
    pub fn begin_write(&self) -> Result<Vec<macaron_runtime::local::TaskGuard>, &'static str> {
        if self.options.contains_key("dry-run")
            || self.options.contains_key("candidates")
            || !(matches!(
                self.command,
                "backup"
                    | "restore"
                    | "sync"
                    | "init"
                    | "project bind"
                    | "project archive"
                    | "project unarchive"
                    | "repair"
                    | "thread analyze"
                    | "thread create"
                    | "thread trust-origin"
            ) || self.command == "setup"
                && self.options.keys().any(|k| {
                    k.ends_with("-device") || matches!(*k, "include-pins" | "include-groups")
                }))
        {
            return Ok(vec![]);
        }
        let home = home_dir().ok_or("请设置 HOME。")?;
        macaron_runtime::setup::writer::acquire(
            self.platform.ok_or("缺少本机服务。")?,
            &home,
            &codex_home(&home),
        )
    }
}

/// Only the native launcher supplies this interaction. It is never decoded
/// from argv, environment, a history cursor or a data RPC.
pub fn authorize_output(
    req: &Request,
    confirm: impl FnOnce(&str) -> bool,
) -> Result<(), &'static str> {
    let history = matches!(
        req.command,
        "snapshot list"
            | "thread list"
            | "thread read"
            | "thread turns"
            | "thread items"
            | "thread search"
            | "thread occurrences"
    ) || req.command == "project list"
        && ["source", "from", "snapshot"]
            .iter()
            .any(|k| req.options.contains_key(k));
    if history && (req.options.contains_key("non-interactive") || !confirm(req.command)) {
        return Err("无法核验本机阅读接收方。请在可信终端本人确认。");
    }
    Ok(())
}

pub fn reading_challenge() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_owned()
}
