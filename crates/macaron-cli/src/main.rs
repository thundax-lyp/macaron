#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[path = "setup.rs"]
mod setup;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    // run owns usage and generic errors. Keep partial reports intact.
    dispatch(&args)
}
pub(crate) fn dispatch(args: &[&str]) -> ExitCode {
    let mut status = 0;
    let code = macaron_cli::run(args, |request| {
        #[cfg(any(unix, windows))]
        if matches!(request.command, "restore" | "verify" | "thread read")
            && request.options.contains_key("source")
            || request.command == "backup" && request.options.contains_key("output")
        {
            status = macaron_cli::portable::run(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if matches!(request.command, "sync" | "diff" | "device list")
            || request.command == "setup" && request.options.keys().any(|k| k.ends_with("-device"))
        {
            status = macaron_cli::sources::run(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if request.command == "restore" {
            status = macaron_cli::archive::restore(request)?;
            return Ok(());
        }
        #[cfg(any(unix, windows))]
        if request.command == "project list" {
            return macaron_cli::projects::run(request);
        }
        #[cfg(any(unix, windows))]
        if macaron_cli::archive::handles(request.command) {
            status = macaron_cli::archive::run(request)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "project bind" {
            status = macaron_cli::projects::bind(request)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "setup" {
            status = setup::run(request)?;
            return Ok(());
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if request.command == "status" {
            let result = macaron_app_server::in_process::status()?;
            if request.options.contains_key("json") {
                println!("{result}")
            } else {
                let d = &result["data"];
                println!(
                    "最近任务 {}，上次成功 备份 {} 恢复 {} 同步 {}，本机检查时间 {}。来源状态 {}，上次观察时间 {}，版本 {}，范围 {}，观察会话数 {}（非实时）",
                    d["lastResult"],
                    d["lastBackupAt"],
                    d["lastRestoreAt"],
                    d["lastSyncAt"],
                    d["checkedAt"],d["remoteStatus"],d["remoteObservedAt"],d["remoteVersion"],d["remoteScope"],d["threads"]["total"]
                );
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
            status = macaron_cli::doctor::print_report(
                request.options.contains_key("json"),
                request.options.get("trusted-codex").map(|v| v[0]),
            );
            return Ok(());
        }
        Err("Command unavailable in this build. Check for updates.")
    });
    ExitCode::from(code.max(status))
}
