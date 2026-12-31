//! Private staging and conditional publication for a single remote operation.
use crate::storage::local::Local;
use crate::{
    contracts::Failure,
    credential::{Access, Target},
};
use serde_json::Value;
use std::{
    fs::File,
    path::{Path, PathBuf},
};
use uuid::Uuid;
pub type Result<T> = std::result::Result<T, &'static str>;
pub mod git;
pub mod s3;

#[derive(Clone, serde::Serialize)]
#[serde(untagged)]
pub enum Endpoint {
    Git(git::Endpoint),
    S3(s3::Endpoint),
}
impl Endpoint {
    pub fn anchor(&self, home: &Path) -> PathBuf {
        match self {
            Self::Git(e) => e.anchor(home),
            Self::S3(e) => e.anchor(home),
        }
    }
    pub fn separate(&self, path: &Path, overlap: fn(&Path, &Path) -> bool) -> bool {
        match self {
            Self::Git(e) => e.path().is_none_or(|p| !overlap(p, path)),
            Self::S3(_) => true,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::Git(_) => "git",
            Self::S3(_) => "s3",
        }
    }
}

pub trait Publication {
    fn base(&self) -> &str;
    fn view(&self) -> &Path;
    fn separate(&self, p: &Path) -> bool;
    fn device(&self, id: Uuid) -> Result<(Local, File)>;
    fn snapshot(&self, id: &str) -> Option<Local>;
    fn still_current(&self) -> bool;
    fn publish_with(
        &self,
        scope: &str,
        before: &mut dyn FnMut() -> std::result::Result<(), Failure>,
    ) -> std::result::Result<(), Failure>;
    fn initialize(&self) -> Result<()>;
}
pub type Store = Box<dyn Publication>;
pub trait Factory: Send + Sync {
    fn configured(&self, config: &Value, vault: Access) -> Result<Store>;
    fn connect(&self, endpoint: &Endpoint, vault: Access) -> Result<Store>;
    fn verify(&self, endpoint: &Endpoint, home: &Path, target: &Target, value: &[u8]) -> bool;
}
