pub use macaron_core::credential::*;
pub struct System;
fn entry(target: &Target) -> Result<keyring::Entry> {
    keyring::Entry::new("org.macaron.sync.credentials.v1", target.id()).map_err(|_| BLOCKED)
}
impl Vault for System {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        match entry(t)?.get_secret() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(BLOCKED),
        }
    }
    fn write(&self, t: &Target, v: &[u8]) -> Result<()> {
        entry(t)?.set_secret(v).map_err(|_| BLOCKED)
    }
    fn remove(&self, t: &Target) -> Result<()> {
        match entry(t)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(BLOCKED),
        }
    }
}
