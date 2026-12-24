use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(|s| s.to_str())
    {
        Some("--version" | "-V") => println!(
            "{}",
            macaron_core::version_line("macaron").expect("valid CLI name")
        ),
        Some("--help" | "-h") | None => {
            println!("Session Sync (development)\nUsage: macaron [--help | --version]")
        }
        _ => {
            eprintln!("Session Sync: unsupported command in this development build");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
