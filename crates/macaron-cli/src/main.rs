#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[path = "setup.rs"]
mod setup;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    // run owns usage and generic errors. Keep partial reports intact.
    dispatch(&args, setup::prompt)
}
pub(crate) fn dispatch(args: &[&str], prompt: setup::Prompt) -> ExitCode {
    let mut status = 0;
    let code = macaron_cli::run(args, |mut request| {
        let unlock = request.options.remove("unlock").is_some();
        if unlock && matches!(request.command, "thread search" | "thread occurrences") {
            request.options.insert("unlock", vec![]);
        }
        let package_unlock = unlock && request.options.contains_key("source");
        let action = || {
            #[cfg(any(unix, windows))]
            if matches!(request.command, "restore" | "verify" | "thread read")
                && request.options.contains_key("source")
                || request.command == "backup" && request.options.contains_key("output")
            {
                status = macaron_cli::portable::run(request, prompt, package_unlock)?;
                return Ok(());
            }
            #[cfg(any(unix, windows))]
            if matches!(request.command, "sync" | "device list")
                || request.command == "setup"
                    && request.options.keys().any(|k| k.ends_with("-device"))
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
            if matches!(
                request.command,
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
                status = setup::run(request, prompt)?;
                return Ok(());
            }
            if request.command == "doctor" {
                status = macaron_cli::doctor_a::print_report(request.options.contains_key("json"));
                return Ok(());
            }
            Err("Command unavailable in this build. Check for updates.")
        };
        if unlock && !package_unlock {
            setup::once(prompt, action)?
        } else {
            action()
        }
    });
    ExitCode::from(code.max(status))
}
