#![cfg(any(target_os = "macos", target_os = "linux", windows))]
use macaron_app_server::in_process::credentials;
fn operate(
    task: Maintenance<'_>,
    ttl: Duration,
    show: impl FnOnce(&str, &str, &str) -> bool,
) -> Result<bool> {
    credentials::operate(task, |id, label, restricted| {
        macaron_web_server::handoff::exchange(id, label, restricted, ttl, show)
    })
}
use macaron_runtime::credential::*;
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

#[cfg(windows)]
#[path = "support/windows.rs"]
mod windows;
struct Home(PathBuf);

fn tree(dir: &std::path::Path) -> HashMap<PathBuf, Vec<u8>> {
    let mut snapshot = HashMap::new();
    for item in fs::read_dir(dir).unwrap() {
        let item = item.unwrap();
        let path = item.path();
        if item.file_type().unwrap().is_dir() {
            snapshot.extend(tree(&path));
            snapshot.insert(path, vec![]);
        } else {
            let bytes = fs::read(&path).unwrap();
            snapshot.insert(path, bytes);
        }
    }
    snapshot
}

impl Home {
    fn new() -> Self {
        let p = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&p).unwrap();
        for leaf in ["home", "codex", "target"] {
            let path = p.join(leaf);
            fs::create_dir(&path).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            }
            #[cfg(windows)]
            windows::mode(&path, 0o700);
        }
        Self(p)
    }

    fn cli(&self, options: &[&str], code: i32) -> serde_json::Value {
        let out = self
            .command(env!("CARGO_BIN_EXE_macaron"))
            .args(["setup", "--json"])
            .args(options)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert!(out.stderr.is_empty());
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn configure(&self) {
        let target = self.0.join("target");
        let mut args = vec!["--storage", "local", "--path", target.to_str().unwrap()];
        let preview = self.cli(&args, 1);
        let answer = format!(
            "{}=save",
            preview["confirmations"][0]["id"].as_str().unwrap()
        );
        args.extend(["--confirm", &answer]);
        let saved = self.cli(&args, 0);
        assert!(self.binding().0 == saved);
    }
    fn binding(&self) -> (serde_json::Value, HashMap<PathBuf, Vec<u8>>) {
        use macaron_runtime::identity::Device;
        let dir = self.0.join("home/.macaron");
        let before = tree(&dir);
        let state = self.cli(&[], 0);
        let data = &state["data"];
        assert_eq!(data["configured"], true);
        assert_eq!(data["storage"], "local");
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("setup.json")).unwrap()).unwrap();
        assert!(config["dataset"] == data["repository"] && data["repository"].is_string());
        let device = Device::open(
            macaron_adapters::PLATFORM
                .open(dir.join("identity"))
                .unwrap(),
        )
        .unwrap();
        assert!(device.source().id().to_string() == data["device"]);
        assert!(before == tree(&dir));
        (state, before)
    }
    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.env("HOME", self.0.join("home"))
            .env("CODEX_HOME", self.0.join("codex"))
            .env("USERPROFILE", self.0.join("home"));
        cmd
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
// Only the parent owns cleanup. The operation and every CLI read use the same private roots.
fn isolated(name: &str, run: impl FnOnce(&Home)) {
    const MARKER: &str = "CFG02_CONFIGURED_TEST";
    if let Some(root) = std::env::var_os(MARKER) {
        let h = std::mem::ManuallyDrop::new(Home(root.into()));
        assert_eq!(macaron_cli::home_dir().unwrap(), h.0.join("home"));
        assert_eq!(
            PathBuf::from(std::env::var_os("CODEX_HOME").unwrap()),
            h.0.join("codex")
        );
        run(&h);
        return;
    }
    let h = Home::new();
    h.configure();
    let before = h.binding();
    let out = h
        .command(std::env::current_exe().unwrap().to_str().unwrap())
        .args(["--exact", name, "--include-ignored"])
        .env(MARKER, &h.0)
        .output()
        .unwrap();
    assert!(
        out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed"),
        "isolated {name} failed"
    );
    assert!(before == h.binding());
}
#[derive(Default)]
struct Memory(std::sync::Mutex<HashMap<String, Vec<u8>>>);
impl Vault for Memory {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        Ok(self.0.lock().unwrap().get(t.id()).cloned())
    }
    fn write(&self, t: &Target, v: &[u8]) -> Result<()> {
        self.0.lock().unwrap().insert(t.id().into(), v.to_vec());
        Ok(())
    }
    fn remove(&self, t: &Target) -> Result<()> {
        self.0.lock().unwrap().remove(t.id());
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
#[ignore = "pnpm test:extended --backend git"]
fn unattended() {
    let h = Home::new();
    let sink = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    sink.set_nonblocking(true).unwrap();
    let before = tree(&h.0);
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
    assert!(before == tree(&h.0));
}

#[test]
fn no_channel_and_expiry() {
    isolated("no_channel_and_expiry", no_channel_and_expiry_case);
}
fn no_channel_and_expiry_case(h: &Home) {
    let v = Memory::default();
    let t = git();
    v.write(&t, b"old").unwrap();
    for available in [false, true] {
        let before = h.binding();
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
        assert!(before == h.binding());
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
    isolated("chromium", chromium_case);
}
// Isolated Git smart HTTP endpoint. Serve the credential probe from a real
// empty bare repository. Reject wrong values without issuing a challenge.
fn git_server(
    h: &Home,
    sample: String,
    anonymous: &'static str,
    requests: usize,
) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{BufRead, BufReader};
    let dir = macaron_adapters::storage::git::command_directory(&h.0)
        .unwrap()
        .join("store.git");
    assert!(h
        .command("git")
        .args(["init", "--bare", "--template="])
        .arg(&dir)
        .output()
        .unwrap()
        .status
        .success());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/store.git", listener.local_addr().unwrap());
    let job = std::thread::spawn(move || {
        for _ in 0..requests {
            let (mut conn, _) = listener.accept().unwrap();
            let lines = BufReader::new(&conn)
                .lines()
                .map(|v| v.unwrap())
                .take_while(|v| !v.is_empty())
                .collect::<Vec<_>>();
            assert!(lines[0].starts_with("GET /store.git/info/refs?service=git-upload-pack "));
            let anon = !lines.iter().any(|l| l.starts_with("Authorization:"));
            if anon && anonymous == "drop" {
                continue;
            }
            if !(anon && anonymous == "200")
                && !lines
                    .iter()
                    .any(|l| l == &format!("Authorization: Bearer {sample}"))
            {
                let code = if anon { anonymous } else { "403" };
                conn.write_all(
                    format!("HTTP/1.1 {code} Denied\r\nContent-Length: 0\r\n\r\n").as_bytes(),
                )
                .unwrap();
                continue;
            }
            let out = Command::new("git")
                .arg("http-backend")
                .env("GIT_PROJECT_ROOT", dir.parent().unwrap())
                .env("GIT_HTTP_EXPORT_ALL", "1")
                .env("REQUEST_METHOD", "GET")
                .env("PATH_INFO", "/store.git/info/refs")
                .env("QUERY_STRING", "service=git-upload-pack")
                .output()
                .unwrap();
            assert!(out.status.success());
            conn.write_all(b"HTTP/1.0 200 OK\r\n").unwrap();
            conn.write_all(&out.stdout).unwrap();
        }
        assert!(Command::new("git")
            .current_dir(dir)
            .args(["for-each-ref"])
            .output()
            .is_ok_and(|o| o.status.success() && o.stdout.is_empty()));
    });
    (url, job)
}
fn chromium_case(h: &Home) {
    let sample = uuid::Uuid::new_v4().to_string();
    let (repository, server) = git_server(h, sample.clone(), "403", 5);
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
                &repository,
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
    let endpoint = macaron_runtime::git::Endpoint::new(&repository, "main").unwrap();
    assert!(!macaron_adapters::storage::git::verify(
        &endpoint,
        &h.0.join("home"),
        &t,
        b"wrong"
    ));
    exercise_browser(h, t, v, sample, |t, value| {
        macaron_adapters::storage::git::verify(&endpoint, &h.0.join("home"), t, value)
    });
    server.join().unwrap();
}

#[test]
fn abrupt_exit() {
    let marker = "CFG02_TEST_CHILD";
    if let Some(root) = std::env::var_os(marker) {
        let root = PathBuf::from(root);
        assert_eq!(macaron_cli::home_dir().unwrap(), root.join("home"));
        assert_eq!(
            PathBuf::from(std::env::var_os("CODEX_HOME").unwrap()),
            root.join("codex")
        );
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
    h.configure();
    let before = h.binding();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut child = h
        .command(std::env::current_exe().unwrap().to_str().unwrap())
        .args(["--exact", "abrupt_exit"])
        .env(marker, &h.0)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..300 {
        if h.0.join("home/url").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let url = fs::read_to_string(h.0.join("home/url")).unwrap();
    assert!(TcpStream::connect(&url[7..url.len() - 1]).is_ok());
    child.kill().unwrap();
    assert!(!child.wait().unwrap().success());
    closed(&url);
    assert!(before == h.binding());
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
fn local_without_verifier_is_not_a_credential_target() {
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

// Same expectations on macOS, Windows and Linux; no real system vault.
#[test]
#[ignore = "pnpm test:extended --backend git"]
fn git_anonymous_probe() {
    for status in ["503", "drop", "200", "401", "403"] {
        let h = Home::new();
        let sample = uuid::Uuid::new_v4().to_string();
        let (url, server) = git_server(&h, sample.clone(), status, 2);
        let endpoint = macaron_runtime::git::Endpoint::new(&url, "main").unwrap();
        let t = Target::new("git", &[&url, "main"]).unwrap();
        let vault = Memory::default();
        vault.write(&t, b"previous").unwrap();
        let m = Maintenance {
            target: &t,
            vault: &vault,
            verify: Some(&|t, value| {
                macaron_adapters::storage::git::verify(&endpoint, &h.0.join("home"), t, value)
            }),
        };
        let result = m.apply(format!("update:{sample}").as_bytes());
        server.join().unwrap();
        let authorized = matches!(status, "401" | "403");
        assert_eq!(result == Ok(true), authorized, "anonymous status {status}");
        let saved = vault.read(&t).unwrap().unwrap();
        assert!(
            saved
                == if authorized {
                    sample.as_bytes()
                } else {
                    b"previous"
                }
        );
    }
}

#[path = "../../tests/s3_service.rs"]
mod s3_service;
#[test]
#[ignore = "requires MACARON_RUSTFS and Chromium"]
fn s3_handoff() {
    isolated("s3_handoff", |h| {
        let service = s3_service::Service::start();
        let sample = service.secret.clone();
        let v = Memory::default();
        let t = Target::new(
            "s3",
            &[&service.bucket, "us-east-1", &service.url, "private"],
        )
        .unwrap();
        let endpoint = macaron_runtime::s3::Endpoint::new(
            &service.bucket,
            "us-east-1",
            &service.url,
            "private",
        )
        .unwrap();
        assert!(!macaron_adapters::storage::s3::verify(
            &endpoint,
            &h.0.join("home"),
            &t,
            b"wrong:invalid"
        ));
        exercise_browser(h, t, v, sample, |t, value| {
            macaron_adapters::storage::s3::verify(&endpoint, &h.0.join("home"), t, value)
        });

        let list = service.request("GET", "?list-type=2");
        assert_eq!(list.0, 200);
        assert!(String::from_utf8(list.1)
            .unwrap()
            .contains("<KeyCount>0</KeyCount>"));
    });
}

fn exercise_browser(
    h: &Home,
    t: Target,
    v: Memory,
    sample: String,
    verify_backend: impl Fn(&Target, &[u8]) -> bool,
) {
    let url = RefCell::new(String::new());
    for action in ["update", "cancel", "reuse", "revoke"] {
        let before = h.binding();
        let verify = |_: &Target, value: &[u8]| {
            closed(&url.borrow());
            verify_backend(&t, value)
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
        assert!(before == h.binding());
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
fn revoked_unattended() {
    use macaron_app_server::in_process::{Connection, Host, Journal};
    use std::sync::Arc;
    const CHILD: &str = "AUT02_TEST_ENDPOINT";
    if let Ok(url) = std::env::var(CHILD) {
        let vault = Arc::new(Memory::default());
        let target = Target::new("s3", &["test-bucket", "us-east-1", &url, ""]).unwrap();
        vault.write(&target, b"synthetic:AUT02_PRIVATE").unwrap();
        assert!(vault.read(&target).unwrap().is_some());
        vault.remove(&target).unwrap();
        let host = Host {
            platform: macaron_adapters::PLATFORM,
            log: Journal(&macaron_adapters::journal::Disk),
            connection: Some(Connection {
                factory: &macaron_adapters::storage::remote::Backends,
                vault: Some(vault),
            }),
            connect: macaron_adapters::provider::connect,
            diagnose: macaron_adapters::provider::diagnose,
        };
        println!();
        let exit = macaron_cli::dispatch(
            &[
                "setup",
                "--storage",
                "s3",
                "--bucket",
                "test-bucket",
                "--region",
                "us-east-1",
                "--endpoint",
                &url,
                "--non-interactive",
                "--json",
            ],
            host,
            |_| panic!("unexpected handoff"),
        );
        assert_eq!(exit, std::process::ExitCode::FAILURE);
        return;
    }
    let h = Home::new();
    h.configure();
    let sink = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    sink.set_nonblocking(true).unwrap();
    let url = format!("http://{}", sink.local_addr().unwrap());
    let before = tree(&h.0);
    let mut fake = h.command(std::env::current_exe().unwrap().to_str().unwrap());
    fake.env(CHILD, &url)
        .args(["--exact", "revoked_unattended", "--nocapture"]);
    let mut cli = h.command(env!("CARGO_BIN_EXE_macaron"));
    cli.args([
        "setup",
        "--storage",
        "s3",
        "--bucket",
        &uuid::Uuid::new_v4().to_string(),
        "--region",
        "us-east-1",
        "--endpoint",
        &url,
        "--non-interactive",
        "--json",
    ]);
    for (mut command, code) in [(fake, 0), (cli, 1)] {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > Duration::from_secs(15) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("unexpected wait");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let out = child.wait_with_output().unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert!(
            !stdout.contains("AUT02_PRIVATE") && !stdout.contains(&url) && out.stderr.is_empty()
        );
        assert_eq!(out.status.code(), Some(code));
        let data: serde_json::Value = stdout
            .lines()
            .find_map(|l| serde_json::from_str(l).ok())
            .unwrap();
        assert_eq!(data["success"], false);
        assert!(data.get("confirmations").is_none());
        assert!(
            data["error"] == MISSING || (code == 1 && data["error"] == BLOCKED),
            "{data}"
        );
        assert!(before == tree(&h.0));
        assert_eq!(
            sink.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}
