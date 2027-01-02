use std::process::ExitCode;
pub fn dispatch(
    args: &[&str],
    host: macaron_app_server::in_process::Host,
    credentials: impl FnOnce(&crate::Request) -> Result<bool, &'static str>,
) -> ExitCode {
    let mut status = 0;
    let code = crate::run(args, |mut request| {
        request.platform = Some(host.platform);
        request.log = Some(host.log);
        request.connection = host.connection.clone();
        request.connect = Some(host.connect);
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
            || request.command == "setup" && request.options.keys().any(|k| k.ends_with("-device"))
        {
            status = crate::sources::run(request)?;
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
