//! Local M1. Pre-provisioned private directories, stable ancestors and cooperative
//! writers as required by Local. Formal Local original publication requires separate confirmation.
mod listing;
use crate::{history, Request};
#[cfg(windows)]
use macaron_core::local::ntfs;
use macaron_core::local::{try_directory_lock, LockMode};
use macaron_core::{
    assets::{Kind, Position, ReadFailure, Uploads},
    backup, capture,
    identity::Device,
    local::Local,
    provider::{Client, StdioServer, Transport},
    reader,
    repository::published::Published,
    review::Decision,
    storage,
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::{
    fs,
    io::{self, IsTerminal},
    path::{Path, PathBuf},
};
use uuid::Uuid;

struct Restricted<'a>(StdioServer, &'a [&'a str]);
impl Transport for Restricted<'_> {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, v: Value) -> io::Result<()> {
        if v["params"]
            .get("threadId")
            .is_some_and(|id| !id.as_str().is_some_and(|s| self.1.contains(&s)))
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        self.0.send(v)
    }
    fn receive(&mut self) -> io::Result<Value> {
        self.0.receive()
    }
    fn close(&mut self) {
        self.0.close()
    }
}
struct NoFiles;
impl Uploads for NoFiles {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        false
    }
    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        Err(ReadFailure::Denied)
    }
}

pub(crate) use macaron_core::local::private_path as private;
#[cfg(windows)]
fn empty(path: &Path, _: u32) -> Option<bool> {
    let mut empty = true;
    for entry in fs::read_dir(path).ok()? {
        let p = entry.ok()?.path();
        ntfs::private(&p, false)?;
        if p.file_name()? != ".macaron.lock" || fs::metadata(p).ok()?.len() != 0 {
            empty = false
        }
    }
    Some(empty)
}
#[cfg(unix)]
fn empty(path: &Path, uid: u32) -> Option<bool> {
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
pub use macaron_core::setup::comparison_key as key;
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
fn decide(req: &Request, notice: &macaron_core::review::Notice) -> Decision {
    let risks = &notice.risks;
    eprintln!("默认等字节遮盖，长度可见，遮盖版仅供查询。风险类别及数量 {:?}，未检查 {:?}。未做图片 OCR 或语义识别，未命中不保证安全。",risks.counts,risks.unchecked);
    if !risks.counts.is_empty()
        && !req.options.contains_key("non-interactive")
        && !req.options.contains_key("json")
        && io::stdin().is_terminal()
    {
        eprintln!("按回车继续遮盖备份，输入其他内容取消。");
        let mut answer = String::new();
        if !matches!(io::stdin().read_line(&mut answer), Ok(n) if n>0 && answer.trim().is_empty()) {
            return Decision::Cancel;
        }
    }
    Decision::Confirm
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
        return macaron_core::query::offline::manage(home, sync, action[0], &answers);
    }
    let source = crate::codex_home(home);
    let selection = backup::formal::Selection {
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
            let (actual, client) = crate::projects::connect()?;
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
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn next_read_step(project: &str, status: Option<&str>) -> String {
    let prefix = match status {
        Some("granted") => return "已授权，可用 snapshot list 选择快照。".into(),
        Some("failed") => "阅读授权失败，不能据此断源。请重新核对范围。",
        _ => "备份不代表已获阅读许可。若已有许可，可用 snapshot list 核对。",
    };
    format!("{prefix}需要许可时使用 backup --project {project} --offline-read grant 并确认。")
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux", windows)))]
#[test]
fn reading_guidance_requires_positive_grant() {
    for state in [None, Some("unchanged"), Some("failed")] {
        let line = next_read_step("project", state);
        assert!(!line.contains("已授权"));
        assert!(line.contains("--project project --offline-read grant"));
        assert_eq!(line.contains("授权失败"), state == Some("failed"));
    }
    let line = next_read_step("project", Some("granted"));
    assert!(
        line.contains("已授权")
            && line.contains("snapshot list")
            && !line.contains("--offline-read")
    );
}

pub fn run(req: Request) -> Result<u8, &'static str> {
    if req.command == "backup" && !req.options.contains_key("offline-read") {
        eprintln!("{}", crate::projects::SCOPE_NOTICE);
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if req.command == "backup"
        && req.options.contains_key("dry-run")
        && req
            .options
            .get("project")
            .is_some_and(|v| v.len() == 1 && v[0] != "default")
    {
        return preview::run(req);
    }
    if !handles(req.command) {
        return Err("不支持的归档请求");
    }
    let mut guard = None;
    let mut report = execute(&req, &mut guard).ok_or(
        if req.command.ends_with(" list") && req.options.contains_key("cursor") {
            "游标失效或列表不可读，请核对授权与查询条件并从首页重试。"
        } else if req.command == "backup" {
            "备份未完成，请核对本机项目范围、授权、归属与历史完整性。结果不明时先核对仓库。"
        } else {
            "操作未完成，请核对本机配置、授权、来源及指定版本完整性。结果不明时先核对仓库。"
        },
    )?;
    report["schemaVersion"] = json!(1);
    if !req.options.contains_key("json") {
        if let Some(missing) = report["data"]["missing"].as_u64().filter(|n| *n > 0) {
            eprintln!("来源缺图 {missing} 处，404 占位不计入原图。");
        }
        for slot in report["data"]["missingMedia"]
            .as_array()
            .into_iter()
            .flatten()
        {
            eprintln!("缺图位置 {}", history::safe(&slot.to_string()));
        }
        for issue in report["data"]["mediaIssues"]
            .as_array()
            .into_iter()
            .flatten()
        {
            eprintln!("附件受阻 {}", history::safe(&issue.to_string()));
        }
        if let Some(status) = report["data"]["offlineRead"].as_str() {
            eprintln!(
                "本机离线阅读 {}，发布 {}",
                match status {
                    "granted" => "已授权，可用 snapshot list",
                    "revoked" => "已撤销",
                    "unchanged" => "许可未改变",
                    _ => "操作失败，请核对许可",
                },
                report["data"]["published"]
            );
        }
        if let Some(q) = report["confirmations"]
            .as_array()
            .and_then(|qs| qs.iter().find(|q| q["subject"] == "offlineRead"))
        {
            eprintln!(
                "{} 追加 --confirm {}={}。",
                history::safe(q["question"].as_str().unwrap()),
                q["id"].as_str().unwrap(),
                q["options"][2]["value"].as_str().unwrap()
            );
        }
    }
    if let Some(c) = report["confirmations"]
        .get(0)
        .filter(|q| q["subject"] != "offlineRead")
    {
        let d = &report["data"];
        eprintln!(
            "{} 风险 {}，未检查 {}。候选 {}，跳过 {}，遮盖后仅供查询 {}。",
            d["warning"], d["risks"], d["unchecked"], d["selected"], d["skipped"], d["queryOnly"]
        );
        if !req.options.contains_key("json") {
            eprintln!(
                "{} 追加 --confirm {}={} 确认，或选择 cancel、defer。",
                c["question"],
                c["id"].as_str().unwrap(),
                c["options"][0]["value"].as_str().unwrap()
            );
        }
    }
    if req.options.contains_key("json") {
        println!("{}", history::safe(&report.to_string()))
    } else if report["data"]["scope"].is_string() {
        println!("{}", history::safe(&report["data"].to_string()));
    } else if matches!(req.command, "thread search" | "thread occurrences") {
        if report["data"].get("coverage").is_some() {
            print_matches(&req, &report["data"]);
        }
        if let Some(error) = report["error"].as_str() {
            eprintln!("{error}");
        }
    } else if req.command.ends_with(" list") {
        listing::print(&report);
    } else if req.command == "thread read" {
        let data = &report["data"];
        println!(
            "会话 {}  快照 {}",
            history::safe(&data["threadId"].to_string()),
            data["versions"][0]["snapshotId"]
        );
        println!(
            "{}",
            history::navigation(&data["threadId"], &data["versions"][0]["snapshotId"])
        );
        println!("标题 {}", history::safe(&data["title"].to_string()));
        for field in ["turns", "tools"] {
            if let Some(entries) = data["versions"][0][field].as_array() {
                let label = if field == "turns" {
                    "轮次"
                } else {
                    "工具配对"
                };
                for entry in entries {
                    println!("{label} {}", history::safe(&entry.to_string()));
                }
            }
        }
        let degraded = &data["versions"][0]["degradedMessageIndexParts"];
        if degraded != &json!([]) {
            println!("消息索引降级，已读取校验通过的历史。受影响分段 {degraded}")
        }
        if data["versions"][0]["queryOnly"] == true {
            println!("已遮盖，仅供查询")
        } else {
            println!("未遮盖，恢复资格待核验")
        }
        for record in data["versions"][0]["records"].as_array().unwrap() {
            println!("{}", history::safe(&record["event"].to_string()));
            for asset in record["assets"].as_array().unwrap() {
                println!("附件引用 {}", history::safe(&asset.to_string()))
            }
        }
    } else if req.command != "backup" {
        println!("{}", history::terminal(&report["data"]));
    } else if report["data"]["published"] == false && report.get("results").is_none() {
        if report["confirmations"].is_array() {
            eprintln!("待确认，未发布。核对后在原命令追加答复。");
            if report["confirmations"][1]["subject"] == "offlineRead" {
                eprintln!(
                    "仅备份只答 {}，同时授权再答 grant，两项同次提交。",
                    req.options.get("redaction").map_or("mask", |v| v[0])
                );
            }
        }
        if let Some(error) = report["error"].as_str() {
            eprintln!("{error}");
        }
    } else {
        let d = &report["data"];
        if let Some(snapshot) = d["snapshotId"].as_str() {
            if d["changed"] == false {
                println!("沿用已有快照，本次未重复发布。");
            } else if d["changed"] == true {
                println!("已发布新快照。");
            }
            if report["success"] == false {
                println!("部分完成，请核对跳过项和阅读许可。");
            }
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            if let Some(project) = d["projectId"].as_str().filter(|_| d["storage"].is_null()) {
                println!("{}", next_read_step(project, d["offlineRead"].as_str()));
            }
            println!(
                "{}备份  快照 {snapshot}  变更 {}  跳过 {}",
                if d["storage"] == "git" {
                    "Git "
                } else if d["storage"] == "s3" {
                    "S3 "
                } else {
                    "本地"
                },
                d["changed"],
                d["skipped"]
            );
        } else if d["skipped"]
            .as_u64()
            .is_some_and(|n| n > 0 && d["threads"] == n)
        {
            println!("所有会话均已跳过，未发布快照。跳过 {}", d["skipped"]);
        }
        if let Some(error) = report["error"].as_str() {
            println!("{}", history::safe(error));
        }
        if let Some(results) = report["results"].as_array() {
            for r in results {
                if r["success"] == false {
                    println!(
                        "{} {}",
                        history::safe(&r["threadId"].to_string()),
                        r["error"]
                    )
                } else if r["queryOnly"] == true {
                    println!("{} 遮盖 {} 处，仅供查询", r["threadId"], r["maskedCount"])
                } else {
                    println!("{} 未遮盖，恢复资格待核验", r["threadId"])
                }
            }
        } else if let (Some(restricted), Some(pending)) =
            (d["queryOnly"].as_u64(), d["restorePending"].as_u64())
        {
            println!("{restricted} 个遮盖会话仅供查询，不可恢复，{pending} 个会话恢复资格待核验。");
        }
    }
    Ok(u8::from(report["success"] != true))
}

mod legacy;
pub use legacy::legacy_summary;

pub fn restore(req: Request) -> Result<u8, &'static str> {
    if req.options.contains_key("candidates") {
        return crate::sources::run(req);
    }
    let execute = || {
        if req.options.keys().any(|k| {
            !matches!(
                *k,
                "json"
                    | "snapshot"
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
        let home = crate::home_dir()?;
        let host = crate::codex_home(&home);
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
        let local = macaron_core::restore::configured_root(&home)?;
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
            return macaron_core::restore::ProjectRestore {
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
                    let (path, server) = crate::projects::host()?;
                    if path != host {
                        return None;
                    }
                    macaron_core::provider::Client::connect_restore(server).ok()
                },
            );
        }
        let snapshot = req.options.get("snapshot")?[0];
        let thread = req.options.get("thread")?[0];
        macaron_core::restore::Restore {
            from_default: root.is_none(),
            home: &home,
            host: &host,
            map,
            replica: macaron_core::restore::Replica {
                root: root.as_deref().unwrap_or(&local),
                snapshot,
                thread,
            },
        }
        .with_archived(
            &answers,
            req.options.contains_key("dry-run"),
            req.options.contains_key("include-archived"),
            || {
                let (path, server) = crate::projects::host()?;
                if path != host {
                    return None;
                }
                macaron_core::provider::Client::connect_restore(server).ok()
            },
        )
    };
    let mut report = execute().ok_or(
        "恢复暂停，请核对项目或单会话、正式原文、目标绑定、目录和确认。结果未知时请核对原目标。",
    )?;
    report["schemaVersion"] = json!(1);
    if req.options.contains_key("json") {
        println!("{}", history::safe(&report.to_string()));
    } else {
        println!("{}", history::safe(&report["data"].to_string()));
        if let Some(rows) = report["results"].as_array() {
            for row in rows {
                println!("{}", history::safe(&row.to_string()));
            }
        }
        if let Some(qs) = report["confirmations"].as_array() {
            for q in qs {
                eprintln!(
                    "{} 追加 --confirm {}={}",
                    q["question"],
                    q["id"].as_str().unwrap(),
                    q["options"][0]["value"].as_str().unwrap()
                );
            }
        }
        if let Some(err) = report["error"].as_str() {
            eprintln!("{err}")
        }
    }
    Ok(restore_status(&report))
}

/// A partial project report must survive rendering and exit nonzero.
pub fn restore_status(report: &Value) -> u8 {
    u8::from(report["success"] != true)
}

mod commands;
pub use commands::handles;
