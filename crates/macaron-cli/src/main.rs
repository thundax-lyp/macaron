use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = raw.iter().map(|a| a.to_str().unwrap_or("")).collect();
    // run owns usage and generic errors. Keep partial reports intact.
    let mut status = 0;
    let code = macaron_cli::run(&args, |request| {
        if request.command == "doctor" {
            status = macaron_cli::doctor_a::print_report(request.options.contains_key("json"));
            return Ok(());
        }
        Err("Command unavailable in this build. Check for updates.")
    });
    ExitCode::from(code.max(status))
}
