use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    ExitCode::from(macaron_cli::run(&args, |_| {
        // Core does not expose executable operations yet.
        Err("Command unavailable in this build. Check for updates.")
    }))
}
