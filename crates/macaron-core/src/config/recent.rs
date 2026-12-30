//! One local receipt per device and default dataset. Never persist raw reports.
use crate::local::{checks::*, try_directory_lock, LockMode};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[cfg(unix)]
use std::fs;
use std::{io::Write, path::Path};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Operation {
    Backup,
    Restore,
    Sync,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Record {
    device: Uuid,
    dataset: Uuid,
    last_backup_at: Option<i64>,
    last_restore_at: Option<i64>,
    last_sync_at: Option<i64>,
    latest: Option<(Operation, bool, Option<Uuid>)>,
}

fn scope(dir: &Path) -> Option<(Uuid, Uuid)> {
    let c = read_setup(&dir.join("setup.json")).ok()?;
    Some((
        super::setup::uuid(&c["device"])?,
        super::setup::uuid(&c["dataset"])?,
    ))
}

fn load(dir: &Path, device: Uuid, dataset: Uuid) -> Option<(std::path::PathBuf, Record)> {
    let path = dir.join(format!("recent-{device}-{dataset}.json"));
    if absent(&path).ok()? {
        return Some((
            path,
            Record {
                device,
                dataset,
                ..Default::default()
            },
        ));
    }
    let record: Record = serde_json::from_value(read_setup(&path).ok()?).ok()?;
    (record.device == device && record.dataset == dataset).then_some((path, record))
}

fn save(path: &Path, record: &Record) -> Option<()> {
    let tmp = path.with_extension(Uuid::new_v4().to_string());
    let mut file = crate::local::create_file(&tmp).ok()?;
    let bytes = serde_json::to_vec(&serde_json::to_value(record).ok()?).ok()?;
    file.write_all(&bytes).ok()?;
    file.sync_all().ok()?;
    drop(file);
    ensure_file(&tmp).ok()?;
    #[cfg(windows)]
    crate::local::ntfs::replace(&tmp, path).ok()?;
    #[cfg(unix)]
    {
        fs::rename(tmp, path).ok()?;
        fs::File::open(path.parent()?).ok()?.sync_all().ok()?;
    }
    Some(())
}

// Caller holds the configuration lock through completion, including failures
// without a structured report. Sync releases it between phases and rechecks it.
pub(crate) fn finish(
    dir: &Path,
    op: Operation,
    report: Option<Value>,
    member: impl FnOnce() -> Option<Uuid>,
) -> Option<Value> {
    if report
        .as_ref()
        .is_some_and(|r| r["confirmations"].as_array().is_some_and(|a| !a.is_empty()))
    {
        return report;
    }
    let (device, dataset) = scope(dir)?;
    let (path, mut record) = load(dir, device, dataset)?;
    let success = report.as_ref().is_some_and(|r| r["success"] == true);
    let pending = if success {
        let timestamp = match op {
            Operation::Backup => &mut record.last_backup_at,
            Operation::Restore => &mut record.last_restore_at,
            Operation::Sync => &mut record.last_sync_at,
        };
        *timestamp = Some(Utc::now().timestamp_millis());
        None
    } else {
        member()
    };
    record.latest = Some((op, success, pending));
    save(&path, &record)?;
    report
}

fn timestamp(value: Option<i64>) -> Value {
    json!(value
        .and_then(DateTime::from_timestamp_millis)
        .map(|t| t.to_rfc3339()))
}

pub fn status(home: &Path) -> Option<Value> {
    let dir = home.join(".macaron");
    let mut data = json!({"configured":false,"checkedAt":Utc::now().to_rfc3339()});
    if !absent(&dir).ok()? {
        private(&dir).ok()?;
        let _guard = try_directory_lock(&dir, LockMode::Shared)?;
        if !absent(&dir.join("setup.json")).ok()? {
            let (device, dataset) = scope(&dir)?;
            let (_, record) = load(&dir, device, dataset)?;
            data["configured"] = json!(true);
            data["device"] = json!(device);
            data["dataset"] = json!(dataset);
            data["lastBackupAt"] = timestamp(record.last_backup_at);
            data["lastRestoreAt"] = timestamp(record.last_restore_at);
            data["lastSyncAt"] = timestamp(record.last_sync_at);
            data["lastResult"]=json!(record.latest.map(|(operation,success,id)| {
                let pending=if success {json!([])} else {id.map_or(Value::Null,|id|json!([id]))};
                json!({"operation":operation,"success":success,"message":if success {"已完成"} else {"未确认完成，请核对后再重试"},"pending":pending})
            }));
        }
    }
    Some(json!({"schemaVersion":1,"success":true,"data":data}))
}
