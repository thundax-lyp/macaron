use macaron_app_server::parent::Parent;
use std::{io, sync::mpsc, thread};

#[test]
fn eof_closes_admission_before_waiting_for_write() {
    let parent = Parent::default();
    let write = parent.admit().unwrap();
    let watcher = parent.clone();
    let (tx, rx) = mpsc::channel();
    let service = thread::spawn(move || watcher.wait(io::empty(), || tx.send(()).unwrap()));
    rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert!(parent.admit().is_none());
    assert!(!service.is_finished());
    drop(write);
    service.join().unwrap().unwrap();
}

#[test]
fn invalid_channel_also_stops_service() {
    let parent = Parent::default();
    let error = parent.wait(&b"x"[..], || {}).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(parent.admit().is_none());
}

// The lifecycle test can launch this test binary as its owned service.
#[test]
#[ignore = "launched by lifecycle.test.ts with K10_SERVER"]
fn owned_service() {
    let home = std::path::PathBuf::from(std::env::var_os("K10_SERVICE_HOME").unwrap());
    let parent = Parent::from_env().unwrap();
    let write = parent.admit().unwrap();
    std::fs::write(home.join("ready"), std::process::id().to_string()).unwrap();
    parent
        .wait(io::stdin(), || {
            assert!(parent.admit().is_none());
            std::fs::write(home.join("completed"), "done").unwrap();
            drop(write);
        })
        .unwrap();
}
