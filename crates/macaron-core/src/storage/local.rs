//! Local repository capabilities. The store owns the guards for its publication.
use super::{Capabilities, Error, Key, ObjectStore, Reference};
use serde_json::Value;
use std::{
    fs::{File, Metadata},
    io,
    path::Path,
    rc::Rc,
    sync::{Arc, OnceLock},
};
use uuid::Uuid;
type Check<T> = std::result::Result<T, &'static str>;
pub mod checks {
    use super::{Key, Uuid, Value};
    use serde_json::json;
    use std::path::Path;
    pub type Result<T> = std::result::Result<T, &'static str>;
    pub const UNSAFE: &str =
    "请使用当前用户独占的规范绝对目录，Unix 权限设为 0700，Windows 使用私有且可继承的 NTFS ACL。";
    pub const ACCESS: &str = "无法确认本地目录可读写和条件发布能力，请检查权限、文件系统和目录锁。";
    pub const STALE: &str = "确认已失效或已取消。请重新检查目标。";
    pub const STATE: &str = "本机状态不完整或与仓库不符，请保留现场并检查配置和仓库引用。";
    pub type Comparison = fn(super::Platform, &Path, u32, bool, &Value) -> Option<[u8; 32]>;
    pub fn metadata(dataset: Uuid) -> (Key, Vec<u8>) {
        (
            Key::Named(dataset.to_string()),
            json!({"dataset":dataset,"version":1})
                .to_string()
                .into_bytes(),
        )
    }

    pub use super::RepositoryScan;
}
#[derive(Clone, Copy)]
pub enum LockMode {
    Shared,
    Exclusive,
}

#[derive(Default)]
pub struct WriteReport {
    pub reason: OnceLock<String>,
    pub limits: OnceLock<serde_json::Value>,
}
pub type Notice = Arc<WriteReport>;

pub trait Scan {
    fn check(&self, path: &Path) -> Check<()>;
}
pub type RepositoryScan = Rc<dyn Scan>;
pub trait Watch {
    fn current(&self, root: &Path) -> Option<RepositoryScan>;
}
pub trait Archive: ObjectStore {
    // Missing means the reference itself is absent. A dangling object is corrupt.
    fn read_record(&self, name: &str) -> Result<(Reference, Vec<u8>), RecordError>;
    fn commit_record(
        &mut self,
        name: &str,
        expected: Option<u64>,
        raw: &[u8],
    ) -> Result<u64, Error>;
    fn baseline_bytes(&self, row: &Baseline) -> Result<Vec<u8>, RecordError>;
    fn baseline(
        &self,
        name: &str,
        scope: (&str, &str, &str),
    ) -> Result<Option<(Reference, Baseline)>, RecordError>;
    fn interrupt_next_write(&mut self);
    fn fill_next_write(&mut self);
    fn lose_next_ack(&mut self);
    fn initialize_empty(&mut self, dir: &File, key: &Key, bytes: &[u8]) -> Result<(), Error>;
    fn configured(&mut self, dir: File, key: &Key, bytes: &[u8]) -> Result<(), Error>;
    fn device_refs(&self) -> Result<Vec<String>, Error>;
    fn select_branch(
        &mut self,
        name: String,
        refs: &[String],
        markers: &[Key],
    ) -> Result<(), Error>;
    fn check_staging(&self, markers: &[Key]) -> Result<(), Error>;
    fn track_marker(&mut self, key: &Key) -> Result<(), Error>;
    fn discard_markers(&mut self) -> Result<(), Error>;
    fn set_limits(&mut self, dir: &Path, dataset: uuid::Uuid, notice: Notice) -> Option<()>;
    fn capacity_failed(&self) -> bool;
    fn check_stage(&self, key: &Key, size: u64) -> Result<(), Error>;
    fn check_first(&self, name: &str, root: &Key, seal: u64) -> Result<(), Error>;

    fn check_restore_reads(self: Box<Self>, scan: Option<&RepositoryScan>) -> Option<Local>;
}
use crate::sync::baseline::Baseline;
#[derive(Debug, PartialEq, Eq)]
pub enum RecordError {
    Corrupt,
    Storage(Error),
}
impl From<Error> for RecordError {
    fn from(e: Error) -> Self {
        Self::Storage(e)
    }
}
pub type Local = Box<dyn Archive>;
impl ObjectStore for Local {
    fn capabilities(&self) -> Capabilities {
        (**self).capabilities()
    }
    fn is_empty(&self) -> Result<bool, Error> {
        (**self).is_empty()
    }
    fn get(&self, k: &Key) -> Result<Vec<u8>, Error> {
        (**self).get(k)
    }
    fn put(&mut self, k: &Key, v: &[u8]) -> Result<(), Error> {
        (**self).put(k, v)
    }
    fn read_ref(&self, n: &str) -> Result<Reference, Error> {
        (**self).read_ref(n)
    }
    fn compare_exchange(&mut self, n: &str, e: Option<u64>, k: &Key) -> Result<(), Error> {
        (**self).compare_exchange(n, e, k)
    }
}
/// The adapter releases its OS reservation on drop, including early returns.
pub type TaskGuard = Box<dyn Send>;
pub struct Files {
    pub task_lock: fn(&str) -> io::Result<TaskGuard>,
    pub open: fn(&Path) -> Result<Local, Error>,
    pub checked_target: fn(&Path, &Path, &Path) -> Check<(Local, File)>,
    pub scan: fn(&Path) -> Check<RepositoryScan>,
    #[cfg(target_os = "macos")]
    pub watch: fn(&Path) -> Option<Box<dyn Watch>>,
    #[cfg(unix)]
    pub change_stamp: fn(&Metadata) -> Value,
    /// Replace an existing record and confirm the directory update.
    pub publish_record: fn(&Path, &Path) -> Result<(), Error>,
    pub replace: fn(&Path, &Path) -> Result<(), Error>,
    #[cfg(unix)]
    pub no_extended_acl: fn(i32) -> Check<()>,
    pub private: fn(path: &Path) -> Check<()>,
    pub absent: fn(path: &Path) -> Check<bool>,
    pub writable_local: fn(dir: &File, path: &Path) -> Check<()>,
    pub lock: fn(path: &Path) -> Check<File>,
    pub ensure_files: fn(path: &Path) -> Check<()>,
    pub ensure_file: fn(path: &Path) -> Check<()>,
    pub read_setup: fn(path: &Path) -> Check<Value>,
    pub fingerprint: fn(path: &Path) -> Check<Value>,
    pub directory_id: fn(path: &Path) -> Check<[u64; 2]>,
    pub handle_id: fn(file: &File) -> Check<[u64; 2]>,
    pub private_path: fn(path: &Path, uid: u32, dir: bool) -> Option<()>,
    pub owner_field: fn(meta: &Metadata) -> u32,
    pub resource_stamp: fn(path: &Path, m: &Metadata) -> Option<Value>,
    pub rename_exclusive: fn(from: &Path, to: &Path) -> io::Result<()>,
    #[cfg(unix)]
    pub create_child: fn(&File, &Path) -> io::Result<()>,
    pub create_dir: fn(path: &Path) -> io::Result<()>,
    pub create_file: fn(path: &Path) -> io::Result<File>,
    pub effective_uid: fn() -> u32,
    pub try_directory_lock: fn(path: &Path, mode: LockMode) -> Option<File>,
    pub same_root: fn(a: &Path, b: &Path) -> bool,
    pub overlap: fn(a: &Path, b: &Path) -> bool,
    pub full: fn(e: &io::Error) -> bool,
}
#[derive(Clone, Copy)]
pub struct Platform {
    pub files: &'static Files,
    pub images: crate::assets::Decoder,
}
impl Platform {
    pub fn open(self, path: impl AsRef<Path>) -> Result<Local, Error> {
        (self.files.open)(path.as_ref())
    }
    pub fn repository(self, root: &Path, dir: &Path) -> Option<Local> {
        (self.files.read_setup)(&dir.join("setup.json")).ok()?;
        self.open(root).ok()
    }
}
