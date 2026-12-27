// Same assertions on macOS, Linux and Windows. Only temporary, isolated stores.
// Read physical files outside the product's Git and S3 adapters.
use super::*;
use std::collections::BTreeMap;
type Files = BTreeMap<String, Vec<u8>>;
fn digest(raw: &[u8]) -> String {
    ObjectRef::seal(raw)
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat()
}
fn pipe(mut command: Command, input: &[u8]) -> Vec<u8> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    if !out.status.success() {
        let error = String::from_utf8_lossy(&out.stderr);
        let location = error
            .lines()
            .find(|s| s.contains("panicked at"))
            .unwrap_or("child failed");
        panic!("fixture process {:?} {location}", out.status.code());
    }
    out.stdout
}
enum Remote<'a> {
    Git(&'a Path),
    S3(&'a service::Service),
}
const ROOT: &str = "/dev/a/.macaron-s3-v1";
impl Remote<'_> {
    fn head(&self) -> String {
        match self {
            Self::Git(repo) => git::git(repo, &["rev-parse", "main"]),
            Self::S3(s) => {
                let (code, body) = s.request("GET", &format!("{ROOT}/HEAD"));
                assert_eq!(code, 200);
                String::from_utf8(body).unwrap()
            }
        }
    }
    fn files(&self) -> Files {
        let tip = self.head();
        match self {
            Self::Git(repo) => git::git(repo, &["ls-tree", "-r", "--name-only", &tip])
                .lines()
                .map(|path| {
                    let bytes = Command::new("git")
                        .current_dir(macaron_core::git::command_directory(repo).unwrap())
                        .args(["cat-file", "blob", &format!("{tip}:{path}")])
                        .output()
                        .unwrap();
                    assert!(bytes.status.success());
                    (path.to_owned(), bytes.stdout)
                })
                .collect(),
            Self::S3(s) => {
                let read = |hash: &str| {
                    let (code, bytes) = s.request("GET", &format!("{ROOT}/objects/{hash}"));
                    assert_eq!(code, 200);
                    assert_eq!(digest(&bytes), hash);
                    bytes
                };
                let index: Value = serde_json::from_slice(&read(&tip)).unwrap();
                index["files"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(path, id)| (path.clone(), read(text(id))))
                    .collect()
            }
        }
    }
    // Faults are new fixture generations, not rewrites of the product branch.
    fn replace(&self, dir: &Path, path: &str, body: Option<&[u8]>) {
        let tip = self.head();
        match self {
            Self::Git(repo) => {
                let execute = |args: &[&str], input: &[u8]| {
                    let mut c = Command::new("git");
                    c.current_dir(macaron_core::git::command_directory(repo).unwrap())
                        .args(args)
                        .env(
                            "GIT_INDEX_FILE",
                            macaron_core::git::command_directory(dir)
                                .unwrap()
                                .join("index"),
                        )
                        .env("GIT_CONFIG_NOSYSTEM", "1")
                        .env(
                            "GIT_CONFIG_GLOBAL",
                            if cfg!(windows) { "NUL" } else { "/dev/null" },
                        );
                    for role in ["AUTHOR", "COMMITTER"] {
                        c.env(format!("GIT_{role}_NAME"), "fixture")
                            .env(format!("GIT_{role}_EMAIL"), "fixture@example.invalid");
                    }
                    String::from_utf8(pipe(c, input)).unwrap().trim().to_owned()
                };
                execute(&["read-tree", &tip], &[]);
                if let Some(bytes) = body {
                    let blob = execute(&["hash-object", "-w", "--stdin"], bytes);
                    execute(
                        &[
                            "update-index",
                            "--add",
                            "--cacheinfo",
                            "100644",
                            &blob,
                            path,
                        ],
                        &[],
                    );
                } else {
                    execute(
                        &["update-index", "--index-info"],
                        format!("0 {}\t{path}\n", "0".repeat(40)).as_bytes(),
                    );
                }
                let tree = execute(&["write-tree"], &[]);
                let next = execute(&["commit-tree", &tree, "-p", &tip, "-m", "fixture"], &[]);
                execute(&["update-ref", "refs/heads/main", &next, &tip], &[]);
                assert_eq!(self.head(), next);
            }
            Self::S3(s) => {
                let put = |name: &str, raw: &[u8]| {
                    let file = dir.join("upload");
                    fs::write(&file, raw).unwrap();
                    let mut c = Command::new("curl");
                    c.args([
                        "-q",
                        "--noproxy",
                        "*",
                        "-fsS",
                        "-K",
                        "-",
                        "--aws-sigv4",
                        "aws:amz:us-east-1:s3",
                        "-X",
                        "PUT",
                        "--data-binary",
                        &format!("@{}", file.display()),
                        &format!("{}/{}{ROOT}/{name}", s.url, s.bucket),
                    ]);
                    pipe(c, format!("user = \"{}\"\n", s.secret).as_bytes());
                    fs::remove_file(file).unwrap();
                };
                let mut files: BTreeMap<_, _> = self
                    .files()
                    .into_iter()
                    .map(|(k, v)| (k, digest(&v)))
                    .collect();
                if let Some(raw) = body {
                    let id = digest(raw);
                    put(&format!("objects/{id}"), raw);
                    files.insert(path.to_owned(), id);
                } else {
                    files.remove(path).unwrap();
                }
                // Wire order follows the canonical S3 index, not JSON map order.
                let index = format!(
                    r#"{{"generation":"{}","files":{}}}"#,
                    Uuid::new_v4(),
                    serde_json::to_string(&files).unwrap()
                );
                let id = digest(index.as_bytes());
                put(&format!("objects/{id}"), index.as_bytes());
                put("HEAD", id.as_bytes());
                assert_eq!(self.head(), id);
            }
        }
    }
}
#[test]
#[ignore = "LA03_CODEX and MACARON_REL02_READER"]
fn git_remote_proofs() {
    let (repo, url) = git::bare();
    verify(
        Remote::Git(&repo.0),
        &["setup", "--storage", "git", "--repository", &url],
        |m, args, kind, code| m.vault(args, kind, code),
        || {
            git::git(&repo.0, &["rev-list", "--count", "main"])
                .parse()
                .unwrap()
        },
    );
}
#[test]
#[ignore = "LA03_CODEX, MACARON_RUSTFS and MACARON_REL02_READER"]
fn s3_remote_proofs() {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    let svc = service::Service::start();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let origin = format!("http://{addr}");
    let upstream = svc.url.trim_start_matches("http://").to_string();
    let writes = Arc::new(AtomicUsize::new(0));
    let observed = writes.clone();
    let relay = std::thread::spawn(move || {
        for incoming in listener.incoming() {
            let mut stream = incoming.unwrap();
            let Some((line, headers, body)) = proxy::read(&stream) else {
                break;
            };
            let response = proxy::forward(&upstream, &headers, &body);
            if line.starts_with("PUT ") && line.contains("/HEAD ") {
                observed.fetch_add(1, Ordering::SeqCst);
            }
            stream.write_all(&response).unwrap();
        }
    });
    verify(
        Remote::S3(&svc),
        &[
            "setup",
            "--storage",
            "s3",
            "--bucket",
            &svc.bucket,
            "--region",
            "us-east-1",
            "--endpoint",
            &origin,
            "--prefix",
            "dev/a",
        ],
        |m, args, kind, code| Session(m, &svc, &origin).with_input(args, &svc.secret, code, kind),
        || writes.load(Ordering::SeqCst),
    );
    drop(std::net::TcpStream::connect(addr).unwrap());
    relay.join().unwrap();
}

fn verify(
    remote: Remote<'_>,
    setup: &[&str],
    run: impl Fn(&Machine, &[&str], &str, u8) -> Value,
    count: impl Fn() -> usize,
) {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut server, project, _) = Machine::new(&tmp.0.join("publisher"));
    let init = [setup, &["--encrypted", "true"]].concat();
    let confirm = |m: &Machine, args: &[&str], kind: &str, choice: &str| {
        let token = answer(&run(m, args, kind, 1), 0, choice);
        run(m, &[args, &["--confirm", &token]].concat(), kind, 0)
    };
    let bind = |m: &Machine, p: &Value| {
        confirm(
            m,
            &[
                "project",
                "bind",
                text(p),
                m.root.to_str().unwrap(),
                "--unlock",
            ],
            "recovery",
            "bind",
        )["data"]["syncId"]
            .clone()
    };
    let data = confirm(&a, &init, "create", "save")["data"].clone();
    let sync = bind(&a, &project);
    assert_eq!(count(), 1);
    let endpoint = responder();
    let thread=rpc(&mut server,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut server, 3, &thread, "PROOF_ONE");
    let backup = ["backup", "--project", text(&sync), "--unlock"];
    let first = confirm(&a, &backup, "recovery", "mask");
    assert_eq!(count(), 2);
    let first_files = remote.files();
    turn(&mut server, 4, &thread, "PROOF_TWO");
    drop(server);
    let ticket = answer(&run(&a, &backup, "recovery", 1), 0, "mask");
    let apply = [&backup[..], &["--confirm", &ticket]].concat();
    let second = run(&a, &apply, "recovery", 0);
    assert_ne!(first["data"]["snapshotId"], second["data"]["snapshotId"]);
    assert_eq!(count(), 3);
    let good = remote.files();
    let inspect = |files: &Files, fault: &str, versions: &[&Value]| {
        let mut reader = Command::new(env::var_os("MACARON_REL02_READER").unwrap());
        reader.env_clear().current_dir(&tmp.0).args([
            "--ignored",
            "--exact",
            "vault::tests::physical_reader",
            "--nocapture",
        ]);
        let input = json!([files, data["repository"], data["device"], versions, fault]);
        let output = String::from_utf8(pipe(reader, &serde_json::to_vec(&input).unwrap())).unwrap();
        let result = output
            .lines()
            .find_map(|s| s.strip_prefix("READER "))
            .unwrap();
        serde_json::from_str::<Option<(String, Vec<u8>)>>(result).unwrap()
    };
    let versions = [&first["data"], &second["data"]];
    inspect(&first_files, "valid", &versions[..1]).unwrap();
    let (marker, wrong) = inspect(&good, "valid", &versions).unwrap();
    let journal = a
        .home
        .join(".macaron")
        .join(format!("publication.journal-{}", text(&data["repository"])));
    let complete = fs::read(&journal).unwrap();
    let pending = &complete[..complete.len() - 129];
    assert_eq!(complete[pending.len()], 4);
    assert_eq!(pending[pending.len() - 129], 5);
    fs::write(&journal, pending).unwrap();
    let (c, host, third, _) = Machine::new(&tmp.0.join("reader"));
    drop(host);
    confirm(&c, &init, "recovery", "save");
    bind(&c, &third);
    let restore = [
        "restore",
        "--snapshot",
        text(&second["data"]["snapshotId"]),
        "--map",
        text(&sync),
        a.root.to_str().unwrap(),
        c.root.to_str().unwrap(),
        "--unlock",
    ];
    let preview = run(&c, &restore, "recovery", 1);
    let permit = answer(&preview, 0, "restore");
    let execute = [&restore[..], &["--confirm", &permit]].concat();
    for (fault, body) in [("missing", None), ("mismatch", Some(wrong.as_slice()))] {
        remote.replace(&tmp.0, &marker, body);
        let tip = remote.head();
        let damaged = remote.files();
        let mut expected = good.clone();
        if let Some(value) = body {
            expected.insert(marker.clone(), value.to_vec());
        } else {
            expected.remove(&marker);
        }
        assert!(damaged == expected);
        inspect(&damaged, fault, &versions);
        let attempts = count();
        for args in [&apply[..], &backup[..]] {
            let report = run(&a, args, "recovery", 1);
            assert_eq!(report["data"]["publicationStatus"], "unknown");
            assert!(report["success"] == false && report["confirmations"].is_null());
            assert!(fs::read(&journal).unwrap() == pending);
        }
        for args in [&restore[..], &execute[..]] {
            let denied = run(&c, args, "recovery", 1);
            assert!(denied["confirmations"].is_null() && denied["success"] == false);
            assert!(files_for_intent(&c.home).is_empty() && c.host_threads().is_empty());
        }
        assert_eq!(count(), attempts);
        assert_eq!(remote.head(), tip);
        assert!(remote.files() == damaged);
    }
    remote.replace(&tmp.0, &marker, Some(&good[&marker]));
    let tip = remote.head();
    let attempts = count();
    assert_eq!(
        attempts,
        if matches!(remote, Remote::Git(_)) {
            6
        } else {
            3
        }
    );
    for _ in 0..2 {
        let receipt = run(&a, &apply, "recovery", 0);
        assert_eq!(receipt["data"]["snapshotId"], second["data"]["snapshotId"]);
        assert_eq!(receipt["data"]["changed"], false);
        assert_eq!(receipt["data"]["publicationStatus"], "verified");
        assert!(fs::read(&journal).unwrap() == complete);
        assert_eq!(count(), attempts);
        assert_eq!(remote.head(), tip);
    }
    let recovered = remote.files();
    assert!(recovered == good);
    inspect(&recovered, "valid", &versions).unwrap();
    let plan = run(&c, &restore, "recovery", 1);
    assert_eq!(plan["results"][0]["decision"], "prepare");
    assert_eq!(plan["data"]["snapshotId"], second["data"]["snapshotId"]);
    assert!(c.host_threads().is_empty());
}
