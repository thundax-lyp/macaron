#[allow(dead_code)]
#[path = "../../src/bootstrap.rs"]
mod bootstrap;
fn main() -> std::process::ExitCode {
    // Only synthetic UUID-rooted fixture homes. Never default to the developer's home.
    let Some(home) = std::env::var_os("HOME").and_then(|h| std::fs::canonicalize(h).ok()) else {
        return std::process::ExitCode::FAILURE;
    };
    if !home.ancestors().take(4).any(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok())
    }) {
        return std::process::ExitCode::FAILURE;
    }
    let raw: Vec<_> = std::env::args().skip(1).collect();
    let args = raw.iter().map(String::as_str).collect::<Vec<_>>();
    macaron_cli::dispatch_with_reader(&args, bootstrap::host(), bootstrap::credentials, |_| true)
}
