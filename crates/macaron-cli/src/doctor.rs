pub use macaron_app_server::in_process::doctor::{report, Service, Storage};
use std::env;
pub fn print_report(json: bool) -> u8 {
    let result = report(
        env::current_dir().ok().as_deref(),
        Service::Unprobed,
        Storage::Unconfigured,
    );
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
