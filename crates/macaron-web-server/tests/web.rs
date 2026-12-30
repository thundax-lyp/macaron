use macaron_app_server::session::Operation;
use macaron_web_server::web::Web;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    mpsc, Arc,
};
use std::thread;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(5);

fn call(addr: SocketAddr, route: &str, host: &str, origin: &str, token: &str) -> String {
    let mut stream = TcpStream::connect_timeout(&addr, LIMIT).unwrap();
    stream.set_read_timeout(Some(LIMIT)).unwrap();
    write!(
        stream,
        "{route} HTTP/1.1\r\nHost: {host}\r\n{origin}Authorization: Bearer {token}\r\n\r\n"
    )
    .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(!reply.contains(token));
    reply
}

fn secret(web: &Web) -> &str {
    web.entry().split_once('#').unwrap().1
}

fn request(web: &Web, route: &str) -> String {
    let host = web.address().to_string();
    call(
        web.address(),
        route,
        &host,
        &format!("Origin: http://{host}\r\n"),
        secret(web),
    )
}

fn service(bind: SocketAddr, count: &Arc<AtomicUsize>) -> Web {
    let count = count.clone();
    Web::start(bind, vec![Operation::PreviewConfig], move |op| {
        assert!(op == Operation::PreviewConfig);
        count.fetch_add(1, SeqCst);
    })
    .unwrap()
}

#[test]
fn local_only() {
    for bind in ["0.0.0.0:0", "[::]:0", "192.0.2.1:0"] {
        assert!(matches!(Web::start(bind.parse().unwrap(), vec![], |_| {}),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied));
    }
}

#[test]
fn static_and_authorized_routes() {
    for bind in ["127.0.0.1:0", "[::1]:0"] {
        let count = Arc::new(AtomicUsize::new(0));
        let web = service(bind.parse().unwrap(), &count);
        let addr = web.address();
        assert_ne!(addr.port(), 0);
        let host = addr.to_string();
        assert!(web.entry().starts_with(&format!("http://{host}/#")));
        let html = call(addr, "GET /", &host, "", "unused");
        assert!(html.starts_with("HTTP/1.1 200") && html.contains("/bootstrap.js"));
        assert!(request(&web, "GET /bootstrap.js").contains("replaceState"));
        let origin = format!("Origin: http://{host}\r\n");
        let token = secret(&web);
        for (route, h, o, t) in [
            ("GET /", "fake", "", token),
            ("POST /preview", "fake", origin.as_str(), token),
            ("POST /preview", &host, "Origin: null\r\n", token),
            ("POST /preview", &host, "", token),
            ("POST /preview", &host, &origin, "invalid"),
            (
                "POST /preview",
                &host,
                &origin,
                "x-bad\r\nAuthorization: Bearer invalid",
            ),
            ("POST /save", &host, &origin, token),
            ("GET /../secret", &host, &origin, token),
            ("GET /unknown", &host, &origin, token),
            ("POST /preview?cmd=run", &host, &origin, token),
        ] {
            let response = call(addr, route, h, o, t);
            assert!(response.starts_with("HTTP/1.1 403") && response.ends_with("Denied"));
            assert!(!response.contains(token));
        }
        for extra in [
            format!("hOsT: {host}"),
            "Transfer-Encoding: chunked".into(),
            format!("aUTHORIZATION: Bearer {token}"),
        ] {
            assert!(call(
                addr,
                "POST /preview",
                &host,
                &format!("{origin}{extra}\r\n"),
                token
            )
            .starts_with("HTTP/1.1 403"));
        }
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.set_read_timeout(Some(LIMIT)).unwrap();
        write!(stream, "POST /preview HTTP/1.1\r\nHost: {host}\r\n{origin}Authorization: Bearer {token}\r\nContent-Length: 7\r\n\r\ncmd=run").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 403"));
        assert_eq!(count.load(SeqCst), 0);
        assert!(request(&web, "POST /preview").starts_with("HTTP/1.1 200"));
        assert_eq!(count.load(SeqCst), 1);
    }
}

#[test]
fn independent_lifetimes_and_rebind() {
    let count = Arc::new(AtomicUsize::new(0));
    let bind = "127.0.0.1:0".parse().unwrap();
    let mut first = service(bind, &count);
    let other = service(bind, &count);
    let addr = first.address();
    let previous = secret(&first).to_owned();
    drop(TcpStream::connect(addr).unwrap());
    assert!(request(&first, "GET /").starts_with("HTTP/1.1 200"));
    first.stop().unwrap();
    let replacement = service(addr, &count);
    first.stop().unwrap();
    assert!(first.entry().is_empty());
    for web in [&replacement, &other] {
        let host = web.address().to_string();
        assert!(call(
            web.address(),
            "POST /preview",
            &host,
            &format!("Origin: http://{host}\r\n"),
            &previous
        )
        .starts_with("HTTP/1.1 403"));
        assert!(request(web, "POST /preview").starts_with("HTTP/1.1 200"));
    }
    assert_eq!(count.load(SeqCst), 2);
}

#[test]
fn eof_drains_admitted_write() {
    let (tx, rx) = mpsc::channel();
    let (resume, paused) = mpsc::channel();
    let paused = std::sync::Mutex::new(paused);
    let count = Arc::new(AtomicUsize::new(0));
    let writes = count.clone();
    let mut web = Web::start(
        "127.0.0.1:0".parse().unwrap(),
        vec![Operation::SaveConfig],
        move |_| {
            tx.send(()).unwrap();
            paused.lock().unwrap().recv_timeout(LIMIT).unwrap();
            writes.fetch_add(1, SeqCst);
        },
    )
    .unwrap();
    let addr = web.address();
    let token = secret(&web).to_owned();
    let client = thread::spawn(move || {
        call(
            addr,
            "POST /save",
            &addr.to_string(),
            &format!("Origin: http://{addr}\r\n"),
            &token,
        )
    });
    rx.recv_timeout(LIMIT).unwrap();
    let (pipe, writer) = std::io::pipe().unwrap();
    let stop = thread::spawn(move || web.wait_for_parent(pipe).unwrap());
    drop(writer);
    let end = Instant::now() + LIMIT;
    while TcpStream::connect_timeout(&addr, LIMIT).is_ok() {
        assert!(Instant::now() < end);
        thread::sleep(Duration::from_millis(10));
    }
    assert!(!stop.is_finished());
    assert_eq!(count.load(SeqCst), 0);
    resume.send(()).unwrap();
    stop.join().unwrap();
    assert!(client.join().unwrap().starts_with("HTTP/1.1 200"));
    assert_eq!(count.load(SeqCst), 1);
}

#[test]
fn foreground_ownership() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    const CHILD: &str = "K13_FOREGROUND_CHILD";
    if let Ok(mode) = std::env::var(CHILD) {
        let (done, close) = mpsc::channel();
        Web::run_from_env(
            "127.0.0.1:0".parse().unwrap(),
            vec![Operation::PreviewConfig],
            move |_| done.send(()).unwrap(),
            |web| {
                println!("BOUND {}", web.address());
                std::io::stdout().flush()
            },
            |web| {
                assert_eq!(mode, "standalone");
                // The independent caller owns stdin and observes the original
                // byte plus EOF. It can still use the service afterwards.
                let mut input = Vec::new();
                std::io::stdin().read_to_end(&mut input)?;
                assert_eq!(input, b"x");
                assert!(request(web, "POST /preview").starts_with("HTTP/1.1 200"));
                close.recv_timeout(LIMIT).unwrap();
                web.stop()
            },
        )
        .unwrap();
        return;
    }
    for mode in ["owned", "standalone"] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "foreground_ownership", "--nocapture"])
            .env(CHILD, mode)
            .env_remove("MACARON_APP_PARENT")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if mode == "owned" {
            command.env("MACARON_APP_PARENT", "stdin");
        }
        let mut child = command.spawn().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        let addr: SocketAddr = loop {
            line.clear();
            assert_ne!(output.read_line(&mut line).unwrap(), 0);
            if let Some((_, addr)) = line.split_once("BOUND ") {
                break addr.trim().parse().unwrap();
            }
        };
        assert!(call(addr, "GET /", &addr.to_string(), "", "unused").starts_with("HTTP/1.1 200"));
        let mut input = child.stdin.take().unwrap();
        if mode == "standalone" {
            input.write_all(b"x").unwrap();
        }
        drop(input);
        let end = Instant::now() + LIMIT;
        while child.try_wait().unwrap().is_none() {
            if Instant::now() > end {
                let _ = child.kill();
                child.wait().unwrap();
                panic!("service did not exit");
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(child.wait().unwrap().success());
        assert!(TcpStream::connect(addr).is_err());
    }
}
