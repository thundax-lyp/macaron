//! Scope the local common version to this installation, dataset, project and logical thread.
use crate::snapshot::model::bytes;
use macaron_core::storage::local::Platform;
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) fn key(
    platform: Platform,
    dir: &Path,
    dataset: &str,
    sync: &str,
    id: &str,
) -> Option<String> {
    let key = crate::identity::Device::open(platform.open(dir.join("identity")).ok()?)
        .ok()?
        .namespace(dataset)
        .ok()?
        .baseline();
    Some(format!(
        "{key}:{:x}",
        Sha256::digest(bytes(&(sync, id)).ok()?)
    ))
}
