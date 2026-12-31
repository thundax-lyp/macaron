//! In-process and local JSON-RPC service boundary for Macaron Session Sync.

pub fn version_line() -> String {
    macaron_runtime::version_line("macaron-app-server").expect("valid server name")
}

pub mod in_process;
pub mod parent;
pub mod session;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod local;
