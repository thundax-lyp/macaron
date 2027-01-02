use crate::in_process::Request;
use macaron_core::provider::{Access, Session};
use serde_json::Value;
use std::{env, path::PathBuf};

pub(crate) fn connect(req: &Request) -> Option<(PathBuf, Session)> {
    let home = host()?;
    let client = launch(req, &home, Access::Capture)?;
    Some((home, client))
}
pub(crate) fn host() -> Option<PathBuf> {
    match env::var_os("CODEX_HOME") {
        Some(path) => Some(path.into()),
        None => Some(super::home_dir()?.join(".codex")),
    }
}
pub(crate) fn launch(req: &Request, home: &std::path::Path, access: Access<'_>) -> Option<Session> {
    let platform = req.platform?;
    (platform.files.private_path)(home, (platform.files.effective_uid)(), true)?;
    let path = env::var_os("PATH")?;
    let connect = req.connect?;
    let mut candidates = super::candidates(&path).flatten();
    candidates
        .find_map(|p| connect(&p, home, access).transpose())?
        .ok()
}
fn list(req: &Request) -> Option<macaron_runtime::capture::Candidates> {
    let (home, client) = connect(req)?;
    let limit = req
        .options
        .get("limit")
        .map_or(Some(20), |v| v[0].parse().ok())?;
    let cursor = req.options.get("cursor").map(|v| v[0]);

    client.projects(home.to_str()?, limit, cursor).ok()
}

pub fn list_projects(req: &Request) -> Result<macaron_runtime::capture::Candidates, &'static str> {
    if req
        .options
        .keys()
        .any(|k| !matches!(*k, "json" | "non-interactive" | "limit" | "cursor"))
    {
        return Err("仅支持本机项目，不能指定归档、快照或设备来源。");
    }
    list(req).ok_or("项目列表受限。请检查私有 CODEX_HOME、Codex 0.179.0+ 和实验接口 project/list，列表变化或游标失效时请从首页重试。")
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn bind(req: &Request) -> Result<(macaron_runtime::setup::Outcome, Value), &'static str> {
    let access = req.setup_access()?;
    use macaron_runtime::setup::bind_pairs;
    const INVALID: &str =
        "请用 project list 查看本机项目，指定一个原生 ID 和该项目全部现有根目录。";
    let id = req.positional[0];
    let answer = match req.options.get("confirm").map(Vec::as_slice) {
        None => None,
        Some([a]) => Some(*a),
        _ => return Err(INVALID),
    };
    let home = crate::in_process::home_dir().ok_or(INVALID)?;

    let pairs: Vec<_> = req
        .mappings
        .iter()
        .map(|((_, from), to)| (from.unwrap_or_default(), *to))
        .collect();
    let mut targets = if pairs.is_empty() {
        req.positional[1..].to_vec()
    } else {
        pairs.iter().map(|p| p.1).collect()
    };
    targets.sort();
    let (result, review) = bind_pairs(
        access,
        &home,
        None,
        crate::in_process::archive::key,
        answer,
        &pairs,
        || {
            let (source, client) = connect(req).ok_or("无法核验项目，请检查宿主。")?;
            let mut next = None;
            let mut found = None;
            let mut cursors = std::collections::HashSet::new();
            loop {
                let page = client
                    .projects(source.to_str().ok_or(INVALID)?, 100, next.as_deref())
                    .map_err(|_| "无法核验项目，请检查宿主。")?;
                for p in page.items.into_iter().filter(|p| p.id == id) {
                    if found.replace(p).is_some() {
                        return Err(INVALID);
                    }
                }
                next = page.next;
                if next.is_none() {
                    break;
                }
                if !cursors.insert(next.clone()) {
                    return Err(INVALID);
                }
            }
            let project = found.ok_or("项目已不在宿主清单中，绑定失效，请核对项目。")?;
            let mut roots = project.roots.clone();
            roots.sort();
            if pairs.is_empty()
                && roots != targets
                && !(targets.len() == 1
                    && macaron_runtime::setup::matches_root(access.platform, &roots, targets[0]))
            {
                return Err(INVALID);
            }
            Ok((source, project))
        },
    )?;
    Ok((result, review))
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn maintenance(req: &Request) -> Option<Value> {
    let o = &req.options;
    if o.contains_key("cursor") || o.contains_key("limit") {
        return None;
    }
    let [project] = o.get("project")?.as_slice() else {
        return None;
    };
    let home = super::home_dir()?;
    let (host, client) = connect(req)?;
    macaron_runtime::restore::repair::Repair {
        home: &home,
        host: &host,
        project,
        thread: o.get("thread").map(|v| v[0]),
        inspect: req.command == "inspect",
        register: o.contains_key("register"),
        dry: o.contains_key("dry-run"),
        answers: o.get("confirm").map_or(&[], Vec::as_slice),
    }
    .run(req.platform?, &client)
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn historical(req: &Request) -> Option<(std::fs::File, Value)> {
    use macaron_runtime::local::LockMode;
    if req
        .options
        .get("source")
        .is_some_and(|v| v.as_slice() != ["archive"])
    {
        return None;
    }
    let platform = req.platform?;
    let home = super::home_dir()?;
    let dir = home.join(".macaron");
    let owner = (platform.files.effective_uid)();
    for path in [&home, &dir] {
        (platform.files.private_path)(path, owner, true)?;
    }
    let lock = (platform.files.try_directory_lock)(&dir, LockMode::Shared)?;
    let report =
        macaron_runtime::query::offline::projects(platform, &dir, &super::history::query(req))?;
    (report["success"] == true).then_some((lock, report))
}

pub fn origin(req: &Request, input: &str) -> Option<Value> {
    let platform = req.platform?;
    let dir = super::home_dir()?.join(".macaron");
    (platform.files.private_path)(&dir, (platform.files.effective_uid)(), true)?;
    let _guard =
        (platform.files.try_directory_lock)(&dir, macaron_runtime::local::LockMode::Exclusive)?;
    let [key] = req.positional.as_slice() else {
        return None;
    };
    match (req.command, req.options.get("confirm")?.as_slice()) {
        ("thread create", ["model=send"]) => {
            let seconds = match req.options.get("model-timeout") {
                Some(values) => values
                    .first()?
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=3600).contains(n))?,
                None => 600,
            };
            let home = host()?;
            let mut client = launch(req, &home, Access::Restore)?;
            macaron_runtime::restore::origin::create(
                platform,
                &dir,
                &home,
                key,
                &mut client,
                input,
                std::time::Duration::from_secs(seconds),
            )
        }
        ("thread trust-origin", ["origin=trust"]) => {
            macaron_runtime::restore::origin::trust(platform, &dir, key, input)
        }
        _ => None,
    }
}
