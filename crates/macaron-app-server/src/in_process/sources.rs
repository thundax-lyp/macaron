use crate::in_process::Request;
use macaron_runtime::sync::Sync;
use macaron_runtime::{
    local::LockMode,
    sync::sources::{self, Changes},
};
use serde_json::Value;
pub(crate) fn coordinate<T: macaron_core::provider::Native>(
    request: macaron_runtime::sync::relationship::Request<'_>,
    platform: macaron_core::storage::local::Platform,
    log: super::Journal,
    connection: Option<macaron_runtime::remote::Connection>,
    answers: &[(&str, &str)],
    connect: impl FnMut(bool) -> Option<T>,
) -> Option<Value> {
    let locked = request.open(platform)?;
    Sync::execute(locked, log, connection, answers, connect)
}

pub fn run<T>(req: &Request, deliver: impl FnOnce(Value) -> T) -> Result<T, &'static str> {
    let platform = req.platform.ok_or("缺少本机服务。")?;
    let opts = &req.options;
    let dry = opts.contains_key("dry-run");

    let home = crate::in_process::home_dir().ok_or("请设置 HOME。")?;
    let dir = home.join(".macaron");
    if req.command == "sync" && !dry {
        let project = match opts.get("project").map(Vec::as_slice) {
            None => None,
            Some([p]) => Some(*p),
            Some([p, _]) if req.command == "sync" => Some(*p),
            _ => return Err("移动同步请明确选择两个不同项目。"),
        };
        let answers = opts
            .get("confirm")
            .into_iter()
            .flatten()
            .map(|a| a.split_once('='))
            .collect::<Option<Vec<_>>>()
            .ok_or("确认无效。")?;
        let source = crate::in_process::codex_home(&home);
        let mut r = coordinate(
            macaron_runtime::sync::relationship::Request {
                home: &home,
                source: &source,
                project,
                second: opts.get("project").and_then(|v| v.get(1)).copied(),
                recover_thread: opts.get("recover-thread").map(|v| v[0]),
                from: opts.get("from").map(Vec::as_slice),
                channel: "cli",
                binding: None,
            },
            platform,
            req.log.ok_or("缺少发布日志服务。")?,
            req.connection.clone(),
            &answers,
            |write| {
                let path = crate::in_process::projects::host()?;
                if path != source {
                    return None;
                }
                use macaron_core::provider::Access;
                super::projects::launch(
                    req,
                    &path,
                    if write {
                        Access::Restore
                    } else {
                        Access::Capture
                    },
                )
            },
        )
        .ok_or("未核实同步状态，请检查授权、来源和本机状态，结果未知时先查批次。")?;
        r["schemaVersion"] = 1.into();
        return Ok(deliver(r));
    }
    let mode = if req.command == "setup" && !dry {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    };
    let _lock = (platform.files.try_directory_lock)(&dir, mode).ok_or("无法锁定本机配置。")?;
    let mut result = match req.command {
        "restore" if dry => sources::candidates::preview(
            platform,
            &dir,
            &crate::in_process::codex_home(&home),
            opts.get("project").map(Vec::as_slice),
            opts.get("from").map(Vec::as_slice),
            opts.get("snapshot").map(|v| v[0]),
        ),
        "diff" => {
            let Some([project]) = opts.get("project").map(Vec::as_slice) else {
                return Err("请指定一个项目。");
            };
            sources::diff(
                platform,
                &dir,
                &crate::in_process::codex_home(&home),
                project,
                opts.get("from").map(Vec::as_slice),
                (
                    opts.get("limit").map_or(20, |v| v[0].parse().unwrap_or(0)),
                    opts.get("cursor").map(|v| v[0]),
                ),
                || crate::in_process::projects::connect(req).map(|(_, c)| c),
            )
        }
        "sync" if dry => sources::preview(
            platform,
            &dir,
            &crate::in_process::codex_home(&home),
            opts.get("project").map(Vec::as_slice),
            opts.get("from").map(Vec::as_slice),
            || crate::in_process::projects::connect(req).map(|(_, c)| c),
        ),

        "device list" => {
            let mut result = sources::manage(platform, &dir, None, &Changes::default(), true, None)
                .ok_or("无法核对来源。")?;
            let data = &mut result["data"];
            let rows = data["items"].as_array_mut().ok_or("设备列表不可用。")?;
            let limit = opts.get("limit").map_or(20, |v| v[0].parse().unwrap_or(20));
            if let Some(cursor) = opts.get("cursor") {
                let pos = rows
                    .iter()
                    .position(|r| r["id"] == cursor[0])
                    .ok_or("请从首页重新列举。")?;
                rows.drain(..=pos);
            }
            let next = if rows.len() > limit {
                rows.truncate(limit);
                rows[limit - 1]["id"].clone()
            } else {
                Value::Null
            };
            data["nextCursor"] = next;
            Some(result)
        }
        "setup" => {
            let mut changes = Changes::default();
            for (key, values) in opts {
                let ids = match *key {
                    "authorize-device" => &mut changes.authorize,
                    "revoke-device" => &mut changes.revoke,
                    "include-device" => &mut changes.include,
                    "exclude-device" => &mut changes.exclude,
                    "confirm" | "dry-run" | "json" | "non-interactive" => continue,
                    _ => return Err("请单独管理来源设备。"),
                };
                for v in values {
                    ids.insert(v.parse().map_err(|_| "设备 UUID 无效。")?);
                }
            }
            let answer = match opts.get("confirm").map(Vec::as_slice) {
                None => None,
                Some([a]) => Some(a.split_once('=').ok_or("确认无效。")?),
                _ => return Err("请只提交一项来源确认。"),
            };
            sources::manage(platform, &dir, None, &changes, dry, answer)
        }
        _ => None,
    }
    .ok_or("请核对 Local 配置、授权、项目和设备 UUID。保存结果不明请先用 device list 读回。")?;
    result["schemaVersion"] = 1.into();
    Ok(deliver(result))
}
