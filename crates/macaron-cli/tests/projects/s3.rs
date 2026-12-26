// macOS/Linux/Windows: same official host, independent private homes and
// credential store. The child substitutes only the system credential adapter.
use super::*;
use macaron_core::credential::{Result, Target, Vault};
use std::{io::Write, process::Stdio, rc::Rc};
#[path = "../../../tests/s3_proxy.rs"]
mod proxy;
#[path = "../../../tests/s3_service.rs"]
mod service;
struct Sample(String, String);
impl Vault for Sample {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        assert_eq!(self.0, t.id());
        Ok((!self.1.is_empty()).then(|| self.1.clone().into_bytes()))
    }
    fn write(&self, _: &Target, _: &[u8]) -> Result<()> {
        panic!()
    }
    fn remove(&self, _: &Target) -> Result<()> {
        panic!()
    }
}
#[test]
#[ignore = "private child of s3_restore"]
fn driver() {
    let (args, id, value, status): (Vec<String>, String, String, u8) =
        serde_json::from_reader(std::io::stdin()).unwrap();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let status_seen = macaron_core::vault::with_store(Rc::new(Sample(id, value)), || {
        crate::cli::dispatch(&args, |_, _| panic!())
    });
    assert_eq!(status_seen, std::process::ExitCode::from(status));
}
struct Session<'a>(&'a Machine, &'a service::Service, &'a str);
impl Session<'_> {
    #[track_caller]
    fn request(&self, args: &[&str], secret: &str, status: u8) -> Value {
        let m = self.0;
        let svc = self.1;
        let target = Target::new("s3", &[&svc.bucket, "us-east-1", self.2, "dev/a"]).unwrap();
        let mut child = Command::new(env::current_exe().unwrap())
            .env_clear()
            .env("PATH", m.program.parent().unwrap())
            .env("HOME", &m.home)
            .env("CODEX_HOME", &m.host)
            .current_dir(&m.home)
            .args([
                "--ignored",
                "--exact",
                "offline::restore::s3::driver",
                "--nocapture",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(
                json!([([args, &["--json"]].concat()), target.id(), secret, status])
                    .to_string()
                    .as_bytes(),
            )
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert!(!stdout.contains(&svc.secret));
        let data: Value = stdout
            .lines()
            .find_map(|v| serde_json::from_str(v).ok())
            .unwrap_or_default();
        assert!(
            out.status.success() && !data.is_null(),
            "{} {:?} {}",
            args[0],
            data["error"],
            String::from_utf8_lossy(&out.stderr)
        );
        data
    }
    fn run(&self, args: &[&str], status: u8) -> Value {
        self.request(args, &self.1.secret, status)
    }
    fn confirm(&self, args: &[&str], choice: &str) -> Value {
        let q = self.run(args, 1);
        self.run(&[args, &["--confirm", &answer(&q, 0, choice)]].concat(), 0)
    }
    fn attach(&self, project: &Value) -> String {
        let service = self.1;
        let setup = [
            "setup",
            "--storage",
            "s3",
            "--bucket",
            &service.bucket,
            "--region",
            "us-east-1",
            "--endpoint",
            self.2,
            "--prefix",
            "dev/a",
            "--encrypted",
            "false",
            "--non-interactive",
        ];
        assert_eq!(
            self.request(&setup, "", 1)["error"],
            macaron_core::credential::MISSING
        );
        assert!(text(&self.request(&setup, "denied:invalid", 1)["error"]).contains("拒绝"));
        let saved = self.confirm(&setup[..setup.len() - 1], "save");
        assert_eq!(saved["data"]["storage"], "s3");
        assert_eq!(self.run(&["setup"], 0)["data"], saved["data"]);
        let row = self.confirm(
            &[
                "project",
                "bind",
                text(project),
                self.0.root.to_str().unwrap(),
            ],
            "bind",
        );
        text(&row["data"]["syncId"]).into()
    }
}
#[test]
#[ignore = "set LA03_CODEX and MACARON_RUSTFS"]
fn s3_restore() {
    let svc = service::Service::start();
    let neighbor = "/dev/ab/sentinel";
    assert_eq!(svc.request("PUT", neighbor).0, 200);
    let before = svc.request("GET", neighbor);
    assert_eq!(before.0, 200);
    let head = || svc.request("GET", "/dev/a/.macaron-s3-v1/HEAD");
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, _) = Machine::new(&tmp.0.join("source"));

    // Drop the second successful publication reply, and count all HEAD
    // writes, including replays, independently from the returned summaries.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let origin = format!("http://{addr}");
    let upstream = svc.url.trim_start_matches("http://").to_owned();
    let (stop, done) = std::sync::mpsc::channel();
    let relay = std::thread::spawn(move || {
        let mut writes = 0;
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            if done.try_recv().is_ok() {
                break;
            }
            let Some((line, headers, body)) = proxy::read(&stream) else {
                continue;
            };
            let response = proxy::forward(&upstream, &headers, &body);
            if line.starts_with("PUT ") && line.contains("/HEAD ") {
                assert!(response.starts_with(b"HTTP/1.1 200"));
                writes += 1;
                if writes == 3 {
                    continue;
                }
            }
            stream.write_all(&response).unwrap();
        }
        writes
    });
    let source = Session(&a, &svc, &origin);
    let sync = source.attach(&project);
    let dataset = source.run(&["setup"], 0)["data"].clone();
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    let backup = ["backup", "--project", &sync];
    let mut first = String::new();
    let mut snapshots = vec![];
    for (i, msg) in ["FIRST_RST", "SECOND_RST"].into_iter().enumerate() {
        turn(&mut s, 3 + i as u64, &id, msg);
        let pending = source.run(&backup, 1);
        let token = answer(&pending, 0, "mask");
        let journal = a.home.join(".macaron").join(format!(
            "publication.journal-{}",
            text(&dataset["repository"])
        ));

        if i == 0 {
            first = token.clone()
        }
        let confirmed = [&backup[..], &["--confirm", &token]].concat();

        let denied = |args: &[&str]| {
            let original = head();
            let result = source.run(
                &[
                    args,
                    &["--allow-image", a.root.join("probe.txt").to_str().unwrap()],
                ]
                .concat(),
                1,
            );
            assert_eq!(result["data"]["published"], false);
            assert_eq!(result["data"]["storage"], "s3");
            assert_eq!(head(), original);
        };
        let original = ["backup", "--project", &sync, "--redaction", "original"];
        denied(&original);
        let publish = || source.run(&confirmed, 0);
        let r = if i == 1 {
            competition(&svc, &tmp.0, publish)
        } else {
            publish()
        };
        let tip = head();
        assert_eq!(tip.0, 200);
        let read = |id: &[u8]| {
            let object = svc.request(
                "GET",
                &format!(
                    "/dev/a/.macaron-s3-v1/objects/{}",
                    std::str::from_utf8(id).unwrap()
                ),
            );
            assert_eq!(object.0, 200);
            object.1
        };
        let index: Value = serde_json::from_slice(&read(&tip.1)).unwrap();
        let proofs = markers(&svc, &tip.1);
        assert_eq!(proofs.len(), i + 1);
        assert!(proofs.iter().any(|p| p["generation"] == i + 1
            && p["version"]["snapshot"] == r["data"]["snapshotId"]
            && p["version"]["device"] == dataset["device"]
            && p["version"]["manifest"] == r["data"]["manifest"]));
        let prefix = format!("{}/ref-", text(&dataset["device"]));
        let reference = index["files"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(k, _)| k.starts_with(&prefix))
            .unwrap()
            .1;
        let observed = read(text(reference).as_bytes());
        let remote: Value = serde_json::from_slice(&observed).unwrap();
        assert_eq!(remote["version"], i + 1);
        if i == 1 {
            // Simulate a process loss after the ref is updated, before the
            // final journal frame is durable. A new process must find this batch.
            let bytes = fs::read(&journal).unwrap();
            assert_eq!(bytes[bytes.len() - 129], 4);
            fs::write(&journal, &bytes[..bytes.len() - 129]).unwrap();
        }
        denied(&[&original[..], &["--confirm", &token]].concat());
        let again = source.run(&confirmed, 0);
        assert_eq!(again["data"]["snapshotId"], r["data"]["snapshotId"]);
        assert_eq!(again["data"]["changed"], false);
        for report in [&r, &again] {
            assert_eq!(report["data"]["storage"], "s3");
            assert!(report["data"]["offlineRead"].is_null());
        }

        if i == 1 {
            let frames = fs::read(&journal).unwrap();
            let reply = source.run(&[&backup[..], &["--confirm", &first]].concat(), 0);
            assert_eq!(reply["data"]["snapshotId"], snapshots[0]);
            assert_eq!(reply["data"]["changed"], false);
            assert!(frames == fs::read(&journal).unwrap());
            assert_eq!(read(text(reference).as_bytes()), observed);
        }
        assert_eq!(head(), tip);
        snapshots.push(text(&r["data"]["snapshotId"]).to_owned());
    }

    stop.send(()).unwrap();
    drop(std::net::TcpStream::connect(addr).unwrap());
    assert_eq!(relay.join().unwrap(), 3);
    assert_ne!(snapshots[0], snapshots[1]);
    drop(s);
    fs::rename(tmp.0.join("source"), tmp.0.join("disconnected")).unwrap();

    let tip = head();
    for (i, snap) in snapshots.iter().enumerate() {
        let (b, other, dest, _) = Machine::new(&tmp.0.join(format!("target-{i}")));
        drop(other);
        let session = Session(&b, &svc, &svc.url);
        session.attach(&dest);
        let joined = session.run(&["setup"], 0)["data"].clone();
        assert_eq!(joined["repository"], dataset["repository"]);
        assert_ne!(joined["device"], dataset["device"]);
        let (tx, rx) = std::sync::mpsc::channel();
        let service = observed_fixture(false, Some(tx));
        fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {service:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(&id),
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        session.run(&args[..5], 1);
        let q = session.run(&args, 1);
        assert_eq!(q["data"]["messages"], (i + 1) * 2);
        let done = session.confirm(&args, "restore");
        let target = &done["data"]["targetThreadId"];
        assert!(target.is_string() && target != &id);
        let mut host = b.start();
        let nested = b.root.join("nested");
        let r = rpc(
            &mut host,
            10,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        assert_eq!(r["thread"]["projectId"], dest);
        assert_eq!(r["thread"]["turns"], json!([]));
        rpc(
            &mut host,
            11,
            "thread/resume",
            json!({"threadId":target,"projectId":dest,"cwd":nested,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":service,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        turn(&mut host, 12, target, "NEW_RST");
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let texts: Vec<_> = request["input"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["content"][0]["text"].as_str())
            .filter(|t| matches!(*t, "FIRST_RST" | "SECOND_RST" | "NEW_RST" | "LA05_CANARY"))
            .collect();
        let mut expected = vec!["FIRST_RST", "LA05_CANARY"];
        if i == 1 {
            expected.extend(["SECOND_RST", "LA05_CANARY"])
        }
        expected.push("NEW_RST");
        assert_eq!(texts, expected);

        assert_eq!(head(), tip);
        assert_eq!(svc.request("GET", neighbor), before);
    }
}

// Read the physical index and completion records independently of Core.
fn markers(svc: &service::Service, head: &[u8]) -> Vec<Value> {
    let read = |id: &str| {
        let (code, body) = svc.request("GET", &format!("/dev/a/.macaron-s3-v1/objects/{id}"));
        assert_eq!(code, 200);
        serde_json::from_slice::<Value>(&body).unwrap_or_default()
    };
    let index = read(std::str::from_utf8(head).unwrap());
    index["files"]
        .as_object()
        .unwrap()
        .values()
        .map(|id| read(text(id)))
        .filter(|v| v["version"]["snapshot"].is_string() && v["generation"].is_number())
        .collect()
}

fn competition(svc: &service::Service, tmp: &Path, publish: impl FnOnce() -> Value) -> Value {
    use std::{
        net::{TcpListener, TcpStream},
        sync::mpsc,
        thread,
        time::Duration,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let endpoint = format!("http://{addr}");
    let upstream = svc.url.trim_start_matches("http://").to_owned();
    let (ready, wait) = mpsc::channel();
    let (release, hold) = mpsc::channel();
    let (stop, done) = mpsc::channel();
    let relay = thread::spawn(move || {
        let mut uploads = 0;
        let mut conflicts = 0;
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            if done.try_recv().is_ok() {
                break;
            }
            let Some((line, headers, body)) = proxy::read(&stream) else {
                continue;
            };
            if line.starts_with("PUT ") && line.contains("/objects/") {
                uploads += 1;
                if uploads == 2 {
                    continue;
                }
            }
            let cas = line.starts_with("PUT ") && line.contains("/HEAD ");
            if cas {
                ready.send(body.clone()).unwrap();
                hold.recv_timeout(Duration::from_secs(25)).unwrap();
            }
            let response = proxy::forward(&upstream, &headers, &body);
            if cas {
                assert!(response.starts_with(b"HTTP/1.1 412"));
                conflicts += 1;
            }
            stream.write_all(&response).unwrap();
        }
        conflicts
    });
    let (m, mut host, project, _) = Machine::new(&tmp.join("competitor"));
    let client = Session(&m, svc, &endpoint);
    let sync = client.attach(&project);
    let dataset = client.run(&["setup"], 0)["data"].clone();
    let fixture = responder();
    let id=rpc(&mut host,2,"thread/start",json!({"cwd":m.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":fixture,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut host, 3, &id, "COMPETING_RST");
    let backup = ["backup", "--project", &sync];
    let attempt = || {
        let token = answer(&client.run(&backup, 1), 0, "mask");
        client.run(&[&backup[..], &["--confirm", &token]].concat(), 1)
    };
    let candidate = |point: u8| {
        let frames = fs::read(m.home.join(".macaron").join(format!(
            "publication.journal-{}",
            text(&dataset["repository"])
        )))
        .unwrap();
        let last = &frames[frames.len() - 129..];
        assert_eq!(last[0], point);
        uuid::Builder::from_random_bytes(last[33..49].try_into().unwrap())
            .into_uuid()
            .to_string()
    };
    let head = || svc.request("GET", "/dev/a/.macaron-s3-v1/HEAD");
    let original = head();
    assert!(text(&attempt()["error"]).contains("未发布"));
    let interrupted = candidate(2);
    assert_eq!(head(), original);
    let (target, other, dest, _) = Machine::new(&tmp.join("observer"));
    drop(other);
    let observer = Session(&target, svc, &svc.url);
    observer.attach(&dest);
    let refused = |snap: &str| {
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(&id),
            "--map",
            &sync,
            m.root.to_str().unwrap(),
            target.root.to_str().unwrap(),
        ];
        let report = observer.run(&args, 1);
        assert!(report["confirmations"].is_null() && report["data"]["targetThreadId"].is_null());
        let mut host = target.start();
        for archived in [false, true] {
            let page = rpc(
                &mut host,
                1 + u64::from(archived),
                "thread/list",
                json!({"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
            );
            assert!(page["nextCursor"].is_null() && page["data"] == json!([]));
        }
    };
    refused(&interrupted);
    let (winner, loser) = thread::scope(|scope| {
        let losing = scope.spawn(attempt);
        let index = wait.recv_timeout(Duration::from_secs(25)).unwrap();
        let loser = candidate(5);
        assert_ne!(loser, interrupted);
        let staged = markers(svc, &index);
        assert!(staged.iter().any(|p| p["version"]["snapshot"] == loser
            && p["version"]["device"] == dataset["device"]
            && p["generation"] == 1));
        assert_eq!(head(), original);
        refused(&loser);
        let winner = publish();
        let tip = head();
        assert_ne!(tip, original);
        release.send(()).unwrap();
        assert!(text(&losing.join().unwrap()["error"]).contains("拒绝发布"));
        assert_eq!(candidate(3), loser);
        assert_eq!(head(), tip);
        (winner, loser)
    });
    stop.send(()).unwrap();
    drop(TcpStream::connect(addr).unwrap());
    assert_eq!(relay.join().unwrap(), 1);
    let published = markers(svc, &head().1);
    assert!(published
        .iter()
        .all(|p| p["version"]["snapshot"] != loser && p["version"]["snapshot"] != interrupted));
    refused(&loser);
    refused(&interrupted);
    winner
}
