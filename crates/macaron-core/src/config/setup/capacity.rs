use super::*;
use crate::local::overlap;

fn checked(path: &Path) -> Option<()> {
    private(path).ok()?;
    #[cfg(unix)]
    no_extended_acl(std::os::fd::AsRawFd::as_raw_fd(&File::open(path).ok()?)).ok()?;
    Some(())
}

// Both stores are flat. Count each physical address once, never walk references.
fn measure(path: &Path, expected_id: Option<[u64; 2]>) -> Option<u64> {
    checked(path)?;
    let id = directory_id(path).ok()?;
    if expected_id.is_some_and(|expected| expected != id) {
        return None;
    }
    let stamp = fingerprint(path).ok()?;
    let files = inventory(path)?;
    if files != inventory(path)?
        || fingerprint(path).ok()? != stamp
        || directory_id(path).ok()? != id
    {
        return None;
    }
    checked(path)?;
    files
        .values()
        .try_fold(0u64, |n, (len, _)| n.checked_add(*len))
}

type Inventory = std::collections::BTreeMap<std::ffi::OsString, (u64, SystemTime)>;

// Avoid contending with sync's nonblocking writer locks. Do not return a
// partial total if publication changes the visible set between observations.
fn inventory(path: &Path) -> Option<Inventory> {
    let mut files = Inventory::new();
    for entry in fs::read_dir(path).ok()? {
        let entry = entry.ok()?;
        let file = entry.path();
        ensure_file(&file).ok()?;
        let meta = file.symlink_metadata().ok()?;
        if !meta.is_file() {
            return None;
        }
        if files
            .insert(entry.file_name(), (meta.len(), meta.modified().ok()?))
            .is_some()
        {
            return None;
        }
    }
    Some(files)
}

fn usage(scope: &str, bytes: Option<u64>, kind: &str, limits: &str) -> Value {
    let (kind, limits) = if bytes.is_some() {
        (kind, limits)
    } else {
        ("unknown", "目录身份、访问权限或枚举完整性无法确认")
    };
    json!({"scope":scope,"bytes":bytes,"kind":kind,"source":"Local 文件长度","limits":limits})
}

/// Only the native launcher supplies paths. No project or history content is returned.
pub fn capacity(home: &Path, source: &Path, target: &Path) -> Option<Value> {
    let dir = home.join(".macaron");
    if overlap(source, &dir) || overlap(target, &dir) || overlap(source, target) {
        return None;
    }
    let config = || {
        checked(home)?;
        checked(&dir)?;
        if !absent(&dir.join("local.json")).ok()? {
            return None;
        }
        let c = read_setup(&dir.join("setup.json")).ok()?;
        let identity = dir.join("identity");
        checked(&identity)?;
        ensure_files(&identity).ok()?;
        let device = Device::open(Local::open(&identity).ok()?)
            .ok()?
            .source()
            .id();
        let id = serde_json::from_value(c["directory"].clone()).ok()?;
        if c.get("git").is_some()
            || c.get("s3").is_some()
            || c != expected(&c, target, id, uuid(&c["dataset"])?, device)?
        {
            return None;
        }
        Some((c, id, fingerprint(&dir).ok()?, fingerprint(&identity).ok()?))
    };
    let initial = config()?;
    let (ref c, id, ..) = initial;
    let archive = state_path(&dir, c, "received")?;
    let local = match absent(&archive) {
        Ok(true) => Some(0),
        Ok(false) => measure(&archive, None),
        Err(_) => None,
    };
    let repo = measure(target, Some(id));
    if config()? != initial {
        return None;
    }
    let time = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(json!({
        "observedAtUnixSeconds":time,
        "local":usage("当前数据集接收归档及资源",local,"measured","仅文件长度，不含 Codex 私有存储及其他数据集"),
        "repository":usage("当前 Local 仓库全部可见文件（含引用及元数据）",repo,"estimated","不含文件系统开销或不可见版本，不代表计费或可回收空间")
    }))
}
