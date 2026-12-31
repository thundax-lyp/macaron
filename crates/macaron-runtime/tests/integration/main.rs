//! Local persistence, filesystem effects and child process ownership.
#[path = "../fixtures/assets.rs"]
mod asset_fixture;
mod config;
#[path = "../fixtures/media.rs"]
mod media_fixture;
mod storage {
    mod local;
}
mod identity;
mod journal;
mod query {
    mod reader;
}
mod protection {
    mod review;
    mod risk;
}
mod media {
    mod assets;
    mod offline;
}
mod provider;

// A Unix child can briefly retain open file descriptions until exec. Keep
// immediate unlock assertions apart from process creation, even for unrelated paths.
#[cfg(unix)]
static PROCESS_CREATION: std::sync::RwLock<()> = std::sync::RwLock::new(());
