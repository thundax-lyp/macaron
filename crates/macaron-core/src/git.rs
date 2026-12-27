//! A disposable, no-checkout clone per operation. Only blobs selected from
//! the observed commit enter the private ObjectStore. Never run tree filters.
use crate::{
    contracts::Failure,
    credential::{System, Target, Vault, MISSING},
    local::{checks::*, Local},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use uuid::Uuid;

const BAD: &str = "无法确认 Git 专用仓库、权限或分支版本。请核对目标并重新预览。";
const EMPTY: &str = "0000000000000000000000000000000000000000";
fn git() -> Command {
    #[cfg(unix)]
    let mut c = Command::new("/usr/bin/git");
    #[cfg(windows)]
    let mut c = Command::new("git.exe");
    c.env_clear();
    #[cfg(windows)]
    for k in ["SystemRoot", "PATH", "TEMP", "TMP"] {
        if let Some(v) = std::env::var_os(k) {
            c.env(k, v);
        }
    }
    #[cfg(unix)]
    c.env("PATH", "/usr/bin:/bin");
    c.env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .args([
            "-c",
            "http.followRedirects=false",
            "-c",
            "credential.helper=",
            "-c",
            "user.name=Macaron",
            "-c",
            "user.email=backup@localhost",
        ]);
    c
}
fn output(c: &mut Command) -> Result<String> {
    let o = c.output().map_err(|_| BAD)?;
    if !o.status.success() {
        return Err(BAD);
    }
    String::from_utf8(o.stdout)
        .map(|s| s.trim_end().to_string())
        .map_err(|_| BAD)
}
fn oid(v: &str) -> bool {
    v.len() == 40 && v.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    url: String,
    branch: String,
}
impl Endpoint {
    pub fn new(url: &str, branch: &str) -> Result<Self> {
        let e = Self {
            url: url.into(),
            branch: branch.into(),
        };
        let name = e.reference();
        if branch.starts_with('-') || output(git().args(["check-ref-format", &name])).is_err() {
            return Err(BAD);
        }
        if let Some(p) = e.path() {
            if !url.starts_with("file:///")
                || url.starts_with("file:////")
                || url.contains(['@', '?', '#', '%', '\\'])
                || url.contains(char::is_control)
                || !p.is_absolute()
                || !p.to_string_lossy().ends_with(".git")
            {
                return Err(BAD);
            }
        } else {
            e.account()?;
            let rest = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://127.0.0.1:"))
                .ok_or(MISSING)?;
            let (host, path) = rest.split_once('/').ok_or(BAD)?;
            if host.is_empty()
                || path.split('/').any(|p| matches!(p, "" | "." | ".."))
                || url.starts_with("http:") && host.parse::<u16>().is_err()
            {
                return Err(BAD);
            }
        }
        Ok(e)
    }
    pub(crate) fn separate(&self, other: &Path) -> bool {
        self.path().is_none_or(|p| !crate::local::overlap(p, other))
    }
    fn path(&self) -> Option<&Path> {
        let p = self.url.strip_prefix("file://")?;
        #[cfg(windows)]
        let p = p.strip_prefix('/').unwrap_or(p);
        Some(Path::new(p))
    }
    fn reference(&self) -> String {
        format!(
            "refs/heads/{}",
            if self.branch.is_empty() {
                "main"
            } else {
                &self.branch
            }
        )
    }
    fn account(&self) -> Result<Target> {
        Target::new("git", &[&self.url, &self.branch])
    }
    pub fn verify(&self, home: &Path, t: &Target, value: &[u8]) -> bool {
        let check = || -> Result<bool> {
            if self.path().is_some() || self.account()?.id() != t.id() {
                return Err(BAD);
            }
            private(home)?;
            let dir = home.join(".macaron");
            let config = dir.join("setup.json");
            let expected = if absent(&dir)? {
                None
            } else {
                private(&dir)?;
                if absent(&config)? {
                    None
                } else {
                    let c = read_setup(&config)?;
                    (c["git"] == json!(self)).then(|| c["dataset"].clone())
                }
            };
            let observed = GitStore::open(self, Some(value))?;
            if expected
                .is_some_and(|id| observed.dataset.is_none() || json!(observed.dataset) != id)
            {
                return Err(BAD);
            }
            // An anonymous listing cannot authenticate the submitted token.
            observed.anonymous_denied()
        };
        check().unwrap_or(false)
    }
    pub fn anchor(&self, home: &Path) -> PathBuf {
        home.join(format!(
            ".macaron-git-{:x}",
            Sha256::digest(json!(self).to_string())
        ))
    }
    pub(crate) fn parse(v: &Value) -> Result<Self> {
        let e: Self = serde_json::from_value(v.clone()).map_err(|_| BAD)?;
        Self::new(&e.url, &e.branch)
    }
    fn access(&self) -> Result<Option<Vec<u8>>> {
        if let Some(p) = self.path() {
            // file URLs use '/' even though NTFS canonical paths use '\\'.
            #[cfg(windows)]
            let native = PathBuf::from(p.to_str().ok_or(BAD)?.replace('/', "\\"));
            #[cfg(windows)]
            let p = native.as_path();
            private(p)?;
            // Only dedicated, trusted local bare stores. Never accept local
            // command settings, object alternates, or executable store hooks.
            if !p
                .join("config")
                .symlink_metadata()
                .is_ok_and(|m| m.is_file())
                || !absent(&p.join("objects/info/alternates"))?
                || !absent(&p.join("objects/info/http-alternates"))?
                || !absent(&p.join("commondir"))?
                || !absent(&p.join("info/attributes"))?
                || !absent(&p.join("shallow"))?
            {
                return Err(BAD);
            }
            for name in ["objects", "refs", "hooks", "objects/info", "refs/heads"] {
                let path = p.join(name);
                if !absent(&path)? && !path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                    return Err(BAD);
                }
            }
            if !absent(&p.join("hooks"))? {
                for hook in fs::read_dir(p.join("hooks")).map_err(|_| BAD)? {
                    if !hook
                        .map_err(|_| BAD)?
                        .file_name()
                        .to_string_lossy()
                        .ends_with(".sample")
                    {
                        return Err(BAD);
                    }
                }
            }
            let keys = output(git().current_dir(p).args([
                "config",
                "--file",
                "config",
                "--no-includes",
                "--name-only",
                "--list",
            ]))?;
            if keys.lines().any(|k| {
                !matches!(
                    k,
                    "core.repositoryformatversion"
                        | "core.filemode"
                        | "core.bare"
                        | "core.ignorecase"
                        | "core.precomposeunicode"
                        | "core.symlinks"
                        | "core.logallrefupdates"
                        | "core.protectntfs"
                        | "receive.denynonfastforwards"
                        | "receive.denydeletes"
                        | "receive.fsckobjects"
                )
            }) {
                return Err(BAD);
            }
            if output(
                git()
                    .current_dir(p)
                    .args(["rev-parse", "--absolute-git-dir"]),
            )?
            .replace('\\', "/")
                != p.to_string_lossy().replace('\\', "/")
            {
                return Err(BAD);
            }
            if output(
                git()
                    .current_dir(p)
                    .args(["rev-parse", "--is-bare-repository"]),
            )? != "true"
            {
                return Err(BAD);
            }
            Ok(None)
        } else {
            System.read(&self.account()?)?.map(Some).ok_or(MISSING)
        }
    }
}
// Only for existing, private Git working directories. Keep the original
// spelling for storage identities and never rewrite arbitrary endpoint URLs.
pub fn command_directory(path: &Path) -> Result<&Path> {
    #[cfg(windows)]
    {
        let plain = dunce::simplified(path);
        if !crate::local::same_root(path, plain) {
            return Err(BAD);
        }
        Ok(plain)
    }
    #[cfg(unix)]
    Ok(path)
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn mkdir(p: &Path) -> Result<()> {
    crate::local::create_dir(p).map_err(|_| BAD)?;
    private(p)
}
pub(crate) struct GitStore {
    temp: Temp,
    command_dir: PathBuf,
    endpoint: Endpoint,
    auth: Option<Vec<u8>>,
    pub(crate) base: String,
    files: BTreeMap<String, String>,
    pub(crate) view: PathBuf,
    pub(crate) dataset: Option<Uuid>,
}
impl GitStore {
    fn cmd(&self) -> Command {
        let mut c = git();
        c.current_dir(&self.command_dir)
            .env("HOME", &self.command_dir);
        if let Some(v) = &self.auth {
            c.env("GIT_CONFIG_COUNT", "1")
                .env("GIT_CONFIG_KEY_0", "http.extraHeader")
                .env(
                    "GIT_CONFIG_VALUE_0",
                    format!("Authorization: Bearer {}", String::from_utf8_lossy(v)),
                );
        }
        c
    }
    fn run(&self, args: &[&str]) -> Result<String> {
        output(self.cmd().args(args))
    }
    // Only the anonymous Git request gets header tracing. No supplied
    // credentials, no body, no trace file, no propagation of raw diagnostics.
    fn anonymous_denied(&self) -> Result<bool> {
        let out = git()
            .current_dir(&self.command_dir)
            .env("HOME", &self.command_dir)
            .env("GIT_TRACE_CURL", "1")
            .env("GIT_TRACE_CURL_NO_DATA", "1")
            .args(["ls-remote", "--refs", &self.endpoint.url])
            .output()
            .map_err(|_| BAD)?;
        if out.status.success() {
            return Ok(false);
        }
        let trace = String::from_utf8_lossy(&out.stderr);
        let mut statuses = trace.lines().filter_map(|line| {
            let (_, header) = line.split_once("<= Recv header: ")?;
            header
                .strip_prefix("HTTP/")?
                .split_ascii_whitespace()
                .nth(1)
        });
        // Multiple responses do not prove which request failed.
        Ok(matches!(statuses.next(), Some("401" | "403")) && statuses.next().is_none())
    }
    pub(crate) fn still_current(&self) -> bool {
        self.head().is_ok_and(|tip| tip == self.base)
    }
    fn head(&self) -> Result<String> {
        let s = self.run(&["ls-remote", "--refs", &self.endpoint.url])?;
        if s.is_empty() {
            return Ok(EMPTY.into());
        }
        let (id, r) = s.split_once('\t').ok_or(BAD)?;
        if !oid(id) || r != self.endpoint.reference() {
            return Err(BAD);
        }
        Ok(id.into())
    }
    pub(crate) fn connect(e: &Endpoint) -> Result<Self> {
        Self::open(e, e.access()?.as_deref())
    }
    fn open(e: &Endpoint, auth: Option<&[u8]>) -> Result<Self> {
        if auth
            .is_some_and(|v| v.is_empty() || v.len() > 4096 || !v.iter().all(u8::is_ascii_graphic))
        {
            return Err(BAD);
        }
        let root = std::env::temp_dir()
            .canonicalize()
            .map_err(|_| BAD)?
            .join(Uuid::new_v4().to_string());
        mkdir(&root)?;
        let temp = Temp(root);
        let view = temp.0.join("view");
        mkdir(&view)?;
        let mut g = Self {
            command_dir: command_directory(&temp.0)?.to_owned(),
            temp,
            endpoint: e.clone(),
            auth: auth.map(Vec::from),
            base: String::new(),
            files: BTreeMap::new(),
            view,
            dataset: None,
        };
        g.run(&["init", "--template=", "--quiet"])?;
        g.base = g.head()?;
        if g.base != EMPTY {
            g.run(&[
                "fetch",
                "--no-tags",
                "--no-recurse-submodules",
                &e.url,
                &e.reference(),
            ])?;
            if g.run(&["rev-parse", "FETCH_HEAD"])? != g.base {
                return Err(BAD);
            }
            g.run(&["read-tree", &g.base])?;
            for row in g.run(&["ls-tree", "-r", &g.base])?.lines() {
                let (id, path) = row
                    .strip_prefix("100644 blob ")
                    .and_then(|v| v.split_once('\t'))
                    .ok_or(BAD)?;
                let (scope, file) = path.split_once('/').ok_or(BAD)?;
                let hash = file
                    .strip_prefix("obj-")
                    .or_else(|| file.strip_prefix("ref-"))
                    .ok_or(BAD)?;
                if !oid(id)
                    || hash.len() != 64
                    || !hash
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                    || scope != "repository" && Uuid::parse_str(scope).is_err()
                {
                    return Err(BAD);
                }
                g.files.insert(path.into(), id.into());
            }
            if g.files
                .keys()
                .filter(|p| p.starts_with("repository/"))
                .count()
                != 2
            {
                return Err(BAD);
            }
            g.extract("repository", &g.view)?;
            let id = crate::remote::dataset(&Local::open(&g.view).map_err(|_| BAD)?).ok_or(BAD)?;
            g.dataset = Some(id);
        }
        Ok(g)
    }
    fn extract(&self, scope: &str, dir: &Path) -> Result<()> {
        let ids = self
            .files
            .iter()
            .filter(|(name, _)| name.starts_with(&format!("{scope}/")))
            .map(|(_, id)| format!("{id}\n"))
            .collect::<String>();
        let list = self.temp.0.join("batch");
        fs::write(&list, ids).map_err(|_| BAD)?;
        let out = self
            .cmd()
            .args(["cat-file", "--batch"])
            .stdin(fs::File::open(list).map_err(|_| BAD)?)
            .output()
            .map_err(|_| BAD)?;
        if !out.status.success() {
            return Err(BAD);
        }
        let mut data = out.stdout.as_slice();
        for (name, id) in &self.files {
            let Some(file) = name.strip_prefix(&format!("{scope}/")) else {
                continue;
            };
            let end = data.iter().position(|c| *c == b'\n').ok_or(BAD)?;
            let size = std::str::from_utf8(&data[..end])
                .map_err(|_| BAD)?
                .strip_prefix(&format!("{id} blob "))
                .ok_or(BAD)?
                .parse::<usize>()
                .map_err(|_| BAD)?;
            let (blob, tail) = data[end + 1..].split_at_checked(size).ok_or(BAD)?;
            data = tail.strip_prefix(b"\n").ok_or(BAD)?;
            if blob.starts_with(b"version https://git-lfs.github.com/spec/") {
                return Err("Git LFS 实体未验证，停止读取。");
            }
            crate::local::create_file(&dir.join(file))
                .and_then(|mut f| f.write_all(blob))
                .map_err(|_| BAD)?;
        }
        Ok(())
    }
    pub(crate) fn configured(c: &Value) -> Result<Option<Self>> {
        let Some(v) = c.get("git") else {
            return Ok(None);
        };
        let e = Endpoint::parse(v)?;
        let root = Path::new(c["target"].as_str().ok_or(BAD)?);
        if e.anchor(root.parent().ok_or(BAD)?) != root {
            return Err(BAD);
        }
        let g = Self::connect(&e)?;
        let id = g.dataset.ok_or(BAD)?;
        if c["dataset"] != json!(id) {
            return Err(BAD);
        }
        Ok(Some(g))
    }
    pub(crate) fn separate(&self, p: &Path) -> bool {
        self.endpoint.separate(p)
    }
    pub(crate) fn device(&self, id: Uuid) -> Result<(Local, fs::File)> {
        self.extract(&id.to_string(), &self.view)?;
        Ok((Local::open(&self.view).map_err(|_| BAD)?, lock(&self.view)?))
    }
    pub(crate) fn snapshot(&self, id: &str, codec: Option<&crate::vault::Codec>) -> Option<Local> {
        let key = format!(
            "obj-{:x}",
            Sha256::digest(json!({"Named":format!("published-v1:{id}")}).to_string())
        );
        let key = codec.map_or_else(|| key.clone(), |c| c.address(&key));
        let mut matches = self
            .files
            .keys()
            .filter_map(|p| p.strip_suffix(&format!("/{key}")));
        let scope = matches.next()?;
        Uuid::parse_str(scope).ok()?;
        if matches.next().is_some() {
            return None;
        }
        self.extract(scope, &self.view).ok()?;
        let raw = fs::read(self.view.join(&key)).ok()?;
        let bytes = match codec {
            Some(c) => c.decode(&key, &raw).ok()?,
            None => raw,
        };
        let proof: Value = serde_json::from_slice(&bytes).ok()?;
        if proof["version"]["device"] != scope {
            return None;
        }
        Local::open(&self.view).ok()
    }
}

impl GitStore {
    fn candidate(&self, scope: &str) -> Result<String> {
        ensure_files(&self.view)?;
        for entry in fs::read_dir(&self.view).map_err(|_| BAD)? {
            let name = entry
                .map_err(|_| BAD)?
                .file_name()
                .into_string()
                .map_err(|_| BAD)?;
            if name == ".macaron.lock" {
                continue;
            }
            if fs::read(self.view.join(&name))
                .map_err(|_| BAD)?
                .starts_with(b"version https://git-lfs.github.com/spec/")
            {
                return Err(BAD);
            }
            let id = self.run(&["hash-object", "-w", "--no-filters", &format!("view/{name}")])?;
            if !oid(&id) {
                return Err(BAD);
            }
            if let Some(old) = self.files.get(&format!("repository/{name}")) {
                if old == &id {
                    continue;
                }
                // Only a header rotation may replace the repository envelope.
                if scope != "repository" || !name.starts_with("obj-") {
                    return Err(BAD);
                }
            }
            let key = format!("{scope}/{name}");
            if let Some(old) = self.files.get(&key) {
                if *old == id {
                    continue;
                }
                if scope != "repository" && !name.starts_with("ref-") {
                    return Err(BAD);
                }
            }
            self.run(&["update-index", "--add", "--cacheinfo", "100644", &id, &key])?;
        }
        let tree = self.run(&["write-tree"])?;
        let mut args = vec!["commit-tree", &tree, "-m", "Macaron snapshot batch"];
        if self.base != EMPTY {
            args.extend(["-p", &self.base])
        }
        self.run(&args)
    }
    pub(crate) fn publish(&self, scope: &str) -> std::result::Result<(), Failure> {
        self.publish_with(scope, || Ok(()))
    }
    pub(crate) fn publish_with(
        &self,
        scope: &str,
        before_push: impl FnOnce() -> std::result::Result<(), Failure>,
    ) -> std::result::Result<(), Failure> {
        let denied = || Failure::Rejected(BAD.into());
        let commit = self.candidate(scope).map_err(|_| denied())?;
        // Normal push alone permits recreation after deletion. Compare the
        // receive-pack advertisement too, then rely on its atomic old-id check.
        self.install_guard()?;
        let unavailable = |_: &str| Failure::Unknown("无法复核 Git 远端。".into());
        if self.endpoint.access().map_err(unavailable)? != self.auth
            || self.head().map_err(unavailable)? != self.base
        {
            return Err(denied());
        }
        before_push()?;
        self.push(&commit)
    }
    fn install_guard(&self) -> std::result::Result<(), Failure> {
        let denied = || Failure::Rejected(BAD.into());
        let hooks = self.temp.0.join(".git/hooks");
        mkdir(&hooks).map_err(|_| denied())?;
        let hook = hooks.join("pre-push");
        fs::write(
            &hook,
            br#"#!/bin/sh
if read -r src new dst old && test "$old" = "$MACARON_BASE" && test "$dst" = "$MACARON_REF"
then
    exit 0
fi
: > .git/stale
exit 1
"#,
        )
        .map_err(|_| denied())?;
        #[cfg(unix)]
        fs::set_permissions(hook, fs::Permissions::from_mode(0o700)).map_err(|_| denied())?;
        Ok(())
    }
    fn push(&self, commit: &str) -> std::result::Result<(), Failure> {
        let branch = self.endpoint.reference();
        let result = self
            .cmd()
            .env("MACARON_BASE", &self.base)
            .env("MACARON_REF", &branch)
            .args([
                "push",
                "--porcelain",
                &self.endpoint.url,
                &format!("{commit}:{branch}"),
            ])
            .output();
        self.reconcile(
            commit,
            self.temp.0.join(".git/stale").is_file()
                || result.is_ok_and(|v| {
                    v.stdout.split(|b| *b == b'\n').any(|l| {
                        l.starts_with(b"!\t")
                            && l.split(|b| *b == b'\t').nth(2).is_some_and(|s| {
                                s.starts_with(b"[rejected]") || s.starts_with(b"[remote rejected]")
                            })
                    })
                }),
        )
    }
    fn reconcile(&self, commit: &str, rejected: bool) -> std::result::Result<(), Failure> {
        let unknown = || Failure::Unknown("Git 回执未知，请先核对远端。".into());
        let actual = self.head().map_err(|_| unknown())?;
        if actual == commit {
            return Ok(());
        }
        if actual != EMPTY && actual != self.base {
            self.run(&[
                "fetch",
                "--no-tags",
                "--no-recurse-submodules",
                &self.endpoint.url,
                &self.endpoint.reference(),
            ])
            .map_err(|_| unknown())?;
            if self
                .run(&["rev-parse", "FETCH_HEAD"])
                .map_err(|_| unknown())?
                != actual
            {
                return Err(unknown());
            }
            if self
                .run(&["merge-base", "--is-ancestor", commit, &actual])
                .is_ok()
            {
                return Ok(());
            }
        }
        if rejected {
            Err(Failure::Rejected(BAD.into()))
        } else {
            Err(unknown())
        }
    }
}

#[cfg(test)]
#[path = "git_tests.rs"]
mod tests;
