use super::*;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn legacy_summary(home: &Path, source: &Path) -> Option<Value> {
    let dir = home.join(".macaron");
    let lock = try_directory_lock(&dir, LockMode::Shared)?;
    #[cfg(windows)]
    let owner = 0;
    #[cfg(windows)]
    let _guard = lock;
    #[cfg(unix)]
    let owner = lock.metadata().ok()?.uid();
    let path = dir.join("local.json");
    legacy_only(&dir)?;
    private(&path, owner, false)?;
    let raw = fs::read(path).ok()?;
    let c: Value = serde_json::from_slice(&raw).ok()?;
    validate_config(&c, &raw)?;
    let target = Path::new(c["target"].as_str()?);
    let identity = dir.join("identity");
    private(target, owner, true)?;
    private(&identity, owner, true)?;
    for (a, b) in [(source, target), (source, &dir), (&dir, target)] {
        if !source.is_absolute() || macaron_runtime::local::overlap(a, b) {
            return None;
        }
    }
    let blank = empty(target, owner)?;
    let device = if empty(&identity, owner)? {
        if !blank || dir.join("comparison").symlink_metadata().is_ok() {
            return None;
        }
        None
    } else {
        let id = Device::open(Local::open(identity).ok()?)
            .ok()?
            .source()
            .id();
        key(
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
