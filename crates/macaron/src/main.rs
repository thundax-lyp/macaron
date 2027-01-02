mod bootstrap;
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    // run owns usage and generic errors. Keep partial reports intact.
    dispatch(&args)
}
pub(crate) fn dispatch(args: &[&str]) -> ExitCode {
    let mut host = bootstrap::host();
    if args
        .iter()
        .copied()
        .take_while(|arg| *arg != "--")
        .any(|arg| arg == "--non-interactive")
    {
        if let Some(connection) = &mut host.connection {
            connection.vault = Some(std::sync::Arc::new(
                macaron_adapters::credential::Unattended,
            ));
        }
        return macaron_cli::dispatch(args, host, |_| Err("无人值守模式无法办理本机授权。"));
    }
    macaron_cli::dispatch_with_reader(args, host, bootstrap::credentials, bootstrap::personal_read)
}
