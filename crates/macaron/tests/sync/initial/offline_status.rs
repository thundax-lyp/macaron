use super::*;

// TEST-30. The trusted launcher issues a separate service credential.
fn status_wire(m: &Machine, status: bool) -> Wire {
    use macaron_app_server::local::{Local, Server};
    let local = Local {
        host: macaron_app_server::in_process::Host {
            platform: macaron_adapters::PLATFORM,
            log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
            connection: None,
            connect: macaron_adapters::provider::connect,
            diagnose: macaron_adapters::provider::diagnose,
        },
        home: m.home.clone(),
        source: m.host.clone(),
        target: m.store.clone(),
        program: m.program.clone(),
    };
    let bind = if status {
        Server::bind_status
    } else {
        Server::bind
    };
    let (service, addr, key) = bind(local, Default::default()).unwrap();
    let mut w = Wire::connect(addr, key, "", move || service.serve_one().unwrap());
    w.init();
    w
}

fn request(w: &mut Wire, method: &str) -> Value {
    use std::io::{BufRead, Write};
    let params = if method == "Status" {
        json!({"offline":true})
    } else {
        json!({})
    };
    let frame = json!({"token":w.token,"host":w.addr,"origin":format!("http://{}",w.addr),"rpc":{"id":4,"jsonrpc":"2.0","method":method,"params":params}});
    writeln!(w.socket.get_mut(), "{frame}").unwrap();
    let mut line = String::new();
    if w.socket.read_line(&mut line).unwrap() == 0 {
        return Value::Null;
    }
    serde_json::from_str(&line).unwrap()
}

fn set_proxy(command: &mut Command, proxy: &str) {
    for key in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ] {
        command.env(key, proxy);
    }
}

// Only the parent makes the RPC connection. The server may initiate connections
// solely to the parent's counting socket. Pass the token over a private socket pair.
#[cfg(target_os = "macos")]
fn sandbox_status(m: &Machine) -> Wire {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
        os::{fd::OwnedFd, unix::net::UnixStream},
    };
    let (parent, client) = UnixStream::pair().unwrap();
    let counter = TcpListener::bind("127.0.0.1:0").unwrap();
    counter.set_nonblocking(true).unwrap();
    let blocked = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = counter.local_addr().unwrap();
    let profile = format!(
        r#"(version 1)(allow default)(deny file-write*)(deny network-outbound)(allow network-outbound (remote ip "localhost:{}"))"#,
        addr.port()
    );
    let mut command = m.command("/usr/bin/sandbox-exec");
    set_proxy(&mut command, &format!("http://{addr}"));
    let mut child = command
        .args(["-p", &profile])
        .arg(env::current_exe().unwrap())
        .args(["--exact", "initial::offline_status", "--ignored"])
        .env(
            "MNT_STATUS_CONTROL",
            blocked.local_addr().unwrap().to_string(),
        )
        .stdin(OwnedFd::from(client))
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(parent).read_line(&mut line).unwrap();
    let (endpoint, key) = line.trim().split_once(' ').unwrap();
    // Drain exactly the positive control before Initialize.
    drop(counter.accept().unwrap());
    let mut wire = Wire::connect(endpoint.parse().unwrap(), key.into(), "", move || {
        assert!(child.wait().unwrap().success());
        assert_eq!(
            counter.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    });
    wire.init();
    wire
}

pub(super) fn verify_disconnected_status() {
    #[cfg(target_os = "macos")]
    if let Ok(blocked) = env::var("MNT_STATUS_CONTROL") {
        use macaron_app_server::local::{Local, Server};
        use std::net::TcpStream;
        assert_eq!(
            TcpStream::connect(blocked).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        drop(
            TcpStream::connect(
                env::var("HTTP_PROXY")
                    .unwrap()
                    .strip_prefix("http://")
                    .unwrap(),
            )
            .unwrap(),
        );
        let local = Local {
            host: macaron_app_server::in_process::Host {
                platform: macaron_adapters::PLATFORM,
                log: macaron_runtime::journal::Journal(&macaron_adapters::journal::Disk),
                connection: None,
                connect: macaron_adapters::provider::connect,
                diagnose: macaron_adapters::provider::diagnose,
            },
            home: env::var_os("HOME").unwrap().into(),
            source: env::var_os("CODEX_HOME").unwrap().into(),
            program: PathBuf::new(),
            target: PathBuf::new(),
        };
        let (service, addr, key) = Server::bind_status(local, Default::default()).unwrap();
        use std::{
            io::Write,
            os::{fd::AsFd, unix::net::UnixStream},
        };
        let mut private = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned().unwrap());
        writeln!(private, "{addr} {key}").unwrap();
        service.serve_one().unwrap();
        return;
    }
    let tmp = Temp(rpc_temp());
    let (a, mut source, project, sync) = Machine::new(&tmp.0.join("a"));
    scope::add(&mut source, 10, &a.root, &project);
    let publish = || {
        a.confirm(
            &["backup", "--project", &sync, "--redaction", "original"],
            "original",
        )
    };
    publish();
    let (b, host, p, _) = Machine::new(&tmp.0.join("b"));
    drop(host);
    let local = join(&b, &a.store, &p);
    let device = list(&a)["device"].clone();
    b.confirm(&["setup", "--authorize-device", text(&device)], "save");
    let read = || b.run(&["status", "--offline"], 0)["data"].clone();
    let unknown = |v: Value| {
        assert_eq!(v["remoteStatus"], "unknown");
        assert!(v["remoteObservedAt"].is_null() && v["remoteVersion"].is_null());
        let counts = v["threads"].as_object().unwrap();
        assert_eq!(counts.len(), 8);
        assert!(counts.values().all(Value::is_null));
    };
    let disconnected = |expected: &Value| {
        let detached = tmp.0.join("offline");
        fs::rename(&a.store, &detached).unwrap();
        let before = macaron_state(config(&b), false);
        #[cfg(target_os = "macos")]
        for _ in 0..2 {
            let out = b
                .command("/usr/bin/sandbox-exec")
                .args([
                    "-p",
                    "(version 1)(allow default)(deny network*)(deny file-write*)",
                    &binary(),
                    "status",
                    "--offline",
                    "--json",
                ])
                .output()
                .unwrap();
            assert!(out.status.success());
            assert_eq!(
                serde_json::from_slice::<Value>(&out.stdout).unwrap()["data"]["remoteVersion"],
                expected["remoteVersion"]
            );
        }
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let proxy = format!("http://{}", listener.local_addr().unwrap());
        for _ in 0..2 {
            let mut command = b.command(binary());
            set_proxy(&mut command, &proxy);
            let out = command
                .args(["status", "--offline", "--json"])
                .output()
                .unwrap();
            assert!(out.status.success());
            let cli: Value = serde_json::from_slice(&out.stdout).unwrap();
            #[cfg(target_os = "macos")]
            let mut w = sandbox_status(&b);
            #[cfg(not(target_os = "macos"))]
            let mut w = status_wire(&b, true);
            let rpc = request(&mut w, "Status");
            w.finish();
            assert!(before == macaron_state(config(&b), false));
            assert_eq!(rpc["result"]["data"]["lastResult"]["pending"], Value::Null);
            for v in [&cli["data"], &rpc["result"]["data"]] {
                if expected["remoteVersion"].is_null() {
                    unknown(v.clone());
                    continue;
                }
                assert_eq!(v["remoteStatus"], "stale");
                assert_eq!(v["remoteVersion"], expected["remoteVersion"]);
                assert_eq!(v["remoteObservedAt"], expected["remoteObservedAt"]);
                assert_ne!(v["checkedAt"], v["remoteObservedAt"]);
                assert_eq!(v["threads"]["total"], 1);
                assert!(v["threads"]["synced"].is_null());
            }
        }
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(before == macaron_state(config(&b), false));
        fs::rename(detached, &a.store).unwrap();
    };
    let empty = read();
    disconnected(&empty);
    unknown(read());
    let cmd = ["sync", "--project", &local];
    let q = b.run(&cmd, 1);
    let first = read();
    let store = macaron_adapters::PLATFORM.open(&a.store).unwrap();
    let version = latest_version(&store, &a)["snapshot"].clone();
    assert!(version.is_string());
    assert_eq!(first["lastResult"], empty["lastResult"]);
    assert_eq!(first["remoteVersion"], version);
    assert_eq!(
        first["remoteScope"],
        json!({"device":device,"project":sync})
    );
    assert!(first["remoteObservedAt"].is_string() && first["lastSyncAt"].is_null());
    let permit = answer(&q, 0, "restore");
    let result = b.run(&[&cmd[..], &["--confirm", &permit]].concat(), 1);
    assert_eq!(result["results"][0]["prepared"], true);
    let old = read();
    assert_ne!(old["remoteObservedAt"], first["remoteObservedAt"]);
    assert_eq!(old["remoteVersion"], version);
    let observation = config(&b).join(format!(
        "observation-{}-{}.json",
        text(&old["device"]),
        text(&old["dataset"])
    ));
    let bytes = fs::read(&observation).unwrap();
    b.run(&["backup", "--project", &Uuid::new_v4().to_string()], 1);
    let failed = read();
    assert_eq!(failed["lastResult"]["operation"], "backup");
    assert_eq!(failed["lastResult"]["success"], false);
    assert_ne!(failed["lastResult"], old["lastResult"]);
    assert_eq!(failed["remoteObservedAt"], old["remoteObservedAt"]);
    assert!(bytes == fs::read(&observation).unwrap());
    disconnected(&old);
    let before = macaron_state(config(&b), false);
    for (status, method, bad) in [
        (true, "Status", true),
        (true, "Doctor", false),
        (false, "Status", false),
    ] {
        let mut w = status_wire(&b, status);
        if bad {
            w.token = "wrong".into()
        }
        assert!(request(&mut w, method).is_null());
        w.finish();
    }
    assert!(before == macaron_state(config(&b), false));

    let mut w = status_wire(&b, true);
    b.configure(&b.store);
    assert_ne!(read()["dataset"], old["dataset"]);
    unknown(read());
    assert_eq!(request(&mut w, "Status")["error"]["code"], -32000);
    w.finish();
    b.configure(&a.store);
    assert_eq!(read()["remoteVersion"], version);
    scope::add(&mut source, 20, &a.root, &project);
    drop(source);
    publish();
    let next = latest_version(&store, &a)["snapshot"].clone();
    assert_ne!(version, next);
    b.run(&cmd, 1);
    let new = read();
    assert_eq!(new["remoteVersion"], next);
    assert_ne!(old["remoteObservedAt"], new["remoteObservedAt"]);
    assert_eq!(new["threads"]["total"], 2);
    let page = b.run(&["status", "--offline", "--limit", "1"], 0);
    let cursor = text(&page["data"]["nextCursor"]);
    let reject = || {
        let failure = b.run(&["status", "--offline", "--cursor", cursor], 1);
        assert_eq!(failure["success"], false);
        assert!(failure.get("data").is_none());
    };
    let path = observation;
    let saved = fs::read(&path).unwrap();
    fs::write(&path, b"{}").unwrap();
    reject();
    unknown(read());
    fs::write(path, saved).unwrap();
    let mut w = status_wire(&b, true);
    b.confirm(&["setup", "--revoke-device", text(&device)], "save");
    reject();
    assert_eq!(request(&mut w, "Status")["error"]["code"], -32000);
    w.finish();
    unknown(read());
}
