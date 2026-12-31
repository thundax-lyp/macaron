//! Official Codex and operating system integrations.
pub mod provider;
use macaron_core::{assets, contracts, segments};

pub mod credential;
pub mod journal;
pub mod storage;
use storage::remote;
pub mod images;
use macaron_core::objects;
use storage::local;
pub const PLATFORM: macaron_core::storage::local::Platform =
    macaron_core::storage::local::Platform {
        files: &local::FILES,
        images: &images::Codec,
    };
