pub use macaron_core::credential::*;
pub struct System;
const SERVICE: &str = "org.macaron.sync.credentials.v1";
fn entry(target: &Target) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, target.id()).map_err(|_| BLOCKED)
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

// Only for a one-command CLI process. Never install this in a shared GUI host.
pub struct Unattended;
impl Vault for Unattended {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        #[cfg(target_os = "macos")]
        {
            use security_framework_sys::keychain::SecKeychainSetUserInteractionAllowed;
            // SAFETY: the process-wide switch takes a Boolean and no pointers.
            // Leave interaction disabled through every publication recheck.
            if unsafe { SecKeychainSetUserInteractionAllowed(0) } != 0 {
                return Err(BLOCKED);
            }
        }
        #[cfg(any(target_os = "macos", windows))]
        {
            System.read(t)
        } // Windows uses CredReadW without a UI.
        #[cfg(target_os = "linux")]
        {
            use dbus_secret_service::{EncryptionType, SecretService};
            // keyring unlocks locked items. Search the same exact attributes
            // but never call Unlock, Prompt or the legacy collection fallback.
            let service = SecretService::connect(EncryptionType::Dh).map_err(|_| BLOCKED)?;
            let items = service
                .search_items(std::collections::HashMap::from([
                    ("target", "default"),
                    ("service", SERVICE),
                    ("username", t.id()),
                ]))
                .map_err(|_| BLOCKED)?;
            match (items.locked.as_slice(), items.unlocked.as_slice()) {
                ([], []) => Ok(None),
                ([], [item]) => item.get_secret().map(Some).map_err(|_| BLOCKED),
                _ => Err(BLOCKED),
            }
        }
    }
    fn write(&self, _: &Target, _: &[u8]) -> Result<()> {
        Err(BLOCKED)
    }
    fn remove(&self, _: &Target) -> Result<()> {
        Err(BLOCKED)
    }
}
