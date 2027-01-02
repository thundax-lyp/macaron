//! Trusted native launcher only. One loopback stream per decision context.
use crate::{
    parent::Parent,
    session::{Operation, Request, Scope, Session},
};
use macaron_runtime::local::LockMode;
use macaron_runtime::{
    provider::{Access as NativeAccess, Session as NativeSession},
    setup::{self, Outcome},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub(crate) use macaron_runtime::setup::comparison_key as key;

pub struct Local {
    pub host: crate::in_process::Host,
    pub home: PathBuf,
    pub source: PathBuf,
    pub program: PathBuf,
    pub target: PathBuf,
}
use macaron_runtime::config::recent::StatusGrant;
pub struct Server {
    status: Option<(StatusGrant, Instant)>,
    listener: TcpListener,
    session: Session,
    parent: Parent,
    local: Local,
    ttl: Duration,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    rpc: Rpc,
    host: String,
    origin: String,
    token: String,
}
#[derive(Deserialize)]
struct Rpc {
    jsonrpc: String,
    id: u64,
    #[serde(flatten)]
    call: Call,
}
#[derive(Deserialize)]
#[serde(tag = "method", content = "params", deny_unknown_fields)]
enum Call {
    Initialize {
        version: u32,
    },
    Doctor {
        #[serde(default)]
        probe: bool,
    },
    Preview {},
    Capacity {},
    Status {
        offline: bool,
    },
    List {
        cursor: Option<String>,
    },
    Bind {
        project: String,
        root: String,
    },
    Decide {
        confirmation: String,
        choice: String,
    },
}
enum Plan {
    Save,
    Bind(String, String),
}
struct Pending {
    plan: Plan,
    core: String,
    ticket: String,
    issued: Instant,
}
#[derive(Default)]
struct Context {
    ready: bool,
    pending: Option<Pending>,
}
const INVALID: &str = "请重新核对本机配置与项目选择。";
fn random() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("random"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
impl Server {
    /// Pass address and secret privately to the native client. Never log the tuple.
    pub fn bind(local: Local, parent: Parent) -> io::Result<(Self, SocketAddr, String)> {
        Self::listen(local, parent, None)
    }
    pub fn bind_status(local: Local, parent: Parent) -> io::Result<(Self, SocketAddr, String)> {
        let grant = StatusGrant::issue(local.host.platform, &local.home)
            .ok_or(io::ErrorKind::PermissionDenied)?;
        Self::listen(local, parent, Some((grant, Instant::now())))
    }
    fn listen(
        local: Local,
        parent: Parent,
        status: Option<(StatusGrant, Instant)>,
    ) -> io::Result<(Self, SocketAddr, String)> {
        use Operation::*;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let secret = random()?;
        let session = Session::new(
            addr,
            secret.clone(),
            Scope::Service,
            if status.is_some() {
                vec![Handshake, OfflineStatus]
            } else {
                vec![
                    Handshake,
                    Doctor,
                    PreviewConfig,
                    Capacity,
                    ListProjects,
                    SelectProject,
                    Decide,
                ]
            },
        )
        .map_err(|_| io::ErrorKind::PermissionDenied)?;
        Ok((
            Self {
                status,
                listener,
                session,
                parent,
                local,
                ttl: Duration::from_secs(300),
            },
            addr,
            secret,
        ))
    }
    pub fn limit_confirmation_age(&mut self, age: Duration) {
        self.ttl = self.ttl.min(age)
    }
    /// Caller owns the accept loop and shuts down the listener on parent EOF.
    pub fn serve_one(&self) -> io::Result<()> {
        let (mut reader, peer) = accept_local(&self.listener)?;
        let mut context = Context::default();
        loop {
            let Some(line) = read_frame(&mut reader)? else {
                return Ok(());
            };
            let Some(_permit) = self.parent.admit() else {
                return Ok(());
            };
            let Ok(frame) = serde_json::from_slice::<Frame>(&line) else {
                return Ok(());
            };
            let operation = match frame.rpc.call {
                Call::Initialize { .. } => Operation::Handshake,
                Call::Status { .. } => Operation::OfflineStatus,
                Call::Doctor { .. } => Operation::Doctor,
                Call::Preview {} => Operation::PreviewConfig,
                Call::Capacity {} => Operation::Capacity,
                Call::List { .. } => Operation::ListProjects,
                Call::Bind { .. } => Operation::SelectProject,
                Call::Decide { .. } => Operation::Decide,
            };
            let request = request_source(peer, &frame.host, &frame.origin, &frame.token);
            if frame.rpc.jsonrpc != "2.0" {
                return Ok(());
            }
            let mut guard = None;
            let Ok(result) = self.session.dispatch(&request, operation, |_| {
                if let Some((grant, start)) = &self.status {
                    if start.elapsed() >= self.ttl {
                        return Err(INVALID);
                    }
                    if matches!(frame.rpc.call, Call::Status { offline: true }) && context.ready {
                        return grant
                            .read(self.local.host.platform, &self.local.home, &mut guard)
                            .ok_or(INVALID);
                    }
                    if StatusGrant::issue(self.local.host.platform, &self.local.home).as_ref()
                        != Some(grant)
                    {
                        return Err(INVALID);
                    }
                }
                self.local.run(&mut context, frame.rpc.call, self.ttl)
            }) else {
                return Ok(());
            };
            let reply = match result {
                Ok(v) => json!({"jsonrpc":"2.0","id":frame.rpc.id,"result":v}),
                Err(message) => {
                    json!({"jsonrpc":"2.0","id":frame.rpc.id,"error":{"code":-32000,"message":message}})
                }
            };
            writeln!(reader.get_mut(), "{reply}")?;
        }
    }
}
type ResultOf<T> = Result<T, &'static str>;
impl Local {
    fn client(&self) -> ResultOf<NativeSession> {
        (self.host.platform.files.private_path)(
            &self.source,
            (self.host.platform.files.effective_uid)(),
            true,
        )
        .ok_or(INVALID)?;
        if !self.program.is_absolute() {
            return Err(INVALID);
        }
        (self.host.connect)(&self.program, &self.source, NativeAccess::Capture)
            .ok()
            .flatten()
            .ok_or(INVALID)
    }
    fn apply(&self, plan: &Plan, answer: Option<&str>) -> ResultOf<Outcome> {
        let access = setup::Access {
            platform: self.host.platform,
            connection: self.host.connection.as_ref(),
        };
        match plan {
            Plan::Save => setup::configure(
                access,
                &self.home,
                &self.source,
                Some(&self.target),
                answer,
                key,
            ),
            Plan::Bind(project, root) => {
                setup::bind_project_at(access, &self.home, Some(&self.target), key, answer, || {
                    let client = self.client()?;
                    let mut cursor = None;
                    loop {
                        let page = client
                            .projects(self.source.to_str().ok_or(INVALID)?, 100, cursor.as_deref())
                            .map_err(|_| INVALID)?;
                        if let Some(p) = page.items.into_iter().find(|p| &p.id == project) {
                            if !setup::matches_root(self.host.platform, &p.roots, root) {
                                return Err(INVALID);
                            }
                            return Ok((self.source.clone(), p));
                        }
                        cursor = Some(page.next.ok_or(INVALID)?);
                    }
                })
            }
        }
    }
    fn run(&self, ctx: &mut Context, call: Call, ttl: Duration) -> ResultOf<Value> {
        if !ctx.ready {
            if matches!(call, Call::Initialize { version: 1 }) {
                ctx.ready = true;
                return Ok(json!({"version":1}));
            }
            return Err(INVALID);
        }
        // Competing proposals, confirmations and cancellations must not consume
        // either the connection ticket or the saved binding proposal.
        let binding = match &call {
            Call::Bind { .. } => true,
            Call::Decide { confirmation, .. } => ctx.pending.as_ref().is_some_and(|p| {
                matches!(p.plan, Plan::Bind(..))
                    && p.ticket == *confirmation
                    && p.issued.elapsed() < ttl
            }),
            _ => false,
        };
        let _task = if binding {
            match setup::writer::acquire(self.host.platform, &self.home, &self.source) {
                Ok(guards) => Some(guards),
                Err(e) => {
                    if macaron_runtime::restore::configured_root(self.host.platform, &self.home)
                        .as_deref()
                        != Some(&self.target)
                    {
                        return Err(INVALID);
                    }
                    return Ok(crate::in_process::writer_result(e));
                }
            }
        } else {
            None
        };
        let plan = match call {
            Call::Initialize { .. } | Call::Status { .. } => return Err(INVALID),
            Call::Doctor { probe } => {
                use crate::in_process::doctor::{report, trusted_report, Service, Storage};
                let path = Some(self.home.as_path());
                return Ok(if probe {
                    trusted_report(self.host.diagnose, path, &self.program)
                } else {
                    report(path, Service::Unprobed, Storage::Unconfigured)
                });
            }
            Call::List { cursor } => {
                let page = self
                    .client()?
                    .projects(self.source.to_str().ok_or(INVALID)?, 100, cursor.as_deref())
                    .map_err(|_| INVALID)?;
                let items: Vec<_> = page
                    .items
                    .into_iter()
                    .map(|p| json!({"id":p.id,"name":p.name,"roots":p.roots,"threadCount":null}))
                    .collect();
                return Ok(json!({"items":items,"nextCursor":page.next}));
            }
            Call::Capacity {} => {
                return macaron_runtime::setup::capacity(
                    self.host.platform,
                    &self.home,
                    &self.source,
                    &self.target,
                )
                .ok_or(INVALID)
            }
            Call::Preview {} => Plan::Save,
            Call::Bind { project, root } => Plan::Bind(project, root),
            Call::Decide {
                confirmation,
                choice,
            } => {
                let p = ctx.pending.take().ok_or(INVALID)?;
                if p.ticket != confirmation || p.issued.elapsed() >= ttl {
                    return Err(INVALID);
                }
                let action = match p.plan {
                    Plan::Save => "save",
                    Plan::Bind(..) => "bind",
                };
                if choice == "cancel" {
                    if action == "bind" {
                        match self.apply(&p.plan, Some(&format!("{}=cancel", p.core))) {
                            Err("已暂缓绑定，原确认项已失效。") => (),
                            Err(e) => return Err(e),
                            Ok(_) => return Err(INVALID),
                        }
                    }
                    return Ok(json!({"cancelled":true}));
                }
                if choice != action {
                    return Err(INVALID);
                }
                return match self.apply(&p.plan, Some(&format!("{}={action}", p.core)))? {
                    Outcome::Saved(data) => Ok(data),
                    _ => Err(INVALID),
                };
            }
        };
        ctx.pending = None;
        let issued = Instant::now();
        let ticket = random().map_err(|_| INVALID)?;
        match self.apply(&plan, None)? {
            Outcome::Candidate(core) => {
                let value = match &plan {
                    Plan::Save => {
                        json!({"confirmation":ticket,"target":self.target,"redaction":"mask","question":format!("{}确认初始化空目录并保存身份？", macaron_runtime::setup::STORAGE_WARNING),"options":["save","cancel"]})
                    }
                    Plan::Bind(project, root) => {
                        json!({"confirmation":ticket,"target":self.target,"project":project,"root":root,"question":"确认绑定为默认遮盖备份范围？不授权采集。","options":["bind","cancel"]})
                    }
                };
                ctx.pending = Some(Pending {
                    plan,
                    core,
                    ticket,
                    issued,
                });
                Ok(value)
            }
            Outcome::Saved(data) => Ok(data),
            _ => Err(INVALID),
        }
    }
}
pub mod data;

fn accept_local(
    listener: &TcpListener,
) -> io::Result<(BufReader<std::net::TcpStream>, SocketAddr)> {
    let (socket, peer) = listener.accept()?;
    socket.set_read_timeout(Some(Duration::from_secs(300)))?;
    socket.set_write_timeout(Some(Duration::from_secs(10)))?;
    Ok((BufReader::new(socket), peer))
}
fn read_frame(reader: &mut BufReader<std::net::TcpStream>) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    reader.by_ref().take(65537).read_until(b'\n', &mut line)?;
    Ok((line.len() <= 65536 && line.last() == Some(&b'\n')).then_some(line))
}
fn request_source<'a>(
    peer: SocketAddr,
    host: &'a str,
    origin: &'a str,
    token: &'a str,
) -> Request<'a> {
    Request {
        peer: peer.ip(),
        host,
        origin,
        token,
    }
}
pub mod model;
