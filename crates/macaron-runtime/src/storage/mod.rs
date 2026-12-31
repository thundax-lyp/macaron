pub use macaron_core::storage::*;
pub mod local;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod git;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod s3;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod remote;
