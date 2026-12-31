#![cfg(any(target_os = "macos", target_os = "linux", windows))]
use macaron_adapters::provider::{StdioServer, Transport};
use macaron_app_server::local::{Local, Server};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    path::PathBuf,
    process::Command,
    thread,
    time::Duration,
};
struct Site(PathBuf);
impl Drop for Site {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
impl Site {
    fn new() -> Self {
        let base = env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("la12-{}", getrandom::u64().unwrap()));
        for name in ["source", "home", "target", "a/same", "b/same", "other"] {
            #[cfg(windows)]
            fs::create_dir_all(base.join(name)).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                fs::DirBuilder::new()
                    .mode(0o700)
                    .recursive(true)
                    .create(base.join(name))
                    .unwrap();
            }
        }
        Self(base)
    }
    fn server(&self, target: &str) -> (Server, String, String) {
        let (s, addr, key) = Server::bind(
            Local {
                host: macaron_app_server::in_process::Host {
                    platform: macaron_adapters::PLATFORM,
                    log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                    connection: None,
                    connect: macaron_adapters::provider::connect,
                    diagnose: macaron_adapters::provider::diagnose,
                },
                home: self.0.join("home"),
                source: self.0.join("source"),
                target: self.0.join(target),
                program: env::var_os("LA03_CODEX").unwrap_or_default().into(),
            },
            Default::default(),
        )
        .unwrap();
        (s, addr.to_string(), key)
    }
    fn status(&self) -> Value {
        let out = Command::new(env::var_os("LA12_CLI").unwrap())
            .env_clear()
            .env("HOME", self.0.join("home"))
            .env("CODEX_HOME", self.0.join("source"))
            .args(["setup", "--json"])
            .output()
            .unwrap();
        assert!(out.status.success());
        serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"].clone()
    }
}
struct Wire(BufReader<TcpStream>, Value);
impl Wire {
    fn new(addr: &str, key: &str) -> Self {
        Self(
            BufReader::new(TcpStream::connect(addr).unwrap()),
            json!({"host":addr,"origin":format!("http://{addr}"),"token":key}),
        )
    }
    fn call(&mut self, method: &str, params: Value) -> Value {
        self.1["rpc"] = json!({"jsonrpc":"2.0","id":7,"method":method,"params":params});
        writeln!(self.0.get_mut(), "{}", self.1).unwrap();
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        if line.is_empty() {
            return Value::Null;
        }
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], 7);
        reply
    }
    fn init(&mut self) {
        assert_eq!(
            self.call("Initialize", json!({"version":1}))["result"]["version"],
            1
        )
    }
    fn decide(&mut self, p: &Value, choice: &str) -> Value {
        self.call(
            "Decide",
            json!({"confirmation":p["result"]["confirmation"],"choice":choice}),
        )
    }
}
#[test]
fn restricted() {
    let site = Site::new();
    let (mut s, a, k) = site.server("target");
    s.limit_confirmation_age(Duration::ZERO);
    let worker = thread::spawn(move || {
        for _ in 0..7 {
            s.serve_one().unwrap()
        }
    });
    assert!(Wire::new(&a, "wrong").call("List", json!({})).is_null());
    for field in ["token", "host", "origin"] {
        let mut w = Wire::new(&a, &k);
        w.init();
        w.1[field] = json!("invalid");
        assert!(w.call("Preview", json!({})).is_null())
    }
    for (method, params) in [
        ("ReadHistory", json!({})),
        ("Preview", json!({"original":true})),
    ] {
        let mut w = Wire::new(&a, &k);
        w.init();
        assert!(w.call(method, params).is_null())
    }
    let mut w = Wire::new(&a, &k);
    assert!(w.call("Preview", json!({}))["error"].is_object());
    w.init();
    let bad = site.0.join("target/unknown");
    fs::write(&bad, b"keep").unwrap();
    assert!(w.call("Preview", json!({}))["error"].is_object());
    assert_eq!(fs::read(&bad).unwrap(), b"keep");
    fs::remove_file(bad).unwrap();
    let p = w.call("Preview", json!({}));
    assert!(p["result"]["confirmation"].is_string());
    assert!(w.decide(&p, "save")["error"].is_object());
    assert_eq!(fs::read_dir(site.0.join("target")).unwrap().count(), 0);
    drop(w);
    worker.join().unwrap();
}
fn rpc(s: &mut StdioServer, id: u64, method: &str, params: Value) -> Value {
    s.send(json!({"method":method,"id":id,"params":params}))
        .unwrap();
    loop {
        let frame = s.receive().unwrap();
        if frame["id"] == id {
            assert!(
                frame.get("error").is_none(),
                "{method} {:?}",
                frame["error"]["code"]
            );
            return frame["result"].clone();
        }
    }
}
#[test]
#[ignore = "LA03_CODEX and LA12_CLI absolute binaries"]
fn official() {
    let site = Site::new();
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let mut native = StdioServer::spawn(&program, &site.0.join("source")).unwrap();
    rpc(
        &mut native,
        0,
        "initialize",
        json!({"clientInfo":{"name":"probe","version":"1.0.0"},"capabilities":{"experimentalApi":true}}),
    );
    native.send(json!({"method":"initialized"})).unwrap();
    let mut choices = vec![];
    for (n, name) in ["a/same", "b/same"].iter().enumerate() {
        let root = site.0.join(name);
        let p = rpc(
            &mut native,
            n as u64 + 1,
            "project/create",
            json!({"name":"same","roots":[{"path":root}],"idempotencyKey":format!("la12-{n}"),"metadata":{"marker":"CANARY"}}),
        );
        choices.push(json!({"project":p["project"]["id"],"root":root}));
    }
    native.close();
    let (s, a, k) = site.server("target");
    let worker = thread::spawn(move || {
        for _ in 0..3 {
            s.serve_one().unwrap()
        }
    });
    let mut w = Wire::new(&a, &k);
    w.init();
    let first = w.call("Preview", json!({}));
    drop(w);
    let mut w = Wire::new(&a, &k);
    w.init();
    let p = w.call("Preview", json!({}));
    assert_ne!(p["result"]["confirmation"], first["result"]["confirmation"]);
    assert!(w.decide(&first, "save")["error"].is_object());
    assert_eq!(site.status()["configured"], false);
    let p = w.call("Preview", json!({}));
    let saved = w.decide(&p, "save");
    let before = site.status();
    assert_eq!(before["bound"], false);
    assert_eq!(before["repository"], saved["result"]["repository"]);
    let target = site.0.join("target");
    let snapshot = || {
        let mut files = vec![];
        let mut dirs = vec![target.clone()];
        while let Some(d) = dirs.pop() {
            for f in fs::read_dir(d).unwrap() {
                let path = f.unwrap().path();
                if path.is_dir() {
                    dirs.push(path)
                } else {
                    files.push((path.clone(), fs::read(path).unwrap()))
                }
            }
        }
        files.sort();
        files
    };
    let baseline = snapshot();
    assert_eq!(baseline.len(), 2);
    assert!(baseline
        .iter()
        .any(|(_, bytes)| serde_json::from_slice::<Value>(bytes)
            .is_ok_and(|v| v["name"] == "repository")));
    let page = w.call("List", json!({}));
    assert!(!page.to_string().contains("CANARY"));
    let items = page["result"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    for c in &choices {
        let expected = c["root"].as_str().unwrap();
        #[cfg(windows)]
        let expected = expected.strip_prefix(r"\\?\").unwrap_or(expected);
        assert!(items.iter().any(|p| p["name"] == "same"
            && p["id"] == c["project"]
            && p["roots"] == json!([expected])));
    }
    let old = w.call("Bind", choices[0].clone());
    assert!(old["result"]["confirmation"].is_string());
    drop(w);
    let mut w = Wire::new(&a, &k);
    w.init();
    assert!(w.decide(&old, "bind")["error"].is_object());
    assert_eq!(site.status(), before);
    let cancel = w.call("Bind", choices[0].clone());
    assert_eq!(w.decide(&cancel, "cancel")["result"]["cancelled"], true);
    assert!(w.decide(&cancel, "bind")["error"].is_object());
    assert_eq!(site.status(), before);
    let p = w.call("Bind", choices[1].clone());
    for preview in [true, false] {
        let (other, address, secret) = site.server("other");
        let task = thread::spawn(move || other.serve_one().unwrap());
        let mut wrong = Wire::new(&address, &secret);
        wrong.init();
        if preview {
            assert!(wrong.call("Preview", json!({}))["error"].is_object())
        }
        let reply = wrong.call("Bind", choices[0].clone());
        assert!(reply["error"].is_object());
        drop(wrong);
        task.join().unwrap();
        assert_eq!(site.status(), before);
        assert_eq!(snapshot(), baseline);
        assert_eq!(fs::read_dir(site.0.join("other")).unwrap().count(), 0);
    }
    let bound = w.decide(&p, "bind");
    assert!(bound["result"]["syncId"].is_string());
    assert!(w.decide(&p, "bind")["error"].is_object());
    drop(w);
    worker.join().unwrap();
    let after = site.status();
    assert_eq!(after["repository"], before["repository"]);
    assert_eq!(after["device"], before["device"]);
    assert_eq!(after["bindings"].as_array().unwrap().len(), 1);
    let b = &after["bindings"][0];
    assert_eq!(b["syncId"], bound["result"]["syncId"]);
    assert_eq!(b["nativeProject"], choices[1]["project"]);
    let listed = items
        .iter()
        .find(|p| p["id"] == choices[1]["project"])
        .unwrap();
    assert_eq!(b["roots"], listed["roots"]);
    assert_eq!(snapshot(), baseline)
}

#[cfg(unix)]
#[test]
fn capacity_separates_received_archive_and_repository() {
    use std::os::unix::fs::PermissionsExt;
    let site = Site::new();
    let (s, a, k) = site.server("target");
    let worker = thread::spawn(move || s.serve_one().unwrap());
    let mut w = Wire::new(&a, &k);
    w.init();
    let p = w.call("Preview", json!({}));
    assert!(w.decide(&p, "save")["result"].is_object());
    let local = site.0.join("home/.macaron/received");
    let repo = site.0.join("target");
    let mut report = || w.call("Capacity", json!({}))["result"].take();
    assert_eq!(report()["local"]["bytes"], 0);
    assert!(!local.exists());
    macaron_adapters::storage::local::create_dir(&local).unwrap();
    let put = |path: PathBuf, bytes: &[u8]| {
        macaron_adapters::storage::local::create_file(&path)
            .unwrap()
            .write_all(bytes)
            .unwrap();
    };
    put(local.join("asset"), b"local");
    put(repo.join("segment"), b"shared");
    put(repo.join("snapshot1"), b"segment");
    put(repo.join("snapshot2"), b"segment");
    let snapshot = || {
        let mut files = std::collections::BTreeMap::new();
        for dir in [&local, &repo] {
            for item in fs::read_dir(dir).unwrap() {
                let path = item.unwrap().path();
                files.insert(path.clone(), fs::read(path).unwrap());
            }
        }
        files
    };
    let before = snapshot();
    let total: usize = before
        .iter()
        .filter(|(p, _)| p.starts_with(&repo))
        .map(|(_, v)| v.len())
        .sum();
    let first = report();
    assert_eq!(snapshot(), before);
    assert_eq!(first["local"]["bytes"], 5);
    assert_eq!(first["repository"]["bytes"], total);
    assert_eq!(first["local"]["kind"], "measured");
    assert_eq!(first["repository"]["kind"], "estimated");
    assert!(first["observedAtUnixSeconds"].is_u64());
    for key in ["local", "repository"] {
        for field in ["scope", "source", "limits"] {
            assert!(!first[key][field].as_str().unwrap().is_empty());
        }
    }
    // A writer can keep all sync locks throughout a query and still publish.
    {
        use macaron_adapters::storage::local::try_directory_lock;
        use macaron_runtime::local::LockMode;
        let exclusive = |p: &std::path::Path| try_directory_lock(p, LockMode::Exclusive).unwrap();
        let home = site.0.join("home");
        let _home = exclusive(&home);
        let _config = exclusive(&home.join(".macaron"));
        let _repo = exclusive(&repo);
        let _archive = exclusive(&local);
        let concurrent = report();
        assert_eq!(concurrent["repository"], first["repository"]);
        assert_eq!(concurrent["local"], first["local"]);
        put(local.join("another"), b"12");
    }
    let second = report();
    assert_eq!(second["local"]["bytes"], 7);
    assert_eq!(second["repository"], first["repository"]);
    put(repo.join("extra"), b"123");
    let third = report();
    assert_eq!(third["repository"]["bytes"], total + 3);
    assert_eq!(third["local"], second["local"]);
    let before = snapshot();
    for (path, key, other) in [
        (repo.join("extra"), "repository", "local"),
        (local.join("asset"), "local", "repository"),
    ] {
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let partial = report();
        assert_eq!(partial[key]["kind"], "unknown");
        assert_eq!(partial[key].get("bytes"), Some(&Value::Null));
        assert!(partial[key]["limits"].as_str().unwrap().contains("权限"));
        assert_eq!(partial[other], third[other]);
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    }
    assert_eq!(snapshot(), before);
    fs::hard_link(repo.join("extra"), local.join("alias")).unwrap();
    let linked = report();
    assert_eq!(linked["local"]["kind"], "unknown");
    assert_eq!(linked["repository"]["kind"], "unknown");
    fs::remove_file(local.join("alias")).unwrap();
    let home = site.0.join("home");
    let source = site.0.join("source");
    assert!(
        macaron_runtime::setup::capacity(macaron_adapters::PLATFORM, &home, &source, &local)
            .is_none()
    );
    assert!(
        macaron_runtime::setup::capacity(macaron_adapters::PLATFORM, &home, &repo, &repo).is_none()
    );
    fs::rename(&repo, site.0.join("old")).unwrap();
    macaron_adapters::storage::local::create_dir(&repo).unwrap();
    let replaced = report();
    assert_eq!(replaced["repository"]["kind"], "unknown");
    assert_eq!(replaced["local"], third["local"]);
    drop(w);
    worker.join().unwrap();
}

fn doctor_session(site: &Site, program: PathBuf) -> Value {
    let (server, addr, key) = Server::bind(
        Local {
            host: macaron_app_server::in_process::Host {
                platform: macaron_adapters::PLATFORM,
                log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                connection: None,
                connect: macaron_adapters::provider::connect,
                diagnose: macaron_adapters::provider::diagnose,
            },
            home: site.0.join("home"),
            source: site.0.join("source"),
            target: site.0.join("absent"),
            program,
        },
        Default::default(),
    )
    .unwrap();
    let worker = thread::spawn(move || {
        for _ in 0..3 {
            server.serve_one().unwrap()
        }
    });
    let addr = addr.to_string();
    assert!(Wire::new(&addr, "bad")
        .call("Doctor", json!({"probe":true}))
        .is_null());
    {
        let mut w = Wire::new(&addr, &key);
        w.init();
        assert!(w
            .call("Doctor", json!({"probe":true,"program":"/tmp/untrusted"}))
            .is_null());
    }
    let mut w = Wire::new(&addr, &key);
    assert!(w.call("Doctor", json!({"probe":true}))["error"].is_object());
    w.init();
    let status = |v: &Value, name: &str| {
        v["result"]["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["subject"] == name)
            .unwrap()["status"]
            .clone()
    };
    let static_report = w.call("Doctor", json!({}));
    assert_eq!(status(&static_report, "handshake"), "unknown");
    let v = w.call("Doctor", json!({"probe":true}));
    drop(w);
    worker.join().unwrap();
    assert_eq!(v["result"]["data"]["checks"], 16);
    assert_eq!(v["result"]["success"], false);
    for name in [
        "storage.read",
        "storage.write",
        "storage.conditional",
        "host.permissions",
        "binding",
        "thread/read",
        "thread/inject_items",
        "experimentalApi",
    ] {
        assert_eq!(status(&v, name), "unknown");
    }
    assert!(!site.0.join("absent").exists());
    assert_eq!(fs::read_dir(site.0.join("home")).unwrap().count(), 0);
    assert!(!v.to_string().contains(site.0.to_str().unwrap()));
    v["result"]["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["subject"].as_str().unwrap().to_owned(),
                r["status"].clone(),
            )
        })
        .collect()
}

#[test]
fn doctor_without_program() {
    let site = Site::new();
    let status = doctor_session(&site, "codex".into());
    assert_eq!(status["handshake"], "failed");
    assert_eq!(status["thread/list"], "unknown");
}

#[test]
#[ignore = "LA03_CODEX absolute binary"]
fn doctor_official() {
    let site = Site::new();
    let program = PathBuf::from(env::var_os("LA03_CODEX").unwrap());
    let mut native = StdioServer::spawn(&program, &site.0.join("source")).unwrap();
    rpc(
        &mut native,
        0,
        "initialize",
        json!({"clientInfo":{"name":"probe","version":"1.0.0"},"capabilities":{"experimentalApi":false}}),
    );
    native.send(json!({"method":"initialized"})).unwrap();
    let inventory = |native: &mut StdioServer, id: u64| {
        for (offset, archived) in [false, true].into_iter().enumerate() {
            let page = rpc(
                native,
                id + offset as u64,
                "thread/list",
                json!({"archived":archived,"sourceKinds":[]}),
            );
            assert_eq!(page["data"], json!([]));
            assert!(page["nextCursor"].is_null());
        }
        assert!(!site.0.join("absent").exists());
    };
    inventory(&mut native, 1);
    let status = doctor_session(&site, program);
    assert_eq!(status["handshake"], "confirmed");
    assert_eq!(status["version"], "confirmed");
    assert_eq!(status["thread/list"], "confirmed");
    inventory(&mut native, 3);
}

#[cfg(unix)]
#[test]
fn doctor_disconnect_and_missing_method() {
    use std::os::unix::fs::PermissionsExt;
    let site = Site::new();
    let disconnected = doctor_session(&site, "/usr/bin/false".into());
    assert_eq!(disconnected["handshake"], "failed");
    assert_eq!(disconnected["version"], "unknown");
    let program = site.0.join("fixture");
    fs::write(
        &program,
        r#"#!/bin/sh
read -r init
echo '{"id":0,"result":{"userAgent":"codex/0.180.0"}}'
read -r ready
read -r list
echo '{"id":1,"error":{"code":-32601,"message":"missing"}}'
read -r projects
echo '{"id":2,"error":{"code":-32600,"message":"denied"}}'
read -r features
echo '{"id":3,"result":{"data":[],"nextCursor":null}}'
"#,
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    let status = doctor_session(&site, program);
    assert_eq!(status["handshake"], "confirmed");
    assert_eq!(status["thread/list"], "failed");
    assert_eq!(status["project/list"], "unknown");
    assert_eq!(status["experimentalFeature/list"], "confirmed");
}
