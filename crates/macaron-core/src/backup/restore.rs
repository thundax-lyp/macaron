//! Read a formal Local replica without importing the publisher's identity.
//! Completion records locate a generation. The current device ref and the
//! exact catalog prefix must independently agree with it.
pub(super) mod chain;
mod recovery;
pub(super) use recovery::KIND as ATTACHMENT_KIND;
mod succession;
pub(in crate::backup) use chain::extend;
pub mod single;
use super::*;
use crate::{
    binding::{Candidate, Choice, Policy, Root, Settings},
    contracts::{NativeThreadId, Provider},
    local::{checks::*, overlap, Local},
    provider::{Client, Transport},
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::fs::File;
use std::{
    io::Write,
    path::{Component, Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Completion {
    version: VersionRef,
    generation: usize,
    catalog: ObjectRef,
    sync: String,
    native: String,
}

pub(super) fn marker(id: &str) -> Key {
    Key::Named(format!("published-v1:{id}"))
}

pub(super) fn complete(
    store: &mut dyn ObjectStore,
    scope: &Scope,
    name: &str,
    v: &VersionRef,
) -> Option<()> {
    let Some(proof) = completion(store, scope, name, v)? else {
        return Some(());
    };
    put_checked(store, marker(&v.snapshot), &proof).ok()
}

pub(super) fn completion(
    store: &dyn ObjectStore,
    scope: &Scope,
    name: &str,
    v: &VersionRef,
) -> Option<Option<Vec<u8>>> {
    // Replaying a mask-only legacy receipt must not add a new-format marker.
    if load(store, scope, v).ok()?.publication.is_none() {
        return Some(None);
    }
    let mut c = catalog_at(store, scope, &store.read_ref(name).ok()?).ok()?;
    let generation = c.versions.iter().position(|entry| entry == v)? + 1;
    c.versions.truncate(generation);
    let catalog = ObjectRef::seal(&bytes(&c).ok()?);
    if store.get(&catalog.key()).ok()? != bytes(&c).ok()? {
        return None;
    }
    let proof = Completion {
        version: v.clone(),
        generation,
        catalog,
        sync: scope.sync_id.into(),
        native: scope.native_project.into(),
    };
    Some(Some(bytes(&proof).ok()?))
}

pub(super) fn stage_marker(
    store: &mut Local,
    c: &Catalog,
    v: &VersionRef,
    catalog: ObjectRef,
) -> Option<()> {
    let proof = Completion {
        version: v.clone(),
        generation: c.versions.len(),
        catalog,
        sync: c.sync_id.clone(),
        native: c.native_project.clone(),
    };
    put_checked(store, marker(&v.snapshot), &bytes(&proof).ok()?).ok()
}
pub(super) fn check_marker(store: &Local, c: &Catalog, v: &VersionRef) -> Option<()> {
    let p: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
    let raw = bytes(c).ok()?;
    (p.version == *v
        && p.generation == c.versions.len()
        && p.sync == c.sync_id
        && p.native == c.native_project
        && ObjectRef::seal(&raw) == p.catalog
        && store.get(&p.catalog.key()).ok()? == raw)
        .then_some(())
}

pub struct Replica<'a> {
    pub root: &'a Path,
    pub snapshot: &'a str,
    pub thread: &'a str,
}
struct Verified {
    proof: Completion,
    selection: Value,
    head: ObjectRef,
    project: ProjectInfo,
    member: Member,
    data: crate::redaction::Opened,
}
impl Replica<'_> {
    fn open(&self, dir: &Path) -> Option<(Local, Option<crate::remote::Store>)> {
        let c = read_setup(&dir.join("setup.json")).ok()?;
        if c["target"].as_str().map(Path::new) == Some(self.root) {
            if let Some(g) = crate::remote::Store::configured(&c).ok()? {
                if !crate::remote::identical(
                    &Local::open(self.root).ok()?,
                    &Local::open(g.view()).ok()?,
                ) {
                    return None;
                }
                return Some((g.snapshot(self.snapshot)?, Some(g)));
            }
        }
        Some((Local::repository(self.root, dir)?, None))
    }
    fn verify(&self, dir: &Path, purpose: Purpose) -> Option<Verified> {
        let root = self.root;
        private(root).ok()?;
        ensure_files(root).ok()?;
        let stamp = fingerprint(root).ok()?;
        Uuid::parse_str(self.snapshot).ok()?;
        let (store, _git) = self.open(dir)?;
        let p: Completion = decode(&store.get(&marker(self.snapshot)).ok()?).ok()?;
        let v = &p.version;
        if v.snapshot != self.snapshot || p.generation == 0 {
            return None;
        }
        let dataset = Uuid::parse_str(&v.dataset).ok()?;
        let (k, b) = crate::local::checks::metadata(dataset);
        let r = store.read_ref("repository").ok()?;
        if r.version != 1 || r.object != k || store.get(&k).ok()? != b {
            return None;
        }
        let scope = Scope {
            dataset: &v.dataset,
            device: Uuid::parse_str(&v.device).ok()?,
            sync_id: &p.sync,
            native_project: &p.native,
            threads: &[self.thread],
        };
        let reference = store.read_ref(&scope.name().ok()?).ok()?;
        let directory = directory::read(&store, scope.dataset, scope.device, &reference).ok()?;
        // A prior restore from another project is not a grant to create a
        // second target after a move. Stay paused until it can be reconciled.
        if !matches!(purpose, Purpose::Read | Purpose::GrantedRead) {
            for other in directory.projects.iter().filter(|c| c.sync_id != p.sync) {
                for version in &other.versions {
                    if !absent(&dir.join(format!("restore-{}", self.operation_key(version))))
                        .ok()?
                    {
                        return None;
                    }
                }
            }
        }
        let mut c = directory
            .projects
            .into_iter()
            .find(|c| c.sync_id == p.sync && c.native_project == p.native)?;
        if c.versions.get(p.generation - 1) != Some(v) {
            return None;
        }
        let head = ObjectRef::seal(&bytes(&c).ok()?);
        // A later disappearance cannot be interpreted as permission to resurrect.
        for entry in &c.versions[p.generation - 1..] {
            let s = load(&store, &scope, entry).ok()?;
            if !visible(
                s.project.archived == Some(true) && !matches!(purpose, Purpose::IncludeArchived),
                s.members.iter().any(|m| m.thread == self.thread),
                s.skipped,
                purpose,
            ) {
                return None;
            }
        }
        c.versions.truncate(p.generation);
        let prefix = bytes(&c).ok()?;
        if ObjectRef::seal(&prefix) != p.catalog || store.get(&p.catalog.key()).ok()? != prefix {
            return None;
        }
        let (project, member) = resolve(&store, &scope, v, self.thread).ok()?;
        let data =
            crate::redaction::reopen(&store, &member.receipt, &source(self.thread, self.snapshot))
                .ok()?;
        let selection = json!([stamp, p, self.thread]);
        Some(Verified {
            proof: p,
            head,
            selection,
            project,
            member,
            data,
        })
    }

    fn operation_key(&self, version: &VersionRef) -> String {
        association_key(version, self.thread)
    }
    fn read_key(&self, dir: &Path) -> Option<PathBuf> {
        crate::setup::state_path(
            dir,
            &read_setup(&dir.join("setup.json")).ok()?,
            &format!(
                "reading-{:x}",
                Sha256::digest(json!([self.snapshot, self.thread]).to_string())
            ),
        )
    }

    pub fn read(&self, dir: &Path) -> Option<(published::History, String, Uuid)> {
        self.read_media(dir).map(|(h, s, d, _)| (h, s, d))
    }
    pub fn read_media(&self, dir: &Path) -> Option<(published::History, String, Uuid, Value)> {
        let path = self.read_key(dir)?;
        let auth = read_setup(&path).ok()?;
        let sync = auth["binding"]["project"]["syncId"].as_str()?;
        let selected = &auth["selection"];
        let proof: Completion = serde_json::from_value(selected[1].clone()).ok()?;
        let setup = &auth["binding"]["setup"];
        let device = Uuid::parse_str(&proof.version.device).ok()?;
        // Local source permission and the exact reading grant are independent.
        // Exclusion controls coordination only. Never fall back after revocation.
        let policy = if setup["dataset"] == proof.version.dataset
            && setup.get("git").is_none()
            && setup.get("s3").is_none()
        {
            let current = sources::Policy::load(dir)?;
            if current.dataset() != proof.version.dataset || !current.allows(device) {
                return None;
            }
            Some(current)
        } else {
            None
        };
        let live = || {
            policy.as_ref().is_none_or(|p| p.current(dir))
                && offline::scope(dir, sync).as_ref() == Some(&auth["binding"])
                && read_setup(&path).ok().as_ref() == Some(&auth)
        };
        if !live() {
            return None;
        }
        let path = dir.join(format!("restore-{}", self.operation_key(&proof.version)));
        if !absent(&path).ok()? {
            let intent = read_setup(&path).ok()?;
            if intent.get("side").is_some() {
                let a = &intent["association"];
                if policy.is_none()
                    || a[0] != selected[1]
                    || a[1] != auth["binding"]
                    || intent["selection"] != *selected
                    || selected[0] != auth["root"]
                    || selected[2] != self.thread
                    || proof.version.snapshot != self.snapshot
                    || intent["replica"] != json!(self.root)
                {
                    return None;
                }
                if a[4] != self.thread {
                    return None;
                }
                let (history, media) = succession::read_side(dir, a, || {
                    live() && read_setup(&path).ok().as_ref() == Some(&intent)
                })?;
                return Some((history, proof.sync, device, media));
            }
        }
        if !live() || auth["root"] != json!(fingerprint(self.root).ok()?) {
            return None;
        }
        let verified = self.verify(dir, Purpose::GrantedRead)?;
        if verified.selection != auth["selection"] {
            return None;
        }
        let (store, git) = self.open(dir)?;
        let (resources, _) = resources(&verified, &store)?;
        let resources = if git.is_some() { json!([]) } else { resources };
        let p = verified.proof;
        let device = Uuid::parse_str(&p.version.device).ok()?;
        let ids = [self.thread];
        let scope = Scope {
            dataset: &p.version.dataset,
            device,
            sync_id: &p.sync,
            native_project: &p.native,
            threads: &ids,
        };
        let view = published::Published::new(&store, scope, &ids, &live);
        let report = (
            history::open(&view, self.thread, self.snapshot)?,
            p.sync,
            device,
            resources,
        );
        (live() && self.verify(dir, Purpose::GrantedRead)?.selection == verified.selection)
            .then_some(report)
    }
}

fn resources(v: &Verified, store: &dyn ObjectStore) -> Option<(Value, bool)> {
    use crate::assets::Kind;
    use base64::{engine::general_purpose::STANDARD, Engine};
    let original = v.member.original.as_ref()?;
    let records = v.data.native_candidate().ok()?;
    let super::MediaIndex::V1(index) = original.verified_media(records)? else {
        return Some((json!([]), records.iter().any(|r| !r.assets.is_empty())));
    };
    let mut grants = index.iter();
    let mut out = vec![];
    for (ordinal, r) in records.iter().enumerate() {
        for slot in 0..r.assets.len() {
            let g = &grants.next()?.0;
            let e = g.expected();
            if e.position.thread != v.member.thread {
                return None;
            }
            let bytes = media_a::read(store, r, slot, g).ok()?;
            let url = if e.position.kind == Kind::ToolBlob {
                format!(
                    "data:application/octet-stream;base64,{}",
                    STANDARD.encode(bytes)
                )
            } else {
                crate::media_restore::convert(&bytes, e.missing).ok()?
            };
            out.push(json!({"record":ordinal,"slot":slot,"kind":e.position.kind,"missing":e.missing,"blob":e.blob,"url":url}));
        }
    }
    grants
        .next()
        .is_none()
        .then_some((Value::Array(out), false))
}

fn messages(v: &Verified, media: &Value, allow_commands: bool) -> Option<Value> {
    let records = v.data.native_candidate().ok()?;
    let turns = v.member.info.turns.as_ref()?;
    if !v.data.degraded().is_empty() || turns.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    let mut ids = HashSet::new();
    let mut resources = media.as_array()?.iter();
    let mut offset = 0;
    let mut calls = HashSet::new();
    for turn in turns {
        let n = offset;
        while offset < records.len() && records[offset].event["turnId"] == turn.id {
            offset += 1;
        }
        let pair = &records[n..offset];
        if pair.len() < 2 || (!allow_commands && pair.len() != 2) {
            return None;
        }
        if turn.status != "completed"
            || !ids.insert(&turn.id)
            || pair.iter().any(|r| r.event["turnId"] != turn.id)
        {
            return None;
        }
        let user = &pair[0].event["item"];
        let assistant = &pair.last()?.event["item"];
        if user["type"] != "userMessage"
            || assistant["type"] != "agentMessage"
            || pair[1..].iter().any(|r| !r.assets.is_empty())
        {
            return None;
        }
        let mut content = vec![];
        for part in user["content"].as_array()? {
            match part["type"].as_str()? {
                "text" => content.push(json!({"type":"input_text","text":part["text"].as_str()?})),
                "image" | "localImage" => {
                    let resource = resources.next()?;
                    if resource["record"] != n {
                        return None;
                    }
                    content.push(json!({"type":"input_image","image_url":resource["url"]}))
                }
                _ => return None,
            }
        }
        let text = assistant["text"].as_str()?;
        if text.trim().is_empty()
            || content
                .iter()
                .all(|p| p["text"].as_str().is_some_and(|t| t.trim().is_empty()))
        {
            return None;
        }
        items.push(json!({"type":"message","role":"user","content":content}));
        for r in &pair[1..pair.len() - 1] {
            let tool = &r.event["item"];
            let id = tool["id"].as_str()?;
            let command = tool["command"].as_str()?;
            let output = tool["aggregatedOutput"].as_str()?;
            let exit = tool["exitCode"].as_i64()?;
            if tool["type"] != "commandExecution"
                || tool["status"] != "completed"
                || id.trim().is_empty()
                || command.trim().is_empty()
                || !calls.insert(id)
            {
                return None;
            }
            items.push(json!({"type":"function_call","call_id":id,"name":"exec_command","arguments":json!({"cmd":command}).to_string()}));
            items.push(json!({"type":"function_call_output","call_id":id,"output":json!({"exitCode":exit,"output":output}).to_string()}));
        }
        items.push(json!({"type":"message","role":"assistant","content":[{"type":"output_text","text":text}]}));
    }
    (offset == records.len() && resources.next().is_none()).then_some(())?;
    Some(Value::Array(items))
}

type Pair<'a> = (&'a str, Option<&'a str>, &'a str);
type Pairs = std::collections::BTreeMap<String, String>;
#[derive(PartialEq)]
struct Mapping {
    path: PathBuf,
    previous: Value,
    pairs: Pairs,
    row: Value,
    pin: Value,
}
impl Mapping {
    fn save(&self, dir: &Path) -> Option<()> {
        let value = json!({"target":self.row["syncId"],"pairs":self.pairs,"pin":self.pin});
        if self.previous == value {
            return Some(());
        }
        let tmp = dir.join(format!(".mapping-{}", Uuid::new_v4()));
        persist(&tmp, &value)?;
        #[cfg(windows)]
        crate::local::ntfs::replace(&tmp, &self.path).ok()?;
        #[cfg(unix)]
        {
            std::fs::rename(tmp, &self.path).ok()?;
            File::open(dir).ok()?.sync_all().ok()?;
        }
        (read_setup(&self.path).ok()? == value).then_some(())
    }
}
fn mapping(
    dir: &Path,
    c: &Value,
    v: &VersionRef,
    sync: &str,
    sources: &[String],
    map: &[Pair<'_>],
) -> Option<Mapping> {
    if sync == directory::DEFAULT {
        if sources != [directory::DEFAULT] {
            return None;
        }
        let saved = default_target(dir, c, sync)?;
        let to = match map {
            [] => saved.as_deref()?,
            [(id, from, to)] if *id == sync && from.is_none_or(|f| f == sync) => *to,
            _ => return None,
        };
        if saved.as_deref().is_some_and(|s| s != to) {
            return None;
        }
        let rows = Settings::open(&dir.join("identity"), c["dataset"].as_str()?, &[])
            .ok()?
            .bindings();
        let mut matches = rows.into_iter().filter(|b| b["roots"] == json!([to]));
        let row = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        return Some(Mapping {
            path: crate::setup::state_path(dir, c, "default-target")?,
            previous: Value::Null,
            pairs: Pairs::from([(sync.to_owned(), to.to_owned())]),
            row,
            pin: json!([sync, null, to]),
        });
    }
    let sources = crate::setup::sorted(sources.to_vec())?;
    let dataset = c["dataset"].as_str()?;
    let key = digest(json!(["roots-v1", v.dataset, v.device, sync]));
    let path = crate::setup::state_path(dir, c, &format!("roots-{key}"))?;
    let previous = if absent(&path).ok()? {
        Value::Null
    } else {
        read_setup(&path).ok()?
    };
    let saved = !previous.is_null();
    let mut pairs: Pairs = if saved {
        serde_json::from_value(previous["pairs"].clone()).ok()?
    } else {
        Pairs::new()
    };
    let own = c["device"] == v.device && dataset == v.dataset;
    if map.is_empty() && !saved {
        if !own {
            return None;
        }
        for source in &sources {
            pairs.insert(source.clone(), source.clone());
        }
    }
    if saved {
        let pin = &previous["pin"];
        if previous["target"].as_str()?.is_empty()
            || match pairs.len() {
                1 => {
                    let (from, to) = pairs.first_key_value()?;
                    *pin != json!([sync, from, to]) && *pin != json!([sync, null, to])
                }
                _ => *pin != json!(pairs),
            }
        {
            return None;
        }
    }
    let mut seen = std::collections::HashSet::new();
    for &(project, from, to) in map {
        let source = from.or_else(|| (sources.len() == 1).then_some(sources[0].as_str()))?;
        if project != sync || !seen.insert(source) || !sources.iter().any(|s| s == source) {
            return None;
        }
        pairs.insert(source.into(), to.into());
    }
    if !pairs.keys().eq(sources.iter()) || !sources.iter().all(|s| source_valid(s)) {
        return None;
    }
    let targets = crate::setup::sorted(pairs.values().cloned().collect())?;
    let settings = Settings::open(&dir.join("identity"), dataset, &[]).ok()?;
    let rows = settings.bindings();
    // A local binding may have extra roots. Never grant them by prefix or name.
    // Require explicit per-source authorization on that particular local project.
    let mut matches = rows.iter().filter(|b| {
        if own {
            return b["syncId"] == sync
                && b["roots"] == json!(targets)
                && pairs.iter().all(|(from, to)| from == to);
        }
        if saved && seen.len() != sources.len() && b["syncId"] != previous["target"] {
            return false;
        }
        let Some(id) = b["syncId"].as_str() else {
            return false;
        };
        let aliases = settings.aliases(id);
        let exact = b["roots"] == json!(targets);
        pairs.iter().all(|(from, to)| {
            aliases.get(from).map_or(exact, |p| p == to)
                && b["roots"]
                    .as_array()
                    .is_some_and(|roots| roots.iter().any(|r| r == to))
        })
    });
    let row = matches.next()?.clone();
    if matches.next().is_some() {
        return None;
    }
    let pin = if map.is_empty() && saved {
        previous["pin"].clone()
    } else {
        match map {
            [] => Value::Null,
            [one] if sources.len() == 1 => json!(one),
            _ => json!(pairs),
        }
    };
    Some(Mapping {
        path,
        previous,
        pairs,
        row,
        pin,
    })
}
pub struct Restore<'a> {
    pub from_default: bool,
    pub home: &'a Path,
    pub host: &'a Path,
    pub replica: Replica<'a>,
    pub map: &'a [Pair<'a>],
}
enum NativeMode<'a> {
    Single,
    ProjectPreview(&'a Plan),
    ProjectWrite,
}
struct Plan {
    hashes: Value,
    mapping: Mapping,
    binding: Value,
    cwd: PathBuf,
    project: String,
    items: Value,
    identity: String,
    pin: Value,
    key: String,
    selection: Value,
    proof: Completion,
    sensitive: bool,
    preview: Value,
}
#[derive(Clone, Copy)]
enum Purpose {
    GrantedRead,
    Read,
    Restore,
    IncludeArchived,
}

fn restore_purpose(include: bool) -> Purpose {
    if include {
        Purpose::IncludeArchived
    } else {
        Purpose::Restore
    }
}

fn visible(archived: bool, present: bool, skipped: usize, purpose: Purpose) -> bool {
    if archived {
        return matches!(purpose, Purpose::GrantedRead) && present;
    }
    present || (matches!(purpose, Purpose::Read | Purpose::GrantedRead) && skipped > 0)
}

// Parse source paths independently of the destination OS.
fn source_parts(value: &str) -> Option<(bool, Vec<&str>)> {
    use typed_path::{Utf8UnixPath, Utf8WindowsPath, Utf8WindowsPrefix as Prefix};
    let unix = Utf8UnixPath::new(value).is_absolute();
    let split = |ch| ch == '/' || (!unix && ch == '\\');
    // Components may normalize ".". Reject raw dot segments before parsing.
    if value.chars().any(char::is_control)
        || value.starts_with("//")
        || value.split(split).any(|s| matches!(s, "." | ".."))
    {
        return None;
    }
    if unix {
        return Some((true, value.split('/').filter(|s| !s.is_empty()).collect()));
    }
    let path = Utf8WindowsPath::new(value);
    if !path.is_absolute() {
        return None;
    }
    let (drive, raw) = match path.components().prefix_kind()? {
        Prefix::Disk(_) => (true, value),
        Prefix::VerbatimDisk(_) => (true, value.strip_prefix(r"\\?\")?),
        Prefix::UNC(_, _) => (false, value.strip_prefix(r"\\")?),
        Prefix::VerbatimUNC(_, _) => (false, value.strip_prefix(r"\\?\UNC\")?),
        _ => return None,
    };
    let parts: Vec<_> = raw.split(split).filter(|s| !s.is_empty()).collect();
    if !drive && (parts.len() < 2 || parts[0] == "?") {
        return None;
    }
    if parts
        .iter()
        .skip(usize::from(drive))
        .any(|p| p.contains(':') || p.ends_with(['.', ' ']))
    {
        return None;
    }
    Some((false, parts))
}

pub(crate) fn source_valid(path: &str) -> bool {
    source_parts(path).is_some()
}
fn deepest<'a>(pairs: &'a Pairs, cwd: &str) -> Option<(&'a str, &'a str)> {
    let (unix, full) = source_parts(cwd)?;
    let mut found = None;
    let mut depth = None;
    let mut ambiguous = false;
    for (root, to) in pairs {
        let (kind, parts) = source_parts(root)?;
        if kind != unix
            || parts.len() > full.len()
            || !parts
                .iter()
                .zip(&full)
                .all(|(a, b)| a == b || (!unix && a.eq_ignore_ascii_case(b)))
        {
            continue;
        }
        if depth == Some(parts.len()) {
            ambiguous = true
        }
        if depth.is_none_or(|n| parts.len() > n) {
            depth = Some(parts.len());
            ambiguous = false;
            found = Some((root.as_str(), to.as_str()))
        }
    }
    if ambiguous {
        None
    } else {
        found
    }
}
fn mapped(root: &Path, cwd: &Path, target: &Path) -> Option<PathBuf> {
    let (unix, base) = source_parts(root.to_str()?)?;
    let (cwd_unix, full) = source_parts(cwd.to_str()?)?;
    if unix != cwd_unix
        || !target.is_absolute()
        || target
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return None;
    }
    let mut path = target.to_owned();
    fingerprint(&path).ok()?;
    let prefix = full.get(..base.len())?;
    if !base
        .iter()
        .zip(prefix)
        .all(|(a, b)| a == b || (!unix && a.eq_ignore_ascii_case(b)))
    {
        return None;
    }
    for part in &full[base.len()..] {
        if part.contains(['\\', ':']) {
            return None;
        }
        path.push(part);
        fingerprint(&path).ok()?;
    }
    Some(path)
}

fn project_matches(
    id: &str,
    roots: &Value,
    mut fetch: impl FnMut(Option<&str>) -> Option<crate::capture::Candidates>,
) -> Option<()> {
    let mut next = None;
    let mut found = false;
    let mut cursors = std::collections::HashSet::new();
    loop {
        if !cursors.insert(next.clone()) {
            return None;
        }
        let page = fetch(next.as_deref())?;
        for row in page.items.into_iter().filter(|r| r.id == id) {
            if found || json!(crate::setup::sorted(row.roots)?) != *roots {
                return None;
            }
            found = true;
        }
        next = page.next;
        if next.is_none() {
            return found.then_some(());
        }
    }
}

fn association_key(version: &VersionRef, thread: &str) -> String {
    digest(json!([
        version.dataset,
        version.device,
        version.snapshot,
        thread
    ]))
}

pub(super) mod dependencies;

fn digest(value: Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string()))
}

impl Restore<'_> {
    fn target(
        &self,
        dir: &Path,
        c: &Value,
        v: &Verified,
    ) -> Option<(PathBuf, String, Value, Value, Mapping)> {
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        let mapping = mapping(
            dir,
            c,
            &v.proof.version,
            &v.proof.sync,
            v.project.roots.as_ref()?,
            self.map,
        )?;
        let cwd = if v.proof.sync == directory::DEFAULT {
            PathBuf::from(mapping.pairs.get(directory::DEFAULT)?)
        } else {
            let cwd = &v.member.original.as_ref()?.cwd;
            let (source_root, target) = deepest(&mapping.pairs, cwd)?;
            mapped(Path::new(source_root), Path::new(cwd), Path::new(target))?
        };
        let dataset = c["dataset"].as_str()?;
        let row = &mapping.row;
        let project = row["nativeProject"].as_str()?.to_owned();
        let sync = row["syncId"].as_str()?;
        let binding = offline::scope(dir, sync)?;
        let roots: Vec<String> = serde_json::from_value(row["roots"].clone()).ok()?;
        let grants: Vec<_> = roots
            .iter()
            .map(|path| Candidate {
                native_id: project.clone(),
                name: String::new(),
                target: path.into(),
            })
            .collect();
        let current = Settings::open(&dir.join("identity"), dataset, &grants).ok()?;
        let device = Uuid::parse_str(c["device"].as_str()?).ok()?;
        for path in &roots {
            let root = Path::new(path);
            let assigned = Root {
                sync_id: sync,
                source: device,
                path,
            };
            if [dir, self.host, replica, local]
                .iter()
                .any(|p| overlap(root, p))
                || !matches!(current.resolve(assigned,"",Policy::ExplicitOnly).ok()?,Choice::Bound(c) if c.target==root)
            {
                return None;
            }
        }
        let host = fingerprint(self.host).ok()?;
        if crate::setup::project_id(dataset, device, &project, self.host, &roots).ok()? != sync
            || binding["project"] != *row
        {
            return None;
        }
        Some((cwd, project, binding, host, mapping))
    }
    fn plan(&self, dir: &Path, include: bool) -> Option<Plan> {
        private(self.host).ok()?;
        let c = read_setup(&dir.join("setup.json")).ok()?;
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        if [dir, self.host]
            .iter()
            .any(|p| overlap(p, replica) || overlap(p, local))
            || replica != local && overlap(local, replica)
        {
            return None;
        }
        let purpose = restore_purpose(include);
        let v = self.replica.verify(dir, purpose)?;
        if !include && v.member.info.archived == Some(true) {
            return None;
        }
        let (cwd, project, binding, host, mapping) = self.target(dir, &c, &v)?;
        let dataset = c["dataset"].as_str()?;
        let sync = binding["project"]["syncId"].as_str()?;
        if replica == local {
            let own = v.proof.version.device == c["device"];
            if v.proof.version.dataset != dataset
                || (own && v.proof.sync != sync && v.proof.sync != directory::DEFAULT)
            {
                return None;
            }
        }
        let (store, git) = self.replica.open(dir)?;
        let (media, unindexed) = resources(&v, &store)?;
        let resources = media.as_array()?;
        let missing = resources.iter().filter(|r| r["missing"] == true).count();
        // Unsupported mixtures (including compaction markers) can still be
        // inspected under a separate version grant. Never inject a subset.
        let items = if unindexed || (git.is_some() && !resources.is_empty()) {
            json!([])
        } else {
            messages(&v, &media, git.is_none())
                .or_else(|| (!resources.is_empty()).then(|| json!([])))?
        };
        // Native writes require a version that also opens in the archive reader.
        let ids = [self.replica.thread];
        let scope = Scope {
            dataset: &v.proof.version.dataset,
            device: Uuid::parse_str(&v.proof.version.device).ok()?,
            sync_id: &v.proof.sync,
            native_project: &v.proof.native,
            threads: &ids,
        };
        let authorized = || {
            self.replica
                .verify(dir, purpose)
                .is_some_and(|live| live.selection == v.selection && live.head == v.head)
        };
        let view = published::Published::new(&store, scope, &ids, &authorized);
        history::open(&view, self.replica.thread, self.replica.snapshot)?;
        let payload = items.to_string();
        let risks = risk::scan(&[risk::Input::Authorized {
            display: false,
            source: risk::Source::Text(&ObjectRef::seal(payload.as_bytes()), payload.as_bytes()),
        }]);
        // A later eligible publication invalidates a confirmation, not the
        // immutable version and target identity in an existing receipt.
        let identity = digest(json!([
            self.from_default,
            v.selection,
            binding,
            host,
            fingerprint(&cwd).ok()?,
            mapping.pin
        ]));
        let pin = json!([identity, v.head]);
        let key = self.replica.operation_key(&v.proof.version);
        let preview = json!({"snapshotId":self.replica.snapshot,"threadId":self.replica.thread,"sourceDevice":v.proof.version.device,"dataset":v.proof.version.dataset,"projectId":v.proof.sync,"targetProject":project,"cwd":cwd,"resources":resources.len(),"missing":missing,"archiveOnly":items==json!([]),"messages":items.as_array()?.len(),"risks":format!("{:?}",risks.counts),"prepared":false,"discovery":"unknown","history":"Macaron","newThread":items!=json!([])});
        let mut preview = preview;

        preview["runtimeWorkspaceRoots"] = binding["project"]["roots"].clone();
        preview["mappings"] = json!(mapping.pairs);
        preview["previousMappings"] = mapping.previous["pairs"].clone();
        Some(Plan {
            hashes: succession::history(&v).unwrap_or(Value::Null),
            mapping,
            binding,
            cwd,
            project,
            items,
            identity,
            pin,
            key,
            selection: v.selection,
            proof: v.proof,
            sensitive: !risks.counts.is_empty() || !risks.unchecked.is_empty(),
            preview,
        })
    }
}

fn default_target(dir: &Path, c: &Value, sync: &str) -> Option<Option<String>> {
    if sync != directory::DEFAULT {
        return Some(None);
    }
    let path = crate::setup::state_path(dir, c, "default-target")?;
    if absent(&path).ok()? {
        return Some(None);
    }
    let saved = read_setup(&path).ok()?;
    let live = offline::scope(dir, saved["syncId"].as_str()?)?;
    (live["project"] == saved).then_some(Some(saved["roots"][0].as_str()?.to_owned()))
}

fn persist(path: &Path, value: &Value) -> Option<()> {
    let mut f = crate::local::create_file(path).ok()?;
    ensure_file(path).ok()?;
    f.write_all(value.to_string().as_bytes()).ok()?;
    f.sync_all().ok()?;
    #[cfg(unix)]
    File::open(path.parent()?).ok()?.sync_all().ok()?;
    (read_setup(path).ok().as_ref() == Some(value)).then_some(())
}

impl Restore<'_> {
    pub fn execute<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        self.with_archived(answers, dry, false, connect)
    }
    pub fn with_archived<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let busy = || {
            Some(
                json!({"success":false,"error":"恢复目录被占用或无法安全锁定，请释放后重试。","data":{"frozen":true}}),
            )
        };
        let Ok(_home) = lock(self.home) else {
            return busy();
        };
        let Ok(_config) = lock(&dir) else {
            return busy();
        };
        if self.from_default && configured_root(self.home)? != self.replica.root {
            return None;
        }
        // Revocation needs only the local grant and its bound source. It
        // must stay available with an unavailable host or a frozen intent.
        if !dry && (answers.is_empty() || matches!(answers, [(_, "revoke")])) {
            let path = self.replica.read_key(&dir)?;
            if !absent(&path).ok()? {
                let grant = read_setup(&path).ok()?;
                let selected = &grant["selection"];
                let proof: Completion = serde_json::from_value(selected[1].clone()).ok()?;
                let key = self.replica.operation_key(&proof.version);
                let intent = dir.join(format!("restore-{key}"));
                // Revoke the exact local grant even if the replica and receipts are gone.
                Uuid::parse_str(&proof.version.dataset).ok()?;
                Uuid::parse_str(&proof.version.device).ok()?;
                if proof.generation == 0
                    || proof.version.snapshot != self.replica.snapshot
                    || grant["root"][0] != json!(self.replica.root)
                    || *selected != json!([grant["root"], proof, self.replica.thread])
                    || offline::revoke_scope(&dir, grant["binding"]["project"]["syncId"].as_str()?)?
                        != grant["binding"]
                {
                    return None;
                }
                let id = digest(json!(["revoke-v1", grant, epoch(&dir, &key)?]));
                let frozen = match read_setup(&intent) {
                    Ok(saved) if saved.get("side").is_some() => {
                        saved["selection"] != *selected
                            || saved["association"][0] != selected[1]
                            || saved["association"][1] != grant["binding"]
                            || saved["association"][4] != self.replica.thread
                            || saved["replica"] != json!(self.replica.root)
                            || succession::verified_side(&dir, &saved["association"]).is_none()
                    }
                    Ok(saved) if saved.is_array() => {
                        read_setup(&intent.with_extension("ready")).is_err()
                    }
                    Ok(saved) => {
                        saved["association"][0] != selected[1]
                            || saved["association"][1] != grant["binding"]
                            || saved["association"][4] != self.replica.thread
                            || succession::receipt(
                                &intent,
                                &saved,
                                true,
                                &key,
                                self.replica.snapshot,
                            )
                            .is_none()
                    }
                    Err(_) => {
                        ["", "scope", "created", "ready", "handed"]
                            .iter()
                            .any(|ext| !absent(&intent.with_extension(ext)).unwrap_or(false))
                            || succession::received_version(&dir, &proof, self.replica.thread)
                    }
                };
                if let [(given, "revoke")] = answers {
                    if *given != id {
                        return None;
                    }
                    advance(&dir, &key)?;
                    std::fs::remove_file(&path).ok()?;
                    #[cfg(unix)]
                    File::open(&dir).ok()?.sync_all().ok()?;
                    absent(&path).ok()?.then_some(())?;
                    return Some(
                        json!({"success":true,"data":{"readGranted":false,"frozen":frozen}}),
                    );
                }
                let mut report=self.native(&dir,answers,dry,include,connect,NativeMode::Single).unwrap_or_else(||json!({"success":false,"error":"恢复暂停，仍可撤销阅读。","data":{"frozen":frozen}}));
                if report["confirmations"].is_null() {
                    report["confirmations"] = json!([])
                }
                report["data"]["readGranted"] = json!(true);
                report["confirmations"].as_array_mut()?.push(json!({"id":id,"subject":"offlineRead","question":"撤销此版本的副本阅读许可？","options":[{"value":"revoke","label":"撤销阅读"}]}));
                return Some(report);
            }
        }
        self.native(&dir, answers, dry, include, connect, NativeMode::Single)
    }

    fn native<T: Transport>(
        &self,
        dir: &Path,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        mut connect: impl FnMut() -> Option<Client<T>>,
        mode: NativeMode<'_>,
    ) -> Option<Value> {
        let Ok(_host) = lock(self.host) else {
            return Some(
                json!({"success":false,"error":"目标宿主被占用或不可用。","data":{"frozen":true}}),
            );
        };
        // Only a read-only preview can reuse the candidate. Recompute under
        // both locks below. A confirmed write always starts with a fresh plan.
        let owned;
        let p = match mode {
            NativeMode::ProjectPreview(plan) if answers.is_empty() => plan,
            NativeMode::ProjectPreview(_) => return None,
            NativeMode::Single | NativeMode::ProjectWrite => {
                owned = self.plan(dir, include)?;
                &owned
            }
        };
        let Ok(_cwd) = lock(&p.cwd) else {
            return Some(
                json!({"success":false,"error":"工作目录被占用或不可用。","data":{"frozen":true}}),
            );
        };
        let current = || {
            let live = self.plan(dir, include)?;
            (live.pin == p.pin && live.mapping == p.mapping).then_some(())
        };
        current()?;
        let reservation = dir.join(format!("restore-{}", p.key));
        let created = reservation.with_extension("created");
        let receipt = reservation.with_extension("ready");
        let handed = reservation.with_extension("handed");
        let fresh = absent(&reservation).ok()?;
        let mut data = p.preview.clone();
        data["newThread"] = json!(fresh && p.items != json!([]));
        let frozen = || json!({"success":false,"error":"结果未知或关联已变化，已冻结写入，请核对原目标。","data":{"operationId":p.key,"frozen":true}});
        if fresh && (!absent(&handed).ok()? || !absent(&created).ok()? || !absent(&receipt).ok()?) {
            return Some(frozen());
        }
        let association = json!([
            p.proof,
            p.binding,
            fingerprint(self.host).ok()?,
            fingerprint(&p.cwd).ok()?,
            self.replica.thread
        ]);
        let cross = digest(json!([association, p.items]));
        let lookup = || self.route(dir, &association, &p.hashes, &cross, false);
        let Some(route) = lookup() else {
            return Some(frozen());
        };
        let branch = self.branch(dir, p, &route, include)?;
        let side = branch.as_ref();
        let side_pin = side.map_or(Some(Value::Null), succession::Branch::pin)?;
        if let Some(b) = side {
            data["newThread"] = json!(false);
            data["targetThreadId"] = json!(b.main.member.thread);
            data["logicalThreadId"] = side_pin[0]["logical"].clone();
            data["sideThreads"] = json!(1);
            if !matches!(mode, NativeMode::Single) {
                return Some(frozen());
            }
        } else if !route.sides.is_empty() && fresh && route.peer.is_null() {
            return Some(frozen());
        }
        let peer = &route.peer;
        if !peer.is_null() {
            if !fresh {
                return Some(frozen());
            }
            data["newThread"] = json!(false);
        }
        let receive = self.replica.root != Path::new(p.binding["setup"]["target"].as_str()?)
            && (matches!(mode, NativeMode::Single) || !route.prior.is_empty());
        let pin = &p.identity;
        let intent = if fresh || side.is_some() {
            json!({"registered":true,"received":receive,"turnHashes":p.hashes,"fromDefault":self.from_default,"replica":self.replica.root,"cross":cross,"v":2,"association":association,"pin":pin,"key":route.native})
        } else {
            let Ok(saved) = read_setup(&reservation) else {
                return Some(frozen());
            };
            if read_setup(&receipt).is_err()
                || (saved != association
                    && (saved["v"] != 2
                        || saved["association"] != association
                        || saved["pin"] != *pin
                        || saved["key"]
                            .as_str()
                            .and_then(|k| Uuid::parse_str(k).ok())
                            .is_none()))
            {
                return Some(frozen());
            }
            saved
        };
        let legacy = intent == association;
        let save_mapping = || {
            if matches!(mode, NativeMode::Single)
                && !legacy
                && p.proof.sync != directory::DEFAULT
                && !self.map.is_empty()
            {
                p.mapping.save(dir)?;
            }
            Some(())
        };
        let operation = &p.key;
        data["operationId"] = json!(operation);
        let access = self.replica.read_key(dir)?;
        let grant = json!({"selection":p.selection,"binding":p.binding,"root":fingerprint(self.replica.root).ok()?});
        let granted = !absent(&access).ok()?;
        if granted && read_setup(&access).ok()? != grant {
            return None;
        }
        data["readGranted"] = json!(granted);
        let token = digest(json!([
            "restore-v2",
            side_pin,
            include,
            route,
            operation,
            (!fresh).then_some(&intent),
            p.pin,
            granted,
            fresh,
            p.mapping.previous,
            epoch(dir, &p.key)?
        ]));
        let read = digest(json!(["read-v1", token]));
        if dry {
            return answers
                .is_empty()
                .then(|| json!({"success":true,"data":data,"dryRun":true}));
        }
        let mut questions = vec![
            json!({"id":token,"subject":"restore","question":"确认来源设备和版本，接收外部 Local 单会话归档并准备专属续聊线程？旧轮仅在 Macaron 阅读。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}),
        ];
        if side.is_some() {
            questions[0]["question"] = json!("确认恢复所选来源设备和版本？本机主会话保持不变。");
        } else if !peer.is_null() {
            questions[0]["question"] = json!("只读复核已包含所选历史的目标和关联？");
        } else if fresh && !route.prior.is_empty() {
            questions[0]["question"] = json!("确认独占核验旧线程、接收续写归档并另建目标？");
        } else if !fresh {
            questions[0]["question"] = json!(if legacy {
                "确认只读复核旧回执和原目标？"
            } else {
                "确认复核原目标，必要时独占未交接线程并补关联？不会再次注入。"
            });
        }
        if p.items == json!([]) {
            questions.clear();
        }
        if !granted {
            questions.push(json!({"id":read,"subject":"offlineRead","question":"另行授权本机阅读此副本的指定会话版本？","options":[{"value":"grant","label":"允许阅读"},{"value":"cancel","label":"暂不授权"}]}))
        }
        if answers.is_empty() {
            return Some(
                json!({"success":false,"data":data,"confirmations":questions,"error":"请核对来源、目标和风险。"}),
            );
        }
        if matches!(answers,[(id,"cancel")] if *id==token) {
            advance(dir, &p.key)?;
            return Some(json!({"success":false,"error":"已取消恢复。","data":data}));
        }
        let mut apply = false;
        let mut allow = false;
        let mut read_answered = false;
        for &(id, choice) in answers {
            if id == token && !apply && choice == "restore" && p.items != json!([]) {
                apply = true
            } else if id == read
                && !granted
                && !read_answered
                && matches!(choice, "grant" | "cancel")
            {
                read_answered = true;
                allow = choice == "grant"
            } else {
                return None;
            }
        }
        if side.is_some() && !granted && !allow {
            return None;
        }
        if !apply && !allow {
            return None;
        }
        if allow {
            current()?;
            persist(&access, &grant)?;
            data["readGranted"] = json!(true);
        }
        if !apply {
            return Some(json!({"success":false,"data":data,"error":"仅授权阅读，未恢复。"}));
        }
        if p.sensitive {
            return Some(
                json!({"success":false,"data":data,"error":"原文含风险，暂停向模型提供上下文。"}),
            );
        }
        let mut client = connect()?;
        let verify_project = |client: &Client<T>| {
            project_matches(&p.project, &p.binding["project"]["roots"], |cursor| {
                client.projects(self.host.to_str()?, 100, cursor).ok()
            })?;
            if p.proof.version.device == p.binding["setup"]["device"] {
                if p.proof.sync == directory::DEFAULT {
                    if p.proof.native != crate::capture::UNASSIGNED {
                        return None;
                    }
                    return client.verify_unassigned(self.replica.thread).ok();
                }
                let live = client
                    .inspect(
                        "thread/read",
                        json!({"threadId":self.replica.thread,"includeTurns":false}),
                    )
                    .ok()?;
                let original = &live["thread"];
                if original["id"] != self.replica.thread
                    || original["projectId"] != p.proof.native
                    || !original["attachedToThreadId"].is_null()
                {
                    return None;
                }
            }
            Some(())
        };
        verify_project(&client)?;
        current()?;
        if lookup()? != route {
            return Some(frozen());
        }
        if let Some(b) = side {
            let validate = || {
                current()?;
                let id = NativeThreadId(b.main.member.thread.clone());
                let t = client.read(&id).ok()?;
                let t = &t["thread"];
                if t["id"] != id.0
                    || t["projectId"] != p.project
                    || t["cwd"] != json!(p.cwd)
                    || !b.policy.current(dir)
                    || self.branch(dir, p, &route, include)??.pin()? != side_pin
                {
                    return None;
                }
                if !t["forkedFromId"].is_null() || !t["attachedToThreadId"].is_null() {
                    return None;
                }
                b.live_main(t)?;
                if let Some(link) = route.prior.last() {
                    let link = recovery::Link {
                        id: &id,
                        key: link[1].as_str()?,
                        payload: link[2].as_str()?.into(),
                    };
                    link.inspect(&client).ok()?.then_some(())?;
                }
                Some(())
            };
            validate()?;
            let (store, _) = self.replica.open(dir)?;
            let saved = route.preserve(
                dir,
                &b.fork(),
                &association,
                &cross,
                &store,
                self.replica.root,
            )?;
            let after = lookup()?;
            if !after.sides.contains(&saved) {
                return Some(frozen());
            }
            validate()?;
            self.replica.read(dir)?;
            let readable = |s: &Value| {
                let snap = s["association"][0]["version"]["snapshot"].as_str()?;
                let read = Replica {
                    root: self.replica.root,
                    snapshot: snap,
                    thread: self.replica.thread,
                }
                .read_key(dir)?;
                let permission = read_setup(&read).ok()?;
                if permission["binding"] != p.binding
                    || permission["selection"] != s["selection"]
                    || permission["root"] != s["selection"][0]
                {
                    return None;
                }
                let a = &s["association"];
                if a[0]["version"]["dataset"] != b.policy.dataset()
                    || !b
                        .policy
                        .allows(Uuid::parse_str(a[0]["version"]["device"].as_str()?).ok()?)
                {
                    return None;
                }
                Some(
                    json!({"threadId":a[4],"snapshotId":snap,"deviceId":a[0]["version"]["device"],"replica":s["replica"]}),
                )
            };
            data["sideVersions"] = Value::Array(after.sides.iter().filter_map(readable).collect());
            b.policy.current(dir).then_some(())?;
            save_mapping()?;
            data["reused"] = json!(true);
            data["association"] = json!("verified");
            let mut item = data.clone();
            item["success"] = json!(true);
            return Some(json!({"success":true,"data":data,"results":[item]}));
        }
        if !peer.is_null() {
            let result = single::reuse(&client, peer, &p.project, &p.cwd, data);
            current()?;
            if lookup()? != route {
                return Some(frozen());
            }
            // A package owns this handoff. A cross-entry verification is read-only.
            return result.or_else(|| Some(frozen()));
        }
        if fresh && !route.available(&client) {
            return Some(frozen());
        }
        let Some(guard) = route.hold(
            absent(&handed).ok()?,
            &mut connect,
            &p.project,
            &p.cwd,
            &p.binding["project"]["roots"],
        ) else {
            return Some(
                json!({"success":false,"data":data,"error":"无法独占或核实旧目标，保留归档待应用。"}),
            );
        };
        let validate = current;
        let current = || {
            route.check(&guard, &p.project, &p.cwd)?;
            if guard.is_some() && lookup()?.prior != route.prior {
                return None;
            }
            validate()
        };
        current()?;
        let trust_warning = "无法确认原生项目信任保持不变，已暂停该项并保留归档。请在 Codex 核对项目根和信任设置，或改用已授权的安全目录。";
        if p.proof.sync == directory::DEFAULT {
            // Do not pin the first destination until the user can safely use it.
            if fresh && !client.restore_trust_safe(&p.cwd) {
                data["prepared"] = json!(false);
                return Some(json!({"success":false,"data":data,"error":trust_warning}));
            }
            let setup = &p.binding["setup"];
            let path = crate::setup::state_path(dir, setup, "default-target")?;
            if absent(&path).ok()? {
                persist(&path, &p.binding["project"])?;
            }
            current()?;
        }
        let pause = |reason: &str| json!({"success":false,"error":reason,"data":{"operationId":operation,"frozen":true,"prepared":false}});
        let check = |client: &Client<T>, id: &NativeThreadId, owned: bool| {
            let thread = &client.read(id).ok()?["thread"];
            recovery::unchanged(thread, id, &p.project, &p.cwd, owned).then_some(())
        };
        let ready = || {
            let id = NativeThreadId(read_setup(&created).ok()?.as_str()?.to_owned());
            Uuid::parse_str(&id.0).ok()?;
            if id.0 == self.replica.thread
                || read_setup(&reservation).ok()? != intent
                || read_setup(&receipt).ok()? != json!([intent, id.0])
            {
                return None;
            }
            Some(id)
        };
        if fresh {
            current()?;
            let Some(checked) = chain::budget(&client, dir, &p.cwd, &p.items) else {
                return Some(
                    json!({"success":false,"data":data,"error":"容量未知，未创建线程。请核对 ~/.macaron/context-budget.json 与目标模型、提供方和显式 model_context_window，详见 restore --help。归档保留。"}),
                );
            };
            let (budget, needed, limit) = &checked;
            data["capacity"] = json!({"upperBound":needed,"limit":limit});
            if needed > limit {
                return Some(
                    json!({"success":false,"data":data,"error":"上下文容量超限，未创建线程。请核对预算、窗口和压缩阈值，或选择容量足够的模型。归档保留。"}),
                );
            }
            if !client.restore_trust_safe(&p.cwd) {
                data["prepared"] = json!(false);
                return Some(json!({"success":false,"data":data,"error":trust_warning}));
            }
            let manifest = if receive {
                let v = self.replica.verify(dir, restore_purpose(include))?;
                if v.selection != p.selection {
                    return None;
                }
                let (store, remote) = self.replica.open(dir)?;
                if remote.is_some() {
                    return None;
                }
                let bytes = succession::receive(
                    dir,
                    &v,
                    &single::closure(&store, &v.project, &v.member, &v.data)?,
                )?;
                current()?;
                Some(bytes)
            } else {
                None
            };
            persist(
                &reservation.with_extension("scope"),
                &json!([p.proof.version, self.replica.thread]),
            )?;
            route.reserve(&reservation, &intent, manifest)?;
            let mut write = || {
                current()?;
                let (id, policy) = client
                    .start_checked(
                        &p.cwd,
                        Some(&p.project),
                        &p.binding["project"]["roots"],
                        Some((&budget.model, &budget.provider)),
                    )
                    .ok()?;
                Uuid::parse_str(&id.0).ok()?;
                if id.0 == self.replica.thread || route.prior.iter().any(|l| l[0] == id.0) {
                    return None;
                }
                data["targetPolicy"] = policy;
                persist(&created, &json!(id.0))?;
                verify_project(&client)?;
                current()?;
                if read_setup(&reservation).ok()? != intent
                    || read_setup(&created).ok()? != id.0
                    || !absent(&receipt).ok()?
                    || !absent(&handed).ok()?
                {
                    return None;
                }
                if !client.restore_trust_safe(&p.cwd)
                    || chain::budget(&client, dir, &p.cwd, &p.items).as_ref() != Some(&checked)
                    || client
                        .restore_rpc(
                            "thread/inject_items",
                            json!({"threadId":id.0,"items":p.items}),
                        )
                        .ok()?
                        != json!({})
                {
                    return None;
                }
                persist(&receipt, &json!([intent, id.0]))?;
                Some(())
            };
            if write().is_none() {
                return Some(frozen());
            }
        }
        let Some(id) = ready() else {
            return Some(frozen());
        };
        let valid = |c: &Client<T>, owned| {
            current()?;
            verify_project(c)?;
            check(c, &id, owned)?;
            (ready()?.0 == id.0).then_some(())
        };
        if valid(&client, fresh).is_none() {
            return Some(pause("目标有新增、活动写入或身份无法核实。"));
        }
        if recovery::listed(&client, &id).is_none() {
            return Some(pause("目标归档或列表状态不可核实。"));
        }
        if !legacy {
            let link = recovery::Link {
                id: &id,
                key: intent["key"].as_str()?,
                payload: digest(json!([intent, id.0])),
            };
            let committed = !absent(&handed).ok()?;
            let multiple = || pause("同一关联键对应多个目标，已冻结写入，请核对原目标。");
            let present = match link.inspect(&client) {
                Ok(value) => value,
                Err(recovery::LinkError::MultipleTargets) => return Some(multiple()),
                Err(recovery::LinkError::Unknown) => {
                    return Some(pause("关联载荷、归属或分页无法核实。"))
                }
            };
            if committed {
                if !present || read_setup(&handed).ok() != Some(json!(link.payload)) {
                    return Some(frozen());
                }
            } else {
                // Only acquire a writer for an explicitly confirmed unfinished handoff.
                // notLoaded alone says nothing about writers in other processes.
                if !fresh {
                    if !client.restore_trust_safe(&p.cwd) {
                        return Some(pause(trust_warning));
                    }
                    let Ok(resumed) = client.restore_rpc(
                        "thread/resume",
                        json!({"threadId":id.0,"projectId":p.project,"cwd":p.cwd,"runtimeWorkspaceRoots":p.binding["project"]["roots"]}),
                    ) else {
                        return Some(pause("无法独占目标，请先释放会话。"));
                    };
                    if resumed["runtimeWorkspaceRoots"] != p.binding["project"]["roots"]
                        || !recovery::unchanged(&resumed["thread"], &id, &p.project, &p.cwd, true)
                    {
                        return Some(pause("目标已有变化，停止交接。"));
                    }
                }
                if recovery::listed(&client, &id).is_none() {
                    return Some(frozen());
                }
                let mismatch = |client: &Client<T>, expected| match link.inspect(client) {
                    Err(recovery::LinkError::MultipleTargets) => Some(multiple()),
                    Ok(value) if value == expected => None,
                    _ => Some(frozen()),
                };
                if let Some(error) = mismatch(&client, present) {
                    return Some(error);
                }
                if valid(&client, true).is_none() || !absent(&handed).ok()? {
                    return Some(frozen());
                }
                if !present && link.add(&client).is_none() {
                    return Some(pause("关联结果未知，请重新确认并复核。"));
                }
                if let Some(error) = mismatch(&client, true) {
                    return Some(error);
                }
                if valid(&client, true).is_none() {
                    return Some(frozen());
                }
                persist(&handed, &json!(link.payload))?;
                client.close();
                let Some(reopened) = connect() else {
                    return Some(pause("关联已记录，独立重连失败，请重新核验。"));
                };
                client = reopened;
                if let Some(error) = mismatch(&client, true) {
                    return Some(error);
                }
                if valid(&client, false).is_none()
                    || read_setup(&handed).ok() != Some(json!(link.payload))
                {
                    return Some(frozen());
                }
            }
        } else if !absent(&handed).ok()? {
            return Some(frozen());
        }
        let Some(listed) = recovery::listed(&client, &id) else {
            return Some(pause("目标归档或列表状态不可核实。"));
        };
        if valid(&client, false).is_none() {
            return Some(frozen());
        }
        save_mapping()?;
        data["listed"] = json!(listed);
        data["association"] = json!(if legacy { "legacyReadOnly" } else { "verified" });
        data["targetThreadId"] = json!(id.0);
        data["prepared"] = json!(true);
        data["reused"] = json!(!fresh);
        data["discovery"] = json!("readById");
        Some(json!({"success":true,"data":data}))
    }
}

pub fn configured_root(home: &Path) -> Option<PathBuf> {
    let dir = home.join(".macaron");
    private(home).ok()?;
    private(&dir).ok()?;
    Some(PathBuf::from(
        read_setup(&dir.join("setup.json")).ok()?["target"].as_str()?,
    ))
}

// Cancellation and revocation invalidate prior answers even when the data
// and target fingerprints later return to the exact same state.
pub(super) fn epoch(dir: &Path, key: &str) -> Option<Value> {
    let path = crate::setup::state_path(
        dir,
        &read_setup(&dir.join("setup.json")).ok()?,
        &format!("confirmation-{key}"),
    )?;
    if absent(&path).ok()? {
        return Some(Value::Null);
    }
    let value = read_setup(&path).ok()?;
    Uuid::parse_str(value.as_str()?).ok()?;
    Some(value)
}
pub(super) fn advance(dir: &Path, key: &str) -> Option<()> {
    let path = crate::setup::state_path(
        dir,
        &read_setup(&dir.join("setup.json")).ok()?,
        &format!("confirmation-{key}"),
    )?;
    let tmp = dir.join(format!(".approval-{}", Uuid::new_v4()));
    let value = json!(Uuid::new_v4());
    persist(&tmp, &value)?;
    #[cfg(windows)]
    crate::local::ntfs::replace(&tmp, &path).ok()?;
    #[cfg(unix)]
    {
        std::fs::rename(tmp, path).ok()?;
        File::open(dir).ok()?.sync_all().ok()?;
    }
    (epoch(dir, key)? == value).then_some(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn origin_syntax_and_deepest_root_are_independent_of_destination() {
        use super::*;
        let pairs = Pairs::from([
            ("/src".into(), "one".into()),
            ("/src/ui".into(), "two".into()),
        ]);
        for (cwd, expected) in [
            ("/src", Some("one")),
            ("/src/uix", Some("one")),
            ("/src/ui/work", Some("two")),
            ("/src/ui/../work", None),
            ("/src2", None),
            ("/SRC", None),
            ("//src/ui", None),
        ] {
            assert_eq!(deepest(&pairs, cwd).map(|p| p.1), expected);
        }
        let mut windows = Pairs::from([
            (r"C:\src".into(), "one".into()),
            ("c:/src/UI".into(), "two".into()),
        ]);
        assert_eq!(deepest(&windows, r"\\?\C:\src\ui\sub").unwrap().1, "two");
        windows.insert("C:/SRC/ui".into(), "three".into());
        assert!(deepest(&windows, "C:/src/UI").is_none());
        assert_eq!(
            source_parts(r"\\?\UNC\host\share\dir"),
            source_parts(r"\\host\share\dir")
        );
        assert!(source_valid(r"\\host\share"));
        assert!(source_valid(r"/src/a\b"));
        for invalid in [
            r"\\?\UNC\?\share",
            r"\\host\share\.\dir",
            r"\\?\C:\src\..\escape",
            r"C:\src\.\skip",
            r"C:src",
            r"C:\src\.. \escape",
            r"\\.\drive\foo",
            r"\\?\GLOBALROOT\Device",
            r"C:\src\a:ads",
            r"\\host",
            "relative",
            "/x/./y",
        ] {
            assert!(!source_valid(invalid));
        }
    }
    #[test]
    fn all_pages_must_agree_on_one_project() {
        use crate::capture::{Candidate, Candidates};
        for (matches, expected) in [
            (vec![0], true),
            (vec![100], true),
            (vec![1, 100], false),
            (vec![], false),
        ] {
            let mut calls = 0;
            let result = project_matches("target", &json!(["root"]), |cursor| {
                let (range, next) = match cursor {
                    None => (0..100, Some("next".into())),
                    Some("next") => (100..101, None),
                    _ => panic!("unexpected cursor"),
                };
                calls += 1;
                Some(Candidates {
                    items: range
                        .map(|i| Candidate {
                            id: if matches.contains(&i) {
                                "target".into()
                            } else {
                                i.to_string()
                            },
                            name: String::new(),
                            roots: vec!["root".into()],
                        })
                        .collect(),
                    next,
                })
            });
            assert_eq!(calls, 2);
            assert_eq!(result.is_some(), expected);
        }
        assert!(
            project_matches("target", &json!(["root"]), |_| Some(Candidates {
                items: vec![Candidate {
                    id: "target".into(),
                    name: String::new(),
                    roots: vec!["changed".into()]
                }],
                next: None
            }))
            .is_none()
        );
    }

    #[test]
    fn skipped_later_member_does_not_cancel_existing_history_access() {
        assert!(visible(true, true, 0, Purpose::GrantedRead));
        assert!(!visible(true, false, 1, Purpose::GrantedRead));
        assert!(visible(false, false, 1, Purpose::Read));
        assert!(!visible(false, false, 1, Purpose::Restore));
        for purpose in [Purpose::Read, Purpose::Restore] {
            assert!(!visible(false, false, 0, purpose));
            assert!(!visible(true, false, 1, purpose));
            assert!(!visible(true, true, 0, purpose));
            assert!(visible(false, true, 1, purpose));
        }
    }
    use super::*;
    #[test]
    fn mapping_requires_the_exact_origin_and_existing_descendants() {
        let base = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        let target = base.join("target");
        let source = base.join("offline");
        let nested = target.join("sub");
        std::fs::create_dir_all(&nested).unwrap();
        for (root, cwd) in [
            (r"C:\work", r"C:\work\sub"),
            (r"\\?\UNC\host\share", r"\\host\share\sub"),
            (r"\\?\C:\work", "C:/work/sub"),
            (r"\\server\share", r"\\server\share\sub"),
            ("C:/Work", "c:/work/sub"),
            (r"\\Server\SHARE\Root", r"\\server\share\root\sub"),
            ("/work", "/work/sub"),
        ] {
            assert_eq!(
                mapped(Path::new(root), Path::new(cwd), &target),
                Some(nested.clone())
            );
        }
        for (root, cwd) in [
            ("/Work", "/work/sub"),
            (r"C:\work", r"D:\work\sub"),
            (r"C:\work", r"C:\work\..\sub"),
            (r"C:\work", r"C:\work-other\sub"),
            ("/work", r"/work/..\sub"),
            ("/work", "/work/C:/sub"),
            ("/work", r"C:\work\sub"),
            (r"C:work", r"C:work\sub"),
        ] {
            assert!(mapped(Path::new(root), Path::new(cwd), &target).is_none());
        }
        assert_eq!(
            mapped(&source, &source.join("sub"), &target),
            Some(nested.clone())
        );
        for invalid in [
            base.join("offline-other"),
            source.join("../target"),
            source.join("missing"),
            PathBuf::from("sub"),
        ] {
            assert_eq!(mapped(&source, &invalid, &target), None)
        }
        std::fs::remove_dir_all(base).unwrap()
    }
}

#[test]
fn legacy_replay_keeps_project_access() {
    let mut store = Memory::default();
    let device = Uuid::new_v4();
    let scope = Scope {
        dataset: "db",
        device,
        sync_id: "sync",
        native_project: "project",
        threads: &["thread"],
    };
    let snapshot = Uuid::new_v4().to_string();
    let dependency = ObjectRef::seal(b"fixture");
    let manifest=put(&mut store,&bytes(&json!({
        "dataset":"db","origin":{"deviceId":device,"deviceName":"test"},
        "sync_id":"sync","native_project":"project","snapshot":snapshot,"project":{},
        "members":[{"thread":"thread","business":(vec![0u8;32]),"info":{},"receipt":dependency,"content":dependency,"masked":1}],"skipped":0
    })).unwrap()).unwrap();
    let v = VersionRef {
        dataset: "db".into(),
        device: device.to_string(),
        snapshot,
        manifest,
    };
    let catalog = put(
        &mut store,
        &bytes(&Catalog {
            format: FORMAT,
            sync_id: "sync".into(),
            native_project: "project".into(),
            versions: vec![v.clone()],
        })
        .unwrap(),
    )
    .unwrap();
    store
        .compare_exchange("head", None, &catalog.key())
        .unwrap();
    for _ in 0..2 {
        let saved = load(&store, &scope, &v).unwrap();
        assert!(offline::project_readable(&store, &saved, &v.snapshot));
        complete(&mut store, &scope, "head", &v).unwrap();
        assert!(matches!(
            store.get(&marker(&v.snapshot)),
            Err(Storage::Missing)
        ));
    }
}

mod project;
pub use project::ProjectRestore;

pub(super) fn representation(
    store: &Local,
    scope: &Scope,
    catalog: &mut Catalog,
    index: usize,
    default: bool,
) -> Option<(usize, Snapshot)> {
    let mut verified = |i: usize| -> Option<Snapshot> {
        let v = catalog.versions[i].clone();
        let proof: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
        let tail = catalog.versions.split_off(i + 1);
        let prefix = bytes(&catalog).ok()?;
        catalog.versions.extend(tail);
        if proof.version != v
            || proof.sync != catalog.sync_id
            || proof.native != catalog.native_project
            || proof.generation != i + 1
            || ObjectRef::seal(&prefix) != proof.catalog
            || store.get(&proof.catalog.key()).ok()? != prefix
        {
            return None;
        }
        load(store, scope, &v).ok()
    };
    let snapshot = verified(index)?;
    let mut selected_index = index;
    let snapshot = if default && index > 0 && snapshot.publication == Some(Publication::Mask) {
        if let Some(other) = verified(index - 1).filter(|other| {
            pair_matches(&snapshot, other, Publication::Original)
                && other
                    .members
                    .iter()
                    .all(|m| m.original.is_some() && m.masked == 0)
        }) {
            selected_index = index - 1;
            other
        } else {
            snapshot
        }
    } else {
        snapshot
    };
    Some((selected_index, snapshot))
}
