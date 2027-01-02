#![cfg(any(target_os = "macos", target_os = "linux", windows))]
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[cfg(unix)]
use std::{
    fs::{File, Permissions},
    os::unix::fs::{symlink, MetadataExt, PermissionsExt},
};
#[cfg(windows)]
#[path = "support/windows.rs"]
mod windows;
#[cfg(windows)]
#[path = "../../tests/windows_links.rs"]
mod windows_links;
#[cfg(windows)]
use windows::mode;
#[cfg(windows)]
use windows_links::link_dir as symlink;
#[cfg(unix)]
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
    #[cfg(unix)]
    let bits = m.mode();
    #[cfg(windows)]
    let bits = std::os::windows::fs::MetadataExt::file_attributes(&m);
    let mut entries = vec![(p.into(), bits, bytes)];
    if m.is_dir() && (cfg!(windows) || bits & 0o400 != 0) {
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
        #[cfg(windows)]
        let target = if name == "target/../target" {
            PathBuf::from(format!(r"{}\target\..\target", self.0.display()))
        } else {
            target
        };
        let args = [
            "--storage",
            "local",
            "--path",
            target.to_str().unwrap(),
            "--dry-run",
        ];
        if code == 0 {
            let text = String::from_utf8(self.run(&args, 0).stdout).unwrap();
            assert!(text.contains("自行保护") && text.contains("明文"))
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
    assert!(d.get("encrypted").is_none());
    assert_eq!(d["redaction"], "mask");
    assert!(d["warnings"][0].as_str().unwrap().contains("明文"));
    assert_eq!(before, s.json(&[], 0));
}
#[test]
fn identifies_private_directory_without_disclosing_paths() {
    for (name, label) in [
        ("home", "HOME"),
        ("target", "Local 目标"),
        ("home/.macaron", ".macaron"),
    ] {
        let s = Site::new();
        let dir = s.0.join(name);
        if !dir.exists() {
            fs::create_dir(&dir).unwrap();
        }
        mode(&dir, 0o750);
        let result = s.preview("target", 1);
        let error = result["error"].as_str().unwrap();
        assert!(
            error.contains(label)
                && error.contains(if cfg!(windows) { "NTFS ACL" } else { "0700" })
        );
        assert!(!error.contains(s.0.to_str().unwrap()));
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires bwrap and unprivileged user and mount namespaces"]
fn readonly_mount_rejects_preview_and_confirmation_before_writes() {
    let s = Site::new();
    let answer = s.ask();
    let before = tree(&s.0);
    let command = s.command();
    for name in ["target", "home"] {
        let mount = s.0.join(name);
        for extra in [vec!["--dry-run"], vec![], vec!["--confirm", &answer]] {
            let out = Command::new("bwrap")
                .args([
                    "--unshare-user",
                    "--unshare-net",
                    "--bind",
                    "/",
                    "/",
                    "--dev",
                    "/dev",
                    "--ro-bind",
                ])
                .arg(&mount)
                .arg(&mount)
                .args(["--clearenv", "--setenv", "HOME"])
                .arg(s.0.join("home"))
                .args(["--setenv", "CODEX_HOME"])
                .arg(s.0.join("source"))
                .arg("--")
                .arg(command.get_program())
                .args(command.get_args())
                .args(extra)
                .current_dir(&s.0)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(1), "{out:?}");
            let result: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert!(result["error"].as_str().unwrap().contains("只读"));
            assert!(result.get("confirmations").is_none());
            assert_eq!(tree(&s.0), before);
        }
    }
    assert_eq!(s.json(&[], 0)["data"]["configured"], false);
    s.save();
}

#[test]
fn rejects_occupied_locked_and_inaccessible() {
    let s = Site::new();
    let target = s.0.join("target");
    #[cfg(windows)]
    let lock = macaron_adapters::storage::local::ntfs::lock(&target).unwrap();
    #[cfg(unix)]
    let lock = {
        let lock = File::open(&target).unwrap();
        lock.try_lock().unwrap();
        lock
    };
    assert!(s.preview("target", 1).get("data").is_none());
    drop(lock);
    for bits in [0o300, 0o500, 0o755] {
        mode(&target, bits);
        s.preview("target", 1);
    }
    mode(&target, 0o700);
    for name in ["unknown", "repository.json"] {
        let p = target.join(name);
        fs::write(&p, br#"{"version":999,"data":"SECRET"}"#).unwrap();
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
#[cfg(target_os = "macos")]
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
#[cfg(target_os = "macos")]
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

impl Site {
    fn command(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_macaron"));
        c.env_clear()
            .current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .env("CODEX_HOME", self.0.join("source"))
            .args(["setup", "--json", "--storage", "local", "--path"])
            .arg(self.0.join("target"));
        c
    }
    fn ask(&self) -> String {
        let before = tree(&self.0);
        let out = self.command().output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let item = &v["confirmations"][0];
        assert_eq!(v["success"], false);
        assert!(item["question"].as_str().unwrap().contains("明文"), "{v}");
        assert_eq!(item["options"][0]["value"], "save");
        assert_eq!(before, tree(&self.0));
        format!("{}=save", item["id"].as_str().unwrap())
    }
    fn reject(&self, answer: &str) -> Value {
        let before = tree(&self.0);
        let out = self.command().args(["--confirm", answer]).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert_eq!(before, tree(&self.0));
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn save(&self) -> Value {
        let out = self
            .command()
            .args(["--confirm", &self.ask()])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v, self.json(&[], 0));
        v
    }
}

#[test]
fn reopens_private_unbound_repository_without_sessions() {
    use macaron_runtime::{identity::Device, storage::ObjectStore};
    let s = Site::new();
    let v = s.save();
    let data = &v["data"];
    assert_eq!(data["bound"], false);
    assert_eq!(data["redaction"], "mask");
    let config = s.0.join("home/.macaron");
    let device = Device::open(
        macaron_adapters::PLATFORM
            .open(config.join("identity"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(data["device"], device.source().id().to_string());
    let target = s.0.join("target");
    let local = macaron_adapters::PLATFORM.open(&target).unwrap();
    let r = local.read_ref("repository").unwrap();
    assert_eq!(r.version, 1);
    let obj: Value = serde_json::from_slice(&local.get(&r.object).unwrap()).unwrap();
    assert_eq!(
        obj,
        serde_json::json!({"dataset":data["repository"],"version":1})
    );
    assert_eq!(fs::read_dir(&target).unwrap().count(), 2);
    assert_eq!(fs::read_dir(s.0.join("source")).unwrap().count(), 0);
    for dir in [config, target] {
        for (p, m, _) in tree(&dir) {
            #[cfg(windows)]
            {
                let _ = m;
                macaron_adapters::storage::local::ntfs::private(&p, p.is_dir()).unwrap();
            }
            #[cfg(unix)]
            assert_eq!(m & 0o7777, if p.is_dir() { 0o700 } else { 0o600 })
        }
    }
    let before = tree(&s.0);
    let again = s.command().output().unwrap();
    assert!(again.status.success());
    assert_eq!(serde_json::from_slice::<Value>(&again.stdout).unwrap(), v);
    s.preview("source", 1);
    assert_eq!(before, tree(&s.0))
}
#[test]
fn stale_cancel_and_locked_preserve_trees() {
    let s = Site::new();
    let path = s.0.join("target");
    let answer = s.ask();
    assert!(s
        .reject(&answer.replace("=save", "=cancel"))
        .get("confirmations")
        .is_none());
    s.reject("old=save");
    #[cfg(windows)]
    let lock = macaron_adapters::storage::local::ntfs::lock(&path).unwrap();
    #[cfg(unix)]
    let lock = {
        let lock = File::open(&path).unwrap();
        lock.try_lock().unwrap();
        lock
    };
    s.reject(&answer);
    drop(lock);
    fs::rename(&path, s.0.join("old")).unwrap();
    fs::create_dir(&path).unwrap();
    mode(&path, 0o700);
    let changed = s.reject(&answer);
    let item = &changed["confirmations"][0];
    let fresh = format!("{}=save", item["id"].as_str().unwrap());
    assert_ne!(fresh, answer);
    assert_eq!(item["options"][0]["value"], "save");
    assert_eq!(changed["success"], false);
    assert!(item["question"].as_str().unwrap().contains("明文"));
    assert!(s
        .reject(&fresh.replace("=save", "=cancel"))
        .get("confirmations")
        .is_none());
    fs::write(path.join("old"), "SECRET").unwrap();
    assert!(s.reject(&fresh).get("confirmations").is_none());
}
#[test]
fn simultaneous_answers_commit_once() {
    use std::process::Stdio;
    let s = Site::new();
    let answer = s.ask();
    let start = || {
        s.command()
            .args(["--confirm", &answer])
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut children = [start(), start()];
    let mut results = children
        .iter_mut()
        .map(|c| c.wait().unwrap().code().unwrap())
        .collect::<Vec<_>>();
    results.sort();
    assert_eq!(results, [0, 1]);
    s.reject(&answer);
    assert_eq!(s.json(&[], 0)["data"]["configured"], true)
}
#[test]
fn interrupted_commit_and_corruption_are_not_reinitialized() {
    let s = Site::new();
    let v = s.save();
    let dir = s.0.join("home/.macaron");
    let path = dir.join("setup.json");
    let pending = dir.join("pending");
    fs::rename(&path, &pending).unwrap();
    s.json(&[], 1);
    s.preview("target", 1);
    fs::rename(&pending, &path).unwrap();
    assert_eq!(s.json(&[], 0), v);
    mode(&dir.join("comparison"), 0o644);
    s.json(&[], 1);
    mode(&dir.join("comparison"), 0o600);
    fs::write(dir.join("comparison"), [0; 64]).unwrap();
    s.json(&[], 1);
    s.preview("target", 1);
}
#[test]
fn legacy_is_read_only_and_never_replaced() {
    let s = Site::new();
    let dir = s.0.join("home/.macaron");
    fs::create_dir_all(dir.join("identity")).unwrap();
    mode(&dir, 0o700);
    mode(&dir.join("identity"), 0o700);
    let path = dir.join("local.json");
    let c = serde_json::json!({"version":1,"dataset":"test","syncId":"sync","nativeProject":"project","target":s.0.join("target"),"threads":["one"],"inlineImages":[],"confirmMasked":true});
    fs::write(&path, c.to_string()).unwrap();
    mode(&path, 0o600);
    assert_eq!(s.json(&[], 0)["data"]["repository"], "legacy");
    s.preview("target", 1);
    mode(&path, 0o644);
    s.json(&[], 1);
}

#[test]
fn replaced_repository_and_different_empty_target_are_refused() {
    let s = Site::new();
    s.save();
    let path = s.0.join("target");
    let old = s.0.join("previous");
    fs::rename(&path, &old).unwrap();
    fs::create_dir(&path).unwrap();
    mode(&path, 0o700);
    s.json(&[], 1);
    s.preview("target", 1);
    for file in fs::read_dir(&old).unwrap() {
        let f = file.unwrap();
        fs::copy(f.path(), path.join(f.file_name())).unwrap();
    }
    s.json(&[], 1);
    s.preview("target", 1);
}

#[test]
fn failed_comparison_creation_preserves_original_target() {
    use macaron_runtime::setup::configure;
    let s = Site::new();
    let answer = s.ask();
    let target = s.0.join("target");
    let before = tree(&target);
    assert!(configure(
        macaron_runtime::setup::Access {
            platform: macaron_adapters::PLATFORM,
            connection: None
        },
        &s.0.join("home"),
        &s.0.join("source"),
        Some(&target),
        Some(&answer),
        |_, _, _, _, _| None
    )
    .is_err());
    assert!(s.0.join("home/.macaron/identity").is_dir());
    assert_eq!(tree(&target), before);
    s.json(&[], 1);
    s.reject(&answer);
}

#[test]
fn missing_source_must_not_alias_future_config() {
    let s = Site::new();
    let before = tree(&s.0);
    let answer = s.ask();
    let source = s.0.join("home/.MACARON");
    for flags in [vec![], vec!["--dry-run"], vec!["--confirm", &answer]] {
        let out = s
            .command()
            .env("CODEX_HOME", &source)
            .args(flags)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert!(v.get("confirmations").is_none());
        assert!(!source.exists());
        assert_eq!(before, tree(&s.0))
    }
}
#[test]
fn renewed_answer_can_save_only_after_new_decision() {
    let s = Site::new();
    let answer = s.ask();
    let path = s.0.join("target");
    fs::rename(&path, s.0.join("old")).unwrap();
    fs::create_dir(&path).unwrap();
    mode(&path, 0o700);
    let changed = s.reject(&answer);
    let id = changed["confirmations"][0]["id"].as_str().unwrap();
    let out = s
        .command()
        .args(["--confirm", &format!("{id}=save")])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(s.json(&[], 0)["data"]["configured"], true);
    assert_eq!(fs::read_dir(s.0.join("old")).unwrap().count(), 0)
}

// A parallel CLI spawn can inherit another thread's flock until exec.
// Run direct Core lock sequences without sibling spawns. CLI race tests
// still start competing processes explicitly.
fn isolated_core_case() -> bool {
    let thread = std::thread::current();
    let name = thread.name().unwrap();
    if std::env::var("MACARON_CORE_CASE").as_deref() == Ok(name) {
        return true;
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .env("MACARON_CORE_CASE", name)
        .args(["--exact", name, "--test-threads=1"])
        .output()
        .unwrap();
    assert!(
        out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed;"),
        "{out:?}"
    );
    false
}

#[test]
fn replaced_root_or_source_invalidates_saved_selection() {
    if !isolated_core_case() {
        return;
    }
    use macaron_runtime::{
        capture::Candidate,
        setup::{select, Outcome, Selection},
    };
    let s = Site::new();
    s.save();
    let root = s.0.join("project");
    fs::create_dir(&root).unwrap();
    let source = s.0.join("source");
    let p = Candidate {
        id: "one".into(),
        name: "example".into(),
        roots: vec![root.to_str().unwrap().into()],
    };
    let run = |sync: Option<&str>, answer: Option<&str>| {
        select(
            macaron_runtime::setup::Access {
                platform: macaron_adapters::PLATFORM,
                connection: None,
            },
            &s.0.join("home"),
            &source,
            macaron_runtime::setup::comparison_key,
            Selection {
                project: &p,
                sync,
                answer,
            },
        )
    };
    fs::create_dir(s.0.join("other")).unwrap();
    let original = tree(&s.0.join("home/.macaron/identity"));
    let repo = tree(&s.0.join("target"));
    for roots in [
        vec![],
        vec![s.0.join("other").to_str().unwrap().into()],
        p.roots.clone(),
    ] {
        let Outcome::Candidate(t) = run(None, None).unwrap() else {
            panic!()
        };
        let answer = format!("{t}=bind");
        let changed = Candidate {
            id: p.id.clone(),
            name: p.name.clone(),
            roots,
        };
        let lost = s.0.join("disconnected");
        if changed.roots == p.roots {
            fs::rename(&source, &lost).unwrap()
        }
        assert!(select(
            macaron_runtime::setup::Access {
                platform: macaron_adapters::PLATFORM,
                connection: None
            },
            &s.0.join("home"),
            &source,
            macaron_runtime::setup::comparison_key,
            Selection {
                project: &changed,
                sync: None,
                answer: Some(&answer)
            }
        )
        .is_err());
        if lost.exists() {
            fs::rename(lost, &source).unwrap()
        }
        assert!(run(None, Some(&answer)).is_err());
        assert_eq!(s.json(&[], 0)["data"]["bindings"], serde_json::json!([]));
        assert_eq!(tree(&s.0.join("home/.macaron/identity")), original);
        assert_eq!(tree(&s.0.join("target")), repo);
    }
    let Outcome::Candidate(id) = run(None, None).unwrap() else {
        panic!()
    };
    let moved = s.0.join("lost");
    fs::rename(&source, &moved).unwrap();
    let pending = s.0.join("home/.macaron/bind.pending");
    let cancel = format!("{id}=cancel");
    #[cfg(unix)]
    {
        let guard = File::open(pending.parent().unwrap()).unwrap();
        guard.try_lock().unwrap();
        let inherited = guard.try_clone().unwrap();
        drop(guard);
        assert!(run(None, Some(&cancel)).err().unwrap().contains("目录锁"));
        assert_eq!(fs::read_to_string(&pending).unwrap(), id);
        drop(inherited);
    }
    assert_eq!(
        run(None, Some(&cancel)).err(),
        Some("已暂缓绑定，原确认项已失效。")
    );
    assert!(!pending.exists());
    fs::rename(moved, &source).unwrap();
    assert!(run(None, Some(&format!("{id}=bind"))).is_err());
    assert_eq!(s.json(&[], 0)["data"]["bound"], false);
    let Outcome::Candidate(id) = run(None, None).unwrap() else {
        panic!()
    };
    let Outcome::Saved(v) = run(None, Some(&format!("{id}=bind"))).unwrap() else {
        panic!()
    };
    let sync = v["syncId"].as_str().unwrap();
    let before = tree(&s.0);
    for path in [&root, &source] {
        let moved = s.0.join("missing");
        fs::rename(path, &moved).unwrap();
        assert!(run(Some(sync), None).is_err());
        assert!(!path.exists());
        symlink(&moved, path).unwrap();
        assert!(run(Some(sync), None).is_err());
        #[cfg(windows)]
        fs::remove_dir(path).unwrap();
        #[cfg(unix)]
        fs::remove_file(path).unwrap();
        fs::create_dir(path).unwrap();
        mode(path, 0o700);
        assert!(run(Some(sync), None).is_err());
        fs::remove_dir(path).unwrap();
        fs::rename(moved, path).unwrap();
        assert!(matches!(run(Some(sync),None),Ok(Outcome::Saved(data)) if data==v));
    }
    assert_eq!(tree(&s.0), before);
}

#[test]
fn native_home_without_shell_profile() {
    let site = Site::new();
    let before = tree(&site.0);
    let output = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env(
            if cfg!(windows) { "USERPROFILE" } else { "HOME" },
            site.0.join("home"),
        )
        .env("CODEX_HOME", site.0.join("source"))
        .args(["setup", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["data"]["configured"], false);
    assert_eq!(tree(&site.0), before);
}

#[path = "setup/switch.rs"]
mod switch;
