#![cfg(target_os = "macos")]
use serde_json::Value;
use std::{
    fs::{self, File, Permissions},
    os::unix::fs::{symlink, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn mode(p: &Path, bits: u32) {
    fs::set_permissions(p, Permissions::from_mode(bits)).unwrap()
}
fn tree(p: &Path) -> Vec<(PathBuf, u32, Vec<u8>)> {
    let m = p.symlink_metadata().unwrap();
    let bytes = if m.is_file() {
        fs::read(p).unwrap()
    } else if m.is_symlink() {
        fs::read_link(p)
            .unwrap()
            .as_os_str()
            .as_encoded_bytes()
            .to_vec()
    } else {
        vec![]
    };
    let mut entries = vec![(p.into(), m.mode(), bytes)];
    if m.is_dir() && m.mode() & 0o400 != 0 {
        for f in fs::read_dir(p).unwrap() {
            entries.extend(tree(&f.unwrap().path()))
        }
    }
    entries.sort();
    entries
}
struct Site(PathBuf);
impl Drop for Site {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
impl Site {
    fn new() -> Self {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        for name in ["home", "source", "target"] {
            let p = root.join(name);
            fs::create_dir(&p).unwrap();
            mode(&p, 0o700)
        }
        Self(root)
    }
    fn run(&self, args: &[&str], code: i32) -> Output {
        let before = tree(&self.0);
        let output = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .env("CODEX_HOME", self.0.join("source"))
            .arg("setup")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(before, tree(&self.0));
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        assert!(output.stderr.is_empty());
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(!text.contains(self.0.to_str().unwrap()) && !text.contains("SECRET"));
        output
    }
    fn json(&self, args: &[&str], code: i32) -> Value {
        let mut flags = args.to_vec();
        flags.push("--json");
        let v: Value = serde_json::from_slice(&self.run(&flags, code).stdout).unwrap();
        assert_eq!(v["schemaVersion"], 1);
        assert_eq!(v["success"], code == 0);
        v
    }
    fn preview(&self, name: &str, code: i32) -> Value {
        let target = self.0.join(name);
        let args = [
            "--storage",
            "local",
            "--path",
            target.to_str().unwrap(),
            "--encrypted",
            "false",
            "--dry-run",
        ];
        if code == 0 {
            let text = String::from_utf8(self.run(&args, 0).stdout).unwrap();
            assert!(text.contains("推荐加密") && text.contains("明文"))
        }
        self.json(&args, code)
    }
}
#[test]
fn empty_preview_preserves_summary() {
    let s = Site::new();
    let before = s.json(&[], 0);
    assert_eq!(before["data"]["configured"], false);
    let v = s.preview("target", 0);
    let d = &v["data"];
    assert_eq!(d["configured"], false);
    assert_eq!(d["repository"], "empty");
    assert_eq!(d["encrypted"], false);
    assert_eq!(d["redaction"], "mask");
    assert!(d["warnings"][0].as_str().unwrap().contains("明文"));
    assert_eq!(before, s.json(&[], 0));
}
#[test]
fn rejects_occupied_locked_and_inaccessible() {
    let s = Site::new();
    let target = s.0.join("target");
    let lock = File::open(&target).unwrap();
    lock.try_lock().unwrap();
    s.preview("target", 1);
    drop(lock);
    for bits in [0o300, 0o500, 0o755] {
        mode(&target, bits);
        s.preview("target", 1);
    }
    mode(&target, 0o700);
    for name in ["unknown", "repository.json"] {
        let p = target.join(name);
        fs::write(&p, br#"{"encrypted":true,"locked":true,"data":"SECRET"}"#).unwrap();
        assert!(s.preview("target", 1)["error"]
            .as_str()
            .unwrap()
            .contains("非空"));
        fs::remove_file(p).unwrap();
    }
}
#[test]
fn rejects_aliases_and_overlap() {
    let s = Site::new();
    symlink(s.0.join("target"), s.0.join("alias")).unwrap();
    for name in ["alias", "target/../target", "source", "home", "missing"] {
        s.preview(name, 1);
    }
    fs::remove_dir(s.0.join("source")).unwrap();
    symlink(s.0.join("target"), s.0.join("source")).unwrap();
    s.preview("target", 1);
}
#[test]
fn invalid_usage() {
    let s = Site::new();
    for line in [
        "--storage local --dry-run",
        "--path SECRET",
        "--encrypted invalid",
        "--dry-run --confirm a=b",
        "--credentials --dry-run",
        "--password SECRET",
    ] {
        s.json(&line.split_whitespace().collect::<Vec<_>>(), 2);
    }
}

#[test]
fn append_only_directory_cannot_replace_references() {
    let s = Site::new();
    let path = s.0.join("target");
    let flag = |name| {
        assert!(Command::new("/usr/bin/chflags")
            .arg(name)
            .arg(&path)
            .status()
            .unwrap()
            .success());
    };
    flag("uappnd");
    let result = std::panic::catch_unwind(|| s.preview("target", 1));
    flag("nouappnd");
    assert!(result.unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("条件发布"));
    s.preview("target", 0);
}

#[test]
fn deny_delete_child_prevents_publish() {
    let s = Site::new();
    let chmod = |args: &[&str]| {
        assert!(Command::new("/bin/chmod")
            .args(args)
            .arg(s.0.join("target"))
            .status()
            .unwrap()
            .success());
    };
    chmod(&["+a", "everyone deny delete_child"]);
    let result = std::panic::catch_unwind(|| s.preview("target", 1));
    chmod(&["-N"]);
    assert!(result.unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("条件发布"));
    s.preview("target", 0);
}
