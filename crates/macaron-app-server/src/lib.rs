//! Local JSON-RPC service boundary for Macaron Session Sync.

pub fn version_line() -> String {
    macaron_core::version_line("macaron-app-server").expect("valid server name")
}

pub mod credential;
pub mod parent;
pub mod session;
pub mod web;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod local;
