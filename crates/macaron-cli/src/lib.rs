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

pub fn codex_home(home: &std::path::Path) -> std::path::PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(Into::into)
        .unwrap_or_else(|| home.join(".codex"))
}
fn candidates(
    path: &std::ffi::OsStr,
) -> impl Iterator<Item = std::io::Result<std::path::PathBuf>> + '_ {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .filter_map(|dir| {
            let file = dir.join(if cfg!(windows) { "codex.exe" } else { "codex" });
            let meta = match file.metadata() {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if !meta.is_file() {
                return None;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o111 == 0 {
                    return None;
                }
            }
            Some(Ok(file))
        })
}

#[cfg(any(unix, windows))]
pub mod sources;
