use super::*;
use std::{io::Write, sync::OnceLock, time::SystemTime};

const INPUT: &str = "archive.rpc";
fn executable(root: &Path) -> PathBuf {
    root.join(format!("codex{}", std::env::consts::EXE_SUFFIX))
}

// Keep the binary in Cargo's build tree across invocations of this test build.
// Serialize first use even if two runners start the same build together.
fn build() -> PathBuf {
    let test = std::env::current_exe().unwrap();
    let version = test
        .metadata()
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = test.with_extension(format!("host-{version}"));
    fs::create_dir_all(&dir).unwrap();
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("lock"))
        .unwrap();
    lock.lock().unwrap();
    let bin = executable(&dir);
    if !bin.exists() {
        let src = dir.join("host.rs");
        fs::write(&src, include_str!("host.rs")).unwrap();
        let tmp = dir.join(format!("building{}", std::env::consts::EXE_SUFFIX));
        let started = std::time::Instant::now();
        let status = Command::new("rustc")
            .arg("--edition=2021")
            .arg(src)
            .arg("-o")
            .arg(&tmp)
            .status()
            .unwrap();
        assert!(status.success());
        eprintln!("archive host compiled in {:?}", started.elapsed());
        fs::rename(tmp, &bin).unwrap();
    }
    bin
}

pub(super) fn install(root: &Path, data: &str) {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    let path = executable(root);
    if !path.exists() {
        let bin = BIN.get_or_init(build);
        #[cfg(unix)]
        symlink(bin, path).unwrap();
        #[cfg(windows)]
        fs::copy(bin, path).unwrap();
    }
    fs::write(root.join(INPUT), data).unwrap();
}

pub(super) fn remove_host(root: &Path) {
    fs::remove_file(executable(root)).unwrap();
    fs::remove_file(root.join(INPUT)).unwrap();
}

// Optional marks outside the tree compared by the no-write assertions.
impl Home {
    pub(super) fn mark(&self, event: &str) {
        if std::env::var_os("MACARON_ARCHIVE_TIMING").is_some() {
            let mut file = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.0.with_extension("timing"))
                .unwrap();
            writeln!(
                file,
                "{} {} {event}",
                SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap()
                    .as_micros(),
                std::thread::current().name().unwrap_or("unknown")
            )
            .unwrap();
        }
    }
}
