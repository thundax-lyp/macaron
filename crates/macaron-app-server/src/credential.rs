//! One temporary listener per explicit interactive setup request.
use crate::session::{Operation, Request, Scope, Session};
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>Macaron</title>
<meta name="viewport" content="width=device-width, initial-scale=1">
<h1>本机凭证</h1><p id="target">TARGET</p>
<label>一次性授权<input type="password" autocomplete="off"></label>
<button disabled>授权</button><button hidden>取消</button>
<button hidden id="reuse">复用</button><button hidden id="revoke">撤销本机授权</button><p role="status"></p><script src="/credential.js"></script>"#;
const SCRIPT: &str = r#"(() => {
const field = document.querySelector("input");
const [submit, cancel] = document.querySelectorAll("button");
const status = document.querySelector("[role=status]");
const reuse = document.getElementById("reuse"), revoke = document.getElementById("revoke");
const target = document.getElementById("target").textContent;
const mode = target.startsWith("vault-") ? target.split("-")[1] : "";
const panel = document.createElement("section");
const control = (label, type) => {
    const row = document.createElement("label"), input = document.createElement("input");
    row.textContent = label;
    input.type = type;
    input.autocomplete = "off";
    row.append(input);
    panel.append(row, document.createElement("br"));
    return input;
};
let recovery, saved, code, next, repeat;
const vault = () => {
    const labels = {pack:"创建独立加密包",create:"创建加密仓库", join:"加入加密仓库", change:"更新密码",
        remember:"允许本机自动解锁", forget:"关闭本机自动解锁", once:"仅本次解锁"};
    submit.textContent = labels[mode];
    field.labels[0].hidden = mode === "forget";
    field.labels[0].firstChild.textContent = (mode === "create" || mode === "pack") ? "新密码（至少 12 个字符）" : "密码或恢复密钥";
    submit.before(panel);
    if (mode === "create" || mode === "pack") {
        if (mode === "pack") panel.append("独立包使用单独密码，不会更改仓库凭证。");
        code = btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(32))));
        panel.append("请另存恢复密钥，勿发送给模型。",document.createElement("br"),code,document.createElement("br"));
        saved = control("我已将恢复密钥另存到安全位置", "checkbox");
    } else if (mode !== "forget") recovery = control("使用恢复密钥", "checkbox");
    if (mode === "change") {
        panel.append("改密不会撤销其他设备、恢复密钥或旧副本。");
        next = control("新密码（至少 12 个字符）", "password");
    }
    if (next || saved) repeat = control("再次输入新密码", "password");
};
const restricted = target.startsWith("revoke-");
const maintenance = restricted || target.startsWith("manage-");
let token = "";
const post = (path, auth, body, extra = {}) => fetch(path, {
    method: "POST", redirect: "error", credentials: "omit", body,
    headers: {Authorization: "Bearer " + auth,
        "X-Target": document.getElementById("target").textContent, ...extra}
});
const finish = message => {
    token = field.value = code = "";
    if (next) next.value = "";
    if (repeat) repeat.value = "";
    panel.replaceChildren();
    field.disabled = submit.disabled = cancel.disabled = reuse.disabled = revoke.disabled = true;
    status.textContent = message;
};
window.addEventListener("pagehide", () => finish("已离开页面"));
submit.disabled = false;
reuse.onclick = revoke.onclick = submit.onclick = cancel.onclick = async event => {
    const action = event.target;
    if (token && action !== cancel && maintenance &&
        !confirm("确认对本机目标 " + target + " 执行“" + action.textContent + "”？")) return;
    const value = field.value;
    if (token && mode && action !== cancel) {
        const password = next ? next.value : value;
        if (repeat && (Array.from(password.trim()).length < 12 || password !== repeat.value || (saved && !saved.checked))) {
            status.textContent = "请核对新密码和另存确认。";
            return;
        }
        if (!confirm("确认执行“" + submit.textContent + "”？")) return;
    }
    field.value = "";
    submit.disabled = cancel.disabled = reuse.disabled = revoke.disabled = true;
    try {
        if (!token) {
            const key = Array.from(crypto.getRandomValues(new Uint8Array(32)),
                b => b.toString(16).padStart(2, "0")).join("");
            if (!(await post("/authorize", value, "", {"X-Session": key})).ok) throw Error();
            token = key;
            field.labels[0].firstChild.textContent = "凭证";
            submit.textContent = "提交凭证";
            cancel.hidden = submit.disabled = cancel.disabled = reuse.disabled = revoke.disabled = false;
            if (mode) vault();
            if (maintenance) {
                revoke.hidden = false;
                reuse.hidden = restricted;
                field.labels[0].hidden = submit.hidden = restricted;
                submit.textContent = "验证并更新";
                if (restricted) status.textContent = "验证器不可用，仅可撤销本机授权。";
            }
        } else {
            const abort = event.target === cancel;
            const body = mode ? JSON.stringify({kind:saved ? "create" : recovery?.checked ? "recovery" : "password",
                secret:value, new:code || next?.value || "", saved:!!saved?.checked}) : !maintenance ? value : action === revoke ? "revoke" :
                action === reuse ? "reuse" : "update:" + value;
            const response = await post(abort ? "/cancel" : "/credential", token, abort ? "" : body);
            if (!response.ok) throw Error();
            finish(abort ? "已取消" : "已提交，请返回 CLI 核对最终结果");
        }
    } catch { finish("未确认完成，请返回 Codex 核对"); }
};
})();"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Cancelled,
    Expired,
    Failed,
    CredentialsReady,
}

pub struct CredentialPage {
    address: SocketAddr,
    outcome: Arc<Mutex<Option<Outcome>>>,
    listener: Option<JoinHandle<()>>,
}

struct State<F> {
    local: SocketAddr,
    target: String,
    session: Session,
    grant: Option<String>,
    deliver: Option<F>,
    deadline: Instant,
    outcome: Arc<Mutex<Option<Outcome>>>,
}

fn denied() -> io::Error {
    io::ErrorKind::PermissionDenied.into()
}

impl CredentialPage {
    /// Supply a non-sensitive target identifier and a trusted local handoff
    /// (never argv, stdout or a URL). False means no secure channel exists.
    /// The synchronous callback must be bounded and must not reenter this page.
    pub fn start(
        interactive: bool,
        ip: IpAddr,
        target: &str,
        lifetime: Duration,
        handoff: impl FnOnce(&str) -> bool,
        deliver: impl FnOnce(&str, &[u8]) -> bool + Send + 'static,
    ) -> io::Result<Self> {
        if !interactive
            || !ip.is_loopback()
            || !(1..=128).contains(&target.len())
            || !target
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            || lifetime.is_zero()
            || lifetime > Duration::from_secs(900)
        {
            return Err(denied());
        }
        let socket = TcpListener::bind((ip, 0))?;
        socket.set_nonblocking(true)?;
        let address = socket.local_addr()?;
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|_| denied())?;
        let grant = bytes.map(|b| format!("{b:02x}")).concat();
        let session = Session::new(
            address,
            grant.clone(),
            Scope::Configuration,
            vec![Operation::TestStorage],
        )
        .map_err(|_| denied())?;
        if !handoff(&grant) {
            return Err(denied());
        }
        let outcome = Arc::new(Mutex::new(None));
        let state = State {
            local: address,
            target: target.into(),
            session,
            grant: Some(grant),
            deliver: Some(deliver),
            deadline: Instant::now() + lifetime,
            outcome: outcome.clone(),
        };
        let listener = thread::Builder::new().spawn(move || state.run(socket))?;
        Ok(Self {
            address,
            outcome,
            listener: Some(listener),
        })
    }

    /// Safe for manual opening if the automatic launcher fails.
    pub fn url(&self) -> String {
        format!("http://{}/", self.address)
    }

    pub fn cancel(self) -> Outcome {
        self.stop();
        self.wait()
    }

    fn stop(&self) {
        self.outcome
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert(Outcome::Cancelled);
    }

    pub fn wait(mut self) -> Outcome {
        if self.listener.take().unwrap().join().is_err() {
            return Outcome::Failed;
        }
        self.outcome
            .lock()
            .map_or(Outcome::Failed, |v| v.unwrap_or(Outcome::Failed))
    }
}

impl Drop for CredentialPage {
    fn drop(&mut self) {
        if let Some(listener) = self.listener.take() {
            self.stop();
            let _ = listener.join();
        }
    }
}

struct Pending {
    stream: TcpStream,
    peer: IpAddr,
    bytes: Vec<u8>,
    since: Instant,
}

impl Pending {
    fn poll(&mut self) -> io::Result<bool> {
        let mut buffer = [0; 4096];
        match self.stream.read(&mut buffer) {
            Ok(0) => Err(denied()),
            Ok(n) => {
                self.bytes.extend_from_slice(&buffer[..n]);
                if self.bytes.len() > 16384 {
                    return Err(denied());
                }
                Ok(true)
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn reply(&mut self, mime: &str, body: &str) -> io::Result<()> {
        self.stream.set_nonblocking(false)?;
        self.stream
            .set_write_timeout(Some(Duration::from_millis(200)))?;
        let status = if body == "Denied" {
            "403 Forbidden"
        } else {
            "200 OK"
        };
        write!(self.stream, "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'; form-action 'none'\r\n\r\n{body}",body.len())
    }
}

impl<F: FnOnce(&str, &[u8]) -> bool> State<F> {
    // One owner serializes transitions. Incomplete connections never own the grant.
    fn run(mut self, socket: TcpListener) {
        let mut pending = Vec::new();
        loop {
            {
                let mut result = self.outcome.lock().unwrap();
                if Instant::now() >= self.deadline {
                    result.get_or_insert(Outcome::Expired);
                }
                if result.is_some() {
                    return;
                }
            }
            if pending.len() < 16 {
                match socket.accept() {
                    Ok((stream, peer)) => {
                        if stream.set_nonblocking(true).is_ok() {
                            pending.push(Pending {
                                stream,
                                peer: peer.ip(),
                                bytes: vec![],
                                since: Instant::now(),
                            });
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => (),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => return,
                }
            }
            pending.retain_mut(|p| {
                if p.since.elapsed() >= Duration::from_secs(2) {
                    return false;
                }
                match p.poll() {
                    Ok(false) => true,
                    Err(_) => false,
                    Ok(true) => match self.route(&p.bytes, p.peer) {
                        Ok(None) => true,
                        Ok(Some((mime, body))) => {
                            let _ = p.reply(mime, &body);
                            false
                        }
                        Err(_) => {
                            let _ = p.reply("text/plain", "Denied");
                            false
                        }
                    },
                }
            });
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn route(&mut self, bytes: &[u8], peer: IpAddr) -> io::Result<Option<(&'static str, String)>> {
        let mut headers = [httparse::EMPTY_HEADER; 48];
        let mut req = httparse::Request::new(&mut headers);
        let httparse::Status::Complete(offset) = req.parse(bytes).map_err(|_| denied())? else {
            return Ok(None);
        };
        if req.version != Some(1) || !peer.is_loopback() {
            return Err(denied());
        }
        for (i, h) in req.headers.iter().enumerate() {
            if h.name.eq_ignore_ascii_case("Transfer-Encoding")
                || req.headers[..i]
                    .iter()
                    .any(|other| h.name.eq_ignore_ascii_case(other.name))
            {
                return Err(denied());
            }
        }
        let header = |name: &str| {
            req.headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(name))
                .map(|h| std::str::from_utf8(h.value).map_err(|_| denied()))
                .transpose()
        };
        let host = header("Host")?.ok_or_else(denied)?;
        let origin = header("Origin")?;
        if host != self.local.to_string() || origin.is_some_and(|o| o != format!("http://{host}")) {
            return Err(denied());
        }
        let length = header("Content-Length")?.unwrap_or("0");
        if !length.bytes().all(|b| b.is_ascii_digit()) {
            return Err(denied());
        }
        let size = length.parse::<usize>().map_err(|_| denied())?;
        let body = &bytes[offset..];
        if size > 8192 || body.len() > size {
            return Err(denied());
        }
        if body.len() < size {
            return Ok(None);
        }
        let mut result = self.outcome.lock().unwrap();
        if result.is_some() || Instant::now() >= self.deadline {
            return Err(denied());
        }
        let path = req.path.ok_or_else(denied)?;
        if req.method == Some("GET") && size == 0 {
            return match path {
                "/" => Ok(Some(("text/html", PAGE.replace("TARGET", &self.target)))),
                "/credential.js" => Ok(Some(("text/javascript", SCRIPT.into()))),
                _ => Err(denied()),
            };
        }
        if req.method != Some("POST") || header("X-Target")? != Some(&self.target) {
            return Err(denied());
        }
        let request = Request {
            peer,
            host,
            origin: origin.ok_or_else(denied)?,
            token: header("Authorization")?
                .and_then(|v| v.strip_prefix("Bearer "))
                .ok_or_else(denied)?,
        };
        use Operation::{CancelConfig, TestStorage};
        let operation = match (path, self.grant.is_some(), size) {
            ("/authorize", true, 0) | ("/credential", false, 1..) => TestStorage,
            ("/cancel", false, 0) => CancelConfig,
            _ => return Err(denied()),
        };
        self.session
            .dispatch(&request, operation, |_| ())
            .map_err(|_| denied())?;
        if let Some(grant) = &self.grant {
            let key = header("X-Session")?.ok_or_else(denied)?;
            if key.len() != 64
                || !key.bytes().all(|b| b.is_ascii_hexdigit())
                || key.eq_ignore_ascii_case(grant)
            {
                return Err(denied());
            }
            self.session = Session::new(
                self.local,
                key.into(),
                Scope::Configuration,
                vec![TestStorage, CancelConfig],
            )
            .map_err(|_| denied())?;
            self.grant = None;
        } else if operation == CancelConfig {
            *result = Some(Outcome::Cancelled);
        } else {
            *result = Some(Outcome::Failed);
            if !(self.deliver.take().ok_or_else(denied)?)(&self.target, body) {
                return Err(denied());
            }
            *result = Some(Outcome::CredentialsReady);
        }
        Ok(Some(("text/plain", String::new())))
    }
}
