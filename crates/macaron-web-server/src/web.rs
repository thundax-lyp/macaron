//! Instance-local Web bootstrap. The fragment is a secret for the launcher,
//! never part of an HTTP request target. No filesystem or shell fallback.
use macaron_app_server::parent::Parent;
use macaron_app_server::session::{Operation, Request, Scope, Session};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>Macaron</title>
<h1>Macaron</h1><p>Local service</p><button disabled>Preview</button><script src="/bootstrap.js"></script>"#;
const SCRIPT: &str = r#"const token = location.hash.slice(1);
history.replaceState(null, "", "/");
const preview = document.querySelector("button");
preview.disabled = !token;
preview.onclick = async () => {
    preview.disabled = true;
    const result = document.querySelector("p");
    try {
        const response = await fetch("/preview", {
            method: "POST", redirect: "error", headers: {Authorization: "Bearer " + token}
        });
        result.textContent = response.ok ? "Preview accepted" : "Denied";
    } catch {
        result.textContent = "Service unavailable";
    } finally {
        preview.disabled = false;
    }
};"#;

struct Routes<F> {
    host: String,
    session: Session,
    handler: F,
}

pub struct Web {
    address: SocketAddr,
    entry: String,
    gate: Parent,
    listener: Option<JoinHandle<io::Result<()>>>,
}

impl Web {
    /// Foreground process entry. Publish the entry only to the trusted
    /// launcher. Standalone owners supply their own shutdown mechanism.
    pub fn run_from_env(
        bind: SocketAddr,
        grants: Vec<Operation>,
        handler: impl Fn(Operation) + Send + Sync + 'static,
        ready: impl FnOnce(&Web) -> io::Result<()>,
        standalone: impl FnOnce(&mut Web) -> io::Result<()>,
    ) -> io::Result<()> {
        let parent = Parent::from_env();
        let owned = parent.is_some();
        let mut web = Self::bind(bind, grants, handler, parent.unwrap_or_default())?;
        ready(&web)?;
        if owned {
            web.wait_for_parent(io::stdin())
        } else {
            standalone(&mut web)?;
            web.stop()
        }
    }

    /// Bind one explicit IPv4 or IPv6 loopback. Port zero requests a free port.
    /// The handler must finish its write before returning.
    pub fn start(
        bind: SocketAddr,
        grants: Vec<Operation>,
        handler: impl Fn(Operation) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        Self::bind(bind, grants, handler, Parent::default())
    }

    fn bind(
        bind: SocketAddr,
        grants: Vec<Operation>,
        handler: impl Fn(Operation) + Send + Sync + 'static,
        gate: Parent,
    ) -> io::Result<Self> {
        if !bind.ip().is_loopback() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let listener = TcpListener::bind(bind)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| io::Error::other("session unavailable"))?;
        let token = bytes.map(|b| format!("{b:02x}")).concat();
        let host = if address.port() == 80 {
            address.to_string().trim_end_matches(":80").to_owned()
        } else {
            address.to_string()
        };
        let entry = format!("http://{host}/#{token}");
        let session = Session::new(address, token, Scope::Service, grants)
            .map_err(|_| io::ErrorKind::PermissionDenied)?;
        let routes = Arc::new(Routes {
            host,
            session,
            handler,
        });
        let admission = gate.clone();
        let listener = thread::Builder::new().spawn(move || {
            let mut workers: Vec<JoinHandle<()>> = Vec::new();
            while admission.admit().is_some() {
                workers.retain(|worker| !worker.is_finished());
                if workers.len() < 16 {
                    match listener.accept() {
                        Ok((mut stream, peer)) => {
                            let routes = routes.clone();
                            let gate = admission.clone();
                            workers.push(thread::Builder::new().spawn(move || {
                                let _ = routes.serve(&mut stream, peer, gate);
                            })?);
                            continue;
                        }
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => (),
                        Err(e) => return Err(e),
                    }
                }
                thread::park_timeout(Duration::from_millis(10));
            }
            drop(listener);
            for worker in workers {
                let _ = worker.join();
            }
            Ok(())
        })?;
        Ok(Self {
            address,
            entry,
            gate,
            listener: Some(listener),
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// Only the App-owned launcher passes its dedicated stdin pipe here.
    pub fn wait_for_parent(&mut self, pipe: impl Read) -> io::Result<()> {
        if self.listener.is_none() {
            return Ok(());
        }
        let result = self.gate.wait(pipe, || {
            if let Some(listener) = &self.listener {
                listener.thread().unpark();
            }
        });
        self.entry.clear();
        if let Some(listener) = self.listener.take() {
            listener
                .join()
                .map_err(|_| io::Error::other("listener failed"))??;
        }
        result
    }

    pub fn stop(&mut self) -> io::Result<()> {
        self.wait_for_parent(io::empty())
    }
}

impl Drop for Web {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

impl<F: Fn(Operation)> Routes<F> {
    fn serve(&self, stream: &mut TcpStream, peer: SocketAddr, gate: Parent) -> io::Result<()> {
        stream.set_nonblocking(false)?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut buffer = [0; 8192];
        let mut used = 0;
        let deadline = Instant::now() + Duration::from_secs(2);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            stream.set_read_timeout(Some(left))?;
            let n = stream.read(&mut buffer[used..])?;
            if n == 0 {
                break;
            }
            used += n;
            if buffer[..used].windows(4).any(|w| w == b"\r\n\r\n") {
                let Some(_permit) = gate.admit() else {
                    return Ok(());
                };
                let response = self.route(&buffer[..used], peer).unwrap_or((
                    "403 Forbidden",
                    "text/plain",
                    "Denied",
                ));
                let (status, mime, body) = response;
                return write!(stream, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'\r\n\r\n{body}", body.len());
            }
        }
        Ok(())
    }

    fn route(
        &self,
        bytes: &[u8],
        peer: SocketAddr,
    ) -> Option<(&'static str, &'static str, &'static str)> {
        let mut headers = [httparse::EMPTY_HEADER; 48];
        let mut req = httparse::Request::new(&mut headers);
        if req.parse(bytes).ok()? != httparse::Status::Complete(bytes.len())
            || req.version != Some(1)
            || !peer.ip().is_loopback()
        {
            return None;
        }
        for (i, header) in req.headers.iter().enumerate() {
            if req.headers[..i]
                .iter()
                .any(|h| h.name.eq_ignore_ascii_case(header.name))
                || header.name.eq_ignore_ascii_case("Transfer-Encoding")
                || (header.name.eq_ignore_ascii_case("Content-Length") && header.value != b"0")
            {
                return None;
            }
        }
        let value = |name: &str| {
            req.headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(name))
                .map(|h| h.value)
        };
        let host = std::str::from_utf8(value("Host")?).ok()?;
        let origin = value("Origin");
        if host != self.host || origin.is_some_and(|v| v != format!("http://{host}").as_bytes()) {
            return None;
        }
        // Bodyless capability probes until the business RPC contract is fixed.
        let operation = match (req.method?, req.path?) {
            ("GET", "/") => return Some(("200 OK", "text/html", PAGE)),
            ("GET", "/bootstrap.js") => return Some(("200 OK", "text/javascript", SCRIPT)),
            ("POST", "/preview") => Operation::PreviewConfig,
            ("POST", "/save") => Operation::SaveConfig,
            _ => return None,
        };
        let request = Request {
            peer: peer.ip(),
            host,
            origin: std::str::from_utf8(origin?).ok()?,
            token: std::str::from_utf8(value("Authorization")?)
                .ok()?
                .strip_prefix("Bearer ")?,
        };
        self.session
            .dispatch(&request, operation, &self.handler)
            .ok()?;
        Some(("200 OK", "text/plain", ""))
    }
}
