use crate::Request;
use macaron_core::{
    local::{try_directory_lock, LockMode},
    sync::sources::{self, Changes},
};
use serde_json::Value;

pub fn run(req: Request) -> Result<u8, &'static str> {
    let opts = &req.options;
    let dry = opts.contains_key("dry-run");
    let json = opts.contains_key("json");
    let home = crate::home_dir().ok_or("请设置 HOME。")?;
    let dir = home.join(".macaron");
    if req.command == "sync" && !dry {
        let project = match opts.get("project").map(Vec::as_slice) {
            None => None,
            Some([p]) => Some(*p),
            _ => return Err("首次同步请指定单个绑定项目。"),
        };
        let answers = opts
            .get("confirm")
            .into_iter()
            .flatten()
            .map(|a| a.split_once('='))
            .collect::<Option<Vec<_>>>()
            .ok_or("确认无效。")?;
        let source = crate::codex_home(&home);
        let mut r = macaron_core::sync::Sync {
            home: &home,
            source: &source,
            project,
            from: opts.get("from").map(Vec::as_slice),
            channel: "cli",
            binding: None,
        }
        .execute(&answers, |write| {
            let (path, server) = crate::projects::host()?;
            if path != source {
                return None;
            }
            use macaron_core::provider::Client;
            if write {
                Client::connect_restore(server).ok()
            } else {
                Client::connect_capture(server).ok()
            }
        })
        .ok_or("未核实首次同步，请检查授权、来源和本机状态，结果未知时先查批次。")?;
        r["schemaVersion"] = 1.into();
        if json {
            println!("{r}");
        } else {
            println!(
                "{} {}",
                r["error"].as_str().unwrap_or("同步完成"),
                r["data"]
            );
            if let Some(q) = r["confirmations"].get(0) {
                println!(
                    "{} 原命令追加 --confirm {}={} 或 =cancel。",
                    q["question"],
                    q["id"].as_str().unwrap_or_default(),
                    q["options"][0]["value"].as_str().unwrap_or_default()
                );
            }
        }
        return Ok(u8::from(r["success"] != true));
    }
    let mode = if req.command == "setup" && !dry {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    };
    let _lock = try_directory_lock(&dir, mode).ok_or("无法锁定本机配置。")?;
    let mut result = match req.command {
        "restore" if dry => sources::candidates::preview(
            &dir,
            &crate::codex_home(&home),
            opts.get("project").map(Vec::as_slice),
            opts.get("from").map(Vec::as_slice),
            opts.get("snapshot").map(|v| v[0]),
        ),
        "sync" if dry => sources::preview(
            &dir,
            &crate::codex_home(&home),
            opts.get("project").map(Vec::as_slice),
            opts.get("from").map(Vec::as_slice),
            || crate::projects::connect().map(|(_, c)| c),
        ),

        "device list" => {
            let mut result = sources::manage(&dir, None, &Changes::default(), true, None)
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
            sources::manage(&dir, None, &changes, dry, answer)
        }
        _ => None,
    }
    .ok_or("请核对 Local 配置、授权、项目和设备 UUID。保存结果不明请先用 device list 读回。")?;
    let status = u8::from(result["success"] != true);
    if json {
        result["schemaVersion"] = 1.into();
        println!("{result}");
    } else {
        let data = &result["data"];
        if req.command == "restore" {
            println!(
                "只读恢复候选，完整性 {}，未选择或写入。项目 {}，跳过 {}",
                data["complete"], data["projects"], data["skipped"]
            );
        } else if req.command == "sync" {
            if data["actions"][0]["reason"] == "sourceMismatch" {
                println!("同步预演暂停，当前采集来源与已有批次不一致。请核对 CODEX_HOME。");
                for failure in data["actions"].as_array().into_iter().flatten().skip(1) {
                    println!(
                        "暂停，无法读取来源 {}，不能按空分支处理。",
                        failure["device"]
                    );
                }
                return Ok(status);
            }
            if data["sourceReason"] == "discoveryIncomplete" {
                println!("设备发现不完整，待授权列表不可用。已按本次选择核对来源。");
            }
            println!("只读同步预演，本机 {}，参与来源 {}，排除 {}，待授权 {}，来源说明 {}。正式执行前须重新核对。",data["device"],data["sourceDeviceIds"],data["excluded"],data["pendingAuthorization"],data["sourceReason"]);
            println!("项目 {}", data["projects"]);
            for action in data["actions"].as_array().into_iter().flatten() {
                let label = match action["action"].as_str() {
                    Some("publish") => "拟发布",
                    Some("restore") => "拟引入",
                    Some("unchanged") => "无变化",
                    Some("none") => "无操作",
                    _ => "暂停",
                };
                let why = match action["reason"].as_str() {
                    Some("projectMetadataChanged") => "项目资料变化",
                    Some("ownershipUnknown") => "无法核对原项目归属",
                    Some("moveNeedsBoth") => "跨项目移动需同时选择原项目和目标项目",
                    Some("moveReview") => "跨项目移动需整体复核",
                    Some("dependencyReview") => "需复核关联来源，不自动扩大范围",
                    Some("mappingRequired") => "需先确认项目映射",
                    Some("noCommonVersion") => "缺少共同版本",
                    Some("sourceUnavailable") => "无法读取来源，不能按空分支处理",
                    Some("observationFailed") => "无法核实项目或快照",
                    Some("incompleteOrArchived") => "采集不完整、项目已归档或移动待核对",
                    Some("queryOnly") => "仅限查阅",
                    Some("mediaReview") => "附件需复核",
                    Some("localMissingWithoutBaseline") => "本机缺失，须裁决，不能推断删除",
                    Some("divergentSources") => "多个来源内容分歧",
                    Some("remoteOnly") => "仅来源有记录",
                    Some("localOnly") => "仅本机有记录",
                    Some("localChanged") => "本机内容变化",
                    Some("sameObservedHistory") => "已观察历史一致",
                    Some("empty") => "未发现会话",
                    _ => "请核对操作原因",
                };
                println!("{label}，{why}。{action}");
            }
        } else {
            println!("来源设备 {data}");
            if let Some(q) = result["confirmations"].get(0) {
                println!(
                    "{} 原命令追加 --confirm {}=save 或 =cancel。",
                    q["question"].as_str().unwrap_or_default(),
                    q["id"].as_str().unwrap_or_default()
                );
            }
        }
    }
    Ok(status)
}
