//! Explicit per-operation remote access. Local-only callers cannot open a remote.
use super::{local::Local, Key, ObjectStore};
pub use macaron_core::remote::Endpoint;
use macaron_core::remote::{Factory, Result};
use serde_json::Value;
pub type Store = macaron_core::remote::Store;
#[derive(Clone)]
pub struct Connection {
    pub factory: &'static dyn Factory,
    pub vault: crate::credential::Access,
}
pub fn configured(config: &Value, connection: Option<&Connection>) -> Result<Option<Store>> {
    if config.get("git").is_none() && config.get("s3").is_none() {
        return Ok(None);
    }
    let conn = connection.ok_or(crate::credential::BLOCKED)?;
    conn.factory
        .configured(config, conn.vault.clone())
        .map(Some)
}
pub(crate) use macaron_core::storage::dataset;
pub(crate) fn identical(a: &Local, b: &Local) -> bool {
    let check = || {
        let id = dataset(a)?;
        let key = Key::Named(id.to_string());
        Some(dataset(b)? == id && a.get(&key).ok()? == b.get(&key).ok()?)
    };
    check() == Some(true)
}
