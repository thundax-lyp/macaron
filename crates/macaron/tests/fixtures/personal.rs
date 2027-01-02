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
    macaron_cli::dispatch_with_reader(&args, bootstrap::host(), bootstrap::credentials, |scope| {
        bootstrap::confirm_read(scope, |message| {
            if args.starts_with(&["thread", "analyze"]) {
                let source = std::env::var_os("CODEX_HOME")?;
                if std::fs::canonicalize(source).ok()? != home.parent()?.join("host") {
                    return None;
                }
                if std::env::var_os("FIXTURE_WAIT").is_some() {
                    eprintln!("confirming");
                    assert_eq!(std::io::stdin().read_line(&mut String::new()).unwrap(), 1);
                }
                if std::env::var_os("FIXTURE_CANCEL").is_some() {
                    return Some("invalid\n".into());
                }
                assert!(message.contains("一次模型分析") && message.contains("遮盖文本"));
            }
            let code = message.rsplit_once("确认码 ")?.1.split_once('，')?.0;
            Some(format!("{code}\n"))
        })
    })
}
