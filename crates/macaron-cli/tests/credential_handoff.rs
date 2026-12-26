#![cfg(any(target_os = "macos", target_os = "linux", windows))]
#[allow(dead_code)]
#[path = "../src/setup/credentials.rs"]
mod credentials;
use credentials::operate;
use macaron_core::credential::*;
use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    io::Write,
    net::TcpStream,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};
const TTL: Duration = Duration::from_secs(20);
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        let p = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&p).unwrap();
        fs::write(p.join("binding"), b"old").unwrap();
        Self(p)
    }
    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.env("HOME", &self.0)
            .env("CODEX_HOME", self.0.join("codex"))
            .env("USERPROFILE", &self.0);
        cmd
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        assert_eq!(fs::read(self.0.join("binding")).unwrap(), b"old");
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[derive(Default)]
struct Memory(RefCell<HashMap<String, Vec<u8>>>);
impl Vault for Memory {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        Ok(self.0.borrow().get(t.id()).cloned())
    }
    fn write(&self, t: &Target, v: &[u8]) -> Result<()> {
        self.0.borrow_mut().insert(t.id().into(), v.to_vec());
        Ok(())
    }
    fn remove(&self, t: &Target) -> Result<()> {
        self.0.borrow_mut().remove(t.id());
        Ok(())
    }
}
fn git() -> Target {
    Target::new("git", &["https://example.org/r", "main"]).unwrap()
}
fn closed(url: &str) {
    assert!(TcpStream::connect(&url[7..url.len() - 1]).is_err());
}

#[test]
fn unattended() {
    let h = Home::new();
    let sink = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    sink.set_nonblocking(true).unwrap();
    for extra in ["", "--credentials"] {
        let out = h
            .command(env!("CARGO_BIN_EXE_macaron"))
            .args(
                format!(
                    "setup --storage git --repository http://{}/r --non-interactive --json",
                    sink.local_addr().unwrap()
                )
                .split_whitespace(),
            )
            .args(extra.split_whitespace())
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(if extra.is_empty() { 1 } else { 2 })
        );
        assert!(out.stderr.is_empty());
        let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(data["success"], false);
        if extra.is_empty() {
            assert_eq!(data["error"], MISSING);
        }
    }
    assert_eq!(
        sink.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(fs::read_dir(&h.0).unwrap().count(), 1);
}

#[test]
fn no_channel_and_expiry() {
    let v = Memory::default();
    let t = git();
    v.write(&t, b"old").unwrap();
    for available in [false, true] {
        let url = RefCell::new(String::new());
        let r = operate(
            Maintenance {
                target: &t,
                vault: &v,
                verify: None,
            },
            Duration::from_millis(100),
            |u, g, label| {
                assert!(label.contains(t.id()) && !u.contains(g));
                *url.borrow_mut() = u.into();
                available
            },
        );
        assert!(r
            .unwrap_err()
            .contains(if available { "过期" } else { "无法安全" }));
        closed(&url.borrow());
        assert!(v.read(&t).unwrap().unwrap() == b"old");
    }
}

#[test]
fn scoped_and_verified() {
    let v = Memory::default();
    let t = git();
    let mut m = Maintenance {
        target: &t,
        vault: &v,
        verify: None,
    };
    assert_eq!(m.apply(b"update:new"), Err(UNAVAILABLE));
    m.verify = Some(&|_, v| v == b"new");
    assert_eq!(m.apply(b"reuse"), Err(MISSING));
    assert_eq!(m.apply(b"update:new"), Ok(true));
    assert!(m.apply(b"update:wrong").is_err());
    assert_eq!(m.apply(b"reuse"), Ok(true));
    for other in [
        Target::new("git", &["https://example.org/r", "other"]).unwrap(),
        Target::new("s3", &["bucket", "region", "", ""]).unwrap(),
    ] {
        assert!(v.read(&other).unwrap().is_none());
    }
    assert!(Target::new("git", &["https://user@example.org/r", ""]).is_err());
}

#[test]
#[ignore = "isolated Chromium"]
fn chromium() {
    let h = Home::new();
    let v = Memory::default();
    let mut parsed = None;
    assert_eq!(
        macaron_cli::run(
            &[
                "setup",
                "--credentials",
                "--storage",
                "git",
                "--repository",
                "https://example.org/r",
                "--branch",
                "main",
                "--json"
            ],
            |req| {
                parsed = Some(credentials::target(&req)?);
                Ok(())
            }
        ),
        0
    );
    let t = parsed.unwrap();
    assert_eq!(t.id(), git().id());
    let sample = uuid::Uuid::new_v4().to_string();
    let url = RefCell::new(String::new());
    for action in ["update", "cancel", "reuse", "revoke"] {
        let verify = |_: &Target, value: &[u8]| {
            closed(&url.borrow());
            value == sample.as_bytes()
        };

        let r = operate(
            Maintenance {
                target: &t,
                vault: &v,
                verify: if action == "revoke" {
                    None
                } else {
                    Some(&verify)
                },
            },
            TTL,
            |u, g, _| {
                *url.borrow_mut() = u.to_owned();
                let mut child = h
                    .command("node")
                    .arg("../../scripts/tests/credential.mjs")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap();
                let mut input = child.stdin.take().unwrap();
                input
                    .write_all(
                        serde_json::json!([u, g, action, sample])
                            .to_string()
                            .as_bytes(),
                    )
                    .unwrap();
                drop(input);
                let out = child.wait_with_output().unwrap();
                assert!(
                    out.status.success() && out.stdout.is_empty() && out.stderr.is_empty(),
                    "browser {action}"
                );
                true
            },
        );
        closed(&url.borrow());
        if action == "cancel" {
            assert!(r.unwrap_err().contains("取消"))
        } else {
            assert_eq!(r, Ok(action != "revoke"))
        }
        assert!(
            v.read(&t).unwrap().as_deref()
                == if action == "revoke" {
                    None
                } else {
                    Some(sample.as_bytes())
                }
        );
    }
}

#[test]
fn abrupt_exit() {
    let marker = "CFG02_TEST_CHILD";
    if std::env::var_os(marker).is_some() {
        let t = git();
        let v = Memory::default();
        let _ = operate(
            Maintenance {
                target: &t,
                vault: &v,
                verify: None,
            },
            TTL,
            |u, _, _| {
                let dir = macaron_cli::home_dir().unwrap();
                fs::write(dir.join("pending"), u).unwrap();
                fs::rename(dir.join("pending"), dir.join("url")).unwrap();
                true
            },
        );
        return;
    }
    let h = Home::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut child = h
        .command(std::env::current_exe().unwrap().to_str().unwrap())
        .args(["--exact", "abrupt_exit"])
        .env(marker, "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..300 {
        if h.0.join("url").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let url = fs::read_to_string(h.0.join("url")).unwrap();
    assert!(TcpStream::connect(&url[7..url.len() - 1]).is_ok());
    child.kill().unwrap();
    assert!(!child.wait().unwrap().success());
    closed(&url);
    assert!(TcpStream::connect(listener.local_addr().unwrap()).is_ok());
}

#[test]
fn blocked_store_never_falls_back() {
    struct Locked;
    impl Vault for Locked {
        fn read(&self, _: &Target) -> Result<Option<Vec<u8>>> {
            Err("locked")
        }
        fn write(&self, _: &Target, _: &[u8]) -> Result<()> {
            Err("locked")
        }
        fn remove(&self, _: &Target) -> Result<()> {
            Err("locked")
        }
    }
    let t = git();
    let m = Maintenance {
        target: &t,
        vault: &Locked,
        verify: Some(&|_, _| true),
    };
    for body in ["update:test", "reuse", "revoke"] {
        assert_eq!(m.apply(body.as_bytes()), Err("locked"))
    }
}

#[test]
fn encrypted_or_local_without_verifier_is_not_a_credential_target() {
    for args in [
        "setup --credentials",
        "setup --credentials --storage local --path /tmp",
    ] {
        assert_eq!(
            macaron_cli::run(&args.split_whitespace().collect::<Vec<_>>(), |req| {
                assert!(credentials::target(&req).is_err());
                Ok(())
            }),
            0
        );
    }
}
