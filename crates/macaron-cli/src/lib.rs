mod args;
pub use args::{run, Request};
pub mod doctor_a;

#[cfg(any(unix, windows))]
pub mod archive;

#[cfg(any(unix, windows))]
pub mod projects;

#[cfg(any(unix, windows))]
mod history;

/// Prefer an explicit HOME (including isolated test homes). A native Windows
/// shell commonly supplies only USERPROFILE.
pub fn home_dir() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME");
    #[cfg(windows)]
    let home = home.or_else(|| std::env::var_os("USERPROFILE"));
    home.filter(|s| !s.is_empty()).map(Into::into)
}
#[cfg(any(unix, windows))]
pub mod portable;
