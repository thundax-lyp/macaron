//! Macaron Session Sync domain and storage boundary.

pub mod assets;
pub mod backup;
pub mod binding;
pub mod capture;
pub mod contracts;
pub mod identity;
pub mod journal;
pub mod lineage;
pub mod local;
pub mod media_a;
pub mod media_preview;
pub mod media_restore;
pub mod objects;
pub mod preferences_a;
pub mod provider;
pub mod reader;
pub mod redaction;
pub mod review_a;
pub mod risk;
pub mod segments;
pub mod storage;
pub mod versions_a;

/// Format a component's version line using the shared workspace version.
pub fn version_line(component: &str) -> Option<String> {
    if component.is_empty() || component.contains(char::is_whitespace) {
        return None;
    }
    Some(format!("{component} {}", env!("CARGO_PKG_VERSION")))
}

pub mod portable;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod setup;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod credential;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod git;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod remote;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod s3;
pub mod vault;

#[cfg(test)]
mod wire_tests;
