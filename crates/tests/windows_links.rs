//! Test fixtures for Windows local volumes. Junctions exercise reparse-point
//! rejection without granting SeCreateSymbolicLinkPrivilege to the test user.
use std::os::windows::process::CommandExt;
use std::{fs, io, os::windows::fs as win, path::Path, process::Command};

fn junction(target: &Path, link: &Path) -> io::Result<()> {
    // mklink expects drive paths, not the verbatim prefix from canonicalize.
    let target = target.canonicalize()?;
    let parent = link.parent().unwrap().canonicalize()?;
    let drive_path = |p: &Path| {
        let s = p.to_str().unwrap();
        s.strip_prefix(r"\\?\").unwrap_or(s).to_owned()
    };
    let result = Command::new("cmd.exe")
        .args(["/d", "/v:off", "/c"])
        .raw_arg(r#"mklink /J "%MACARON_LINK%" "%MACARON_TARGET%""#)
        .env(
            "MACARON_LINK",
            drive_path(&parent.join(link.file_name().unwrap())),
        )
        .env("MACARON_TARGET", drive_path(&target))
        .output()?;
    assert!(result.status.success(), "{result:?}");
    assert_eq!(link.canonicalize()?, target);
    assert_eq!(fs::read_link(link)?.canonicalize()?, target);
    Ok(())
}

#[allow(dead_code)]
pub fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
    match win::symlink_dir(&target, &link) {
        Err(e) if e.raw_os_error() == Some(1314) => junction(target.as_ref(), link.as_ref()),
        result => result,
    }
}

#[allow(dead_code)]
pub fn link_file(target: impl AsRef<Path>, link: &Path) -> io::Result<()> {
    let target = target.as_ref();
    match win::symlink_file(target, link) {
        Err(e) if e.raw_os_error() == Some(1314) => {
            // Keep the reparse point at the exact file slot under test.
            let parent = target.parent().unwrap();
            if Some(parent) != link.parent() {
                return junction(parent, link);
            }
            let dir = target.with_extension("junction-target");
            fs::create_dir_all(&dir)?;
            junction(&dir, link)
        }
        result => result,
    }
}
