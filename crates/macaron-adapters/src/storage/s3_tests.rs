use super::*;
use crate::credential::Access;
use crate::credential::{Result, Vault};
use crate::local::{checks::metadata, Local};
use macaron_core::storage::local::Archive as _;
use macaron_core::storage::{Key, ObjectStore};
#[path = "../../../tests/s3_proxy.rs"]
mod proxy;
#[path = "../../../tests/s3_service.rs"]
mod service;
struct Memory(String);
impl Vault for Memory {
    fn read(&self, _: &Target) -> Result<Option<Vec<u8>>> {
        Ok(Some(self.0.clone().into_bytes()))
    }
    fn write(&self, _: &Target, _: &[u8]) -> Result<()> {
        panic!()
    }
    fn remove(&self, _: &Target) -> Result<()> {
        panic!()
    }
}
fn init(vault: &Access, e: &Endpoint) {
    let s = Store::connect(e, vault.clone()).unwrap();
    let (k, b) = metadata(Uuid::new_v4());
    Local::open(&s.view)
        .unwrap()
        .initialize_empty(&checks::lock(&s.view).unwrap(), &k, &b)
        .unwrap();
    s.publish_with("repository", || Ok(())).unwrap();
}
fn stage(vault: &Access, e: &Endpoint, id: Uuid, value: &[u8]) -> Store {
    let s = Store::connect(e, vault.clone()).unwrap();
    let (mut local, file) = s.device(id).unwrap();
    let (k, b) = metadata(s.dataset.unwrap());
    local.configured(file, &k, &b).unwrap();
    let key = Key::Named("fixture".into());
    local.put(&key, value).unwrap();
    local.compare_exchange("latest", None, &key).unwrap();
    s
}
#[test]
#[ignore = "pnpm test:extended --backend s3"]
fn namespace() {
    for prefix in [
        "../foo",
        "a//b",
        "a/",
        "/b",
        "./a",
        "a/%2f",
        "a/.macaron-s3-v1",
        "a:b",
    ] {
        assert!(Endpoint::new("test", "region", "", prefix).is_err())
    }
    for url in [
        "http://example.org",
        "http://127.0.0.1/other",
        "https://a@b",
        "https://a?q",
    ] {
        assert!(Endpoint::new("test", "region", url, "").is_err())
    }
}
#[test]
#[ignore = "set MACARON_RUSTFS to local binary"]
fn isolated_cas() {
    let service = service::Service::start();
    let e = Endpoint::new(&service.bucket, "us-east-1", &service.url, "").unwrap();
    let missing = Endpoint::new("absent-bucket", "us-east-1", &service.url, "").unwrap();
    assert_eq!(
        Store::open(&missing, service.secret.as_bytes()).err(),
        Some(ABSENT)
    );
    assert_eq!(
        Store::open(&e, b"unauthorized:incorrect").err(),
        Some(DENIED)
    );
    {
        let vault: Access = Some(std::sync::Arc::new(Memory(service.secret.clone())));
        assert_eq!(service.request("PUT", "/foreign").0, 200);
        assert_eq!(Store::connect(&e, vault.clone()).err(), Some(BAD));
        assert_eq!(service.request("GET", "/.macaron-s3-v1/HEAD").0, 404);
        assert_eq!(service.request("DELETE", "/foreign").0, 204);
        init(&vault, &e);
        let id = Uuid::new_v4();
        let old = service.request("GET", "/.macaron-s3-v1/HEAD");
        assert_eq!(old.0, 200);
        let a = stage(&vault, &e, id, b"loser");
        let b = stage(&vault, &e, id, b"winner");
        let interrupted = stage(&vault, &e, id, b"incomplete");
        assert!(interrupted
            .publish_with(&id.to_string(), || Err(Failure::Failed(
                "interrupted".into()
            )))
            .is_err());
        assert_eq!(service.request("GET", "/.macaron-s3-v1/HEAD"), old);
        assert!(Store::connect(&e, vault.clone())
            .unwrap()
            .device(id)
            .unwrap()
            .0
            .read_ref("latest")
            .is_err());
        let mut won = None;
        let outcome = a.publish_with(&id.to_string(), || {
            b.publish_with(&id.to_string(), || Ok(()))?;
            won = Some(service.request("GET", "/.macaron-s3-v1/HEAD"));
            Ok(())
        });
        assert!(matches!(outcome, Err(Failure::Rejected(_))));
        let head = service.request("GET", "/.macaron-s3-v1/HEAD");
        assert_ne!(head, old);
        assert_eq!(Some(head), won);
        let current = Store::connect(&e, vault.clone()).unwrap();
        let (view, _lock) = current.device(id).unwrap();
        assert_eq!(
            view.get(&view.read_ref("latest").unwrap().object).unwrap(),
            b"winner"
        );
    }
}

// Forward the signed HTTP bytes to RustFS. Only the selected response or
// request is dropped. Neither requests nor authorization headers are logged.
#[test]
#[ignore = "set MACARON_RUSTFS to local binary"]
fn wire_faults() {
    use std::{
        net::{TcpListener, TcpStream},
        sync::{
            atomic::{AtomicUsize, Ordering::SeqCst},
            Arc,
        },
    };
    let server = service::Service::start();
    let direct = Endpoint::new(&server.bucket, "us-east-1", &server.url, "suite/c").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let e = Endpoint::new(
        &server.bucket,
        "us-east-1",
        &format!("http://{addr}"),
        "suite/c",
    )
    .unwrap();
    let upstream = server.url.trim_start_matches("http://").to_owned();
    let mode = Arc::new(AtomicUsize::new(0));
    let state = mode.clone();
    let thread = std::thread::spawn(move || {
        let mut changes = 0;
        let mut uploads = 0;
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            if state.load(SeqCst) == 9 {
                break;
            }
            let Some((line, headers, body)) = proxy::read(&stream) else {
                continue;
            };
            if line.starts_with("PUT ") && line.contains("/probe/") && state.load(SeqCst) == 1 {
                stream.write_all(b"HTTP/1.1 501 Not Implemented\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
                continue;
            }
            if line.starts_with("PUT ") && line.contains("/objects/") && state.load(SeqCst) == 2 {
                uploads += 1;
                if uploads == 2 {
                    continue;
                }
            }

            if state.load(SeqCst) == 5 && line.contains("/probe/") {
                assert!(!line.starts_with("DELETE "));
                if line.starts_with("GET ") {
                    stream.write_all(b"HTTP/1.1 200 OK\r\nETag: \"other\"\r\nContent-Length: 7\r\nConnection: close\r\n\r\nforeign").unwrap();
                    continue;
                }
            }
            if line.starts_with("DELETE ") {
                assert!(headers.to_ascii_lowercase().contains("if-match: "))
            }
            let result = proxy::forward(&upstream, &headers, &body);
            if state.load(SeqCst) == 5 && line.starts_with("PUT ") && line.contains("/probe/") {
                assert!(result.starts_with(b"HTTP/1.1 200"));
                continue;
            }

            if line.starts_with("PUT ") && line.contains("/probe/") && state.load(SeqCst) == 4 {
                assert!(result.starts_with(b"HTTP/1.1 200"));
                state.store(0, SeqCst);
                continue;
            }
            if line.starts_with("PUT ") && line.contains("/HEAD ") {
                changes += 1;
                if state.load(SeqCst) == 3 {
                    assert!(result.starts_with(b"HTTP/1.1 200"));
                    continue;
                }
            }
            stream.write_all(&result).unwrap();
        }
        (changes, uploads)
    });
    {
        let vault: Access = Some(std::sync::Arc::new(Memory(server.secret.clone())));
        let api = Api::new(&direct, server.secret.as_bytes()).unwrap();
        let id = Uuid::new_v4();
        mode.store(1, SeqCst);
        let s = Store::connect(&e, vault.clone()).unwrap();
        let (key, bytes) = metadata(id);
        Local::open(&s.view)
            .unwrap()
            .initialize_empty(&checks::lock(&s.view).unwrap(), &key, &bytes)
            .unwrap();
        assert!(matches!(
            s.publish_with("repository", || panic!()),
            Err(Failure::Rejected(_))
        ));
        assert!(api.empty().unwrap());

        let neighbor = "/suite/c2/sentinel";
        assert_eq!(server.request("PUT", neighbor).0, 200);
        let sentinel = server.request("GET", neighbor);
        assert_eq!(sentinel.0, 200);
        mode.store(4, SeqCst);
        assert!(s.publish_with("repository", || panic!()).is_err());
        assert_eq!(mode.load(SeqCst), 0);
        assert_eq!(server.request("GET", "/suite/c/.macaron-s3-v1/HEAD").0, 404);
        assert!(
            api.empty().unwrap(),
            "residual probe after dropped PUT response"
        );
        assert_eq!(server.request("GET", neighbor), sentinel);
        init(&vault, &e);
        let initial = api.get("HEAD").unwrap().unwrap();
        assert_eq!(server.request("GET", neighbor), sentinel);
        mode.store(2, SeqCst);
        let incomplete = stage(&vault, &e, id, b"partial");
        assert!(matches!(
            incomplete.publish_with(&id.to_string(), || panic!()),
            Err(Failure::Failed(_))
        ));
        assert_eq!(api.get("HEAD").unwrap().unwrap(), initial);
        assert!(Store::connect(&direct, vault.clone())
            .unwrap()
            .device(id)
            .unwrap()
            .0
            .read_ref("latest")
            .is_err());
        mode.store(3, SeqCst);
        let ready = stage(&vault, &e, id, b"complete");
        ready.publish_with(&id.to_string(), || Ok(())).unwrap();
        assert_ne!(api.get("HEAD").unwrap().unwrap(), initial);
        let tip = api.get("HEAD").unwrap();
        mode.store(5, SeqCst);
        assert_eq!(s.api.probe(), Err(RESIDUAL));
        let list = server.request(
            "GET",
            "?list-type=2&prefix=suite%2Fc%2F.macaron-s3-v1%2Fprobe%2F",
        );
        assert_eq!(list.0, 200);
        assert!(String::from_utf8(list.1)
            .unwrap()
            .contains("<KeyCount>1</KeyCount>"));
        assert_eq!(api.get("HEAD").unwrap(), tip);
        assert_eq!(server.request("GET", neighbor), sentinel);
        let current = Store::connect(&direct, vault.clone()).unwrap();
        let (view, _guard) = current.device(id).unwrap();
        let record = view.read_ref("latest").unwrap();
        assert_eq!(record.version, 1);
        assert_eq!(view.get(&record.object).unwrap(), b"complete");
    }
    mode.store(9, SeqCst);
    drop(TcpStream::connect(addr).unwrap());
    assert_eq!(thread.join().unwrap(), (2, 2));
}
