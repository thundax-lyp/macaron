//! Local M1. Pre-provisioned private directories, stable ancestors and cooperative
//! writers as required by Local. Formal Local original publication requires separate confirmation.
mod listing;
use crate::{history, Request};
#[cfg(windows)]
use macaron_core::local::ntfs;
use macaron_core::local::{try_directory_lock, LockMode};
use macaron_core::{
    assets::{Kind, Position, ReadFailure, Uploads},
    backup,
    backup::published::Published,
    capture,
    identity::Device,
    local::Local,
    provider::{Client, StdioServer, Transport},
    reader,
    review_a::Decision,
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
fn decide(req: &Request, notice: &macaron_core::review_a::Notice) -> Decision {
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
        return backup::offline::manage(home, sync, action[0], &answers);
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

fn render(
    req: &Request,
    view: &Published,
    c: &Value,
    device: Uuid,
    epoch: Option<Uuid>,
) -> Option<Value> {
    let list = req.command.ends_with(" list");
    if list {
        return listing::page(req, view, c, device);
    }
    let sync = c["syncId"].as_str()?;
    let thread = *req.positional.first()?;
    let snapshot = *req.options.get("snapshot")?.first()?;
    if req
        .options
        .get("revision")
        .is_some_and(|v| v != &[snapshot])
    {
        return None;
    }
    if matches!(req.command, "thread search" | "thread occurrences") {
        return backup::history::search(&history::query(req), view, c, device, epoch);
    }
    if req.command != "thread read" {
        return history::page(req, view, sync, &device.to_string(), epoch);
    }
    let opened = history::open(view, thread, snapshot)?;
    detail(opened, thread, snapshot, sync, device)
}
fn detail(
    opened: backup::published::History,
    thread: &str,
    snapshot: &str,
    sync: &str,
    device: Uuid,
) -> Option<Value> {
    let info = opened.info;
    let history = opened.reading;
    Some(json!({"success":true,"data":{
        "threadId":thread,"title":info.title.or(info.name),"projectId":sync,"updatedAt":listing::updated(opened.updated_at).map(listing::utc),
        "versions":[{"snapshotId":snapshot,"versionId":snapshot,"sources":[device.to_string()],
                     "turns":info.turns,"tools":history.tools,
                     "degradedMessageIndexParts":history.degraded,
                     "redacted":history.masked,"queryOnly":history.masked,"records":history.records}]
    }}))
}

fn execute(req: &Request, guard: &mut Option<fs::File>) -> Option<Value> {
    let publish = matches!(
        req.command,
        "backup" | "project archive" | "project unarchive"
    );
    let list = matches!(req.command, "snapshot list" | "thread list");
    for (name, values) in &req.options {
        match *name {
            "json" | "non-interactive" => (),
            "confirm" | "offline-read" | "allow-image" | "dry-run" if publish => (),
            "project" | "limit" | "cursor" | "title" | "since" | "until" if list => (),
            "unlock" if matches!(req.command, "thread search" | "thread occurrences") => (),
            "project" | "from" if req.command == "thread search" => (),
            "project" if publish && !values.is_empty() => (),
            "redaction" if publish && matches!(values.as_slice(), ["mask" | "original"]) => (),
            "replica" if req.command == "thread read" => (),
            "snapshot" | "revision" | "since" | "until" | "limit" | "cursor" if !publish => (),
            _ => return None,
        }
    }
    let home = crate::home_dir()?;
    let owner = macaron_core::local::effective_uid();
    private(&home, owner, true)?;
    let dir = home.join(".macaron");
    let path = dir.join("local.json");
    private(&dir, owner, true)?;
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if publish && dir.join("setup.json").symlink_metadata().is_ok() {
        return configured(req, &home);
    }
    if publish && req.options.get("project").is_none_or(|ids| ids.len() != 1) {
        return None;
    }
    if req.options.contains_key("confirm")
        || req.options.contains_key("offline-read")
        || req
            .options
            .get("redaction")
            .is_some_and(|v| v[0] == "original")
    {
        return None;
    }
    // Provisioners take the exclusive directory lock before changing grants.
    let mode = if publish {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    };
    let lock = try_directory_lock(&dir, mode)?;
    if !publish {
        *guard = Some(lock);
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if !publish && dir.join("setup.json").symlink_metadata().is_ok() {
        if req.command == "thread search" && !req.options.contains_key("snapshot") {
            return backup::offline::search(&dir, None, &history::query(req));
        }
        if req.command != "snapshot list" && !req.options.contains_key("snapshot") {
            return None;
        }
        if let Some(root) = req.options.get("replica") {
            let source = backup::restore::Replica {
                root: Path::new(root[0]),
                snapshot: req.options.get("snapshot")?[0],
                thread: req.positional[0],
            };
            if req
                .options
                .get("revision")
                .is_some_and(|v| v != &[source.snapshot])
            {
                return None;
            }
            let (history, sync, device, media) = source.read_media(&dir)?;
            let mut value = detail(history, source.thread, source.snapshot, &sync, device)?;
            if req.options.contains_key("json") && media != json!([]) {
                value["data"]["versions"][0]["resources"] = media;
            }
            return Some(value);
        }
        if !list {
            return backup::offline::fixed(&dir, &history::query(req), |view, c, device, epoch| {
                render(req, view, c, device, Some(epoch))
            });
        }
        return backup::offline::read_project(
            &dir,
            req.options.get("project").map(|p| p[0]),
            |view, c, device, epoch| {
                if req
                    .options
                    .get("project")
                    .is_some_and(|ids| ids.iter().any(|id| c["syncId"] != *id))
                {
                    return None;
                }
                let report = render(req, view, c, device, Some(epoch))?;
                if report["data"]["gaps"]
                    .as_array()
                    .is_some_and(|g| g.iter().any(|x| x["reason"] == "unavailable"))
                {
                    return None;
                }
                Some(report)
            },
        );
    }
    if req.options.contains_key("replica") {
        return None;
    }
    legacy_only(&dir)?;
    private(&path, owner, false)?;
    let raw = fs::read(&path).ok()?;
    let c: Value = serde_json::from_slice(&raw).ok()?;
    validate_config(&c, &raw)?;
    let dataset = c["dataset"].as_str()?;
    let sync = c["syncId"].as_str()?;
    let project = c["nativeProject"].as_str()?;
    let target = c["target"].as_str()?;
    let threads = ids(&c["threads"])?;
    let images = ids(&c["inlineImages"])?;
    if publish {
        if req.options.get("project")?[0] != sync {
            return None;
        }
    } else if (!list
        && req.command != "thread search"
        && !threads.contains(req.positional.first()?))
        || (req.command != "snapshot list" && req.options.get("snapshot")?.len() != 1)
    {
        return None;
    }
    let root = Path::new(target);
    let state = dir.join("identity");
    let separate = |a: &Path, b: &Path| !macaron_core::local::overlap(a, b);
    if !separate(root, &dir) {
        return None;
    }
    private(root, owner, true)?;
    private(&state, owner, true)?;
    let source = crate::codex_home(&home);
    if !source.is_absolute() || !separate(root, &source) || !separate(&dir, &source) {
        return None;
    }
    if publish {
        private(&source, owner, true)?;
    }
    let current =
        || private(&path, owner, false).is_some() && fs::read(&path).ok().as_ref() == Some(&raw);
    let collect = || {
        let server = crate::projects::launch(&source)?;
        let client = Client::connect_capture(Restricted(server, &threads)).ok()?;
        let capture = match client.capture(&[capture::Scope {
            project,
            known: &threads,
        }]) {
            Ok(capture) => capture,
            Err(capture::Gap::EmptyProject(probe)) => {
                let reason = match probe.as_deref() {
                    None => "已知会话元数据可读，但未列出",
                    Some(capture::Gap::Attached) => "已知会话为不支持的附属线程",
                    Some(capture::Gap::WrongIdentity) => "已知会话归属冲突",
                    Some(_) => "已知会话元数据无法核实，请检查权限与服务",
                };
                return Some(Err(
                    json!({"success":false,"data":{"projectId":sync,"threads":0,"complete":false,"enumeration":"unknown","published":false},"error":format!("本机所选项目观察到 0 条，覆盖未知，未发布。{reason}。")}),
                ));
            }
            Err(gap) => {
                match gap {
                    capture::Gap::Attached => eprintln!("附属持久线程不支持，已停止采集。"),
                    _ => eprintln!("本机项目归属、权限或历史无法确认，已停止采集。"),
                }
                return None;
            }
        };
        if capture
            .iter()
            .flat_map(|p| &p.threads)
            .any(|h| h.archived.is_none())
        {
            eprintln!("已知会话未列出，覆盖未知，已停止发布。");
            return None;
        }
        drop(client);
        if !current() {
            return None;
        }

        Some(Ok(capture))
    };
    let blank = empty(root, owner)?;
    let new = empty(&state, owner)?;
    let identity = Local::open(&state).ok()?;
    let mut store = Local::open(root).ok()?;
    let mut initial = None;
    let device = if new {
        if !publish || !blank || dir.join("comparison").symlink_metadata().is_ok() {
            return None;
        }
        initial = Some(match collect()? {
            Ok(c) => c,
            Err(report) => return Some(report),
        });
        Device::initialize(identity).ok()?
    } else {
        Device::open(identity).ok()?
    };
    let bound = || backup::Scope {
        dataset,
        device: device.source().id(),
        sync_id: sync,
        native_project: project,
        threads: &threads,
    };
    let scope = bound();
    if !publish {
        let view = Published::new(&store, scope, &images, &current);
        let report = render(req, &view, &c, device.source().id(), None)?;
        return current().then_some(report);
    }

    let comparison = key(
        &dir,
        owner,
        new,
        &json!([scope.device, dataset, target, sync, project]),
    )?;
    let expected = match backup::versions(&store, &scope) {
        Ok(v) => Some(v.len() as u64),
        Err(backup::Error::Storage(storage::Error::Missing)) => None,
        _ => return None,
    };
    let capture = match initial {
        Some(c) => c,
        None => match collect()? {
            Ok(c) => c,
            Err(report) => return Some(report),
        },
    };
    let mut cancelled = false;
    let result = backup::publish(
        &mut store,
        backup::Request {
            scope: bound(),
            device: &device,
            destination: target,
            snapshot: Uuid::new_v4(),
            comparison_key: &comparison,
            expected,
        },
        capture.first()?,
        &mut NoFiles,
        |e| e.position.kind == Kind::Inline && images.contains(&e.position.thread.as_str()),
        |notice| {
            let action = decide(req, notice);
            cancelled = action == Decision::Cancel;
            if current() {
                action
            } else {
                Decision::Cancel
            }
        },
    );
    if matches!(result, Err(backup::Error::Cancelled)) {
        let error = if cancelled {
            "已取消备份，未发布快照。"
        } else {
            "授权已变化，已停止备份，未发布快照。"
        };
        return Some(json!({"success":false,"error":error,"data":{"published":false}}));
    }
    let result = result.ok()?;
    let mut results = vec![];
    let mut total = 0usize;
    for (thread, reason) in &result.skipped {
        results.push(json!({"threadId":thread,"projectId":sync,"success":false,
            "error":format!("未备份：{reason:?}")}));
    }
    if let Some(v) = &result.version {
        for t in threads
            .iter()
            .filter(|t| !result.skipped.iter().any(|(id, _)| id == **t))
        {
            if !current() {
                return None;
            }
            let grant = backup::locate(&store, &scope, v, t).ok()?;
            let reader::Pin::Receipt(pin) = grant.pin else {
                return None;
            };
            let copy = macaron_core::redaction::reopen(&store, &pin, &grant.source).ok()?;
            let count = copy.masked_count();
            total = total.checked_add(count)?;
            results.push(json!({"threadId":t,"projectId":sync,"success":true,"published":true,
                "direction":"publish","queryOnly":count>0,"maskedCount":count,"restorable":if count>0{Some(false)}else{None}}));
        }
    }
    let mut report = json!({
        "success":result.exit_code()==0,"results":results,
        "data":{"projects":1,"threads":threads.len(),"changed":result.changed,
                "skipped":result.skipped.len(),"redacted":total>0,"maskedCount":total}
    });
    if let Some(v) = result.version {
        report["data"]["snapshotId"] = json!(v.snapshot)
    } else {
        report["data"]["published"] = json!(false);
    }
    if !result.skipped.is_empty() {
        report["error"] = json!("有会话未备份，请检查授权、历史完整性和媒体支持。");
    }
    Some(report)
}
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
    if !matches!(
        req.command,
        "backup"
            | "project archive"
            | "project unarchive"
            | "thread read"
            | "thread turns"
            | "thread items"
            | "snapshot list"
            | "thread list"
            | "thread search"
            | "thread occurrences"
    ) {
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

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn legacy_summary(home: &Path, source: &Path) -> Option<Value> {
    let dir = home.join(".macaron");
    let lock = try_directory_lock(&dir, LockMode::Shared)?;
    #[cfg(windows)]
    let owner = 0;
    #[cfg(windows)]
    let _guard = lock;
    #[cfg(unix)]
    let owner = lock.metadata().ok()?.uid();
    let path = dir.join("local.json");
    legacy_only(&dir)?;
    private(&path, owner, false)?;
    let raw = fs::read(path).ok()?;
    let c: Value = serde_json::from_slice(&raw).ok()?;
    validate_config(&c, &raw)?;
    let target = Path::new(c["target"].as_str()?);
    let identity = dir.join("identity");
    private(target, owner, true)?;
    private(&identity, owner, true)?;
    for (a, b) in [(source, target), (source, &dir), (&dir, target)] {
        if !source.is_absolute() || macaron_core::local::overlap(a, b) {
            return None;
        }
    }
    let blank = empty(target, owner)?;
    let device = if empty(&identity, owner)? {
        if !blank || dir.join("comparison").symlink_metadata().is_ok() {
            return None;
        }
        None
    } else {
        let id = Device::open(Local::open(identity).ok()?)
            .ok()?
            .source()
            .id();
        key(
            &dir,
            owner,
            false,
            &json!([
                id,
                c["dataset"],
                c["target"],
                c["syncId"],
                c["nativeProject"]
            ]),
        )?;
        Some(id)
    };
    Some(
        json!({"configured":true,"storage":"local","repository":"legacy","device":device,"encrypted":false,"bound":true,"redaction":"mask"}),
    )
}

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
        let local = backup::restore::configured_root(&home)?;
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
            return backup::restore::ProjectRestore {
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
        backup::restore::Restore {
            from_default: root.is_none(),
            home: &home,
            host: &host,
            map,
            replica: backup::restore::Replica {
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

fn print_matches(req: &Request, data: &Value) {
    use history::argument as quote;
    let unlock = if req.options.contains_key("unlock") {
        " --unlock"
    } else {
        ""
    };
    let mut range = String::new();
    for key in ["since", "until"] {
        if let Some(values) = req.options.get(key) {
            range.push_str(&format!(" --{key} {}", values[0]));
        }
    }
    let coverage = &data["coverage"];
    let snapshot = quote(&coverage["snapshotId"]);
    let emit = |line: String| println!("{}", history::safe(&line));
    if coverage.is_array() {
        emit(format!("已授权范围 {coverage}"))
    } else {
        emit(format!(
            "项目 {}  快照 {}  来源 {}（仅已授权的归档）",
            coverage["projectId"], snapshot, coverage["sources"]
        ));
    }
    if data["messageIndexDegraded"] == true {
        println!("消息索引降级，已回查归档正文。");
    }
    if data["items"] == json!([]) && data["gaps"] == json!([]) {
        println!("本次查询范围内无匹配。");
    }
    for hit in data["items"].as_array().into_iter().flatten() {
        if let Some(cursor) = hit["turnCursor"].as_str() {
            emit(format!(
                "轮次 {} 条目 {} 时间 {} 字节位置 {}  {}",
                hit["turnId"], hit["itemId"], hit["timestamp"], hit["byteStart"], hit["snippet"]
            ));
            emit(format!(
                "展开轮次 macaron thread turns --snapshot {snapshot}{unlock} --cursor {cursor} -- {}",
                quote(&coverage["threadId"])
            ));
        } else {
            emit(format!(
                "会话 {} {}  {}",
                hit["threadId"], hit["title"], hit["snippet"]
            ));
            if hit["titleTruncated"] == true {
                println!("标题已截断，完整标题请用 thread read 查阅。");
            }
            for version in hit["versions"].as_array().into_iter().flatten() {
                let snapshot = quote(&version["snapshotId"]);
                if coverage.is_array() {
                    emit(format!(
                        "版本 {} 来源 {}  {} {}",
                        version["snapshotId"],
                        version["locations"],
                        version["snippet"],
                        if version["equivalence"] == "unknown" {
                            "同版关系未知"
                        } else {
                            ""
                        }
                    ));
                }
                let command = format!(
                    "macaron thread occurrences --snapshot {snapshot}{unlock}{range} -- {}",
                    quote(&hit["threadId"])
                );
                emit(format!(
                    "逐次定位 {}",
                    with_term(&command, req.positional[0])
                ));
            }
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        emit(format!("保留原查询条件，续页使用 --cursor {next}"));
    }
}

// Command substitution strips final LFs. Protect them with a sentinel
// removed inside a subshell, without mutating the caller's parameters.
fn with_term(command: &str, term: &str) -> String {
    if term.ends_with('\n') {
        let protected = history::argument(&json!(format!("{term}x")));
        format!(r#"( set -- {protected} && {command} "${{1%x}}" )"#)
    } else {
        format!("{command} {}", history::argument(&json!(term)))
    }
}
