use std::process::Command;

#[test]
fn help_and_version_are_available() {
    for (flag, expected) in [
        ("--help", "Usage: macaron"),
        ("--version", env!("CARGO_PKG_VERSION")),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .arg(flag)
            .output()
            .unwrap();
        assert!(result.status.success());
        assert!(String::from_utf8_lossy(&result.stdout).contains(expected));
    }
}

#[test]
fn help_distinguishes_available_handlers_from_syntax() {
    for (command, expected) in [
        ("doctor", "静态检查"),
        ("restore", "restore --snapshot <id> --thread <id>"),
        ("backup", "backup --project <sync-id>"),
        (
            "thread read",
            "thread read <thread-id> --snapshot <snapshot-id>",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .args(command.split_whitespace())
            .arg("--help")
            .output()
            .unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        let unavailable =
            !cfg!(any(unix, windows)) && matches!(command, "backup" | "thread read" | "restore");
        assert!(text.contains(if unavailable {
            "仅支持参数解析"
        } else {
            expected
        }));
    }
}

#[test]
fn unknown_command_fails_without_reporting_success() {
    let result = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .arg("__unknown_command__")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(!result.stderr.is_empty());
}
