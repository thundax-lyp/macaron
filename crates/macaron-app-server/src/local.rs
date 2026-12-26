//! Trusted native launcher only. One loopback stream per decision context.
use crate::{
    parent::Parent,
    session::{Operation, Request, Scope, Session},
};
#[cfg(windows)]
use macaron_core::local::ntfs;
use macaron_core::{
    objects::ObjectRef,
    provider::{Client, StdioServer},
    setup::{self, Outcome},
};
use serde::Deserialize;
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[cfg(windows)]
pub(crate) fn private(p: &Path, _: u32, dir: bool) -> Option<()> {
    ntfs::private(p, dir)
}
#[cfg(unix)]
fn private(path: &Path, uid: u32, dir: bool) -> Option<()> {
    let m = path.symlink_metadata().ok()?;
    (m.uid() == uid
        && m.mode() & 0o077 == 0
        && if dir {
            m.is_dir() && path.canonicalize().ok()?.as_os_str() == path.as_os_str()
        } else {
            m.is_file() && m.nlink() == 1
        })
    .then_some(())
}
// Local comparison file format shared with CLI archive::key.
fn key(dir: &Path, uid: u32, new: bool, binding: &Value) -> Option<[u8; 32]> {
    let path = macaron_core::setup::comparison_path(dir, binding)?;
    let checksum = |k: &[u8]| ObjectRef::seal(&[binding.to_string().as_bytes(), k].concat()).sha256;
    if new {
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).ok()?;
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.create_new(true).write(true).open(&path).ok()?;
        file.write_all(&secret).ok()?;
        file.write_all(&checksum(&secret)).ok()?;
        file.sync_all().ok()?;
        #[cfg(unix)]
        fs::File::open(dir).ok()?.sync_all().ok()?;
    }
    private(&path, uid, false)?;
    let bytes: [u8; 64] = fs::read(path).ok()?.try_into().ok()?;
    let (secret, check) = bytes.split_at(32);
    (checksum(secret) == check).then_some(secret.try_into().ok()?)
}

pub struct Local {
    pub home: PathBuf,
    pub source: PathBuf,
    pub program: PathBuf,
    pub target: PathBuf,
}
pub struct Server {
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
    Preview {},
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
        use Operation::*;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let secret = random()?;
        let session = Session::new(
            addr,
            secret.clone(),
            Scope::Service,
            vec![
                Handshake,
                PreviewConfig,
                ListProjects,
                SelectProject,
                Decide,
            ],
        )
        .map_err(|_| io::ErrorKind::PermissionDenied)?;
        Ok((
            Self {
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
        let (socket, peer) = self.listener.accept()?;
        socket.set_read_timeout(Some(Duration::from_secs(300)))?;
        socket.set_write_timeout(Some(Duration::from_secs(10)))?;
        let mut reader = BufReader::new(socket);
        let mut context = Context::default();
        loop {
            let mut line = Vec::new();
            reader.by_ref().take(65537).read_until(b'\n', &mut line)?;
            if line.len() > 65536 || line.last() != Some(&b'\n') {
                return Ok(());
            }
            let Some(_permit) = self.parent.admit() else {
                return Ok(());
            };
            let Ok(frame) = serde_json::from_slice::<Frame>(&line) else {
                return Ok(());
            };
            let operation = match frame.rpc.call {
                Call::Initialize { .. } => Operation::Handshake,
                Call::Preview {} => Operation::PreviewConfig,
                Call::List { .. } => Operation::ListProjects,
                Call::Bind { .. } => Operation::SelectProject,
                Call::Decide { .. } => Operation::Decide,
            };
            let request = Request {
                peer: peer.ip(),
                host: &frame.host,
                origin: &frame.origin,
                token: &frame.token,
            };
            if frame.rpc.jsonrpc != "2.0" {
                return Ok(());
            }
            let Ok(result) = self.session.dispatch(&request, operation, |_| {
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
    fn client(&self) -> ResultOf<Client<StdioServer>> {
        // SAFETY: geteuid has no pointer arguments.
        #[cfg(windows)]
        private(&self.source, 0, true).ok_or(INVALID)?;
        #[cfg(unix)]
        private(&self.source, unsafe { libc::geteuid() }, true).ok_or(INVALID)?;
        if !self.program.is_absolute() {
            return Err(INVALID);
        }
        Client::connect_capture(
            StdioServer::spawn(&self.program, &self.source).map_err(|_| INVALID)?,
        )
        .map_err(|_| INVALID)
    }
    fn apply(&self, plan: &Plan, answer: Option<&str>) -> ResultOf<Outcome> {
        match plan {
            Plan::Save => {
                setup::configure(&self.home, &self.source, Some(&self.target), answer, key)
            }
            Plan::Bind(project, root) => {
                setup::bind_project_at(&self.home, Some(&self.target), key, answer, || {
                    let client = self.client()?;
                    let mut cursor = None;
                    loop {
                        let page = client
                            .projects(self.source.to_str().ok_or(INVALID)?, 100, cursor.as_deref())
                            .map_err(|_| INVALID)?;
                        if let Some(p) = page.items.into_iter().find(|p| &p.id == project) {
                            if !setup::matches_root(&p.roots, root) {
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
        let plan = match call {
            Call::Initialize { .. } => return Err(INVALID),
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
                        json!({"confirmation":ticket,"target":self.target,"encrypted":false,"redaction":"mask","question":"推荐加密。明文可能暴露敏感内容，确认初始化空目录并保存身份？","options":["save","cancel"]})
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
