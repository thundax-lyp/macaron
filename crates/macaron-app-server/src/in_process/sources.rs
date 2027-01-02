use crate::in_process::Request;
use macaron_runtime::sync::relationship::{Locked, Problem};
use macaron_runtime::{
    local::LockMode,
    sync::sources::{self, Changes},
};
use serde_json::{json, Value};

use macaron_runtime::sync::{
    init::{self, Mode, Outcome},
    Sync,
};

pub(crate) enum Action {
    Init,
    Preview,
    Sync {
        flags: (Option<bool>, Option<bool>),
        unattended: bool,
        log: super::Journal,
        connection: Option<macaron_runtime::remote::Connection>,
    },
}
fn problem(error: Problem) -> Value {
    let (code, message) = match error {
        Problem::ProjectRequired => ("PROJECT_REQUIRED", "请明确选择一个本机项目。"),
        Problem::Unbound => ("PROJECT_UNBOUND", "未找到已绑定的本机项目。"),
        Problem::Unavailable => ("PROJECT_UNAVAILABLE", "无法核实本机项目绑定。"),
        Problem::InvalidState => (
            "INIT_STATE_INVALID",
            "初始化记录损坏或不可读，请核实本机状态。",
        ),
        Problem::Stale => ("INIT_STALE", "初始化确认已失效，请重新执行 init。"),
        Problem::InvalidChoice => ("INIT_STALE", "请明确选择本轮列出的来源项目。"),
        Problem::Cancelled => ("INIT_CANCELLED", "已取消初始化。"),
    };
    json!({"success":false,"error":message,"data":{"code":code,"published":false,"baselineAdvanced":false}})
}
fn init_report(locked: &Locked, mode: Mode, outcome: Outcome) -> Value {
    let mut report = json!({"success":true,"data":{"initialized":false,"project":locked.project(),"sourceDeviceIds":locked.selected(),"published":false,"baselineAdvanced":false,"next":"sync"}});
    if matches!(mode, Mode::Preview) {
        report["data"]["preview"] = json!(true);
    }
    match outcome {
        Outcome::Failed(error) => return problem(error),
        Outcome::Ready(ready) => report["data"]["initialized"] = json!(ready),
        Outcome::Review {
            token,
            reviews,
            choices,
        } => {
            report["success"] = json!(false);
            report["data"]["code"] = json!("INIT_REQUIRED");
            report["data"]["next"] = json!("init");
            report["data"]["review"] = Value::Array(reviews);
            report["error"] = json!("请对待确认的项目分别执行 macaron init，并保持来源选择一致。");
            if matches!(mode, Mode::Manual(_)) {
                if choices.requires_separate_init() {
                    report["error"] = json!("多个来源需要指定项目，请按 --from 分别初始化。");
                    return report;
                }
                let mut options = match choices.question() {
                    None => vec![json!({"value":"initialize","label":"建立关系"})],
                    Some((_, ids)) => ids
                        .iter()
                        .map(|id| json!({"value":format!("initialize:{id}"),"label":id}))
                        .collect(),
                };
                options.push(json!({"value":"cancel","label":"取消"}));
                report["error"] = json!("请确认初始关系。");
                report["confirmations"] = json!([{"id":token,"subject":"relationship","question":"核对来源项目和本机缺项后选择对应关系。接收、补回和发布另行确认。","options":options}]);
            }
        }
    }
    report
}
pub(crate) fn coordinate<T: macaron_core::provider::Native>(
    request: macaron_runtime::sync::relationship::Request<'_>,
    platform: macaron_core::storage::local::Platform,
    action: Action,
    answers: &[(&str, &str)],
    mut connect: impl FnMut(bool) -> Option<T>,
) -> Option<Value> {
    let Some(locked) = request.open(platform) else {
        if matches!(action, Action::Sync { .. }) && request.storage_denied(platform) == Some(true) {
            return Some(
                json!({"success":false,"error":"存储目录不可访问或权限不满足要求，请恢复执行账户权限后重试。","data":{"code":"STORAGE_ACCESS_DENIED","published":false,"baselineAdvanced":false}}),
            );
        }
        return None;
    };
    let mode = match action {
        Action::Init => Mode::Manual(answers),
        Action::Preview => Mode::Preview,
        Action::Sync { .. } => Mode::Automatic,
    };
    if !locked.verify_only() {
        let pending = match locked.pending() {
            Ok(p) => p,
            Err(r)
                if matches!(mode, Mode::Automatic)
                    && request.second.is_none()
                    && request.binding.is_none()
                    && answers.is_empty()
                    && r == Problem::Unbound =>
            {
                return Sync::record_failure(&locked, problem(r))
            }
            Err(r) => return Some(problem(r)),
        };
        if !pending.ready() || !matches!(mode, Mode::Automatic) {
            let outcome = init::prepare(pending, mode, || connect(false))?;
            if !matches!((mode, &outcome), (Mode::Automatic, Outcome::Ready(true))) {
                return Some(init_report(&locked, mode, outcome));
            }
        }
    }
    let Action::Sync {
        flags,
        log,
        connection,
        unattended,
    } = action
    else {
        return None;
    };
    if flags != (None, None) {
        locked.save_preferences(flags)?;
    }
    if unattended {
        Sync::unattended(locked, log, connection, connect)
    } else {
        Sync::execute(locked, log, connection, answers, connect)
    }
}

pub fn run<T>(req: &Request, deliver: impl FnOnce(Value) -> T) -> Result<T, &'static str> {
    let platform = req.platform.ok_or("缺少本机服务。")?;
    let opts = &req.options;
    let dry = opts.contains_key("dry-run");

    let home = crate::in_process::home_dir().ok_or("请设置 HOME。")?;
    let dir = home.join(".macaron");
    if req.command == "init" || req.command == "sync" && !dry {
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
                run_id: opts.get("run-id").map(|v| v[0]),
                recover_thread: opts.get("recover-thread").map(|v| v[0]),
                from: opts.get("from").map(Vec::as_slice),
                channel: "cli",
                binding: None,
            },
            platform,
            if req.command == "sync" {
                Action::Sync {
                    flags: (None, None),
                    unattended: opts.contains_key("non-interactive")
                        && !opts.contains_key("recover-thread")
                        && opts.get("project").is_none_or(|ids| ids.len() == 1),
                    log: req.log.ok_or("缺少发布日志服务。")?,
                    connection: req.connection.clone(),
                }
            } else if dry {
                Action::Preview
            } else {
                Action::Init
            },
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
        .ok_or("未核实初始化或同步状态，请检查授权、来源和本机状态，结果未知时先查批次。")?;
        // Initialization and storage refusals can return before Sync::execute.
        if let Some(id) = opts.get("run-id").filter(|_| r.get("run").is_none()) {
            r["run"] = json!({"id":id[0],"project":project,"sources":opts.get("from")});
        }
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
        "setup" if opts.contains_key("include-pins") || opts.contains_key("include-groups") => {
            if opts.keys().any(|k| {
                !matches!(
                    *k,
                    "include-pins"
                        | "include-groups"
                        | "project"
                        | "json"
                        | "dry-run"
                        | "non-interactive"
                )
            }) || opts.get("project").is_some_and(|v| v.len() != 1)
            {
                return Err("请单独指定一个项目设置组织偏好。");
            }
            let flag = |key: &str| opts.get(key).map(|v| v[0] == "true");
            sources::preferences(
                platform,
                &dir,
                opts.get("project").map(|v| v[0]),
                flag("include-pins"),
                flag("include-groups"),
                dry,
            )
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
