mod bootstrap;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    // run owns usage and generic errors. Keep partial reports intact.
    dispatch(&args)
}
pub(crate) fn dispatch(args: &[&str]) -> ExitCode {
    macaron_cli::dispatch(args, bootstrap::host(), bootstrap::credentials)
}
