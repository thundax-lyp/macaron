use macaron_app_server::{
    credential::{CredentialPage, Outcome},
    web::Web,
};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    sync::{Arc, Barrier, Mutex},
    thread,
    time::Duration,
};

const TTL: Duration = Duration::from_secs(5);
const LOCAL: Ipv4Addr = Ipv4Addr::LOCALHOST;
const SAMPLE: &str = "synthetic-input";

struct Fixture {
    page: CredentialPage,
    addr: SocketAddr,
    grant: String,
    calls: Arc<Mutex<(&'static str, usize)>>,
}

fn start(ttl: Duration, accept: bool) -> Fixture {
    let mut grant = String::new();
    let calls = Arc::new(Mutex::new(("original", 0)));
    let count = calls.clone();
    let handoff = |g: &str| {
        grant = g.into();
        true
    };
    let deliver = move |target: &str, body: &[u8]| {
        count.lock().unwrap().1 += 1;
        assert!(target == "repo-A" && body == SAMPLE.as_bytes());
        accept
    };
    let page = CredentialPage::start(true, LOCAL.into(), "repo-A", ttl, handoff, deliver).unwrap();
    let url = page.url();
    let addr: SocketAddr = url[7..url.len() - 1].parse().unwrap();
    assert_eq!(addr.ip(), LOCAL);
    assert_ne!(addr.port(), 0);
    assert!(url == format!("http://{addr}/") && grant.len() == 64);
    Fixture {
        page,
        addr,
        grant,
        calls,
    }
}

fn send(addr: SocketAddr, request: &str) -> String {
    let Ok(mut socket) = TcpStream::connect(addr) else {
        return String::new();
    };
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut response = String::new();
    if socket.write_all(request.as_bytes()).is_ok() {
        let _ = socket.read_to_string(&mut response);
    }
    assert!(!response.contains(SAMPLE));
    response
}

fn post(addr: SocketAddr, path: &str, auth: &str) -> String {
    let body = if path == "credential" { SAMPLE } else { "" };
    let extra = if path == "authorize" {
        format!("X-Session: {}\r\n", key())
    } else {
        String::new()
    };
    format!("POST /{path} HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://{addr}\r\nAuthorization: Bearer {auth}\r\nX-Target: repo-A\r\n{extra}Content-Length: {}\r\n\r\n{body}",body.len())
}
fn key() -> String {
    "a".repeat(64)
}
fn ok(response: &str) -> bool {
    response.starts_with("HTTP/1.1 200 ")
}
fn denied(addr: SocketAddr, request: &str) {
    assert!(send(addr, request).starts_with("HTTP/1.1 403 "));
}
fn race(addr: SocketAddr, request: &str) {
    let barrier = Barrier::new(2);
    thread::scope(|s| {
        let run = || {
            barrier.wait();
            ok(&send(addr, request))
        };
        let first = s.spawn(run);
        assert_ne!(run(), first.join().unwrap());
    });
}
impl Fixture {
    fn authorize(&self) -> String {
        post(self.addr, "authorize", &self.grant)
    }
    fn submit(&self) -> String {
        post(self.addr, "credential", &key())
    }
    fn finish(self, outcome: Outcome, n: usize) {
        assert_eq!(self.page.wait(), outcome);
        closed(self.addr, &self.calls, n);
    }
}
fn closed(addr: SocketAddr, calls: &Mutex<(&'static str, usize)>, n: usize) {
    assert!(TcpStream::connect(addr).is_err());
    assert_eq!(*calls.lock().unwrap(), ("original", n));
}

#[test]
fn unsafe_launch_stops_before_delivery() {
    for (interactive, ip, target) in [
        (false, LOCAL, "A"),
        (true, Ipv4Addr::UNSPECIFIED, "A"),
        (true, LOCAL, "https://user@host"),
    ] {
        let ip = ip.into();
        let result =
            CredentialPage::start(interactive, ip, target, TTL, |_| panic!(), |_, _| panic!());
        assert!(result.is_err());
    }
    assert!(
        CredentialPage::start(true, LOCAL.into(), "A", TTL, |_| false, |_, _| panic!()).is_err()
    );
}

#[test]
fn manual_url_is_public_but_cannot_authorize() {
    let f = start(TTL, true);
    let other = start(TTL, true);
    assert!(f.grant != other.grant);
    let a = f.addr;
    for path in ["/", "/credential.js"] {
        let response = send(a, &format!("GET {path} HTTP/1.1\r\nHost: {a}\r\n\r\n"));
        assert!(ok(&response) && response.contains("Cache-Control: no-store"));
        for forbidden in [
            &f.grant[..],
            "localStorage",
            "sessionStorage",
            "indexedDB",
            "document.cookie",
            "console.",
            "location.hash",
        ] {
            assert!(!response.contains(forbidden));
        }
    }
    let auth = f.authorize();
    for invalid in [
        auth.replace("Host: ", "Host: fake:"),
        auth.replace("http:", "https:"),
        auth.replace("repo-A", "repo-B"),
        auth.replace("Host:", "Host: fake\r\nHost:"),
        auth.replace(&f.grant, &other.grant),
        auth.replace(&key(), &f.grant),
        f.submit(),
    ] {
        denied(a, &invalid);
    }
    assert_eq!(f.calls.lock().unwrap().1, 0);
    assert_eq!(other.page.cancel(), Outcome::Cancelled);
    closed(other.addr, &other.calls, 0);
}

#[test]
fn one_exchange_one_delivery_no_business_routes() {
    let f = start(TTL, true);
    let a = f.addr;
    let _slow = TcpStream::connect(a).unwrap();
    race(a, &f.authorize());
    denied(a, &f.authorize());
    denied(a, &post(a, "credential", &f.grant));
    denied(a, &f.submit().replace("repo-A", "repo-B"));
    for path in ["history", "sync", "preview", "save"] {
        denied(a, &post(a, path, &key()));
    }
    assert_eq!(f.calls.lock().unwrap().1, 0);
    race(a, &f.submit());
    f.finish(Outcome::CredentialsReady, 1);
}

#[test]
fn failure_consumes_the_session() {
    let f = start(TTL, false);
    let response = send(f.addr, &f.authorize());
    assert!(ok(&response) && !response.contains(&f.grant) && !response.contains(&key()));
    denied(f.addr, &f.submit());
    f.finish(Outcome::Failed, 1);
}

#[test]
fn termination_revokes_only_this_listener() {
    let web = Web::start((LOCAL, 0).into(), vec![], |_| panic!()).unwrap();
    for mode in 0..4 {
        let short = Duration::from_millis(500);
        let f = start(if mode == 0 { short } else { TTL }, true);
        let a = f.addr;
        assert!(ok(&send(a, &f.authorize())));
        let mut partial = TcpStream::connect(a).unwrap();
        let request = f.submit();
        partial
            .write_all(&request.as_bytes()[..request.len() - 1])
            .unwrap();
        match mode {
            0 => f.finish(Outcome::Expired, 0),
            1 => {
                assert!(ok(&send(a, &post(a, "cancel", &key()))));
                f.finish(Outcome::Cancelled, 0);
            }
            2 => {
                assert_eq!(f.page.cancel(), Outcome::Cancelled);
                closed(a, &f.calls, 0);
            }
            _ => {
                drop(f.page);
                closed(a, &f.calls, 0);
            }
        }
        let _ = partial.write_all(b"t");
        let w = web.address();
        let get = format!("GET / HTTP/1.1\r\nHost: {w}\r\n\r\n");
        assert!(ok(&send(w, &get)));
    }
}
