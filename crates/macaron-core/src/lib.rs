//! Macaron use cases, domain rules and persistence adapters.

pub mod backup;
pub mod config;
pub mod contracts;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod credential;
pub mod journal;
pub mod media;
pub mod project;
pub mod protection;
pub mod provider;
pub mod query;
pub mod repository;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod restore;
pub mod session;
pub mod snapshot;
pub mod storage;
pub mod sync;

pub use config::identity;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use config::setup;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use credential::vault;
pub use media::{assets, preview as media_preview, restore as media_restore};
pub use project::binding;
pub use protection::{redaction, review, risk};
pub use provider::capture;
pub use query::reader;
pub use snapshot::{objects, portable, segments, versions};
pub use storage::local;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub use storage::{git, remote, s3};
pub use sync::{lineage, preferences};

/// Format a component's version line using the shared workspace version.
pub fn version_line(component: &str) -> Option<String> {
    if component.is_empty() || component.contains(char::is_whitespace) {
        return None;
    }
    Some(format!("{component} {}", env!("CARGO_PKG_VERSION")))
}

#[cfg(test)]
mod wire_tests;
