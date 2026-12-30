//! Official App Server stdio and trusted host adapters.
#[cfg(unix)]
#[path = "unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
use crate::contracts::{Failure, NativeThreadId, Provider};
use semver::Version;
use serde_json::{json, Value};
trait ChildChannel: Sized {
    type Input: io::Write + Send + 'static;
    type Output: io::Read + Send + 'static;
    fn prepare(command: &mut Command, home: &Path) -> io::Result<Self>;
    fn attach(&mut self, child: &mut Child) -> io::Result<(Self::Input, Self::Output)>;
    fn shutdown(&self);
    fn finish(&self, worker: std::thread::JoinHandle<()>);
}
use std::{
    cell::RefCell,
    io,
    process::Child,
    sync::mpsc::{Receiver, Sender},
    time::Duration,
};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc,
};

pub trait Transport {
    /// Only trusted adapters for a local child or isolated fixture opt in.
    fn local_capture(&self) -> bool {
        false
    }
    fn send(&mut self, frame: Value) -> io::Result<()>;
    fn receive(&mut self) -> io::Result<Value>;
    /// Exact last response, when provided by a byte-oriented transport.
    fn take_frame(&mut self) -> Option<String> {
        None
    }
    fn close(&mut self) {}
}

/// Only owns the child returned by spawn. No attach-by-PID path.
pub struct StdioServer {
    channel: Option<platform::Channel>,
    child: Child,
    input: Option<Sender<Value>>,
    acknowledgement: Option<Receiver<()>>,
    output: Option<Receiver<String>>,
    frame: Option<String>,
    workers: Vec<std::thread::JoinHandle<()>>,
}
impl StdioServer {
    #[cfg(any(unix, windows))]
    pub fn spawn(program: &Path, home: &Path) -> Result<Self, Failure> {
        Self::spawn_if_permitted(program, home)?.ok_or_else(unavailable)
    }

    /// None only when the OS denied process creation. Setup and RPC failures
    /// must never cause a caller to try another host.
    #[cfg(any(unix, windows))]
    pub fn spawn_if_permitted(program: &Path, home: &Path) -> Result<Option<Self>, Failure> {
        Self::launch(program, home, false)
    }

    /// Start only the operator-selected binary, outside the project.
    pub fn diagnostic(program: &Path, home: &Path) -> Result<Self, Failure> {
        if !program.is_absolute() || !home.is_absolute() {
            return Err(unavailable());
        }
        Self::launch(program, home, true)?.ok_or_else(unavailable)
    }

    fn launch(program: &Path, home: &Path, isolated: bool) -> Result<Option<Self>, Failure> {
        let mut command = Command::new(program);
        if isolated {
            command.current_dir(home);
        }
        command
            .arg("app-server")
            .env_clear()
            .env("CODEX_HOME", home)
            .env("HOME", home);
        let mut channel =
            platform::Channel::prepare(&mut command, home).map_err(|_| unavailable())?;
        let mut child = match command.stderr(Stdio::null()).spawn() {
            Ok(child) => child,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => return Ok(None),
            Err(_) => return Err(unavailable()),
        };
        drop(command);
        let (mut stdin, stdout) = channel.attach(&mut child).map_err(|_| {
            let _ = child.kill();
            let _ = child.wait();
            unavailable()
        })?;
        let (input, requests) = mpsc::channel::<Value>();
        let (responses, output) = mpsc::sync_channel(16);
        let (written, ack) = mpsc::channel();
        let writer = std::thread::spawn(move || {
            for frame in requests {
                if writeln!(stdin, "{frame}").is_err() || (isolated && written.send(()).is_err()) {
                    break;
                }
            }
        });
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Some(frame) = line.ok() else {
                    break;
                };
                if responses.send(frame).is_err() {
                    break;
                }
            }
        });
        Ok(Some(Self {
            channel: Some(channel),
            child,
            input: Some(input),
            acknowledgement: isolated.then_some(ack),
            output: Some(output),
            frame: None,
            workers: vec![writer, reader],
        }))
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }
    pub fn exited(&mut self) -> io::Result<bool> {
        Ok(self.child.try_wait()?.is_some())
    }
}
impl Transport for StdioServer {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> io::Result<()> {
        self.input
            .as_ref()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .send(frame)
            .map_err(|_| io::ErrorKind::BrokenPipe)?;
        if let Some(ack) = &self.acknowledgement {
            ack.recv_timeout(Duration::from_secs(15))
                .map_err(|_| io::ErrorKind::BrokenPipe)?;
        }
        Ok(())
    }
    fn receive(&mut self) -> io::Result<Value> {
        let line = self
            .output
            .as_ref()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| io::ErrorKind::TimedOut)?;
        let value = serde_json::from_str(&line)?;
        self.frame = Some(line);
        Ok(value)
    }
    fn take_frame(&mut self) -> Option<String> {
        self.frame.take()
    }
    fn close(&mut self) {
        let Some(channel) = self.channel.take() else {
            return;
        };
        channel.shutdown();
        self.input.take();
        self.output.take();
        if self.child.kill().is_ok() {
            let _ = self.child.wait();
        } else {
            let _ = self.child.try_wait();
        }
        for worker in self.workers.drain(..) {
            channel.finish(worker);
        }
    }
}
impl Drop for StdioServer {
    fn drop(&mut self) {
        self.close()
    }
}

/// Verified host support intersected with caller permissions. The official
/// initialize result reports a version, not a method inventory.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub read: bool,
    pub inject: bool,
}
fn unavailable() -> Failure {
    Failure::Rejected("App Server unavailable or incompatible".into())
}
fn failed() -> Failure {
    Failure::Failed("App Server request failed".into())
}
fn unknown() -> Failure {
    Failure::Unknown("Verify target before any further write".into())
}

struct Connection<T> {
    transport: T,
    next: u64,
    closed: bool,
    caps: Capabilities,
    experimental: bool,
}
#[derive(Clone, Copy, Default)]
pub enum Availability {
    Available,
    Missing,
    #[default]
    Unknown,
}
pub const DIAGNOSTIC_METHODS: [&str; 3] =
    ["thread/list", "project/list", "experimentalFeature/list"];
pub struct Diagnosis {
    pub version: Option<String>,
    pub connected: bool,
    pub methods: [Availability; 3],
}
pub struct Client<T>(RefCell<Connection<T>>);
pub type Reply = Result<Value, Failure>;

// The local App Server formats OS failures in the host language. Never
// classify by suffix alone: an unrelated error could quote that same text.
fn local_file_error(message: &Value, code: i32) -> bool {
    cfg!(windows) && *message == io::Error::from_raw_os_error(code).to_string()
}
impl<T: Transport> Connection<T> {
    fn close(&mut self) {
        if !self.closed {
            self.closed = true;
            self.caps = Capabilities::default();
            self.transport.close();
        }
    }
    fn response(&mut self) -> io::Result<Value> {
        for _ in 0..256 {
            let frame = self.transport.receive()?;
            if frame.get("method").is_none() {
                return Ok(frame);
            }
            // Never approve server requests during inspection.
            if frame.get("id").is_some() {
                break;
            }
        }
        Err(io::ErrorKind::InvalidData.into())
    }
    fn batch(&mut self, method: &str, params: Vec<Value>, write: bool) -> Vec<Reply> {
        let mut replies = vec![Err(unavailable()); params.len()];
        let permitted = if write {
            self.caps.inject
        } else {
            self.caps.read
        };
        if self.closed || !permitted {
            return replies;
        }
        let first = self.next;
        for (param, slot) in params.into_iter().zip(&mut replies) {
            let id = self.next;
            self.next += 1;
            *slot = Err(if write { unknown() } else { failed() });
            let frame = json!({"id":id,"method":method,"params":param});
            if self.transport.send(frame).is_err() {
                self.close();
                return replies;
            }
        }
        let mut seen = vec![false; replies.len()];
        for _ in 0..replies.len() {
            let Ok(frame) = self.response() else {
                self.close();
                break;
            };
            let Some(index) = frame["id"]
                .as_u64()
                .and_then(|id| id.checked_sub(first))
                .and_then(|i| usize::try_from(i).ok())
                .filter(|&i| i < seen.len() && !seen[i])
            else {
                self.close();
                break;
            };
            seen[index] = true;
            match (frame.get("result"), frame.get("error")) {
                (Some(value), None)
                    if value.is_object()
                        && (method != "thread/read" || value["thread"].is_object()) =>
                {
                    replies[index] = Ok(value.clone());
                }
                (None, Some(error)) if error["code"].is_i64() && error["message"].is_string() => {
                    if method == "fs/readFile"
                        && error["code"] == -32603
                        && (matches!(
                            error["message"].as_str(),
                            Some(
                                "No such file or directory (os error 2)"
                                    | "The system cannot find the file specified. (os error 2)"
                            )
                        ) || local_file_error(&error["message"], 2))
                    {
                        replies[index] = Err(Failure::Rejected("confirmed absent".into()));
                    } else if method == "fs/readFile"
                        && error["code"] == -32603
                        && (matches!(
                            error["message"].as_str(),
                            Some(
                                "Permission denied (os error 13)"
                                    | "Operation not permitted (os error 1)"
                                    | "Access is denied. (os error 5)"
                            )
                        ) || local_file_error(&error["message"], 5))
                    {
                        replies[index] = Err(Failure::Rejected("upload denied".into()));
                    } else if error["code"] == -32601 {
                        if write {
                            self.caps.inject = false
                        } else {
                            self.caps.read = false
                        }
                        replies[index] = Err(Failure::Rejected(format!("{method} unavailable")));
                    } else if !write || error["code"] == -32602 {
                        replies[index] = Err(failed());
                    }
                }
                _ => {
                    self.close();
                    break;
                }
            }
        }
        replies
    }
}
impl<T: Transport> Client<T> {
    pub fn connect(transport: T, caps: Capabilities) -> Result<Self, Failure> {
        Self::initialize(transport, caps, false)
    }
    /// Dedicated connection for confirmed context imports.
    pub fn connect_restore(transport: T) -> Result<Self, Failure> {
        Self::initialize(
            transport,
            Capabilities {
                read: true,
                inject: true,
            },
            true,
        )
    }
    pub fn start_restore(&mut self, cwd: &Path) -> Result<NativeThreadId, Failure> {
        self.start_in_project(cwd, None, &Value::Null)
    }
    pub(crate) fn start_in_project(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
    ) -> Result<NativeThreadId, Failure> {
        self.start_checked(cwd, project, roots, None)
            .map(|(id, _)| id)
    }
    // Codex 0.180 can persist project trust during start itself. Do not
    // infer host trust from a Macaron mapping or from a writable sandbox.
    pub(crate) fn restore_trust_safe(&self, cwd: &Path) -> bool {
        self.inspect("config/read", json!({"cwd":cwd,"includeLayers":false}))
            .is_ok_and(|reply| restore_roots_trusted(cwd, &reply["config"]) == Some(true))
    }

    pub(crate) fn start_checked(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
        model: Option<(&str, &str)>,
    ) -> Result<(NativeThreadId, Value), Failure> {
        let mut params =
            json!({"cwd":cwd,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only"});
        if let Some((name, provider)) = model {
            if !self.restore_trust_safe(cwd) {
                return Err(unavailable());
            }
            // Use the host policy resolved for the destination cwd. Never copy the source policy.
            params = json!({"cwd":cwd,"ephemeral":false});
            params["modelProvider"] = json!(provider);
            params["model"] = json!(name);
        }
        if let Some(id) = project {
            params["projectId"] = json!(id);
            params["runtimeWorkspaceRoots"] = roots.clone();
        }
        let res = self
            .0
            .get_mut()
            .batch("thread/start", vec![params], true)
            .pop()
            .unwrap()?;
        if let Some(project) = project {
            let t = &res["thread"];
            if model.is_some_and(|(name, provider)| {
                res["model"] != name || res["modelProvider"] != provider
            }) || res["runtimeWorkspaceRoots"] != *roots
                || t["projectId"] != project
                || t["cwd"] != json!(cwd)
                || !t["attachedToThreadId"].is_null()
                || t["turns"] != json!([])
            {
                return Err(unknown());
            }
        }
        Ok((
            NativeThreadId(
                res["thread"]["id"]
                    .as_str()
                    .filter(|v| !v.is_empty())
                    .ok_or_else(failed)?
                    .to_owned(),
            ),
            json!({"approvalPolicy":res["approvalPolicy"],"sandbox":res["sandbox"]["type"]}),
        ))
    }
    /// Dedicated read-only capture connection.
    pub fn connect_capture(transport: T) -> Result<Self, Failure> {
        if !transport.local_capture() {
            return Err(unavailable());
        }
        Self::initialize(
            transport,
            Capabilities {
                read: true,
                inject: false,
            },
            true,
        )
    }
    pub(crate) fn set_name(&self, id: &str, name: &str) -> Option<()> {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject || name.trim().is_empty() {
            return None;
        }
        let reply = conn
            .batch(
                "thread/name/set",
                vec![json!({"threadId":id,"name":name})],
                true,
            )
            .pop()?
            .ok()?;
        (reply == json!({})).then_some(())
    }
    pub(crate) fn set_archived(&self, id: &str, archive: bool) -> Option<()> {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject {
            return None;
        }
        let method = if archive {
            "thread/archive"
        } else {
            "thread/unarchive"
        };
        let reply = conn
            .batch(method, vec![json!({"threadId":id})], true)
            .pop()?
            .ok()?;
        (if archive {
            reply == json!({})
        } else {
            reply["thread"]["id"] == id
        })
        .then_some(())
    }
    pub(crate) fn restore_rpc(&self, method: &str, params: Value) -> Reply {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject {
            return Err(unavailable());
        }
        let write = match method {
            "thread/attachment/list" | "thread/attachmentOwner/list" => false,
            "thread/resume" | "thread/attachment/add" | "thread/inject_items" => true,
            _ => return Err(unavailable()),
        };
        conn.batch(method, vec![params], write).pop().unwrap()
    }
    pub(crate) fn upload(
        &self,
        path: &str,
        limit: usize,
    ) -> Result<Vec<u8>, crate::assets::ReadFailure> {
        use crate::assets::ReadFailure::*;
        use base64::{engine::general_purpose::STANDARD, Engine};
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.transport.local_capture() || conn.caps.inject {
            return Err(Denied);
        }
        match conn
            .batch("fs/readFile", vec![json!({"path":path})], false)
            .pop()
            .unwrap()
        {
            Err(Failure::Rejected(s)) if s == "confirmed absent" => Err(ConfirmedAbsent),
            Err(Failure::Rejected(s)) if s == "upload denied" => Err(Denied),
            Err(_) => Err(Unavailable),
            Ok(v) => {
                let data = v["dataBase64"].as_str().ok_or(Unavailable)?;
                if data.len() > limit.div_ceil(3) * 4 {
                    return Err(TooLarge);
                }
                STANDARD.decode(data).map_err(|_| Unavailable)
            }
        }
    }
    pub(crate) fn inspect(&self, method: &str, params: Value) -> Reply {
        let mut conn = self.0.borrow_mut();
        match method {
            "project/list"
            | "config/read"
            | "thread/attachment/list"
            | "thread/attachmentOwner/list"
                if conn.experimental => {}
            "thread/list" | "thread/read" | "thread/turns/list" | "thread/items/list" => (),
            _ => return Err(unavailable()),
        }
        conn.batch(method, vec![params], false).pop().unwrap()
    }
    pub(crate) fn take_frame(&self) -> Option<String> {
        self.0.borrow_mut().transport.take_frame()
    }
    fn initialize(transport: T, caps: Capabilities, experimental: bool) -> Result<Self, Failure> {
        Self::negotiate(transport, caps, experimental, &mut None)
    }

    // Never inspect a real thread or use a write as a capability test.
    fn list_availability(&mut self, method: &str) -> Availability {
        use Availability::*;
        let conn = self.0.get_mut();
        if conn.closed {
            return Unknown;
        }
        let id = conn.next;
        conn.next += 1;
        let request = json!({"id":id,"method":method,"params":{"limit":1}});
        let reply = conn.transport.send(request).and_then(|_| conn.response());
        if let Ok(frame) = reply {
            if frame["id"] == id {
                match (frame.get("result"), frame.get("error")) {
                    (Some(page), None)
                        if page["data"].as_array().is_some_and(|rows| {
                            rows.len() <= 1 && rows.iter().all(Value::is_object)
                        }) && (page["nextCursor"].is_null()
                            || page["nextCursor"].is_string()) =>
                    {
                        return Available
                    }
                    (None, Some(e)) if e["message"].is_string() && e["code"].is_i64() => {
                        return if e["code"] == -32601 {
                            Missing
                        } else {
                            Unknown
                        };
                    }
                    _ => (),
                }
            }
        }
        conn.close();
        Unknown
    }

    /// Only for a trusted, isolated diagnostic transport.
    pub fn diagnose(transport: T) -> Diagnosis {
        let mut version = None;
        let result = Self::negotiate(transport, Capabilities::default(), false, &mut version);
        let version = version.map(|version| {
            // Never forward arbitrary user-agent or build metadata.
            let mut label = format!("{}.{}.{}", version.major, version.minor, version.patch);
            if !version.pre.is_empty() {
                let mut parts = version.pre.split('.');
                if matches!(parts.next(), Some("alpha" | "beta" | "rc"))
                    && version.pre.len() <= 32
                    && parts.all(|p| p.parse::<u32>().is_ok())
                {
                    label.push_str(&format!("-{}", version.pre));
                } else {
                    label.push_str("-prerelease");
                }
            }
            label
        });
        if let Ok(mut client) = result {
            let methods = DIAGNOSTIC_METHODS.map(|method| client.list_availability(method));
            client.close();
            return Diagnosis {
                version,
                connected: true,
                methods,
            };
        }
        Diagnosis {
            version,
            connected: false,
            methods: Default::default(),
        }
    }

    fn negotiate(
        transport: T,
        caps: Capabilities,
        experimental: bool,
        observed: &mut Option<Version>,
    ) -> Result<Self, Failure> {
        let mut conn = Connection {
            experimental,
            transport,
            next: 1,
            closed: false,
            caps,
        };
        let mut handshake = || -> Result<(), Failure> {
            conn.transport
                .send(json!({"id":0,"method":"initialize","params":{
                    "clientInfo":{"name":"macaron","version":env!("CARGO_PKG_VERSION")},
                    "capabilities":{"experimentalApi":experimental}
                }}))
                .map_err(|_| unavailable())?;
            let frame = conn.response().map_err(|_| unavailable())?;
            if frame["id"] != 0 || frame.get("error").is_some() {
                return Err(failed());
            }
            let version = frame["result"]["userAgent"]
                .as_str()
                .and_then(|s| s.split_whitespace().next())
                .and_then(|s| s.split_once('/'))
                .and_then(|(_, v)| Version::parse(v).ok())
                .ok_or_else(unavailable)?;
            *observed = Some(version.clone());
            if version < Version::new(0, 179, 0) {
                return Err(Failure::Rejected(
                    "Upgrade codex-cli to 0.179.0 or later".into(),
                ));
            }
            conn.transport
                .send(json!({"method":"initialized"}))
                .map_err(|_| unavailable())
        };
        if let Err(e) = handshake() {
            conn.close();
            return Err(e);
        }
        Ok(Self(RefCell::new(conn)))
    }
    pub fn capabilities(&self) -> Capabilities {
        self.0.borrow().caps
    }
    pub fn close(&mut self) {
        self.0.get_mut().close()
    }
    /// Returns one result per input, in input order.
    pub fn read_many(&self, ids: &[NativeThreadId]) -> Vec<Reply> {
        let params = ids
            .iter()
            .map(|id| json!({"threadId":id.0,"includeTurns":true}))
            .collect();
        self.0
            .borrow_mut()
            .batch("thread/read", params, false)
            .into_iter()
            .zip(ids)
            .map(|(reply, id)| match reply {
                Ok(value) if value["thread"]["id"] != id.0 => Err(failed()),
                other => other,
            })
            .collect()
    }
}
impl<T: Transport> Provider for Client<T> {
    type Content = Value;
    fn read(&self, target: &NativeThreadId) -> Reply {
        self.read_many(std::slice::from_ref(target)).pop().unwrap()
    }
    /// Caller supplies converted Responses items for a dedicated new target.
    /// Use WriteAttempt to retain the receipt across repeated caller actions.
    fn inject(&mut self, target: &NativeThreadId, items: &Value) -> Result<(), Failure> {
        if !items.is_array() {
            return Err(Failure::Rejected("Expected Responses items".into()));
        }
        let receipt = self
            .0
            .get_mut()
            .batch(
                "thread/inject_items",
                vec![json!({"threadId":target.0,"items":items})],
                true,
            )
            .pop()
            .unwrap()
            .map(|_| ());
        if matches!(receipt, Err(Failure::Unknown(_))) {
            self.close()
        }
        receipt
    }
}

/// Synthetic fixture only. Retain a clone of sent for independent inspection.
#[derive(Default)]
pub struct Scripted {
    pub sent: std::rc::Rc<RefCell<Vec<Value>>>,
    pub responses: std::collections::VecDeque<Value>,
}
impl Transport for Scripted {
    fn local_capture(&self) -> bool {
        true
    }
    fn send(&mut self, frame: Value) -> io::Result<()> {
        self.sent.borrow_mut().push(frame);
        Ok(())
    }
    fn receive(&mut self) -> io::Result<Value> {
        self.responses
            .pop_front()
            .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
    }
}

// Check all plausible roots, including markers above the mapped directory.
// Only inspect directory entries. Never parse Git pointers or native files.
fn restore_roots_trusted(cwd: &Path, config: &Value) -> Option<bool> {
    if !cwd.is_absolute() || !cwd.is_dir() {
        return None;
    }
    let mut markers = vec![".git"];
    for value in config.get("project_root_markers")?.as_array()? {
        let marker = value.as_str()?;
        if Path::new(marker).file_name()?.to_str()? != marker {
            return None;
        }
        if marker != ".git" {
            markers.push(marker);
        }
    }
    for dir in cwd.ancestors() {
        let local = (dir == cwd).then_some(".codex");
        for marker in markers.iter().copied().chain(local) {
            match dir.join(marker).symlink_metadata() {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => return None,
                // A linked worktree can resolve to a different trust root.
                Ok(meta) if meta.is_symlink() || (marker == ".git" && !meta.is_dir()) => {
                    return None
                }
                Ok(_) => {}
            }
            if config["projects"][dir.to_str()?]["trust_level"] != "trusted" {
                return Some(false);
            }
        }
    }
    Some(true)
}

pub mod capture;

#[test]
fn archive_requires_a_bound_receipt_without_replay() {
    for (archive, reply) in [
        (true, None),
        (false, Some(json!({"thread":{"id":"other"}}))),
        (true, Some(Value::Null)),
    ] {
        let mut host = Scripted::default();
        host.responses
            .push_back(json!({"id":0,"result":{"userAgent":"codex/0.180.0"}}));
        if let Some(value) = reply {
            host.responses.push_back(json!({"id":1,"result":value}))
        }
        let sent = host.sent.clone();
        let client = Client::connect_restore(host).unwrap();
        assert!(client.set_archived("target", archive).is_none());
        let calls = sent.borrow();
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2]["params"], json!({"threadId":"target"}));
    }
}
