use std::{path::Path, process::Command};

// Exercise real DACL changes in the disposable test tree. Reset restores
// the private ACL inherited from the test account's temporary directory.
pub fn mode(path: &Path, bits: u32) {
    let mut command = Command::new("icacls.exe");
    command.arg(path);
    if matches!(bits, 0o600 | 0o700) {
        if macaron_adapters::storage::local::ntfs::private(path, path.is_dir()).is_some() {
            return;
        }
        command.arg("/reset");
    } else {
        command.args(["/grant", "*S-1-1-0:R"]);
    }
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        macaron_adapters::storage::local::ntfs::private(path, path.is_dir()).is_some(),
        matches!(bits, 0o600 | 0o700)
    );
}
