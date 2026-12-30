use super::*;
use std::sync::{Arc, OnceLock};

#[derive(Default)]
pub(crate) struct WriteReport {
    pub reason: OnceLock<String>,
    pub limits: OnceLock<serde_json::Value>,
}
pub(crate) type Notice = Arc<WriteReport>;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Limits {
    file_bytes: Option<u64>,
    repository_bytes: Option<u64>,
    #[serde(skip)]
    notice: Notice,
}

pub fn full(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded | io::ErrorKind::FileTooLarge
    )
}

impl Local {
    pub(crate) fn set_limits(
        &mut self,
        dir: &Path,
        dataset: uuid::Uuid,
        notice: Notice,
    ) -> Option<()> {
        let path = dir.join(format!("limits-{dataset}.json"));
        if !checks::absent(&path).ok()? {
            checks::ensure_file(&path).ok()?;
            self.limits = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        }
        let _ = notice.limits.set(serde_json::json!({
            "fileBytes": self.limits.file_bytes, "repositoryBytes": self.limits.repository_bytes,
            "availableBytes": null
        }));
        self.limits.notice = notice;
        Some(())
    }

    // The caller holds the writer lock. Count actual flat repository bytes,
    // including immutable candidates from prior attempts, never display estimates.
    pub(super) fn check_size(&self, path: &Path, size: u64, extra: u64) -> Result<()> {
        if let Some(limit) = self.limits.file_bytes.filter(|limit| size > *limit) {
            return Err(self.limit(path, format!("单文件 {size} 字节超过上限 {limit} 字节")));
        }
        if let Some(limit) = self.limits.repository_bytes {
            let mut total = size.checked_add(extra).ok_or(Error::Denied)?;
            for entry in fs::read_dir(&self.root).map_err(failure)? {
                let entry = entry.map_err(failure)?;
                if entry.path() == path {
                    continue;
                }
                let m = entry.metadata().map_err(failure)?;
                if !regular(&m) {
                    return Err(Error::Denied);
                }
                total = total.checked_add(m.len()).ok_or(Error::Denied)?;
            }
            if total > limit {
                return Err(self.limit(
                    path,
                    format!("仓库写入后 {total} 字节超过上限 {limit} 字节"),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn limit(&self, path: &Path, reason: String) -> Error {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let _ = self
            .limits
            .notice
            .reason
            .set(format!("Local 仓库 {name} 写入失败，{reason}。"));
        Error::Capacity
    }

    pub(crate) fn capacity_failed(&self) -> bool {
        self.limits.notice.reason.get().is_some()
    }

    pub(crate) fn check_stage(&self, key: &Key, size: u64) -> Result<()> {
        self.check_size(&self.object(key)?, size, 0)
    }

    // Check the final pair before sealing a first batch and entering Intent.
    pub(crate) fn check_first(&self, name: &str, root: &Key, seal: u64) -> Result<()> {
        let record = Record {
            name: name.into(),
            version: 1,
            target: Target::from_key(root)?,
        };
        let size = serde_json::to_vec(&record)
            .map_err(|_| Error::Denied)?
            .len();
        self.check_size(
            &self.object(&Key::Named(crate::repository::CLOSED.into()))?,
            seal,
            0,
        )?;
        self.check_size(&self.reference(name)?, size as u64, seal)
    }
}

#[test]
fn quota_boundaries() {
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(uuid::Uuid::new_v4().to_string());
    create_dir(&root).unwrap();
    let old = Key::Named("old".into());
    let new = Key::Named("new".into());
    let mut store = Local::open(&root).unwrap();
    store.put(&old, b"prior").unwrap();
    store.compare_exchange("head", None, &old).unwrap();
    let before = store.read_ref("head").unwrap();
    let candidate = [7; 256];
    let used = || {
        fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().metadata().unwrap().len())
            .sum::<u64>()
    };
    let initial = used();
    for file in [true, false] {
        for limit in [255, 256, 257] {
            store.limits = Limits::default();
            if file {
                store.limits.file_bytes = Some(limit);
            } else {
                store.limits.repository_bytes = Some(initial + limit);
            }
            let r = store.put(&new, &candidate);
            let reader = Local::open(&root).unwrap();
            if limit < 256 {
                assert_eq!(r, Err(Error::Capacity));
                assert_eq!(reader.get(&new), Err(Error::Missing));
                assert_eq!(used(), initial);
            } else {
                r.unwrap();
                assert_eq!(reader.get(&new).unwrap(), candidate);
                fs::remove_file(store.object(&new).unwrap()).unwrap();
            }
            assert_eq!(reader.read_ref("head").unwrap(), before);
            assert_eq!(reader.get(&old).unwrap(), b"prior");
        }
    }
    store.limits = Limits::default();
    store.put(&new, &candidate).unwrap();
    let total = used();
    store.limits.repository_bytes = Some(total - 1);
    assert_eq!(
        store.compare_exchange("head", Some(1), &new),
        Err(Error::Capacity)
    );
    store.limits.repository_bytes = Some(total);
    store.interrupt_next_write();
    assert_eq!(
        store.compare_exchange("head", Some(1), &new),
        Err(Error::Unknown)
    );
    let reader = Local::open(&root).unwrap();
    assert_eq!(reader.read_ref("head").unwrap(), before);
    assert_eq!(reader.get(&old).unwrap(), b"prior");
    assert_eq!(used(), total);
    store.compare_exchange("head", Some(1), &new).unwrap();
    let reader = Local::open(&root).unwrap();
    assert_eq!(
        reader
            .get(&reader.read_ref("head").unwrap().object)
            .unwrap(),
        candidate
    );
    assert_eq!(reader.get(&old).unwrap(), b"prior");
    fs::remove_dir_all(root).unwrap();
}
