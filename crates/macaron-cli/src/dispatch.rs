use std::process::ExitCode;
pub fn dispatch(
    args: &[&str],
    host: macaron_app_server::in_process::Host,
    credentials: impl FnOnce(&crate::Request) -> Result<bool, &'static str>,
) -> ExitCode {
    dispatch_with_reader(args, host, credentials, |_| false)
}
pub fn dispatch_with_reader(
    args: &[&str],
    host: macaron_app_server::in_process::Host,
    credentials: impl FnOnce(&crate::Request) -> Result<bool, &'static str>,
    reader: impl FnOnce(&str) -> bool,
) -> ExitCode {
    let mut status = 0;
    let code = crate::run(args, |mut request| {
        request.platform = Some(host.platform);
        request.log = Some(host.log);
        request.connection = host.connection.clone();
        request.connect = Some(host.connect);
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "thread analyze" {
            let result = macaron_app_server::in_process::analysis::run(&request, host, reader)
                .ok_or("模型分析未完成。")?;
            let json = request.options.contains_key("json");
            let result = match result {
                Ok(answer) => answer,
                Err(rows) => {
                    status = 1;
                    let message = "模型分析未完成。交付不明时勿重发。";
                    if json {
                        println!(
                            "{}",
                            serde_json::json!({"schemaVersion":1,"success":false,"error":message,"delivery":rows})
                        );
                    } else {
                        eprintln!("{message}");
                        for (index, row) in rows.iter().enumerate() {
                            let (page, state) = if let Some(page) = row.delivered.first() {
                                (page, "已交付")
                            } else if let Some(page) = row.unconfirmed.first() {
                                (page, "无法确认")
                            } else if let Some(page) = row.missing.as_ref().and_then(|v| v.first())
                            {
                                (page, "未交付")
                            } else {
                                continue;
                            };
                            eprintln!("材料 {index} 页 {page}：{state}");
                        }
                    }
                    return Ok(());
                }
            };
            if json {
                println!(
                    "{}",
                    serde_json::json!({"success":true,"schemaVersion":1,"data":{"answer":result,"delivery":"complete"}})
                );
            } else {
                println!("{result}");
            }
            return Ok(());
        }
        macaron_app_server::in_process::authorize_output(&request, reader)?;
        let _task = match request.begin_write() {
            Ok(task) => task,
            Err(e) if request.options.contains_key("json") => {
                println!("{}", macaron_app_server::in_process::writer_error(e));
                status = 1;
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        #[cfg(any(unix, windows))]
        if matches!(request.command, "restore" | "verify" | "thread read")
            && request.options.contains_key("source")
            || request.command == "backup" && request.options.contains_key("output")
        {
            status = crate::portable::run(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if matches!(request.command, "init" | "sync" | "diff" | "device list")
            || request.command == "setup"
                && request.options.keys().any(|k| {
                    k.ends_with("-device") || matches!(*k, "include-pins" | "include-groups")
                })
        {
            status = crate::sources::run(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if matches!(request.command, "thread create" | "thread trust-origin") {
            use std::io::Read;
            let create = request.command == "thread create";
            let (notice, confirm) = if create {
                ("将在指定项目中新建会话并向当前模型发送标准输入。仅输入一行非敏感文本，可能产生费用。确认用 --confirm model=send。","model=send")
            } else {
                ("仅导入原设备独立提供的回执。须经可信渠道核对摘要，不得使用仓库声明。确认用 --confirm origin=trust。","origin=trust")
            };
            if request
                .options
                .get("confirm")
                .is_none_or(|v| v != &[confirm])
            {
                return Err(notice);
            }
            eprintln!("{notice}");
            let mut input = String::new();
            std::io::stdin()
                .take(4097)
                .read_to_string(&mut input)
                .map_err(|_| "输入不可读。")?;
            if input.len() > 4096 {
                return Err("输入过长。");
            }
            let result = macaron_app_server::in_process::projects::origin(&request, input.trim())
                .ok_or(if create {
                "无法核实首轮，可能已发送，请核对宿主，勿自动重试。"
            } else {
                "回执无效、冲突或无法保存。"
            })?;
            println!(
                "{}",
                serde_json::json!({"success":true,"schemaVersion":1,"data":result})
            );
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if request.command == "restore" {
            status = crate::archive::restore(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if request.command == "project list" {
            return crate::projects::run(request);
        }
        #[cfg(any(unix, windows))]
        if crate::archive::handles(request.command) {
            status = crate::archive::run(request)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "project bind" {
            status = crate::projects::bind(request)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "setup" {
            status = crate::setup::run(request, credentials)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "status" {
            let result = macaron_app_server::in_process::status(
                host.platform,
                request
                    .options
                    .get("limit")
                    .and_then(|v| v.first()?.parse().ok()),
                request
                    .options
                    .get("cursor")
                    .and_then(|v| v.first().copied()),
            )?;
            status = u8::from(result["success"] != true);
            if request.options.contains_key("json") {
                println!("{result}")
            } else if status != 0 {
                println!("{}", result["error"]);
            } else {
                let d = &result["data"];
                println!(
                    "最近任务 {}，上次成功 备份 {} 恢复 {} 同步 {}，本机检查时间 {}。来源状态 {}，上次观察时间 {}，版本 {}，范围 {}，观察会话数 {}，已协调 {}，仅供查询 {}，未核实 {}（非实时）",
                    d["lastResult"],
                    d["lastBackupAt"],
                    d["lastRestoreAt"],
                    d["lastSyncAt"],
                    d["checkedAt"],d["remoteStatus"],d["remoteObservedAt"],d["remoteVersion"],d["remoteScope"],d["threads"]["total"],d["threads"]["synced"],d["threads"]["queryOnly"],d["threads"]["unverified"]
                );
                if d["members"].is_array() {
                    println!(
                        "观察 {} 分类 {} 明细 {} 续页 {}",
                        d["observationId"], d["threads"], d["members"], d["nextCursor"]
                    );
                }
            }
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if matches!(request.command, "repair" | "inspect") {
            let result = macaron_app_server::in_process::projects::maintenance(&request).ok_or(
                "无法核实本机登记、目标或确认。请核对原生项目 ID、线程和私有目录，重新预览。",
            )?;
            status = u8::from(result["success"] != true);
            if request.options.contains_key("json") {
                println!("{result}")
            } else {
                println!(
                    "本机核验 {} 项，{}。",
                    result["data"]["count"], result["data"]["results"]
                );
                for a in result["data"]["actions"].as_array().unwrap() {
                    println!(
                        "{} 移除 --dry-run 后追加 --confirm {}={}，取消用 --confirm {}=cancel。",
                        a,
                        a["id"].as_str().unwrap(),
                        a["value"].as_str().unwrap(),
                        a["id"].as_str().unwrap()
                    );
                }
            }
            return Ok(());
        }
        if request.command == "doctor" {
            status = crate::doctor::print_report(
                &host,
                request.options.contains_key("json"),
                request.options.get("trusted-codex").map(|v| v[0]),
            );
            return Ok(());
        }
        Err("Command unavailable in this build. Check for updates.")
    });
    ExitCode::from(code.max(status))
}
