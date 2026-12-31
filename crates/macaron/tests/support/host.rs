//! Native test entry point for the shared POSIX RPC fixtures on Git for Windows.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

pub fn shell() -> PathBuf {
    env::split_paths(&env::var_os("PATH").unwrap())
        .filter(|p| p.is_absolute())
        .flat_map(|p| [p.join("sh.exe"), p.join("../bin/sh.exe")])
        .find(|p| p.is_file())
        .expect("Git for Windows sh.exe")
}
#[allow(dead_code)]
pub fn install(script: &Path) {
    static BIN: OnceLock<Vec<u8>> = OnceLock::new();
    let bytes = BIN.get_or_init(|| {
        let temp = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&temp).unwrap();
        let src = temp.join("host.rs");
        let exe = temp.join("host.exe");
        fs::write(
            &src,
            format!(
                r#"
fn main(){{
 let script=std::env::current_exe().unwrap().with_extension("");
 let script=script.to_str().unwrap().trim_start_matches(r"\\?\").replace('\\',"/");
 let status=std::process::Command::new({:?}).arg(script).status().unwrap();
 std::process::exit(status.code().unwrap_or(1));
}}"#,
                shell()
            ),
        )
        .unwrap();
        let build = Command::new("rustc")
            .arg(src)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        assert!(build.status.success(), "{build:?}");
        let bytes = fs::read(exe).unwrap();
        fs::remove_dir_all(temp).unwrap();
        bytes
    });
    let exe = script.with_extension("exe");
    if !exe.exists() {
        fs::write(exe, bytes).unwrap()
    }
}
