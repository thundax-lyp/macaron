//! Read a formal Local replica without importing the publisher's identity.
//! Completion records locate a generation. The current device ref and the
//! exact catalog prefix must independently agree with it.
use macaron_core::{storage::local::Platform, sync::coordination::Increment};
pub(super) mod chain;
pub mod origin;
mod recovery;
pub mod repair;
pub(super) use recovery::KIND as ATTACHMENT_KIND;
mod succession;
pub(crate) use chain::extend;
pub mod single;
use crate::{
    capture::{History, Project},
    media,
    objects::{decode, encode, ObjectRef, VersionRef},
    project::ProjectInfo,
    protection::comparison::tag,
    query as history,
    query::offline,
    repository::*,
    risk,
    snapshot::model::*,
    storage::{Error as Storage, Key, Memory, ObjectStore},
    sync::sources,
};
#[cfg(test)]
use crate::{
    segments,
    session::{OriginTurn, ThreadInfo},
    versions::FORMAT,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use uuid::Uuid;

use crate::{
    binding::{Candidate, Choice, Policy, Root, Settings},
    contracts::NativeThreadId,
    local::{checks::*, Local},
    provider::Native,
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::fs::File;
use std::{
    io::Write,
    path::{Component, Path, PathBuf},
};

use crate::repository::publication::{marker, Completion};
pub struct Replica<'a> {
    pub connection: Option<crate::remote::Connection>,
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
mod batch;
mod content;
use batch::Batch;
mod replica;
use content::*;
mod mapping;
use mapping::*;
mod native;
mod planning;
pub(crate) use mapping::source_valid;
impl<'a> Restore<'a> {
    // Reopen a receipt in the configured repository without deriving any new grants.
    pub(crate) fn handoff(
        home: &'a Path,
        host: &'a Path,
        root: &'a Path,
        version: &'a VersionRef,
        thread: &'a str,
        map: &'a [Pair<'a>],
        connection: Option<crate::remote::Connection>,
    ) -> Self {
        Self {
            home,
            host,
            from_default: true,
            map,
            replica: Replica {
                connection,
                root,
                snapshot: &version.snapshot,
                thread,
            },
        }
    }
}
pub struct Restore<'a> {
    pub from_default: bool,
    pub home: &'a Path,
    pub host: &'a Path,
    pub replica: Replica<'a>,
    pub map: &'a [Pair<'a>],
}
// Evidence required for continuing an existing native handoff. A restore
// with no guard may not reuse or retire a target on the caller's behalf.
pub(crate) trait ReceiveGuard {
    fn candidates(&self) -> Option<&sources::candidates::Group>;
    fn recovery(&self) -> Option<&String>;
    fn unchanged(&self, id: &str) -> bool;
    fn advancing(&self, id: &str) -> bool;
    fn moved_from(&self) -> Option<&Value>;
    fn moved_tail(
        &self,
        platform: Platform,
        dir: &Path,
        client: &dyn Native,
        id: &str,
        target: &str,
        cwd: &Path,
    ) -> Option<usize>;
    fn destination(&self) -> (&Value, &Value);
    fn verify_images(&self, platform: Platform, dir: &Path) -> Option<()>;
    fn before_receive(&self, platform: Platform, dir: &Path, id: &str) -> Option<&Increment>;
}
enum NativeMode<'a> {
    Status(&'a str, &'a str),
    Single(&'a std::cell::Cell<bool>),

    ProjectPreview(
        &'a Plan,
        Option<&'a Batch>,
        Option<&'a dyn ReceiveGuard>,
        bool,
    ),
    ProjectWrite(
        Option<&'a Batch>,
        Option<&'a dyn ReceiveGuard>,
        Option<&'a sources::candidates::Group>,
    ),
    Recover(Option<&'a Plan>, &'a VersionRef),
}
struct Plan {
    local_text: bool,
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

pub(crate) fn association_key(version: &VersionRef, thread: &str) -> String {
    digest(json!([
        version.dataset,
        version.device,
        version.snapshot,
        thread
    ]))
}

pub(super) mod dependencies;

pub(crate) fn digest(value: Value) -> String {
    format!("{:x}", Sha256::digest(value.to_string()))
}

fn default_target(platform: Platform, dir: &Path, c: &Value, sync: &str) -> Option<Option<String>> {
    if sync != directory::DEFAULT {
        return Some(None);
    }
    let path = crate::setup::state_path(dir, c, "default-target")?;
    if (platform.files.absent)(&path).ok()? {
        return Some(None);
    }
    let saved = (platform.files.read_setup)(&path).ok()?;
    let live = offline::scope(platform, dir, saved["syncId"].as_str()?)?;
    (live["project"] == saved).then_some(Some(saved["roots"][0].as_str()?.to_owned()))
}

pub(crate) fn persist(platform: Platform, path: &Path, value: &Value) -> Option<()> {
    let mut f = (platform.files.create_file)(path).ok()?;
    (platform.files.ensure_file)(path).ok()?;
    f.write_all(value.to_string().as_bytes()).ok()?;
    f.sync_all().ok()?;
    #[cfg(unix)]
    File::open(path.parent()?).ok()?.sync_all().ok()?;
    ((platform.files.read_setup)(path).ok().as_ref() == Some(value)).then_some(())
}

impl Restore<'_> {
    pub fn execute<T: Native>(
        &self,
        platform: Platform,
        answers: &[(&str, &str)],
        dry: bool,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        self.with_archived(platform, answers, dry, false, connect)
    }
    pub fn with_archived<T: Native>(
        &self,
        platform: Platform,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let busy = || {
            Some(
                json!({"success":false,"error":"恢复目录被占用或无法安全锁定，请释放后重试。","data":{"frozen":true}}),
            )
        };
        let Ok(_home) = (platform.files.lock)(self.home) else {
            return busy();
        };
        let Ok(_config) = (platform.files.lock)(&dir) else {
            return busy();
        };

        let started = std::cell::Cell::new(false);
        let report = self.run_single(platform, answers, dry, include, connect, &started);
        if !started.get()
            || configured_root(platform, self.home).as_deref() != Some(self.replica.root)
        {
            return report;
        }
        crate::config::recent::finish(
            platform,
            &dir,
            crate::config::recent::Operation::Restore,
            report,
            || {
                let c = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
                if c.get("git").is_some() || c.get("s3").is_some() {
                    return None;
                }
                let verified = self.replica.verify(platform, &dir, Purpose::Read)?;
                let policy = sources::Policy::load(platform, &dir)?;
                let version = &verified.proof.version;
                if version.dataset != policy.dataset()
                    || !policy.access().allows(version.device.parse().ok()?)
                {
                    return None;
                }
                Uuid::parse_str(&verified.member.thread).ok()
            },
        )
    }
    fn run_single<T: Native>(
        &self,
        platform: Platform,
        answers: &[(&str, &str)],
        dry: bool,
        include: bool,
        connect: impl FnMut() -> Option<T>,
        started: &std::cell::Cell<bool>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        if self.from_default && configured_root(platform, self.home)? != self.replica.root {
            return None;
        }
        // Revocation needs only the local grant and its bound source. It
        // must stay available with an unavailable host or a frozen intent.
        if !dry && (answers.is_empty() || matches!(answers, [(_, "revoke")])) {
            let path = self.replica.read_key(platform, &dir)?;
            if !(platform.files.absent)(&path).ok()? {
                let grant = (platform.files.read_setup)(&path).ok()?;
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
                    || offline::revoke_scope(
                        platform,
                        &dir,
                        grant["binding"]["project"]["syncId"].as_str()?,
                    )? != grant["binding"]
                {
                    return None;
                }
                let id = digest(json!(["revoke-v1", grant, epoch(platform, &dir, &key)?]));
                let frozen = match (platform.files.read_setup)(&intent) {
                    Ok(saved) if saved.get("side").is_some() => {
                        saved["selection"] != *selected
                            || saved["association"][0] != selected[1]
                            || saved["association"][1] != grant["binding"]
                            || saved["association"][4] != self.replica.thread
                            || saved["replica"] != json!(self.replica.root)
                            || succession::verified_side(platform, &dir, &saved["association"])
                                .is_none()
                    }
                    Ok(saved) if saved.is_array() => {
                        (platform.files.read_setup)(&intent.with_extension("ready")).is_err()
                    }
                    Ok(saved) => {
                        saved["association"][0] != selected[1]
                            || saved["association"][1] != grant["binding"]
                            || saved["association"][4] != self.replica.thread
                            || succession::receipt(
                                platform,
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
                            .any(|ext| {
                                !(platform.files.absent)(&intent.with_extension(ext))
                                    .unwrap_or(false)
                            })
                            || succession::received_version(
                                platform,
                                &dir,
                                &proof,
                                self.replica.thread,
                            )
                    }
                };
                if let [(given, "revoke")] = answers {
                    if *given != id {
                        return None;
                    }
                    advance(platform, &dir, &key)?;
                    std::fs::remove_file(&path).ok()?;
                    #[cfg(unix)]
                    File::open(&dir).ok()?.sync_all().ok()?;
                    (platform.files.absent)(&path).ok()?.then_some(())?;
                    return Some(
                        json!({"success":true,"data":{"readGranted":false,"frozen":frozen}}),
                    );
                }
                let mut report=self.native(platform,&dir,answers,(dry,include),connect,NativeMode::Single(started)).unwrap_or_else(||json!({"success":false,"error":"恢复暂停，仍可撤销阅读。","data":{"frozen":frozen}}));
                if report["confirmations"].is_null() {
                    report["confirmations"] = json!([])
                }
                // Prefer a fresh decision for the same replica. A moved or
                // unavailable replica must still allow local removal.
                let granted = replica::current_grant(platform, &dir, &grant).is_some();
                report["data"]["readGranted"] = json!(granted);
                if !granted
                    && report["confirmations"]
                        .as_array()?
                        .iter()
                        .any(|q| q["subject"] == "offlineRead")
                {
                    return Some(report);
                }
                report["confirmations"].as_array_mut()?.push(json!({"id":id,"subject":"offlineRead","question":"撤销此版本的副本阅读许可？","options":[{"value":"revoke","label":"撤销阅读"}]}));
                return Some(report);
            }
        }
        self.native(
            platform,
            &dir,
            answers,
            (dry, include),
            connect,
            NativeMode::Single(started),
        )
    }
}
pub fn configured_root(platform: Platform, home: &Path) -> Option<PathBuf> {
    let dir = home.join(".macaron");
    (platform.files.private)(home).ok()?;
    (platform.files.private)(&dir).ok()?;
    Some(PathBuf::from(
        (platform.files.read_setup)(&dir.join("setup.json")).ok()?["target"].as_str()?,
    ))
}

// Cancellation and revocation invalidate prior answers even when the data
// and target fingerprints later return to the exact same state.
pub(super) fn epoch(platform: Platform, dir: &Path, key: &str) -> Option<Value> {
    let path = crate::setup::state_path(
        dir,
        &(platform.files.read_setup)(&dir.join("setup.json")).ok()?,
        &format!("confirmation-{key}"),
    )?;
    if (platform.files.absent)(&path).ok()? {
        return Some(Value::Null);
    }
    let value = (platform.files.read_setup)(&path).ok()?;
    Uuid::parse_str(value.as_str()?).ok()?;
    Some(value)
}
pub(super) fn advance(platform: Platform, dir: &Path, key: &str) -> Option<()> {
    let path = crate::setup::state_path(
        dir,
        &(platform.files.read_setup)(&dir.join("setup.json")).ok()?,
        &format!("confirmation-{key}"),
    )?;
    let tmp = dir.join(format!(".approval-{}", Uuid::new_v4()));
    let value = json!(Uuid::new_v4());
    persist(platform, &tmp, &value)?;
    (platform.files.publish_record)(&tmp, &path).ok()?;
    (epoch(platform, dir, key)? == value).then_some(())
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
                mapped(
                    macaron_adapters::PLATFORM,
                    Path::new(root),
                    Path::new(cwd),
                    &target
                ),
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
            assert!(mapped(
                macaron_adapters::PLATFORM,
                Path::new(root),
                Path::new(cwd),
                &target
            )
            .is_none());
        }
        assert_eq!(
            mapped(
                macaron_adapters::PLATFORM,
                &source,
                &source.join("sub"),
                &target
            ),
            Some(nested.clone())
        );
        for invalid in [
            base.join("offline-other"),
            source.join("../target"),
            source.join("missing"),
            PathBuf::from("sub"),
        ] {
            assert_eq!(
                mapped(macaron_adapters::PLATFORM, &source, &invalid, &target),
                None
            )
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
        publication::complete(&mut store, &scope, "head", &v).unwrap();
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
    (dataset, device): (&str, Uuid),
    catalog: &mut Catalog,
    index: usize,
    default: bool,
) -> Option<(usize, Snapshot, Option<Snapshot>)> {
    let mut verified = |i: usize| -> Option<Snapshot> {
        let tail = catalog.versions.split_off(i + 1);
        let valid = publication::check_marker(store, catalog, &catalog.versions[i]);
        catalog.versions.extend(tail);
        valid?;
        load(
            store,
            &Scope::project(catalog, dataset, device),
            &catalog.versions[i],
        )
        .ok()
    };
    let snapshot = verified(index)?;
    if default && index > 0 {
        if let Some(other) = snapshot
            .companion(Publication::Original, || verified(index - 1).ok_or(()))
            .ok()
            .flatten()
            .filter(|other| {
                other
                    .members()
                    .iter()
                    .all(|m| m.original.is_some() && m.masked == 0)
            })
        {
            return Some((index - 1, other, Some(snapshot)));
        }
    }
    Some((index, snapshot, None))
}

fn registration_slot(suffix: &str) -> Option<usize> {
    let index: usize = suffix.parse().ok()?;
    (index.to_string() == suffix).then_some(index)
}
