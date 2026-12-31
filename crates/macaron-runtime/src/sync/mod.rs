pub use macaron_core::sync::lineage;

pub use macaron_core::sync::preferences;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod sources;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use sources::first::Sync;
