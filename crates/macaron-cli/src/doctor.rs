pub use macaron_app_server::in_process::doctor::{report, Service, Storage};
use std::env;
pub fn print_report(
    host: &macaron_app_server::in_process::Host,
    json: bool,
    program: Option<&str>,
) -> u8 {
    let cwd = env::current_dir().ok();
    let result = match program {
        Some(p) => macaron_app_server::in_process::doctor::trusted_report(
            host.diagnose,
            cwd.as_deref(),
            p.as_ref(),
        ),
        None => report(cwd.as_deref(), Service::Unprobed, Storage::Unconfigured),
    };
    if json {
        println!("{result}");
    } else {
        println!("Macaron Session Sync · {} 项检查", result["data"]["checks"]);
        for item in result["results"].as_array().unwrap() {
            let field = |name: &str| item[name].as_str().unwrap();
            println!(
                "{} [{}] {} {}",
                field("subject"),
                field("status"),
                field("finding"),
                field("advice")
            );
        }
    }
    u8::from(result["success"] != true)
}
