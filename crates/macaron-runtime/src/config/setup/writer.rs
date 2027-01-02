//! Task lifetime spans the shorter configuration, repository and native locks.
use super::*;
use macaron_core::storage::local::TaskGuard;
use std::io::ErrorKind;

pub const BUSY: &str = "目标已有写任务，请等待结束后重新预检。";

fn lock(platform: Platform, key: String) -> Result<TaskGuard> {
    (platform.files.task_lock)(&key).map_err(|e| {
        if e.kind() == ErrorKind::WouldBlock {
            BUSY
        } else {
            ACCESS
        }
    })
}

pub(super) fn configuration(platform: Platform, home: &Path) -> Result<TaskGuard> {
    lock(
        platform,
        format!("config:{:?}", (platform.files.directory_id)(home)?),
    )
}

pub fn acquire(platform: Platform, home: &Path, host: &Path) -> Result<Vec<TaskGuard>> {
    let mut guards = vec![configuration(platform, home)?];
    let dir = home.join(".macaron");
    if !(platform.files.absent)(&dir)? {
        (platform.files.private_path)(&dir, (platform.files.effective_uid)(), true)
            .ok_or(UNSAFE)?;
        for name in ["setup.json", "local.json"] {
            let path = dir.join(name);
            if !(platform.files.absent)(&path)? {
                let config = (platform.files.read_setup)(&path)?;
                let id = config["dataset"].as_str().ok_or(STATE)?;
                let id = id
                    .parse::<Uuid>()
                    .map_or_else(|_| id.to_owned(), |id| id.to_string());
                guards.push(lock(platform, format!("dataset:{id}"))?);
                break;
            }
        }
    }
    if !(platform.files.absent)(host)? {
        let canonical = host.canonicalize().map_err(|_| ACCESS)?;
        guards.push(lock(
            platform,
            format!("codex:{:?}", (platform.files.directory_id)(&canonical)?),
        )?);
    }
    Ok(guards)
}
