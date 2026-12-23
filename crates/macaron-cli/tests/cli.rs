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
fn unknown_command_fails_without_reporting_success() {
    let result = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .arg("__unknown_command__")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(!result.stderr.is_empty());
}
