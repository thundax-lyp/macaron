use super::*;
use macaron_core::storage::local::Platform;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn legacy_summary(platform: Platform, home: &Path, source: &Path) -> Option<Value> {
    let dir = home.join(".macaron");
    let lock = (platform.files.try_directory_lock)(&dir, LockMode::Shared)?;
    #[cfg(windows)]
    let owner = 0;
    #[cfg(windows)]
    let _guard = lock;
    #[cfg(unix)]
    let owner = lock.metadata().ok()?.uid();
    let path = dir.join("local.json");
    legacy_only(&dir)?;
    (platform.files.private_path)(&path, owner, false)?;
    let raw = fs::read(path).ok()?;
    let c: Value = serde_json::from_slice(&raw).ok()?;
    validate_config(&c, &raw)?;
    let target = Path::new(c["target"].as_str()?);
    let identity = dir.join("identity");
    (platform.files.private_path)(target, owner, true)?;
    (platform.files.private_path)(&identity, owner, true)?;
    for (a, b) in [(source, target), (source, &dir), (&dir, target)] {
        if !source.is_absolute() || (platform.files.overlap)(a, b) {
            return None;
        }
    }
    let blank = empty(platform, target, owner)?;
    let device = if empty(platform, &identity, owner)? {
        if !blank || dir.join("comparison").symlink_metadata().is_ok() {
            return None;
        }
        None
    } else {
        let id = Device::open(platform.open(identity).ok()?)
            .ok()?
            .source()
            .id();
        key(
            platform,
            &dir,
            owner,
            false,
            &json!([
                id,
                c["dataset"],
                c["target"],
                c["syncId"],
                c["nativeProject"]
            ]),
        )?;
        Some(id)
    };
    Some(
        json!({"configured":true,"storage":"local","repository":"legacy","device":device,"bound":true,"redaction":"mask"}),
    )
}
