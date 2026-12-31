use super::*;

#[test]
fn degraded_index() {
    check_damage(false, false);
}

#[test]
fn corrupt_index_and_segment() {
    check_damage(true, false);
}

#[test]
fn missing_or_truncated_segment_with_intact_index() {
    check_damage(false, true);
    check_damage(true, true);
}

#[test]
fn unknown_package_is_never_imported_or_rewritten() {
    let home = Home::new();
    let path = home.0.join("unknown.pack");
    fs::write(&path, b"unknown-format\nSYNTHETIC").unwrap();
    mode(&path, 0o600);
    let before = files(&home.0);
    for command in ["verify", "restore", "thread read a"] {
        home.run(&format!("{command} --source {}", path.display()), 1);
        assert_eq!(before, files(&home.0));
    }
}
