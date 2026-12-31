use macaron_adapters::provider::{Capabilities, Client, Transport};
use macaron_cli::doctor::{report, Service, Storage};
use serde_json::{json, Value};
use std::{fs, io, path::PathBuf, process::Command};

struct Sample(PathBuf);
impl Drop for Sample {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Sample {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("private-marker-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let sample = Self(path);
        fs::create_dir(sample.0.join("home")).unwrap();
        fs::write(sample.0.join("protected"), "private-marker").unwrap();
        sample
    }
    fn invoke(&self, args: &[&str], code: i32) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .env_clear()
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .env("CODEX_HOME", self.0.join("home"))
            .env("PATH", &self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert!(out.stderr.is_empty());
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains("private-marker"));
        assert_eq!(
            fs::read(self.0.join("protected")).unwrap(),
            b"private-marker"
        );
        assert_eq!(fs::read_dir(self.0.join("home")).unwrap().count(), 0);
        text
    }
}
fn check(v: &Value, name: &str, state: &str) {
    let items = v["results"].as_array().unwrap();
    assert_eq!(v["data"]["checks"], items.len());
    let item = items.iter().find(|i| i["subject"] == name).unwrap();
    assert_eq!(item["status"], state);
    assert_eq!(item["success"], state == "confirmed");
    assert_eq!(item["error"].is_string(), state != "confirmed");
    assert!(item["advice"].is_string());
}

#[test]
fn first_install_and_invalid_arguments() {
    let s = Sample::new("first");
    for _ in 0..2 {
        let text = s.invoke(&["doctor", "--json"], 1);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["schemaVersion"], 1);
        assert_eq!(v["success"], false);
        assert!(v["error"].is_string());
        check(&v, "host", "confirmed");
        check(&v, "directory", "confirmed");
        check(&v, "codex.mode", "failed");
        for name in [
            "version",
            "handshake",
            "binding",
            "experimentalApi",
            "storage.read",
            "storage.write",
            "storage.conditional",
        ] {
            check(&v, name, "unknown");
        }
        let human = s.invoke(&["doctor"], 1);
        assert!(human.contains("16 项检查"));
        for item in v["results"].as_array().unwrap() {
            for key in ["subject", "status", "finding", "advice"] {
                assert!(human.contains(item[key].as_str().unwrap()));
            }
        }
        assert_eq!(fs::read_dir(&s.0).unwrap().count(), 2);
    }
    let bad = ["doctor", "--dry-run", "--json"];
    assert_eq!(macaron_cli::run(&bad, |_| panic!("unexpected dispatch")), 2);
    let err: Value = serde_json::from_str(&s.invoke(&bad, 2)).unwrap();
    assert!(err.get("results").is_none());
    assert_eq!(err["success"], false);
    let status: Value = serde_json::from_str(&s.invoke(&["status", "--json"], 0)).unwrap();
    assert_eq!(status["schemaVersion"], 1);
    assert_eq!(status["success"], true);
    assert_eq!(status["data"]["configured"], false);
    assert!(status["data"]["lastResult"].is_null());
    assert_eq!(fs::read_dir(&s.0).unwrap().count(), 2);
}

#[cfg(unix)]
#[test]
fn mode_is_not_a_handshake() {
    use std::os::unix::fs::PermissionsExt;
    let s = Sample::new("mode");
    let file = s.0.join("codex");
    fs::write(&file, b"#!/bin/sh\necho private-marker > called\n").unwrap();
    for (mode, state) in [(0o600, "failed"), (0o700, "confirmed")] {
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        let v: Value = serde_json::from_str(&s.invoke(&["doctor", "--json"], 1)).unwrap();
        check(&v, "codex.mode", state);
        check(&v, "handshake", "unknown");
        assert!(!s.0.join("called").exists());
    }
}

struct Handshake(Vec<Value>);
impl Transport for &mut Handshake {
    fn send(&mut self, frame: Value) -> io::Result<()> {
        self.0.push(frame["method"].clone());
        Ok(())
    }
    fn receive(&mut self) -> io::Result<Value> {
        Ok(json!({"id":0,"result":{"userAgent":"codex/0.180.0 private-marker"}}))
    }
}

#[test]
fn limited_connection_and_storage_observations() {
    let s = Sample::new("storage");
    let config = s.0.join("config");
    fs::write(&config, "private-marker").unwrap();
    for read in [true, false] {
        let mut rpc = Handshake(vec![]);
        let client = Client::connect(
            &mut rpc,
            Capabilities {
                read,
                inject: !read,
            },
        )
        .unwrap();
        for _ in 0..2 {
            let failed = report(Some(&config), Service::Unavailable, Storage::Unavailable);
            for item in ["directory", "handshake", "storage.read"] {
                check(&failed, item, "failed");
            }
            for (source, state) in [
                (Storage::Readable, "unknown"),
                (Storage::ReadOnly, "failed"),
            ] {
                let v = report(
                    Some(&s.0),
                    Service::Connected(client.capabilities()),
                    source,
                );
                check(&v, "handshake", "confirmed");
                for (method, allowed) in [("thread/read", read), ("thread/inject_items", !read)] {
                    check(&v, method, "unknown");
                    let item = v["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|i| i["subject"] == method)
                        .unwrap();
                    let finding = item["finding"].as_str().unwrap();
                    assert!(finding.contains(if allowed {
                        "客户端允许调用"
                    } else {
                        "客户端未启用"
                    }));
                    assert!(finding.contains("握手未确认宿主方法可用性"));
                }
                check(&v, "storage.read", "confirmed");
                check(&v, "storage.write", state);
                check(&v, "storage.conditional", "unknown");
                assert!(!v.to_string().contains("private-marker"));
                assert_eq!(fs::read(&config).unwrap(), b"private-marker");
                assert_eq!(fs::read(s.0.join("protected")).unwrap(), b"private-marker");
            }
        }
        assert_eq!(rpc.0, ["initialize", "initialized"]);
    }
}

#[test]
fn local_listing_does_not_establish_publication_or_loss() {
    let s = Sample::new("revert");
    let root = s.0.join("storage");
    let inspect = |path| report(Some(&s.0), Service::Unprobed, Storage::local(path));
    check(&inspect(None), "storage.read", "unknown");
    check(&inspect(Some(&root)), "storage.read", "failed");
    assert!(!root.exists());
    fs::create_dir(&root).unwrap();
    let protected = root.join("history");
    fs::write(&protected, "private-marker Revert").unwrap();
    let baseline = inspect(Some(&root));
    check(&baseline, "storage.read", "confirmed");
    check(&baseline, "storage.conditional", "unknown");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    fs::write(root.join("extra"), "private-marker").unwrap();
    for _ in 0..2 {
        assert_eq!(baseline, inspect(Some(&root)));
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        assert_eq!(fs::read(&protected).unwrap(), b"private-marker Revert");
        assert_eq!(fs::read(root.join("extra")).unwrap(), b"private-marker");
    }
}

#[cfg(windows)]
#[test]
fn mode_is_not_a_handshake() {
    let s = Sample::new("mode");
    fs::write(s.0.join("codex.exe"), b"not an executable").unwrap();
    let v: Value = serde_json::from_str(&s.invoke(&["doctor", "--json"], 1)).unwrap();
    check(&v, "codex.mode", "unknown");
    check(&v, "handshake", "unknown");
}

#[cfg(unix)]
#[test]
fn explicit_host_isolated_from_path_and_project() {
    use std::os::unix::fs::PermissionsExt;
    let sample = Sample::new("explicit");
    let selected = sample.0.join("selected");
    let decoy = sample.0.join("codex");
    fs::write(&decoy, b"#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&decoy, fs::Permissions::from_mode(0o700)).unwrap();
    sample.invoke(&["doctor", "--trusted-codex", "codex", "--json"], 2);
    let args = [
        "doctor",
        "--trusted-codex",
        selected.to_str().unwrap(),
        "--json",
    ];
    for (reply, version, handshake) in [
        ("", "unknown", "failed"),
        ("codex/0.178.0", "confirmed", "failed"),
        (
            "codex/0.180.0-alpha.5.1+private-marker",
            "confirmed",
            "confirmed",
        ),
    ] {
        fs::write(
            &selected,
            format!(
                r#"#!/bin/sh
[ "$1" = app-server ] && [ "$HOME" = "$CODEX_HOME" ] && [ . -ef "$HOME" ] || exit 1
read -r frame || exit 1
[ -n '{reply}' ] || exit 1
echo '{{"id":0,"result":{{"userAgent":"{reply} private-marker"}}}}'
read -r frame
"#
            ),
        )
        .unwrap();
        fs::set_permissions(&selected, fs::Permissions::from_mode(0o700)).unwrap();
        let text = sample.invoke(&args, 1);
        let v: Value = serde_json::from_str(&text).unwrap();
        check(&v, "codex.mode", "confirmed");
        check(&v, "version", version);
        check(&v, "handshake", handshake);
        if !reply.is_empty() {
            assert!(text.contains(reply.split('/').nth(1).unwrap().split('+').next().unwrap()));
        }
        check(&v, "thread/read", "unknown");
        check(&v, "storage.conditional", "unknown");
    }
}

#[test]
fn diagnostic_rpc_only_lists_after_handshake() {
    use macaron_app_server::in_process::doctor::probe;
    struct Host {
        reply: Option<Value>,
        frames: Vec<Value>,
        closed: bool,
    }
    impl Transport for &mut Host {
        fn send(&mut self, frame: Value) -> io::Result<()> {
            self.frames.push(frame);
            Ok(())
        }
        fn receive(&mut self) -> io::Result<Value> {
            match self.frames.len() {
                3 => Ok(json!({"id":1,"result":{"data":[{"id":"private-marker"}]}})),
                4 => Ok(json!({"id":2,"error":{"code":-32601,"message":"private-marker"}})),
                5 => Ok(json!({"id":3,"result":{"data":null}})),
                _ => self.reply.take().ok_or(io::ErrorKind::UnexpectedEof.into()),
            }
        }
        fn close(&mut self) {
            self.closed = true;
        }
    }
    let s = Sample::new("rpc");
    let repo = s.0.join("repo");
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("object"), "baseline").unwrap();
    let inventory = || {
        let mut entries = fs::read_dir(&repo)
            .unwrap()
            .map(|e| {
                let entry = e.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            })
            .collect::<Vec<_>>();
        entries.sort();
        entries
    };
    let before = inventory();
    for (reply, connected) in [
        (
            Some(json!({"id":0,"result":{"userAgent":"codex/0.180.0"}})),
            true,
        ),
        (None, false),
        (
            Some(json!({"id":0,"result":{"userAgent":"codex/0.179.0","capabilities":{}}})),
            true,
        ),
        (
            Some(json!({"id":1,"result":{"userAgent":"codex/0.180.0"}})),
            false,
        ),
        (
            Some(json!({"id":0,"error":{"message":"private-marker"}})),
            false,
        ),
    ] {
        let mut host = Host {
            reply,
            frames: vec![],
            closed: false,
        };
        let v = probe(Some(&s.0), Client::diagnose(&mut host));
        assert!(!v.to_string().contains("private-marker"));
        check(
            &v,
            "handshake",
            if connected { "confirmed" } else { "failed" },
        );
        for name in [
            "thread/read",
            "thread/inject_items",
            "experimentalApi",
            "binding",
            "storage.read",
            "storage.write",
            "storage.conditional",
        ] {
            check(&v, name, "unknown");
        }
        assert!(host.closed);
        assert_eq!(host.frames.len(), if connected { 5 } else { 1 });
        assert_eq!(host.frames[0]["method"], "initialize");
        assert_eq!(
            host.frames[0]["params"]["capabilities"]["experimentalApi"],
            false
        );
        if connected {
            for (i, name) in ["thread/list", "project/list", "experimentalFeature/list"]
                .iter()
                .enumerate()
            {
                assert_eq!(
                    host.frames[i + 2],
                    json!({"id":i+1,"method":name,"params":{"limit":1}})
                );
            }
            check(&v, "thread/list", "confirmed");
            check(&v, "project/list", "failed");
            check(&v, "experimentalFeature/list", "unknown");
            assert_eq!(host.frames[1], json!({"method":"initialized"}));
        }
        assert_eq!(before, inventory());
    }
}
