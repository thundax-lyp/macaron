use crate::Request;
use macaron_core::provider::{Client, StdioServer};
use serde_json::json;
use std::{env, path::PathBuf};
#[cfg(unix)]
use std::{os::unix::fs::PermissionsExt, process::Command};

pub(crate) fn connect() -> Option<(PathBuf, Client<StdioServer>)> {
    let (home, server) = host()?;
    Some((home, Client::connect_capture(server).ok()?))
}
pub(crate) fn host() -> Option<(PathBuf, StdioServer)> {
    let home = match env::var_os("CODEX_HOME") {
        Some(path) => PathBuf::from(path),
        None => crate::home_dir()?.join(".codex"),
    };
    #[cfg(unix)]
    let uid = Command::new("/usr/bin/id").arg("-u").output().ok()?;
    #[cfg(windows)]
    crate::archive::private(&home, 0, true)?;
    #[cfg(unix)]
    crate::archive::private(
        &home,
        std::str::from_utf8(&uid.stdout).ok()?.trim().parse().ok()?,
        true,
    )?;
    let path = env::var_os("PATH")?;
    let server = env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(if cfg!(windows) { "codex.exe" } else { "codex" }))
        .filter(|p| {
            #[cfg(windows)]
            {
                p.is_file()
            }
            #[cfg(unix)]
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .find_map(|p| StdioServer::spawn_if_permitted(&p, &home).transpose())?
        .ok()?;
    Some((home, server))
}
fn list(req: &Request) -> Option<macaron_core::capture::Candidates> {
    let (home, client) = connect()?;
    let limit = req
        .options
        .get("limit")
        .map_or(Some(20), |v| v[0].parse().ok())?;
    let cursor = req.options.get("cursor").map(|v| v[0]);

    client.projects(home.to_str()?, limit, cursor).ok()
}

pub(crate) const SCOPE_NOTICE:&str="执行宿主为本机，仅连接本机 Codex App Server。正式 Local 省略 --project 动态选择全部已绑定项目及确证无归属的 default，重复指定可固定范围。SSH 挂载和跨主机项目请在项目所在宿主备份。附属持久线程不支持，普通分叉独立核验，附件另核授权。过滤、失联或权限不足可能漏采，缺口数量未知，不能据此判断删除。";
pub fn run(req: Request) -> Result<(), &'static str> {
    if req
        .options
        .keys()
        .any(|k| !matches!(*k, "json" | "non-interactive" | "limit" | "cursor"))
    {
        return Err("仅支持本机项目，不能指定归档、快照或设备来源。");
    }
    let page=list(&req).ok_or("项目列表受限。请检查私有 CODEX_HOME、Codex 0.179.0+ 和实验接口 project/list，列表变化或游标失效时请从首页重试。")?;
    if req.options.contains_key("json") {
        let items: Vec<_> = page
            .items
            .into_iter()
            .map(|p| json!({"id":p.id,"name":p.name,"roots":p.roots,"threadCount":null}))
            .collect();
        println!(
            "{}",
            json!({"schemaVersion":1,"success":true,"data":{"items":items,"nextCursor":page.next,"scopeWarning":SCOPE_NOTICE}})
        );
    } else {
        println!("{SCOPE_NOTICE}\n本机可选项目（未更改选择）");
        for p in page.items {
            println!("{:?}  ID {:?}  {:?}", p.name, p.id, p.roots);
        }
        if let Some(next) = page.next {
            println!("下一页请保留原页大小并加 --cursor {next}");
        }
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn bind(req: Request) -> Result<u8, &'static str> {
    use macaron_core::setup::{bind_pairs, Outcome};
    const INVALID: &str =
        "请用 project list 查看本机项目，指定一个原生 ID 和该项目全部现有根目录。";
    let id = req.positional[0];
    let answer = match req.options.get("confirm").map(Vec::as_slice) {
        None => None,
        Some([a]) => Some(*a),
        _ => return Err(INVALID),
    };
    let home = crate::home_dir().ok_or(INVALID)?;
    let json = req.options.contains_key("json");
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
    let (result, review) = bind_pairs(&home, None, crate::archive::key, answer, &pairs, || {
        let (source, client) = connect().ok_or("无法核验项目，请检查宿主。")?;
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
            && !(targets.len() == 1 && macaron_core::setup::matches_root(&roots, targets[0]))
        {
            return Err(INVALID);
        }
        Ok((source, project))
    })?;
    match result {
        Outcome::Candidate(token) => {
            let question=format!("确认绑定项目 {id:?} 的根目录 {}？原映射 {}，确认后映射 {}。仅设为默认遮盖备份范围，本次不授权采集。",review["roots"],review["previous"],review["mappings"]);
            if json {
                println!(
                    "{}",
                    json!({"schemaVersion":1,"success":false,"error":"需要确认。","confirmations":[{"id":token,"subject":id,"question":question,"options":[{"value":"bind","label":"绑定"},{"value":"cancel","label":"暂缓"}]}]})
                )
            } else {
                println!("{question} 五分钟内追加 --confirm {token}=bind，暂缓请追加 --confirm {token}=cancel。")
            }
            Ok(1)
        }
        Outcome::Saved(data) => {
            if json {
                println!("{}", json!({"schemaVersion":1,"success":true,"data":data}))
            } else {
                println!(
                    "已绑定，未授权采集。备份范围参数 --project {}",
                    data["syncId"].as_str().ok_or(INVALID)?
                )
            }
            Ok(0)
        }
        _ => Err("请先用 setup 初始化本机 Local 仓库。"),
    }
}
