use crate::asset_fixture::*;
#[cfg(any(unix, windows))]
#[test]
fn reopen_without_library() {
    use std::fs;
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap()
        }
    }
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("assets-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    let root = Temp(path);
    let refs = archive(&mut macaron_adapters::PLATFORM.open(&root.0).unwrap());
    verify(&macaron_adapters::PLATFORM.open(&root.0).unwrap(), &refs);
}
