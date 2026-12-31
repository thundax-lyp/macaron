use serde_json::json;
#[cfg(unix)]
#[test]
fn only_owned_process_is_reaped() {
    let _spawn = crate::PROCESS_CREATION.read().unwrap();
    use macaron_adapters::provider::{StdioServer, Transport};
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

#[cfg(windows)]
#[test]
fn only_owned_process_is_reaped() {
    use macaron_adapters::provider::{StdioServer, Transport};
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
