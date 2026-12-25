use crate::Request;
use macaron_core::provider::{Client, StdioServer};
use serde_json::json;
use std::{env, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

fn list(req: &Request) -> Option<macaron_core::capture::Candidates> {
    let home = match env::var_os("CODEX_HOME") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env::var_os("HOME")?).join(".codex"),
    };
    let uid = Command::new("/usr/bin/id").arg("-u").output().ok()?;
    crate::archive::private(
        &home,
        std::str::from_utf8(&uid.stdout).ok()?.trim().parse().ok()?,
        true,
    )?;
    let path = env::var_os("PATH")?;
    let server = env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("codex"))
        .filter(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .find_map(|p| StdioServer::spawn_if_permitted(&p, &home).transpose())?
        .ok()?;
    let limit = req
        .options
        .get("limit")
        .map_or(Some(20), |v| v[0].parse().ok())?;
    let cursor = req.options.get("cursor").map(|v| v[0]);
    let client = Client::connect_capture(server).ok()?;
    client.projects(home.to_str()?, limit, cursor).ok()
}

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
            json!({"schemaVersion":1,"success":true,"data":{"items":items,"nextCursor":page.next}})
        );
    } else {
        println!("本机可选项目（未更改选择）");
        for p in page.items {
            println!("{:?}  ID {:?}  {:?}", p.name, p.id, p.roots);
        }
        if let Some(next) = page.next {
            println!("下一页请保留原页大小并加 --cursor {next}");
        }
    }
    Ok(())
}
