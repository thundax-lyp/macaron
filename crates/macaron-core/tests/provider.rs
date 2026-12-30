//! MNT-01-01 provider boundary.
use macaron_core::{
    contracts::{Failure, NativeThreadId, Provider, WriteAttempt},
    provider::{Capabilities, Client, Scripted},
};
use serde_json::{json, Value};

const READ: Capabilities = Capabilities {
    read: true,
    inject: false,
};
const WRITE: Capabilities = Capabilities {
    read: false,
    inject: true,
};
fn sample(version: &str) -> Scripted {
    let mut rpc = Scripted::default();
    rpc.responses
        .push_back(json!({"id":0,"result":{"userAgent":format!("macaron/{version} (test)")}}));
    rpc
}
fn id(name: &str) -> NativeThreadId {
    NativeThreadId(name.into())
}
fn methods(sent: &[Value]) -> Vec<&str> {
    sent.iter().map(|v| v["method"].as_str().unwrap()).collect()
}
#[test]
fn reverse_reads_are_correlated_and_inspection_never_writes() {
    for _ in 0..2 {
        let mut rpc = sample("0.180.0-alpha.5.1");
        let sent = rpc.sent.clone();
        rpc.responses.extend([
            json!({"method":"thread/status/changed"}),
            json!({"id":2,"result":{"thread":{"id":"b"}}}),
            json!({"id":1,"result":{"thread":{"id":"a"}}}),
        ]);
        let mut client = Client::connect(rpc, READ).unwrap();
        let results = client.read_many(&[id("a"), id("b")]);
        assert_eq!(results.len(), 2);
        for (reply, name) in results.into_iter().zip(["a", "b"]) {
            assert_eq!(reply.unwrap()["thread"]["id"], name);
        }
        assert!(matches!(
            client.inject(&id("protected"), &json!([{}])),
            Err(Failure::Rejected(_))
        ));
        client.close();
        client.close();
        assert!(client.read(&id("a")).is_err());
        let frames = sent.borrow();
        assert_eq!(
            methods(&frames),
            ["initialize", "initialized", "thread/read", "thread/read"]
        );
        assert_eq!(
            frames[0]["params"]["capabilities"]["experimentalApi"],
            false
        );
        for (i, name) in ["a", "b"].iter().enumerate() {
            assert_eq!(frames[i + 2]["id"], i + 1);
            assert_eq!(frames[i + 2]["params"]["threadId"], *name);
        }
    }
}
#[test]
fn incompatible_or_unavailable_stops_before_business() {
    for version in ["0.161.0", "0.179.0-alpha.1", "invalid"] {
        let rpc = sample(version);
        let sent = rpc.sent.clone();
        assert!(matches!(
            Client::connect(rpc, READ),
            Err(Failure::Rejected(_))
        ));
        assert_eq!(methods(&sent.borrow()), ["initialize"]);
    }
    assert!(matches!(
        Client::connect(Scripted::default(), READ),
        Err(Failure::Rejected(_))
    ));
    let rpc = sample("0.179.0");
    let sent = rpc.sent.clone();
    let client = Client::connect(rpc, Capabilities::default()).unwrap();
    assert!(matches!(
        client.read(&id("protected")),
        Err(Failure::Rejected(_))
    ));
    assert_eq!(methods(&sent.borrow()), ["initialize", "initialized"]);
}
#[test]
fn disconnect_freezes_write_without_replay() {
    let rpc = sample("0.179.0");
    let sent = rpc.sent.clone();
    let mut client = Client::connect(rpc, WRITE).unwrap();
    let mut attempt = WriteAttempt::default();
    for _ in 0..2 {
        assert!(matches!(
            attempt.run(|| client.inject(&id("new"), &json!([{"type":"message"}]))),
            Err(Failure::Unknown(_))
        ));
    }
    assert_eq!(client.capabilities(), Capabilities::default());
    assert_eq!(
        methods(&sent.borrow()),
        ["initialize", "initialized", "thread/inject_items"]
    );
}
#[test]
fn errors_are_sanitized_and_missing_method_is_disabled() {
    let mut rpc = sample("0.179.0");
    let sent = rpc.sent.clone();
    for (id, code) in [(1, -32603), (2, -32601)] {
        rpc.responses
            .push_back(json!({"id":id,"error":{"code":code,"message":"synthetic-secret"}}));
    }
    let client = Client::connect(rpc, READ).unwrap();
    let err = client.read(&id("a")).unwrap_err();
    assert!(matches!(err, Failure::Failed(_)));
    assert!(!err.error().contains("synthetic-secret"));
    for _ in 0..2 {
        assert!(matches!(client.read(&id("a")), Err(Failure::Rejected(_))));
    }
    assert!(!client.capabilities().read);
    assert_eq!(sent.borrow().len(), 4);
}
#[cfg(unix)]
#[test]
fn only_owned_process_is_reaped() {
    use macaron_core::provider::{StdioServer, Transport};
    use std::{path::Path, process::Command};
    let home = std::env::temp_dir().join(format!("macaron-f04-{}", std::process::id()));
    std::fs::create_dir(&home).unwrap();
    struct Guard(std::process::Child, std::path::PathBuf);
    impl Drop for Guard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
            std::fs::remove_dir_all(&self.1).unwrap();
        }
    }
    let mut outside = Guard(
        Command::new("/bin/sleep")
            .arg("30")
            .env_clear()
            .spawn()
            .unwrap(),
        home,
    );
    for _ in 0..2 {
        let mut server = StdioServer::spawn(Path::new("/usr/bin/grep"), &outside.1).unwrap();
        assert!(!server.exited().unwrap());
        server.close();
        server.close();
        assert!(server.exited().unwrap());
        assert!(server.send(json!({})).is_err());
        assert!(server.receive().is_err());
        assert!(outside.0.try_wait().unwrap().is_none());
    }
    use std::{
        os::unix::fs::PermissionsExt,
        time::{Duration, Instant},
    };
    let wrapper = outside.1.join("wrapper.sh");
    std::fs::write(
        &wrapper,
        r#"#!/bin/sh
exec 3<&0
# Keep the pipe open until the fixture is removed, with a fallback if the test aborts.
(
    n=0
    while [ -f "$HOME/wrapper.sh" ] && [ "$n" -lt 60 ]; do
        /bin/sleep 0.05
        n=$((n+1))
    done
) <&3 &
echo "$!"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o700)).unwrap();
    for explicit in [true, false] {
        let mut server = StdioServer::spawn(&wrapper, &outside.1).unwrap();
        let pid = server.receive().unwrap().as_u64().unwrap();
        let start = Instant::now();
        while !server.exited().unwrap() {
            assert!(start.elapsed() < Duration::from_secs(1));
            std::thread::yield_now();
        }
        server.send(json!("x".repeat(4 * 1024 * 1024))).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let (done, wait) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            if explicit {
                server.close();
            }
            drop(server);
            done.send(()).unwrap();
        });
        wait.recv_timeout(Duration::from_secs(1)).unwrap();
        worker.join().unwrap();
        assert!(Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .status()
            .unwrap()
            .success());
        assert!(outside.0.try_wait().unwrap().is_none());
    }
}

#[test]
fn mismatched_target_is_never_returned() {
    let mut rpc = sample("0.179.0");
    rpc.responses
        .push_back(json!({"id":1,"result":{"thread":{"id":"other"}}}));
    let client = Client::connect(rpc, READ).unwrap();
    assert!(matches!(client.read(&id("a")), Err(Failure::Failed(_))));
}

#[test]
fn ambiguous_write_error_freezes_connection() {
    let mut rpc = sample("0.179.0");
    let sent = rpc.sent.clone();
    rpc.responses
        .push_back(json!({"id":1,"error":{"code":-32603,"message":"synthetic-secret"}}));
    let mut client = Client::connect(rpc, WRITE).unwrap();
    let items = json!([{"type":"message"}]);
    assert!(matches!(
        client.inject(&id("new"), &items),
        Err(Failure::Unknown(_))
    ));
    assert!(matches!(
        client.inject(&id("new"), &items),
        Err(Failure::Rejected(_))
    ));
    assert_eq!(sent.borrow().len(), 3);
}

#[cfg(windows)]
#[test]
fn only_owned_process_is_reaped() {
    use macaron_core::provider::{StdioServer, Transport};
    use std::{
        fs,
        process::Command,
        time::{Duration, Instant},
    };
    let home = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&home).unwrap();
    let src = home.join("fixture.rs");
    let program = home.join("fixture.exe");
    fs::write(
        &src,
        r#"
fn main(){
    if std::env::args().nth(1).as_deref()==Some("app-server"){
        let mut c=std::process::Command::new(std::env::current_exe().unwrap()).spawn().unwrap();
        println!("{}",c.id());
        c.wait().unwrap();
    }else{
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}"#,
    )
    .unwrap();
    assert!(Command::new("rustc")
        .arg(src)
        .arg("-o")
        .arg(&program)
        .status()
        .unwrap()
        .success());
    let mut outside = Command::new(&program).spawn().unwrap();
    let mut server = StdioServer::spawn(&program, &home).unwrap();
    let descendant = server.receive().unwrap().as_u64().unwrap() as u32;
    server.send(json!("x".repeat(4 * 1024 * 1024))).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    server.close();
    server.close();
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(server.exited().unwrap());
    assert!(server.send(json!({})).is_err());
    assert!(server.receive().is_err());
    assert!(outside.try_wait().unwrap().is_none());
    use windows_sys::Win32::{
        Foundation::{CloseHandle, WAIT_TIMEOUT},
        System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
    };
    // SAFETY: the isolated fixture reports its own child's PID. Query only.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, descendant);
        assert!(!handle.is_null());
        assert_eq!(WaitForSingleObject(handle, 0), WAIT_TIMEOUT);
        WaitForSingleObject(handle, 5000);
        CloseHandle(handle);
    }
    outside.wait().unwrap();
    fs::remove_dir_all(home).unwrap();
}
