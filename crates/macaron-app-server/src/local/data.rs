//! Native-only issuance. No wire method upgrades a configuration connection.
use super::*;
use macaron_runtime::{
    backup::formal::Selection, query as history, query::offline::Binding, sync::sources::Policy,
};
use serde_json::value::RawValue;
use std::collections::BTreeMap;
#[derive(Clone, Copy)]
pub enum Access {
    Publish,
    Read,
    Both,
    SyncPreview,
    RestoreCandidates,
    Sync,
    Sources,
}
enum Issued {
    Project(Binding),
    DefaultPreview(Box<Policy>),
}
impl Issued {
    fn project(&self) -> Option<&Binding> {
        match self {
            Self::Project(binding) => Some(binding),
            Self::DefaultPreview(_) => None,
        }
    }
}
pub struct DataServer {
    listener: TcpListener,
    session: Session,
    parent: Parent,
    local: Local,
    project: String,
    binding: Issued,
    search_scope: BTreeMap<String, Binding>,
    expires: Instant,
    access: Access,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    host: String,
    origin: String,
    token: String,
    rpc: Message,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Message {
    jsonrpc: String,
    id: u64,
    method: String,
    params: Box<RawValue>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hello {
    version: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    project: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    project: String,
    batch: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    project: String,
    batch: String,
    choice: String,
    reading: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Consent {
    #[serde(
        default,
        rename = "sourceDeviceIds",
        deserialize_with = "explicit_list"
    )]
    sources: Option<Vec<String>>,
    project: String,
    confirmation: Option<String>,
    choice: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Search {
    #[serde(default, rename = "projectIds", deserialize_with = "explicit_list")]
    projects: Option<Vec<String>>,
    #[serde(
        default,
        rename = "sourceDeviceIds",
        deserialize_with = "explicit_list"
    )]
    sources: Option<Vec<String>>,
    project: String,
    #[serde(alias = "snapshotId")]
    snapshot: Option<String>,
    #[serde(alias = "threadId")]
    thread: Option<String>,
    #[serde(rename = "searchTerm")]
    term: Option<String>,
    since: Option<String>,
    until: Option<String>,
    revision: Option<String>,

    limit: Option<u8>,
    cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    project: String,
    snapshot: Option<String>,
    thread: Option<String>,
    turn: Option<String>,
    limit: Option<u8>,
    cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct FixedCandidates {
    project: String,
    snapshot: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SyncParams {
    project: String,
    #[serde(default, deserialize_with = "explicit_list")]
    source_device_ids: Option<Vec<String>>,
    confirmation: Option<String>,
    choice: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Preview {
    project: String,
    #[serde(default, deserialize_with = "explicit_list")]
    source_device_ids: Option<Vec<String>>,
}
fn explicit_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<String>>, D::Error> {
    Vec::deserialize(d).map(Some)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sources {
    project: String,
    changes: macaron_runtime::sync::sources::Changes,
    confirmation: Option<String>,
    choice: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RestorePreview {
    limit: Option<u8>,
    cursor: Option<String>,
    project: String,
    from: Option<String>,
    snapshot: Option<String>,
    #[serde(default)]
    mappings: Vec<[String; 2]>,
}
struct PendingData {
    batch: String,
    read: Option<String>,
    issued: Instant,
}
impl DataServer {
    pub fn bind(
        local: Local,
        parent: Parent,
        project: String,
        access: Access,
        lifetime: Duration,
    ) -> io::Result<(Self, SocketAddr, String)> {
        let dir = local.home.join(".macaron");
        let binding = if matches!(access, Access::SyncPreview) && project == "default" {
            Policy::pin_default_preview(local.host.platform, &dir, &local.target)
                .map(Box::new)
                .map(Issued::DefaultPreview)
        } else {
            Binding::pin(local.host.platform, &dir, &project, &local.target).map(Issued::Project)
        }
        .ok_or(io::ErrorKind::PermissionDenied)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let token = random()?;
        let mut grants = vec![Operation::Handshake];
        if !matches!(access, Access::Read) {
            grants.push(Operation::RunTask)
        }
        if matches!(access, Access::Read | Access::Both) {
            grants.push(Operation::ReadHistory)
        }
        let session = Session::new(addr, token.clone(), Scope::Service, grants)
            .map_err(|_| io::ErrorKind::PermissionDenied)?;
        Ok((
            Self {
                listener,
                session,
                parent,
                local,
                project,
                binding,
                search_scope: BTreeMap::new(),
                access,
                expires: Instant::now() + lifetime.min(Duration::from_secs(300)),
            },
            addr,
            token,
        ))
    }
    /// Search-only credentials. The wire request can narrow but never extend this set.
    pub fn bind_search(
        local: Local,
        parent: Parent,
        projects: &[String],
        lifetime: Duration,
    ) -> io::Result<(Self, SocketAddr, String)> {
        let primary = projects.first().ok_or(io::ErrorKind::InvalidInput)?;
        let (mut server, addr, token) =
            Self::bind(local, parent, primary.clone(), Access::Read, lifetime)?;
        for id in projects {
            let b = Binding::pin(
                server.local.host.platform,
                &server.local.home.join(".macaron"),
                id,
                &server.local.target,
            )
            .ok_or(io::ErrorKind::PermissionDenied)?;
            server.search_scope.insert(id.clone(), b);
        }
        Ok((server, addr, token))
    }
    pub fn serve_one(&self) -> io::Result<()> {
        let (mut reader, peer) = accept_local(&self.listener)?;
        let mut ready = false;
        let channel = random()?;
        let mut pending = None;
        let mut consent: Option<String> = None;
        let dir = self.local.home.join(".macaron");
        loop {
            let Some(line) = read_frame(&mut reader)? else {
                return Ok(());
            };
            let Some(_permit) = self.parent.admit() else {
                return Ok(());
            };
            let Ok(frame) = serde_json::from_slice::<Envelope>(&line) else {
                return Ok(());
            };
            let msg = frame.rpc;
            let method = msg.method.as_str();
            let Some(op) = self.operation(method, ready) else {
                return Ok(());
            };
            let request = request_source(peer, &frame.host, &frame.origin, &frame.token);
            if msg.jsonrpc != "2.0"
                || !msg.params.get().starts_with('{')
                || self.session.dispatch(&request, op, |_| ()).is_err()
                || Instant::now() >= self.expires
            {
                return Ok(());
            }
            let mut lock = None;
            let result = (|| {
                if method != "RestorePreview"
                    && (op == Operation::ReadHistory
                        || matches!(
                            method,
                            "Batch" | "Sources" | "SyncPreview" | "SyncDiff" | "RestoreCandidates"
                        ))
                {
                    let mode = if matches!(method, "Batch" | "Sources") {
                        LockMode::Exclusive
                    } else {
                        LockMode::Shared
                    };
                    lock = Some((self.local.host.platform.files.try_directory_lock)(
                        &dir, mode,
                    )?);
                }
                match &self.binding {
                    Issued::Project(b) => b.check(self.local.host.platform, &dir, &self.project)?,
                    Issued::DefaultPreview(p) => {
                        p.current(self.local.host.platform, &dir).then_some(())?
                    }
                }
                if method == "Initialize" {
                    let hello: Hello = serde_json::from_str(msg.params.get()).ok()?;
                    ready = hello.version == 1;
                    return ready.then(|| json!({"version":1}));
                }

                if !self.search_scope.is_empty() && !matches!(method, "Search" | "thread/search") {
                    return None;
                }
                if method == "Sources" {
                    let c: Sources = serde_json::from_str(msg.params.get()).ok()?;
                    if c.project != self.project {
                        return None;
                    }
                    let answer = match (&c.confirmation, &c.choice) {
                        (None, None) => None,
                        (Some(a), Some(b)) => Some((a.as_str(), b.as_str())),
                        _ => return None,
                    };
                    return macaron_runtime::sync::sources::manage(
                        self.local.host.platform,
                        &dir,
                        Some((&self.local.target, &channel)),
                        &c.changes,
                        false,
                        answer,
                    );
                }
                if method == "Sync" {
                    use macaron_runtime::sync::sources;
                    let p: SyncParams = serde_json::from_str(msg.params.get()).ok()?;
                    if p.project != self.project
                        || p.source_device_ids
                            .iter()
                            .flatten()
                            .any(|s| !sources::valid_device_id(s))
                    {
                        return None;
                    }
                    let answers = match (&p.confirmation, &p.choice) {
                        (None, None) => vec![],
                        (Some(a), Some(b)) => vec![(a.as_str(), b.as_str())],
                        _ => return None,
                    };
                    let ids = p
                        .source_device_ids
                        .as_ref()
                        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>());
                    let l = &self.local;
                    return macaron_runtime::sync::Sync {
                        log: l.host.log,
                        connection: l.host.connection.clone(),
                        home: &l.home,
                        source: &l.source,
                        project: Some(&self.project),
                        from: ids.as_deref(),
                        recover_thread: None,
                        channel: &channel,
                        binding: self.binding.project(),
                    }
                    .execute(l.host.platform, &answers, |write| {
                        if !write {
                            return l.client().ok();
                        }
                        if !l.program.is_absolute() {
                            return None;
                        }
                        (l.host.connect)(&l.program, &l.source, NativeAccess::Restore)
                            .ok()
                            .flatten()
                    })
                    .filter(|v| serde_json::to_vec(v).is_ok_and(|b| b.len() <= 65536 - 80));
                }
                if matches!(method, "SyncPreview" | "SyncDiff" | "RestoreCandidates") {
                    if method == "SyncDiff" {
                        #[derive(Deserialize)]
                        #[serde(deny_unknown_fields, rename_all = "camelCase")]
                        struct Diff {
                            project: String,
                            #[serde(default, deserialize_with = "explicit_list")]
                            source_device_ids: Option<Vec<String>>,
                            limit: Option<usize>,
                            cursor: Option<String>,
                        }
                        let p: Diff = serde_json::from_str(msg.params.get()).ok()?;
                        if p.project != self.project
                            || p.source_device_ids
                                .iter()
                                .flatten()
                                .any(|id| !macaron_runtime::sync::sources::valid_device_id(id))
                        {
                            return None;
                        }
                        let ids = p
                            .source_device_ids
                            .as_ref()
                            .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>());
                        let v = macaron_runtime::sync::sources::diff(
                            self.local.host.platform,
                            &dir,
                            &self.local.source,
                            &self.project,
                            ids.as_deref(),
                            (p.limit.unwrap_or(20), p.cursor.as_deref()),
                            || self.local.client().ok(),
                        )?;
                        let frame = json!({"jsonrpc":"2.0","id":msg.id,"result":v});
                        return (serde_json::to_vec(&frame).ok()?.len() < 65536).then_some(v);
                    }
                    let (p, fixed) = match serde_json::from_str::<Preview>(msg.params.get()) {
                        Ok(p) => (p, None),
                        Err(_) if method == "RestoreCandidates" => {
                            let f: FixedCandidates = serde_json::from_str(msg.params.get()).ok()?;
                            (
                                Preview {
                                    project: f.project,
                                    source_device_ids: None,
                                },
                                Some(f.snapshot),
                            )
                        }
                        _ => return None,
                    };
                    if p.project != self.project {
                        return None;
                    }
                    let ids = p.source_device_ids;
                    if ids
                        .iter()
                        .flatten()
                        .any(|v| !macaron_runtime::sync::sources::valid_device_id(v))
                    {
                        return None;
                    }
                    let refs = ids
                        .as_ref()
                        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>());
                    if method == "RestoreCandidates" {
                        let v = macaron_runtime::sync::sources::candidates::preview(
                            self.local.host.platform,
                            &dir,
                            &self.local.source,
                            Some(&[&self.project]),
                            refs.as_deref(),
                            fixed.as_deref(),
                        )?;
                        let frame = json!({"jsonrpc":"2.0","id":msg.id,"result":v});
                        return (serde_json::to_vec(&frame).ok()?.len() < 65536).then_some(v);
                    }
                    return macaron_runtime::sync::sources::preview(
                        self.local.host.platform,
                        &dir,
                        &self.local.source,
                        Some(&[&self.project]),
                        refs.as_deref(),
                        || self.local.client().ok(),
                    )
                    .filter(|v| {
                        serde_json::to_vec(v).is_ok_and(|bytes| bytes.len() <= 65536 - 80)
                    });
                }
                if method == "RestorePreview" {
                    let p: RestorePreview = serde_json::from_str(msg.params.get()).ok()?;
                    if p.project != self.project {
                        return None;
                    }
                    let map: Vec<_> = p
                        .mappings
                        .iter()
                        .map(|[from, to]| (p.project.as_str(), Some(from.as_str()), to.as_str()))
                        .collect();
                    let local = &self.local;
                    return macaron_runtime::restore::ProjectRestore {
                        platform: self.local.host.platform,
                        connection: local.host.connection.clone(),
                        home: &local.home,
                        host: &local.source,
                        root: &local.target,
                        from_default: true,
                        device: p.from.as_deref(),
                        snapshot: p.snapshot.as_deref(),
                        project: Some(&p.project),
                        source_scope: None,
                        map: &map,
                    }
                    .rpc_preview(
                        self.binding.project()?,
                        p.limit.unwrap_or(20),
                        p.cursor.as_deref(),
                        || local.client().ok(),
                    );
                }
                if op == Operation::ReadHistory {
                    if matches!(
                        method,
                        "Search" | "Occurrences" | "thread/search" | "thread/searchOccurrences"
                    ) {
                        return self.search(
                            line.len() + 20 - msg.id.to_string().len(),
                            &dir,
                            method,
                            serde_json::from_str(msg.params.get()).ok()?,
                        );
                    }
                    return self.page(&dir, method, serde_json::from_str(msg.params.get()).ok()?);
                }
                if method == "Consent" {
                    let c: Consent = serde_json::from_str(msg.params.get()).ok()?;
                    if c.project != self.project
                        || pending.is_some()
                        || c.sources
                            .as_ref()
                            .is_some_and(|ids| ids.is_empty() || c.confirmation.is_some())
                    {
                        return None;
                    }
                    return match (c.confirmation, c.choice) {
                        (None, None) if consent.is_none() => {
                            let q = self.binding.project()?.consent_sources(
                                self.local.host.platform,
                                &dir,
                                &self.project,
                                None,
                                c.sources.as_deref(),
                                |v| {
                                    json!({"jsonrpc":"2.0","id":msg.id,"result":v})
                                        .to_string()
                                        .len()
                                        < 65536
                                },
                            )?;
                            consent = q["confirmations"][0]["id"].as_str().map(String::from);
                            Some(q)
                        }
                        (Some(id), Some(choice)) if consent.as_ref() == Some(&id) => {
                            consent = None;
                            self.binding.project()?.consent(
                                self.local.host.platform,
                                &dir,
                                &self.project,
                                Some((&id, &choice)),
                            )
                        }
                        _ => None,
                    };
                }
                if method == "Backup" && consent.is_some() {
                    return None;
                }
                self.task(&dir, method, msg.params.get(), &mut pending)
            })();
            let reply = match result {
                Some(v) => json!({"jsonrpc":"2.0","id":msg.id,"result":v}),
                None => {
                    json!({"jsonrpc":"2.0","id":msg.id,"error":{"code":-32000,"message":"无法核实请求或结果，请核对授权。发布结果未知时先查批次。"}})
                }
            };
            writeln!(reader.get_mut(), "{reply}")?;
            drop(lock);
        }
    }
    fn task(
        &self,
        dir: &Path,
        method: &str,
        params: &str,
        pending: &mut Option<PendingData>,
    ) -> Option<Value> {
        let mut answers = vec![];
        let (p, a);
        match method {
            "Batch" => {
                let b: Batch = serde_json::from_str(params).ok()?;
                if b.project != self.project {
                    return None;
                }
                return self.binding.project()?.batch(
                    self.local.host.platform,
                    self.local.host.log,
                    dir,
                    &self.project,
                    &b.batch,
                );
            }
            "Backup" => {
                let project: Project = serde_json::from_str(params).ok()?;
                if project.project != self.project || pending.is_some() {
                    return None;
                }
            }
            "Confirm" => {
                a = serde_json::from_str::<Answer>(params).ok()?;
                p = pending.take()?;
                if a.project != self.project
                    || a.batch != p.batch
                    || p.issued.elapsed() >= Duration::from_secs(300)
                    || !matches!(a.choice.as_str(), "mask" | "cancel" | "defer")
                {
                    return None;
                }
                answers.push((p.batch.as_str(), a.choice.as_str()));
                if let Some(choice) = a.reading.as_deref() {
                    if !matches!(self.access, Access::Both)
                        || !matches!(choice, "grant" | "cancel" | "defer")
                    {
                        return None;
                    }
                    answers.push((p.read.as_deref()?, choice));
                }
            }
            _ => return None,
        }
        let local = &self.local;
        let selection = Selection {
            platform: self.local.host.platform,
            log: local.host.log,
            connection: local.host.connection.clone(),
            home: &local.home,
            source: &local.source,
            sync: &self.project,
            key,
        };
        let mut report = selection.execute(
            || local.client().ok(),
            &answers,
            None,
            Some(self.binding.project()?),
            matches!(self.access, Access::Both),
        )?;
        if let Some(q) = report.get_mut("confirmations") {
            let questions = q.as_array_mut()?;

            let batch = questions.first()?["id"].as_str()?.to_owned();
            let read = questions
                .get(1)
                .and_then(|v| v["id"].as_str())
                .map(String::from);
            *pending = Some(PendingData {
                batch: batch.clone(),
                read,
                issued: Instant::now(),
            });
            report["data"]["batch"] = json!(batch);
        }
        Some(report)
    }

    fn search(&self, frame_len: usize, dir: &Path, method: &str, p: Search) -> Option<Value> {
        let occurrences = matches!(method, "Occurrences" | "thread/searchOccurrences");
        if p.project != self.project
            || p.thread.is_some() != occurrences
            || (!occurrences && p.revision.is_some())
        {
            return None;
        }
        let size = p.limit.unwrap_or(20).to_string();
        let mut options = BTreeMap::from([("limit", vec![size.as_str()])]);

        if self.search_scope.is_empty() {
            if p.projects.is_some() || p.sources.is_some() {
                return None;
            }
            options.insert("snapshot", vec![p.snapshot.as_deref()?]);
        } else {
            if p.snapshot.is_some() || occurrences {
                return None;
            }
            for (name, values) in [("project", &p.projects), ("from", &p.sources)] {
                if let Some(ids) = values {
                    if ids.is_empty() {
                        return None;
                    }
                    options.insert(name, ids.iter().map(String::as_str).collect());
                }
            }
        }
        if let Some(cursor) = p.cursor.as_deref() {
            options.insert("cursor", vec![cursor]);
        }
        if let Some(revision) = p.revision.as_deref() {
            options.insert("revision", vec![revision]);
        }
        let mut ids = Vec::new();
        if let Some(thread) = p.thread.as_deref() {
            ids.push(thread)
        }
        ids.push(p.term.as_deref()?);
        let req = history::Request {
            positional: &ids,
            options: &options,
            since: match &p.since {
                Some(t) => Some(history::search_time(t)?),
                None => None,
            },
            until: match &p.until {
                Some(t) => Some(history::search_time(t)?),
                None => None,
            },
        };
        if !self.search_scope.is_empty() {
            let report = macaron_runtime::query::offline::search(
                self.local.host.platform,
                dir,
                Some(&self.search_scope),
                &req,
            )?;
            if let Some(next) = report["data"]["nextCursor"].as_str() {
                // Replace an old token, reserve the cursor field and up to 20 digits for the next RPC id.
                let old = p.cursor.as_deref().map_or(0, |c| c.len() + 12);
                if frame_len - old + next.len() + 12 > 65536 {
                    return Some(
                        json!({"success":false,"error":"续页请求超出帧限制，请缩小检索范围。"}),
                    );
                }
            }
            return Some(report);
        }
        self.binding.project()?.read_page(
            self.local.host.platform,
            dir,
            &self.project,
            &req,
            |view, c, device, epoch| {
                if c["syncId"] != self.project {
                    return None;
                }
                let report = history::search(&req, view, c, device, Some(epoch))?;
                (report.to_string().len() < 65000).then_some(report)
            },
        )
    }
    fn page(&self, dir: &Path, method: &str, p: Page) -> Option<Value> {
        let limit = p.limit.unwrap_or(20);
        if !(1..=100).contains(&limit)
            || p.project != self.project
            || p.snapshot.is_some() != (method != "Snapshots")
            || p.thread.is_some() != matches!(method, "Turns" | "Items")
            || p.turn.is_some() != (method == "Items")
        {
            return None;
        }
        let size = limit.to_string();
        let mut opts = BTreeMap::from([("limit", vec![size.as_str()])]);
        for (name, value) in [
            ("cursor", p.cursor.as_deref()),
            ("snapshot", p.snapshot.as_deref()),
        ] {
            if let Some(v) = value {
                opts.insert(name, vec![v]);
            }
        }
        let ids: Vec<_> = p.thread.iter().chain(&p.turn).map(String::as_str).collect();
        let req = history::Request {
            positional: &ids,
            options: &opts,
            since: None,
            until: None,
        };
        self.binding.project()?.read_page(
            self.local.host.platform,
            dir,
            &self.project,
            &req,
            |view, c, device, epoch| {
                if c["syncId"] != self.project {
                    return None;
                }
                let report = if ids.is_empty() {
                    history::list(&req, view, c, device)?
                } else {
                    history::page(&req, view, &self.project, &device.to_string(), Some(epoch))?
                };
                (report["success"] == true).then_some(report)
            },
        )
    }
}

impl DataServer {
    fn operation(&self, method: &str, ready: bool) -> Option<Operation> {
        Some(match method {
            "Initialize" if !ready => Operation::Handshake,
            "RestoreCandidates" if ready && matches!(self.access, Access::RestoreCandidates) => {
                Operation::RunTask
            }
            "Sync" if ready && matches!(self.access, Access::Sync) => Operation::RunTask,
            _ if matches!(self.access, Access::Sync) => return None,
            "SyncPreview" | "SyncDiff" if ready && matches!(self.access, Access::SyncPreview) => {
                Operation::RunTask
            }
            "Sources" if ready && matches!(self.access, Access::Sources) => Operation::RunTask,
            _ if matches!(
                self.access,
                Access::RestoreCandidates | Access::Sources | Access::SyncPreview
            ) =>
            {
                return None
            }
            "Consent" if ready && matches!(self.access, Access::Both) => Operation::RunTask,
            "Backup" | "Confirm" | "Batch" if ready => Operation::RunTask,
            "RestorePreview"
            | "Snapshots"
            | "Threads"
            | "Search"
            | "Occurrences"
            | "thread/search"
            | "thread/searchOccurrences"
            | "Turns"
            | "Items"
                if ready =>
            {
                Operation::ReadHistory
            }
            _ => return None,
        })
    }
}
