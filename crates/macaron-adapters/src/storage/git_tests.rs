use crate::local::{checks::metadata, Local};
use macaron_core::storage::local::Archive as _;
// Same outcomes required on macOS, Linux and Windows. Each endpoint owns an
// isolated bare repository. No default Git environment or publisher identity.
use super::*;
use macaron_core::storage::{Key, ObjectStore};
fn bare() -> (Temp, Endpoint) {
    let path = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("{}.git", Uuid::new_v4()));
    mkdir(&path).unwrap();
    let cmd_path = command_directory(&path).unwrap();
    output(git().current_dir(cmd_path).args([
        "init",
        "--bare",
        "--template=",
        "--initial-branch=main",
    ]))
    .unwrap();
    let url = format!(
        "file:///{}",
        cmd_path
            .to_str()
            .unwrap()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    (Temp(path), Endpoint::new(&url, "main").unwrap())
}
fn server(dir: &Temp, args: &[&str]) -> String {
    output(
        git()
            .current_dir(command_directory(&dir.0).unwrap())
            .args(args),
    )
    .unwrap()
}
fn init(e: &Endpoint) {
    let g = GitStore::connect(e, None).unwrap();
    let (key, bytes) = metadata(Uuid::new_v4());
    let mut local = Local::open(&g.view).unwrap();
    local
        .initialize_empty(&checks::lock(&g.view).unwrap(), &key, &bytes)
        .unwrap();
    g.publish("repository").unwrap();
}
fn stage(e: &Endpoint, id: Uuid, data: &[u8]) -> GitStore {
    let g = GitStore::connect(e, None).unwrap();
    let (mut store, guard) = g.device(id).unwrap();
    let (obj, bytes) = metadata(g.dataset.unwrap());
    store.configured(guard, &obj, &bytes).unwrap();
    let key = Key::Named("sample".into());
    store.put(&key, data).unwrap();
    store.compare_exchange("head", None, &key).unwrap();
    g
}
#[test]
#[ignore = "pnpm test:extended --backend git"]
fn competing_push_and_lost_reply() {
    let (dir, e) = bare();
    init(&e);
    let a = Uuid::new_v4();
    let b = Uuid::new_v4();
    let first = stage(&e, a, b"first");
    let stale = stage(&e, b, b"unpublished");
    let candidate = stale.candidate(&b.to_string()).unwrap();
    stale.install_guard().unwrap();
    assert_eq!(first.base, stale.head().unwrap());
    first.publish(&a.to_string()).unwrap();
    let tip = server(&dir, &["rev-parse", "main"]);
    assert!(matches!(stale.push(&candidate), Err(Failure::Rejected(_))));
    assert_eq!(server(&dir, &["rev-parse", "main"]), tip);
    let tree = server(&dir, &["ls-tree", "-r", "--name-only", "main"]);
    assert!(tree.contains(&a.to_string()) && !tree.contains(&b.to_string()));
    let fresh = stage(&e, b, b"second");
    let commit = fresh.candidate(&b.to_string()).unwrap();
    fresh.install_guard().unwrap();
    // Discard the transport response after receive-pack. Only the independent
    // ref observation may resolve the unknown outcome.
    let _ = fresh
        .cmd()
        .env("MACARON_BASE", &fresh.base)
        .env("MACARON_REF", e.reference())
        .args(["push", e.url(), &format!("{commit}:{}", e.reference())])
        .output()
        .unwrap();
    assert_eq!(fresh.reconcile(&commit, false), Ok(()));
    assert_eq!(server(&dir, &["rev-parse", "main"]), commit);
    assert_eq!(server(&dir, &["rev-list", "--count", "main"]), "3");
    assert_eq!(server(&dir, &["rev-parse", "main^"]), tip);
    for (id, data) in [(a, "first"), (b, "second")] {
        let g = GitStore::connect(&e, None).unwrap();
        let (store, _guard) = g.device(id).unwrap();
        let r = store.read_ref("head").unwrap();
        assert_eq!(r.version, 1);
        assert_eq!(store.get(&r.object).unwrap(), data.as_bytes());
    }
    assert_eq!(
        fresh.reconcile(&candidate, false),
        Err(Failure::Unknown("Git 回执未知，请先核对远端。".into()))
    );
    assert_eq!(server(&dir, &["rev-list", "--count", "main"]), "3");
}
#[test]
#[ignore = "pnpm test:extended --backend git"]
fn deleted_branch_and_pointer_are_not_published() {
    let (dir, e) = bare();
    init(&e);
    let id = Uuid::new_v4();
    let pointer = stage(
        &e,
        id,
        b"version https://git-lfs.github.com/spec/v1\noid sha256:absent",
    );
    assert!(pointer.publish(&id.to_string()).is_err());
    assert_eq!(server(&dir, &["rev-list", "--count", "main"]), "1");
    let g = stage(&e, id, b"stale");
    let candidate = g.candidate(&id.to_string()).unwrap();
    g.install_guard().unwrap();
    server(&dir, &["update-ref", "-d", "refs/heads/main", &g.base]);
    assert!(g.push(&candidate).is_err());
    assert_eq!(server(&dir, &["for-each-ref"]), "");
}
#[test]
#[ignore = "pnpm test:extended --backend git"]
fn unknown_nonempty_or_unsafe_target_is_not_empty() {
    let (dir, e) = bare();
    let tree = server(&dir, &["mktree"]);
    let commit = server(&dir, &["commit-tree", &tree, "-m", "foreign"]);
    server(&dir, &["update-ref", "refs/heads/main", &commit]);
    assert!(GitStore::connect(&e, None).is_err());
    let other = Endpoint::new(e.url(), "other").unwrap();
    assert!(GitStore::connect(&other, None).is_err());
    assert_eq!(server(&dir, &["rev-parse", "main"]), commit);
    assert!(Endpoint::new("https://user@example.org/test", "main").is_err());
    assert!(Endpoint::new(e.url(), "../other").is_err());
    server(&dir, &["config", "core.hooksPath", "outside"]);
    assert!(GitStore::connect(&e, None).is_err());
    assert_eq!(server(&dir, &["rev-parse", "main"]), commit);
}

// All three hosts: the same synthetic bearer is accepted, then revoked by
// the loopback service. A cached checkout cannot prove a fresh authorization.
#[test]
#[ignore = "pnpm test:extended --backend git"]
fn revoked_http_read() {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };
    let (dir, e) = bare();
    init(&e);
    let tip = server(&dir, &["rev-parse", "main"]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let remote = Endpoint::new(&format!("http://{addr}/store.git"), "main").unwrap();
    let bearer = Uuid::new_v4().to_string();
    let credential = bearer.clone();
    let worker = std::thread::spawn(move || {
        for index in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(&stream)
                .lines()
                .map(|line| line.unwrap())
                .take_while(|l| !l.is_empty())
                .collect::<Vec<_>>();
            assert!(lines[0].starts_with("GET /store.git/info/refs?service=git-upload-pack "));
            assert!(lines
                .iter()
                .any(|l| l == &format!("Authorization: Bearer {credential}")));
            if index == 0 {
                let response = git()
                    .arg("http-backend")
                    .env(
                        "GIT_PROJECT_ROOT",
                        command_directory(&dir.0).unwrap().parent().unwrap(),
                    )
                    .env("GIT_HTTP_EXPORT_ALL", "1")
                    .env(
                        "PATH_INFO",
                        format!(
                            "/{}/info/refs",
                            dir.0.file_name().unwrap().to_str().unwrap()
                        ),
                    )
                    .env("QUERY_STRING", "service=git-upload-pack")
                    .env("REQUEST_METHOD", "GET")
                    .output()
                    .unwrap();
                assert!(response.status.success());
                stream.write_all(b"HTTP/1.0 200 OK\r\n").unwrap();
                stream.write_all(&response.stdout).unwrap();
            } else {
                stream
                    .write_all(b"HTTP/1.0 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
                    .unwrap();
            }
        }
        server(&dir, &["rev-parse", "main"])
    });
    // Open the advertised generation, then use the real authenticated fetch.
    // The service revokes access between advertisement and object transfer.
    assert!(GitStore::open(&remote, Some(bearer.as_bytes())).is_err());
    assert!(GitStore::open(&remote, Some(bearer.as_bytes())).is_err());
    assert_eq!(worker.join().unwrap(), tip);
}
