pub use macaron_core::sync::lineage;

pub use macaron_core::sync::preferences;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod sources;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod baseline;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod execution;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod init;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod relationship;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use execution::Sync;
