//! One local receipt per device and default dataset. Never persist raw reports.
use crate::local::LockMode;
use chrono::{DateTime, Utc};
use macaron_core::storage::local::Platform;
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
    #[serde(default)]
    restrictions: std::collections::BTreeMap<String, String>,
    run: Option<(Uuid, String, Vec<Uuid>)>,
    latest: Option<(Operation, bool, Option<Vec<Uuid>>)>,
}

fn scope(platform: Platform, dir: &Path) -> Option<(Uuid, Uuid)> {
    let c = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
    Some((
        super::setup::uuid(&c["device"])?,
        super::setup::uuid(&c["dataset"])?,
    ))
}

fn load(
    platform: Platform,
    dir: &Path,
    device: Uuid,
    dataset: Uuid,
) -> Option<(std::path::PathBuf, Record)> {
    let path = dir.join(format!("recent-{device}-{dataset}.json"));
    if (platform.files.absent)(&path).ok()? {
        return Some((
            path,
            Record {
                device,
                dataset,
                ..Default::default()
            },
        ));
    }
    let record: Record = serde_json::from_value((platform.files.read_setup)(&path).ok()?).ok()?;
    (record.device == device && record.dataset == dataset).then_some((path, record))
}

fn save(platform: Platform, path: &Path, record: &impl Serialize) -> Option<()> {
    let tmp = path.with_extension(Uuid::new_v4().to_string());
    let mut file = (platform.files.create_file)(&tmp).ok()?;
    let saved = (|| {
        let bytes = serde_json::to_vec(&serde_json::to_value(record).ok()?).ok()?;
        file.write_all(&bytes).ok()?;
        file.sync_all().ok()?;
        drop(file);
        (platform.files.ensure_file)(&tmp).ok()?;
        (platform.files.publish_record)(&tmp, path).ok()?;
        Some(())
    })();
    if saved.is_none() {
        let _ = std::fs::remove_file(tmp);
    }
    saved
}

// Caller holds the configuration lock through completion, including failures
// without a structured report. Sync releases it between phases and rechecks it.
pub(crate) fn finish(
    platform: Platform,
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
    let mut report = report;
    let result = persist(platform, dir, op, report.as_mut(), member);
    if result.is_none() {
        return warn(report);
    }
    report
}

pub(crate) fn warn(report: Option<Value>) -> Option<Value> {
    let mut value = report.unwrap_or_else(|| json!({"success":false,"error":"任务未确认完成"}));
    value["summaryWarning"] = json!("最近任务摘要未确认保存，离线状态可能过期。");
    Some(value)
}

fn persist(
    platform: Platform,
    dir: &Path,
    op: Operation,
    report: Option<&mut Value>,
    member: impl FnOnce() -> Option<Uuid>,
) -> Option<()> {
    let (device, dataset) = scope(platform, dir)?;
    let (path, mut record) = load(platform, dir, device, dataset)?;
    let success = report.as_ref().is_some_and(|r| r["success"] == true);
    if let Some(project) = report
        .as_deref()
        .filter(|r| matches!(op, Operation::Sync) && success && r["data"]["restrictions"].is_null())
        .and_then(|r| r["data"]["projectId"].as_str())
    {
        record.restrictions.remove(project);
    }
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
            .map(|id| vec![id])
            .or_else(|| report.as_deref().and_then(|r| failed_members(op, r)))
    };
    record.run = None;
    if matches!(op, Operation::Sync) && success {
        if let Some(run) = report.as_deref().and_then(|r| r.get("run")) {
            record.run = Some((
                serde_json::from_value(run["id"].clone()).ok()?,
                run["project"].as_str()?.to_owned(),
                serde_json::from_value(run["sources"].clone()).ok()?,
            ));
        }
    }
    record.latest = Some((op, success, pending));
    if let Some(r) = report.filter(|r| success && r["data"]["restrictionAlert"] == true) {
        let d = &mut r["data"];
        let key = d["projectId"].as_str()?.to_owned();
        let stamp = d["restrictionKey"].as_str()?.to_owned();
        let old = record.restrictions.insert(key, stamp.clone());
        save(platform, &path, &record)?;
        d["restrictionAlert"] = json!(old != Some(stamp));
        return Some(());
    }
    save(platform, &path, &record)
}

fn failed_members(op: Operation, report: &Value) -> Option<Vec<Uuid>> {
    let mut paused = std::collections::BTreeSet::new();
    if matches!(op, Operation::Sync) {
        paused.extend(
            report["data"]["paused"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(super::setup::uuid),
        );
    }
    let mut ids = Vec::new();
    for row in report["results"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|row| match (op, row["results"].as_array()) {
            (Operation::Restore, Some(members)) => members.as_slice(),
            _ => std::slice::from_ref(row),
        })
    {
        let Some(id) = super::setup::uuid(&row["threadId"]) else {
            continue;
        };
        // Sync snapshots missing IDs before recovery. A successful preparation
        // supersedes that observation, even when the next sync is still due.
        let failed = row["success"] == false
            || (row["prepared"] == false
                && matches!(
                    row["decision"].as_str(),
                    Some("paused" | "targetOrSourceChanged")
                ));
        if failed || row["prepared"] == true {
            paused.remove(&id);
        }
        if failed {
            ids.push(id);
        }
    }
    ids.extend(paused);
    (!ids.is_empty()).then_some(ids)
}

fn timestamp(value: Option<i64>) -> Value {
    json!(value
        .and_then(DateTime::from_timestamp_millis)
        .map(|t| t.to_rfc3339()))
}

use crate::{identity::Device, sync::sources::Policy};
use sha2::{Digest, Sha256};

#[derive(PartialEq)]
pub struct StatusGrant([u8; 32]);

fn digest(v: &impl Serialize) -> Option<[u8; 32]> {
    Some(Sha256::digest(serde_json::to_vec(v).ok()?).into())
}

impl StatusGrant {
    pub fn issue(platform: Platform, home: &Path) -> Option<Self> {
        let dir = home.join(".macaron");
        (platform.files.private)(&dir).ok()?;
        let _guard = (platform.files.try_directory_lock)(&dir, LockMode::Shared)?;
        Self::local(platform, &dir).map(|p| p.0)
    }

    // Deliberately avoid Policy::load: it scans the repository.
    fn local(platform: Platform, dir: &Path) -> Option<(Self, Policy)> {
        let identity = dir.join("identity");
        for path in [dir.parent()?, dir, identity.as_path()] {
            (platform.files.private)(path).ok()?;
            #[cfg(unix)]
            (platform.files.no_extended_acl)(std::os::fd::AsRawFd::as_raw_fd(
                &fs::File::open(path).ok()?,
            ))
            .ok()?;
        }
        (platform.files.ensure_files)(&identity).ok()?;
        let setup = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        if setup.get("git").is_some() || setup.get("s3").is_some() {
            return None;
        }
        let id = Device::open(platform.open(&identity).ok()?)
            .ok()?
            .source()
            .id();
        let dataset = super::setup::uuid(&setup["dataset"])?;
        if setup
            != super::setup::expected(
                &setup,
                Path::new(setup["target"].as_str()?),
                serde_json::from_value(setup["directory"].clone()).ok()?,
                dataset,
                id,
            )?
        {
            return None;
        }
        let policy = Policy::load_checked(platform, dir, json!({"setup":setup}))?;
        let key = digest(&(
            (platform.files.fingerprint)(dir).ok()?,
            (platform.files.fingerprint)(&identity).ok()?,
            setup,
            policy.reading_sources(),
        ))?;
        Some((Self(key), policy))
    }
}

#[derive(Serialize, Deserialize)]
enum Coverage {
    Members(Observations),
    Total(usize),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Observation {
    coverage: Coverage,
    source: Uuid,
    project: String,
    version: String,
    at: i64,
}

use macaron_core::sync::coordination::{Observations, State};
fn detail(id: &str, state: Option<State>) -> Value {
    let s = State::status(state);
    json!({"threadId":id,"queryOnly":s.query_only,"synced":s.synced,
        "localChanged":s.local_changed,"remoteChanged":s.remote_changed,
        "unverified":s.unverified,"conflicts":null,"pendingDeletion":null})
}
fn cache(platform: Platform, dir: &Path) -> Option<std::path::PathBuf> {
    let (device, dataset) = scope(platform, dir)?;
    Some(dir.join(format!("observation-{device}-{dataset}.json")))
}

// Only a verified selected source manifest, never a completion timestamp.
impl Observation {
    pub(crate) fn capture(
        tip: &crate::objects::VersionRef,
        snapshot: &crate::snapshot::model::Snapshot,
        counts: Option<Observations>,
    ) -> Option<Self> {
        let source = snapshot.origin.id();
        tip.belongs_to(&snapshot.dataset, source).then_some(())?;
        let total = snapshot.members().len();
        let coverage = match counts {
            Some(c) if c.members().len() == total => Coverage::Members(c),
            _ => Coverage::Total(total),
        };
        Some(Self {
            coverage,
            source,
            project: snapshot.sync_id.clone(),
            version: tip.snapshot.clone(),
            at: Utc::now().timestamp_micros(),
        })
    }
    pub(crate) fn save(&self, platform: Platform, dir: &Path) -> Option<()> {
        let (grant, policy) = StatusGrant::local(platform, dir)?;
        policy.access().participates(self.source).then_some(())?;
        let seal = digest(&(grant.0, self))?;
        save(platform, &cache(platform, dir)?, &(seal, self))
    }
}

fn cached(
    platform: Platform,
    dir: &Path,
    grant: &StatusGrant,
    policy: &Policy,
) -> Option<([u8; 32], Observation)> {
    let (seal, row): ([u8; 32], Observation) =
        serde_json::from_value((platform.files.read_setup)(&cache(platform, dir)?).ok()?).ok()?;
    (policy.access().participates(row.source)
        && row.at <= Utc::now().timestamp_micros()
        && digest(&(grant.0, &row))? == seal)
        .then_some((seal, row))
}

pub fn status(
    platform: Platform,
    home: &Path,
    limit: Option<usize>,
    cursor: Option<&str>,
) -> Option<Value> {
    let mut guard = None;
    let result = read_status(platform, home, None, &mut guard, limit, cursor)?;
    if cursor.is_some() && result["data"]["members"].is_null() {
        return Some(
            json!({"schemaVersion":1,"success":false,"error":"观察已失效或游标无效，请重新查询状态。"}),
        );
    }
    Some(result)
}

impl StatusGrant {
    /// Keep the shared lock through RPC delivery so revocation cannot race the reply.
    pub fn read(
        &self,
        platform: Platform,
        home: &Path,
        guard: &mut Option<std::fs::File>,
    ) -> Option<Value> {
        read_status(platform, home, Some(self), guard, None, None)
    }
}

fn read_status(
    platform: Platform,
    home: &Path,
    issued: Option<&StatusGrant>,
    guard: &mut Option<std::fs::File>,
    limit: Option<usize>,
    cursor: Option<&str>,
) -> Option<Value> {
    let dir = home.join(".macaron");
    let mut data = json!({"configured":false,"checkedAt":Utc::now().to_rfc3339()});
    let mut authorized = false;
    if !(platform.files.absent)(&dir).ok()? {
        (platform.files.private)(&dir).ok()?;
        *guard = Some((platform.files.try_directory_lock)(&dir, LockMode::Shared)?);
        if !(platform.files.absent)(&dir.join("setup.json")).ok()? {
            let (device, dataset) = scope(platform, &dir)?;
            let (_, record) = load(platform, &dir, device, dataset)?;
            data["checkedAt"] = json!(Utc::now().to_rfc3339());
            data["storage"] = json!("unchecked");
            data["unlocked"] = Value::Null;
            data["projects"] = json!({"active":null,"archived":null});
            data["threads"] = json!({"total":null,"synced":null,"queryOnly":null,"localChanged":null,"remoteChanged":null,"conflicts":null,"pendingDeletion":null,"unverified":null});
            data["remoteObservedAt"] = Value::Null;
            data["remoteVersion"] = Value::Null;
            data["remoteScope"] = Value::Null;
            data["remoteStatus"] = json!("unknown");
            if let Some((grant, policy)) = StatusGrant::local(platform, &dir) {
                authorized = issued == Some(&grant);
                if let Some((seal, row)) = cached(platform, &dir, &grant, &policy) {
                    data["remoteObservedAt"] =
                        json!(DateTime::from_timestamp_micros(row.at)?.to_rfc3339());
                    data["remoteVersion"] = json!(row.version);
                    data["remoteScope"] = json!({"device":row.source,"project":row.project});
                    data["remoteStatus"] = json!("stale");
                    let (total, counts) = match row.coverage {
                        Coverage::Total(n) => (n, None),
                        Coverage::Members(c) => (c.members().len(), Some(c)),
                    };
                    data["threads"]["total"] = json!(total);
                    if let Some(c) = counts {
                        if issued.is_none() {
                            let observation = format!("{:x}", Sha256::digest(seal));
                            data["observationId"] = json!(observation);
                            if limit.is_some() || cursor.is_some() {
                                let offset = match cursor {
                                    None => Some(0),
                                    Some(token) => token
                                        .split_once('.')
                                        .filter(|(id, _)| *id == observation)
                                        .and_then(|(_, n)| n.parse::<usize>().ok())
                                        .filter(|n| *n < total),
                                };
                                if let Some(start) = offset {
                                    let end = start
                                        + limit.unwrap_or(50).clamp(1, 100).min(total - start);
                                    data["members"] = Value::Array(
                                        c.members()[start..end]
                                            .iter()
                                            .map(|(id, state)| detail(id, *state))
                                            .collect(),
                                    );
                                    data["nextCursor"] = json!(
                                        (end < total).then(|| format!("{observation}.{end}"))
                                    );
                                }
                            }
                        }
                        let c = c.counts();
                        let t = &mut data["threads"];
                        t["synced"] = json!(c.synced);
                        t["queryOnly"] = json!(c.query_only);
                        t["unverified"] = json!(c.unverified);
                        t["localChanged"] = json!(c.local_changed);
                        t["remoteChanged"] = json!(c.remote_changed);
                    }
                }
            }
            data["configured"] = json!(true);
            data["device"] = json!(device);
            data["dataset"] = json!(dataset);
            data["lastBackupAt"] = timestamp(record.last_backup_at);
            data["lastRestoreAt"] = timestamp(record.last_restore_at);
            data["lastSyncAt"] = timestamp(record.last_sync_at);
            data["lastResult"]=json!(record.latest.map(|(operation,success,id)| {
                let pending=if success {json!([])} else {json!(id)};
                json!({"operation":operation,"success":success,"message":if success {"已完成"} else {"未确认完成，请核对后再重试"},"pending":pending})
            }));
            if issued.is_none() {
                if let Some((id, project, sources)) = record.run {
                    data["lastResult"]["run"] =
                        json!({"id":id,"project":project,"sources":sources});
                }
            }
        }
    }
    if issued.is_some() {
        authorized.then_some(())?;
        if data["lastResult"].is_object() {
            data["lastResult"]["pending"] = Value::Null;
        }
    }
    Some(json!({"schemaVersion":1,"success":true,"data":data}))
}

#[test]
fn observation_distinguishes_known_size_from_classified_members() {
    use crate::{
        identity::Source,
        objects::{ObjectRef, VersionRef},
        snapshot::model::{Publication, Snapshot},
    };
    let device = Uuid::new_v4();
    let mut tip = VersionRef {
        dataset: "d".into(),
        device: device.to_string(),
        snapshot: "tip".into(),
        manifest: ObjectRef::seal(b"v"),
    };
    let snapshot = Snapshot::publish(
        ("d", Source::new(device, "local".into())),
        ("p", "native", serde_json::from_value(json!({})).unwrap()),
        "original".into(),
        None,
        Publication::Original,
        vec![serde_json::from_value(json!({
            "thread":"t","business":vec![0u8;32],"info":{},
            "receipt":tip.manifest,"content":tip.manifest,"masked":0
        }))
        .unwrap()],
        0,
    )
    .unwrap();
    let members = |rows| Some(Observations::try_from(rows).unwrap());
    for counts in [None, members(vec![])] {
        let cached = Observation::capture(&tip, &snapshot, counts).unwrap();
        assert!(cached.at > 0);
        let encoded = serde_json::to_value(&cached).unwrap();
        assert!(encoded.get("total").is_none());
        let restored: Observation = serde_json::from_value(encoded).unwrap();
        assert_eq!(restored.at, cached.at);
        assert!(matches!(restored.coverage, Coverage::Total(1)));
    }
    assert!(matches!(
        Observation::capture(&tip, &snapshot, members(vec![("t".into(), None)]))
            .unwrap()
            .coverage,
        Coverage::Members(_)
    ));
    tip.dataset = "other".into();
    assert!(Observation::capture(&tip, &snapshot, None).is_none());
}

#[cfg(unix)]
#[test]
fn replacement_failure_keeps_formal_failure() {
    let platform = macaron_adapters::PLATFORM;
    use std::os::unix::fs::DirBuilderExt;
    let dir = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let device = Uuid::new_v4();
    let dataset = Uuid::new_v4();
    let path = dir.join(format!("recent-{device}-{dataset}.json"));
    let config = json!({"device":device,"dataset":dataset});
    (platform.files.create_file)(&dir.join("setup.json"))
        .unwrap()
        .write_all(config.to_string().as_bytes())
        .unwrap();
    let original = json!({"success":false,"error":"fixture","data":{"published":true}});
    let mut report = finish(
        platform,
        &dir,
        Operation::Restore,
        Some(original.clone()),
        || {
            // Occupy the destination after loading but before the atomic rename.
            fs::create_dir(&path).unwrap();
            None
        },
    )
    .unwrap();
    assert!(report
        .as_object_mut()
        .unwrap()
        .remove("summaryWarning")
        .unwrap()
        .is_string());
    assert_eq!(report, original);
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn restore_pending_requires_verified_failure() {
    let id = Uuid::new_v4();
    let mut report = json!({"results":[
        {"threadId":id,"prepared":false,"decision":"unchanged"},
        {"threadId":"invalid","prepared":false,"decision":"paused"},
        {"threadId":id,"prepared":false,"decision":"unverified"}]});
    assert_eq!(failed_members(Operation::Restore, &report), None);
    report["results"][0]["decision"] = json!("targetOrSourceChanged");
    assert_eq!(failed_members(Operation::Restore, &report), Some(vec![id]));
}

#[test]
fn sync_pending_combines_verified_failures() {
    let [publish, receive, missing, ready] = [(); 4].map(|_| Uuid::new_v4());
    let report = json!({"data":{"paused":[receive,missing,ready,"invalid",Uuid::nil()]},"results":[
        {"threadId":publish,"success":false},
        {"threadId":receive,"prepared":false,"decision":"targetOrSourceChanged"},
        {"threadId":ready,"prepared":true},
        {"threadId":Uuid::new_v4(),"prepared":false,"decision":"unverified"}
    ]});
    assert_eq!(
        failed_members(Operation::Sync, &report),
        Some(vec![publish, receive, missing])
    );
}
