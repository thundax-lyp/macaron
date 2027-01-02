mod args;
pub use args::run;
pub use macaron_app_server::in_process::{home_dir, Request};
pub mod doctor;

#[cfg(any(unix, windows))]
pub mod archive;

#[cfg(any(unix, windows))]
pub mod projects;

#[cfg(any(unix, windows))]
mod history;

#[cfg(any(unix, windows))]
pub mod portable;
#[cfg(any(unix, windows))]
pub mod sources;

mod dispatch;
pub use dispatch::{dispatch, dispatch_with_reader};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod setup;
