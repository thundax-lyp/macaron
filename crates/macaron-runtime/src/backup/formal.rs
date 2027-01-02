//! Explicit project selection or dynamic authorized scope. Locks cover fresh capture, review and CAS.
//! A binding alone never starts collection or authorizes external file reads.
use super::*;
use crate::repository::verification::{verify, verify_members};

use crate::{
    binding::{Candidate, Choice, Policy, Root, Settings},
    capture::Gap as CaptureGap,
    contracts::{self, Failure, LogicalThreadId, Revision, Task},
    journal::{Intent, Journal},
    local::{checks::*, Local},
    media_preview,
    provider::Native,
};
use macaron_core::storage::local::Platform;
use serde_json::{json, Value};
use std::path::Path;

mod batch;
mod joined;
mod uploads;

pub(crate) fn source_tag(
    key: &[u8; 32],
    dataset: &str,
    device: Uuid,
    stamp: &Value,
) -> Option<[u8; 32]> {
    Some(tag(
        key,
        &bytes(&("batch-source", dataset, device, stamp)).ok()?,
    ))
}

pub(crate) fn move_key(key: &[u8; 32], thread: &str) -> String {
    tag(key, thread.as_bytes())
        .map(|b| format!("{b:02x}"))
        .concat()
}

// Constructed only after checking the live project and its published move.
#[derive(Serialize)]
pub(crate) struct EmptyArchive {
    sync: String,
    native: String,
    prior: VersionRef,
    moved: VersionRef,
    archive: bool,
}
pub(crate) use uploads::Index as ReusedImages;
// Publication consumes verified capture adjustments, never the synchronization plan.
pub(crate) struct Ownership<'a> {
    pub thread: &'a str,
    pub linked: &'a std::collections::BTreeSet<String>,
    pub peer_project: &'a str,
    pub aligned: bool,
}
pub(crate) fn project_risks(project: &Project) -> Option<risk::Summary> {
    preparation::project_risks(project).ok()
}
pub(crate) fn restriction_risks(history: &History, project: &risk::Summary) -> risk::Summary {
    preparation::combined_risks(std::slice::from_ref(history), project)
}
pub(crate) fn needs_mask(project: &Project) -> Option<bool> {
    let risks = preparation::combined_risks(&project.threads, &project_risks(project)?);
    Some(!risks.counts.is_empty())
}
pub(crate) struct PublicationGuard<'a, T> {
    pub auto_mask: bool,
    pub sides: &'a [crate::snapshot::model::Side],
    pub ownership: Option<Ownership<'a>>,
    pub pin: &'a Value,
    pub current: &'a dyn Fn() -> Option<()>,
    pub project: &'a dyn Fn(&T, &mut Project) -> Option<()>,
    pub images: &'a ReusedImages,
}
struct ProjectOptions<'a, T> {
    publication: Option<&'a std::cell::Cell<bool>>,
    movement: Option<&'a sources::Policy>,
    check: Option<&'a PublicationGuard<'a, T>>,
    paths: &'a [&'a str],
    ids: Option<&'a [&'a str]>,
    archive: Option<bool>,
    dry: bool,
}
impl<T> ProjectOptions<'_, T> {
    const SINGLE: Self = Self {
        publication: None,
        movement: None,
        check: None,
        paths: &[],
        ids: None,
        archive: None,
        dry: false,
    };
}
pub struct Selection<'a> {
    pub platform: Platform,
    pub log: Journal,
    pub connection: Option<crate::remote::Connection>,
    pub home: &'a Path,
    pub source: &'a Path,
    pub key: Comparison,
    pub sync: &'a str,
}

fn review_media_locations(
    threads: &[crate::capture::History],
    media: &media_preview::Preview,
) -> Option<(Vec<Value>, Vec<Value>)> {
    // Resolve ordinals independently of gaps or deduplicated resources.
    // Only expose thread-local record numbers and typed relative pointers.
    let mut ordinals = std::collections::HashMap::new();
    for history in threads {
        let thread = history.metadata["id"].as_str()?;
        for (n, event) in history.entries.iter().flatten().enumerate() {
            let key = (
                thread,
                event["turnId"].as_str()?,
                event["item"]["id"].as_str()?,
            );
            if ordinals.insert(key, n).is_some() {
                return None;
            }
        }
    }
    let locate_issue = |pos: &crate::assets::Position| {
        let key = (pos.thread.as_str(), pos.turn.as_str(), pos.item.as_str());
        let record = ordinals.get(&key)?;
        Some(json!({"thread":pos.thread,"record":record,"pointer":pos.pointer}))
    };
    let issues = media
        .gaps()
        .iter()
        .enumerate()
        .map(|(n, (pos, g))| {
            let mut issue = locate_issue(pos)?;
            issue["index"] = json!(n);
            issue["reason"] = json!(format!("{g:?}"));
            Some(issue)
        })
        .collect::<Option<Vec<_>>>()?;
    let missing_media = media
        .missing
        .iter()
        .map(locate_issue)
        .collect::<Option<Vec<_>>>()?;
    Some((issues, missing_media))
}

impl Selection<'_> {
    pub fn backup<T: Native>(
        &self,

        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
    ) -> Option<Value> {
        self.execute(connect, answer, redaction, None, true)
    }
    pub fn backup_with_images<T: Native>(
        &self,

        paths: &[&str],
        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
    ) -> Option<Value> {
        if !paths.is_empty() && redaction != Some("original") {
            return None;
        }
        self.run(
            connect,
            answer,
            redaction,
            None,
            true,
            ProjectOptions {
                paths,
                ..ProjectOptions::SINGLE
            },
        )
    }
    pub fn execute<T: Native>(
        &self,

        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
        bound: Option<&offline::Binding>,
        allow_reading: bool,
    ) -> Option<Value> {
        self.run(
            connect,
            answer,
            redaction,
            bound,
            allow_reading,
            ProjectOptions::SINGLE,
        )
    }
    pub fn projects<T: Native>(
        &self,

        ids: &[&str],
        (archive, dry): (Option<bool>, bool),
        paths: &[&str],
        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
    ) -> Option<Value> {
        if (!paths.is_empty()
            && (ids.len() != 1 || (archive.is_none() && redaction != Some("original"))))
            || ids.first().copied().unwrap_or("") != self.sync
        {
            return None;
        }
        if dry && (archive.is_some() || !answer.is_empty()) {
            return None;
        }
        if archive.is_some() && (ids.len() != 1 || redaction.is_some()) {
            return None;
        }
        self.run(
            connect,
            answer,
            redaction,
            None,
            true,
            ProjectOptions {
                publication: None,
                paths,
                ids: Some(ids),
                movement: None,
                check: None,
                archive,
                dry,
            },
        )
    }
    pub(crate) fn sync_move<T: Native>(
        &self,

        policy: &sources::Policy,
        other: &str,
        check: Option<&PublicationGuard<T>>,
        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        publication: &std::cell::Cell<bool>,
    ) -> Option<Value> {
        self.run(
            connect,
            answer,
            Some("original"),
            None,
            false,
            ProjectOptions {
                publication: Some(publication),
                movement: Some(policy),
                check,
                ids: Some(&[self.sync, other]),
                ..ProjectOptions::SINGLE
            },
        )
    }
    pub(crate) fn sync<T: Native>(
        &self,

        check: &PublicationGuard<T>,
        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        publication: &std::cell::Cell<bool>,
    ) -> Option<Value> {
        self.run(
            connect,
            answer,
            Some(if check.auto_mask { "mask" } else { "original" }),
            None,
            false,
            ProjectOptions {
                publication: Some(publication),
                check: Some(check),
                ids: Some(&[self.sync]),
                ..ProjectOptions::SINGLE
            },
        )
    }
    fn run<T: Native>(
        &self,

        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
        bound: Option<&offline::Binding>,
        allow_reading: bool,
        options: ProjectOptions<'_, T>,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let guard = (platform.files.lock)(&dir).ok()?;
        let formal = !options.dry
            && options.archive.is_none()
            && options.check.is_none()
            && options.movement.is_none();
        let local = std::cell::Cell::new(false);
        let publication = options.publication.unwrap_or(&local);
        let notice = crate::local::Notice::default();
        let mut report = self.run_locked(
            connect,
            answer,
            redaction,
            (bound, allow_reading),
            options,
            (&guard, publication, notice.clone()),
        );
        if let Some(reason) = notice.reason.get() {
            let r = report.get_or_insert_with(|| json!({"success":false}));
            let prior = r["error"].as_str().unwrap_or("");
            let next = if r["data"]["publicationStatus"] == "unknown" {
                "请先释放空间并核对原批次，禁止直接重试。"
            } else {
                "请先核对发布记录，确认未发布后释放空间或缩小范围再重试。"
            };
            r["error"] = json!(format!("{reason}{prior}{next}"));
        }
        if formal {
            if let (Some(r), Some(limits)) = (&mut report, notice.limits.get()) {
                r["data"]["storageLimits"] = limits.clone();
            }
        }
        // A second answer can decline reading while publication still runs.
        if !formal
            || (!publication.get()
                && ((!answer.is_empty() && report.is_none())
                    || answer.iter().any(|(_, v)| matches!(*v, "cancel" | "defer"))))
        {
            return report;
        }
        crate::config::recent::finish(
            platform,
            &dir,
            crate::config::recent::Operation::Backup,
            report,
            || None,
        )
    }
    fn run_locked<T: Native>(
        &self,

        connect: impl FnOnce() -> Option<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
        (bound, allow_reading): (Option<&offline::Binding>, bool),
        ProjectOptions {
            paths,
            ids: selection,
            movement,
            check,
            archive,
            dry,
            ..
        }: ProjectOptions<'_, T>,
        (guard, started, notice): (&std::fs::File, &std::cell::Cell<bool>, crate::local::Notice),
    ) -> Option<Value> {
        let platform = self.platform;
        // This question grants default-mask access only. Explicit original
        // reading is a separate, version-specific capability.
        let allow_reading = allow_reading && redaction != Some("original");
        if !allow_reading && answer.len() > 1 {
            return None;
        }
        let Self {
            platform: _,
            log: _,
            connection: _,
            home,
            source,
            key,
            sync,
        } = *self;
        let dir = home.join(".macaron");
        let identity = dir.join("identity");
        let _identity = (platform.files.lock)(&identity).ok()?;
        if let Some(check) = check {
            (check.current)()?;
        }
        let owner = (platform.files.owner_field)(&guard.metadata().ok()?);
        let config = dir.join("setup.json");
        let c = (platform.files.read_setup)(&config).ok()?;
        let target = c["target"].as_str()?;
        let root = Path::new(target);
        let (anchor, guard_root) = (platform.files.checked_target)(home, source, root).ok()?;
        let backend = if c.get("s3").is_some() {
            "s3"
        } else if c.get("git").is_some() {
            "git"
        } else {
            "local"
        };
        if !paths.is_empty() && (c.get("git").is_some() || c.get("s3").is_some()) {
            return Some(
                json!({"success":false,"error":"--allow-image 仅支持 Local 原文备份。","data":{"published":false,"storage":backend}}),
            );
        }
        let git = match crate::remote::configured(&c, self.connection.as_ref()) {
            Ok(g) => g,
            Err(reason) => {
                return Some(
                    json!({"success":false,"error":reason,"data":{"storage":backend,"publicationStatus":"unknown"}}),
                )
            }
        };
        let allow_reading = allow_reading && git.is_none();
        if git.is_some() && answer.len() > 1 {
            return None;
        }
        let dataset = c["dataset"].as_str()?;
        let uuid = Uuid::parse_str(dataset).ok()?;
        let device = Device::open(platform.open(&identity).ok()?).ok()?;
        let id = device.source().id();
        let (object, data) = crate::local::checks::metadata(uuid);
        (platform.files.ensure_files)(root).ok()?;
        let (mut store, writer) = if let Some(g) = &git {
            if !g.separate(source)
                || !g.separate(&dir)
                || !crate::remote::identical(&anchor, &platform.open(g.view()).ok()?)
            {
                return None;
            }
            g.device(id).ok()?
        } else {
            (anchor, guard_root.try_clone().ok()?)
        };
        let marker_lock = writer.try_clone().ok()?;
        store.configured(writer, &object, &data).ok()?;
        if git.is_none() && store.set_limits(&dir, uuid, notice).is_none() {
            return Some(
                json!({"success":false,"error":"无法核实 Local 仓库限额，请检查限额文件和权限。"}),
            );
        }
        let comparison = key(platform, &dir, owner, false, &c)?;
        let settings = Settings::open(platform, &identity, dataset, &[])
            .ok()?
            .bindings();
        if let Some(ids) = selection {
            let name = device.namespace(dataset).ok()?.device_ref();
            let multiple = dry || archive.is_some() || ids.len() != 1 || sync == directory::DEFAULT;
            if git.is_some() && multiple {
                return None;
            }
            if git.is_none() {
                let head = match store.read_ref(&name) {
                    Ok(r) => Some(r),
                    Err(Storage::Missing) => None,
                    _ => return None,
                };
                let prior = head
                    .as_ref()
                    .map(|r| directory::read_prior(&store, dataset, id, r))
                    .transpose()
                    .ok()?;
                // The current selection can be narrower than the interrupted
                // batch. Route by validated Local history before testing the
                // legacy single-project intent against the new selection.
                let resume_batch = if prior.is_none() {
                    let journal = crate::setup::state_path(&dir, &c, "publication.journal")?;
                    if (platform.files.absent)(&journal).ok()? {
                        false
                    } else {
                        (platform.files.ensure_file)(&journal).ok()?;
                        self.log.has_local_preparation(&journal).ok()?
                    }
                } else {
                    false
                };
                if resume_batch && store.is_empty().ok()? {
                    // No authenticated staging evidence remains.
                    return None;
                }
                if check.is_some() && prior.is_none() && resume_batch {
                    return None;
                }
                if multiple
                    || check.is_some_and(|c| !c.sides.is_empty())
                    || resume_batch
                    || prior.as_ref().is_some_and(|d| {
                        !d.directory.batches.is_empty() || d.directory.projects[0].sync_id != sync
                    })
                {
                    if prior.is_some() {
                        joined::published(&mut store, name)?;
                    }
                    let validate = || {
                        if movement.is_some_and(|p| !p.current(platform, &dir)) {
                            return None;
                        }
                        if let Some(check) = check {
                            (check.current)()?;
                        }
                        (platform.files.private)(source).ok()?;
                        (platform.files.ensure_files)(&identity).ok()?;
                        (platform.files.ensure_files)(root).ok()?;
                        (platform.files.ensure_file)(&crate::setup::comparison_path(&dir, &c)?)
                            .ok()?;
                        ((platform.files.directory_id)(&dir).ok()?
                            == (platform.files.handle_id)(guard).ok()?
                            && (platform.files.absent)(&dir.join("local.json")).ok()?
                            && (platform.files.read_setup)(&config).ok()? == c
                            && c == crate::setup::expected(
                                &c,
                                root,
                                (platform.files.directory_id)(root).ok()?,
                                uuid,
                                id,
                            )?
                            && key(platform, &dir, owner, false, &c)? == comparison
                            && Device::open(platform.open(&identity).ok()?).ok()?.source()
                                == device.source()
                            && Settings::open(platform, &identity, dataset, &[])
                                .ok()?
                                .bindings()
                                == settings)
                            .then_some(())
                    };
                    validate()?;
                    let ctx = batch::Context {
                        platform: self.platform,
                        log: self.log,
                        started,
                        movement,
                        home,
                        source,
                        dir: &dir,
                        root,
                        device: &device,
                        dataset,
                        settings: &settings,
                        key: &comparison,
                        valid: &validate,
                        archive,
                        check,
                        dry,
                        paths,
                    };
                    return ctx.execute(&mut store, prior, ids, answer, redaction, connect);
                }
            }
        }
        let binding = settings.iter().find(|b| b["syncId"] == sync)?;
        let native = binding["nativeProject"].as_str()?;
        let roots = crate::setup::sorted(serde_json::from_value(binding["roots"].clone()).ok()?)?;
        let grants = root_grants(native, &roots);
        let current = || -> Option<()> {
            if let Some(check) = check {
                (check.current)()?;
            }
            if let Some(b) = bound {
                b.check(platform, &dir, sync)?;
            }
            (platform.files.private)(source).ok()?;
            (platform.files.ensure_files)(&identity).ok()?;
            (platform.files.ensure_files)(root).ok()?;
            (platform.files.ensure_file)(&crate::setup::comparison_path(&dir, &c)?).ok()?;
            let root_id = (platform.files.directory_id)(root).ok()?;
            if grants
                .iter()
                .any(|c| git.as_ref().is_some_and(|g| !g.separate(&c.target)))
                || (platform.files.directory_id)(&dir).ok()?
                    != (platform.files.handle_id)(guard).ok()?
                || !(platform.files.absent)(&dir.join("local.json")).ok()?
                || (platform.files.read_setup)(&config).ok()? != c
                || c != crate::setup::expected(&c, root, root_id, uuid, id)?
                || key(platform, &dir, owner, false, &c)? != comparison
                || Device::open(platform.open(&identity).ok()?).ok()?.source() != device.source()
                || binding["roots"] != json!(roots)
                || grants.iter().any(|c| {
                    [dir.as_path(), source, root]
                        .iter()
                        .any(|p| (platform.files.overlap)(&c.target, p))
                })
                || crate::setup::project_id(platform, dataset, id, native, source, &roots).ok()?
                    != sync
            {
                return None;
            }
            verify_binding(
                platform,
                &identity,
                dataset,
                &grants,
                &roots,
                (sync, id),
                binding,
            )
        };
        current()?;
        // Only inspect the bound catalog here. No thread authority is inferred
        // from it and no source RPC is needed to reconcile a durable receipt.
        let local = Scope {
            dataset,
            device: id,
            sync_id: sync,
            native_project: native,
            threads: &[],
        };
        let name = device.namespace(dataset).ok()?.device_ref();
        if git.is_none() {
            joined::select(
                &mut store,
                dataset,
                name.clone(),
                redaction == Some("original") || check.is_some_and(|g| g.auto_mask),
            )?;
        }
        let versions = match store.read_ref(&name) {
            Ok(head) => catalog_at(&store, &local, &head).ok()?.versions,
            Err(Storage::Missing) => vec![],
            _ => return None,
        };
        if !store.is_empty().ok()? {
            let expected = tag(
                &comparison,
                &bytes(&(INTENT, &name, sync, native, target)).ok()?,
            );
            if store.get(&Key::Named(INTENT.into())).ok()? != expected {
                return None;
            }
        }
        let journal = crate::setup::state_path(&dir, &c, "publication.journal")?;
        let mut approval = None;
        let policy = redaction.unwrap_or("mask");
        let (answer, reading) = match answer {
            [(_, "mask" | "original"), second]
                if matches!(second.1, "grant" | "cancel" | "defer") =>
            {
                (&answer[..1], Some(*second))
            }
            [first, (_, "mask" | "original")]
                if matches!(first.1, "grant" | "cancel" | "defer") =>
            {
                (&answer[1..], Some(*first))
            }
            // Both questions offer cancel/defer. Only the stored ID pair
            // distinguishes them; the live publication token is checked below.
            [first, second] => {
                let (publish, read) = offline::pending_ids(platform, &dir, sync)?;
                let (publication, reading) = if first.0 == publish && second.0 == read {
                    (&answer[..1], *second)
                } else if second.0 == publish && first.0 == read {
                    (&answer[1..], *first)
                } else {
                    return None;
                };
                if !matches!(publication[0].1, "cancel" | "defer")
                    || !matches!(reading.1, "grant" | "cancel" | "defer")
                {
                    return None;
                }
                (publication, Some(reading))
            }
            [_, _, ..] => return None,
            _ => (answer, None),
        };
        let ticket = match answer {
            [(token, choice)] if *choice == policy => Some(*token),
            _ => None,
        };
        // Remote commits include their completion record atomically. Never
        // repair a journal on the strength of a catalog alone.
        let mut missing_markers = Vec::new();
        for v in &versions {
            verify(&store, &local, v)?;
            if let Some(expected) = publication::completion(&store, &local, &name, v)? {
                match store.get(&publication::marker(&v.snapshot)) {
                    Ok(actual) if actual == expected => (),
                    Err(Storage::Missing) if git.is_none() => missing_markers.push(v),
                    _ => {
                        return Some(
                            json!({"success":false,"data":{"publicationStatus":"unknown"},"error":"完成记录缺失或不匹配，已暂停发布。"}),
                        )
                    }
                }
            }
        }
        if git.as_ref().is_some_and(|g| !g.still_current()) {
            return None;
        }
        current()?;
        let missing = (platform.files.absent)(&journal).ok()?;
        // The journal already commits to the batch identity (and snapshot).
        // Retain the exact physical parent as independent negative evidence.
        let git_base = git.as_ref().map(|g| {
            tag(
                &comparison,
                json!(["git-parent-v1", target, dataset, id, sync, native, g.base()])
                    .to_string()
                    .as_bytes(),
            )
        });
        let recovery = if missing {
            if !versions.is_empty() {
                return None;
            }
            crate::journal::Recovery::default()
        } else {
            (platform.files.ensure_file)(&journal).ok()?;
            match self
                .log
                .reconcile_at(&journal, &versions, ticket, |parent, snapshot| {
                    git_base == Some(parent)
                        && matches!(
                            store.get(&publication::marker(snapshot)),
                            Err(Storage::Missing)
                        )
                        && git.as_ref().is_some_and(|g| g.still_current())
                }) {
                Ok(r) => r,
                Err(crate::journal::Error::Unknown) => {
                    return Some(
                        json!({"success":false,"data":{"publicationStatus":"unknown","storage":backend},"error":"无法确认原批次，已暂停发布。"}),
                    )
                }
                Err(_) => return None,
            }
        };
        // Only an exact journal match
        // permits filling a missing locator; never overwrite a foreign one.
        for published in missing_markers {
            current()?;
            publication::complete(&mut store, &local, &name, published)?;
        }
        let receipt = || {
            let snapshot = recovery.receipt.as_deref()?;
            let v = versions.iter().find(|v| v.snapshot == snapshot)?;
            let saved = load(&store, &local, v).ok()?;
            let mut items = Vec::with_capacity(saved.members().len());
            let (total, restricted) = verify_members(&store, v, saved.members(), |m, masked| {
                let query_only = masked > 0;
                items.push(json!({"threadId":m.thread,"snapshotId":v.snapshot,"published":true,"queryOnly":query_only}));
            })?;
            current()?;
            // No live selection: return only the original batch summary.
            let mut result = json!({"success":saved.skipped==0,"data":{"projectId":sync,
                "snapshotId":v.snapshot,"manifest":v.manifest,"published":true,"changed":false,
                "threads":saved.members().len()+saved.skipped,"skipped":saved.skipped,
                "queryOnly":restricted,"restorePending":saved.members().len().checked_sub(restricted)?,
                "redacted":total>0,"maskedCount":total,"complete":false,"enumeration":"unknown"}});
            result["data"]["publicationStatus"] = json!("verified");
            result["data"]["batchItems"] = Value::Array(items);
            if git.is_some() {
                result["data"]["storage"] = json!(backend);
            }
            if saved.skipped != 0 {
                result["error"] = json!("已核实原快照，部分会话未保存。请重新预览。")
            }
            Some(result)
        };
        // An older confirmation addresses a committed batch. A live
        // capture would compare it to the newer tip instead.
        if recovery.repaired
            || (recovery
                .receipt
                .as_ref()
                .is_some_and(|id| versions.last().is_some_and(|v| v.snapshot != *id)))
        {
            return receipt();
        }
        let mut epoch = recovery.epoch;
        if let Some(c) = check {
            epoch = tag(&comparison, &bytes(&(epoch, &c.pin)).ok()?);
        }
        if let Some(g) = &git {
            epoch = tag(&comparison, &bytes(&(epoch, &g.base())).ok()?);
        }
        let closed = if versions.is_empty() && !store.is_empty().ok()? {
            retry_slot(&store, &local, recovery.failed)?
        } else {
            CLOSED.to_owned()
        };
        // An already repaired receipt remains available on transport failure.
        // A live identity mismatch or changed capture cannot authorize replay.
        let Some(client) = connect() else {
            return receipt();
        };
        let gap = |reason: &str, count: Option<usize>| {
            Some(
                json!({"success":false,"error":reason,"data":{"projectId":sync,"published":false,"threads":count,"complete":false,"enumeration":"unknown"}}),
            )
        };
        let mut captured = match client.preview_project(native, &|row| {
            if crate::setup::live_roots(row).as_ref() != Some(&roots) {
                return Err(CaptureGap::Changed);
            }
            current().ok_or(CaptureGap::InvalidScope)
        }) {
            Ok(project) => project,
            Err(CaptureGap::Unavailable(_) | CaptureGap::Malformed(_) | CaptureGap::Cursor(_)) => {
                return receipt()
            }
            Err(CaptureGap::Attached) => {
                return gap("发现不支持的附属持久线程，已暂停项目。", None)
            }
            Err(CaptureGap::WrongIdentity | CaptureGap::Changed) => {
                return gap("归属冲突或项目历史变化，请重新核对。", None)
            }
            Err(_) => return gap("无法确认本机项目、授权或历史，请核对后重试。", None),
        };
        let extend = |p: &mut Project| match check {
            Some(c) => (c.project)(&client, p).map(|_| true),
            None => restore::extend(self.platform, &client, &dir, source, sync, p),
        };
        let Some(inherited) = extend(&mut captured) else {
            return gap(
                "无法验证续聊来源、唯一关联或阅读权限，请核对原归档及授权。",
                None,
            );
        };
        if inherited && git.is_some() {
            return gap("连续换机仅支持 Local。", None);
        }
        let threads = captured
            .threads
            .iter()
            .map(|h| h.metadata["id"].as_str())
            .collect::<Option<Vec<_>>>()?;
        if threads.is_empty() {
            return gap(
                "本机所选项目观察到 0 条，覆盖未知，未发布。请核对过滤条件、归属及权限。",
                Some(0),
            );
        }
        // Compare only with previously saved IDs. Never use a catalog as a read grant.
        let observed: HashSet<_> = threads.iter().copied().collect();
        for version in &versions {
            if load(&store, &local, version)
                .ok()?
                .members()
                .iter()
                .any(|m| !observed.contains(m.thread.as_str()))
            {
                // Only a bound Local CLI request may migrate a legacy catalog.
                // Reuse its locked client but collect and confirm the batch afresh.
                if let Some(ids) = selection.filter(|_| git.is_none() && reading.is_none()) {
                    current()?;
                    let head = store.read_ref(&name).ok()?;
                    let prior = directory::read_prior(&store, dataset, id, &head).ok()?;
                    let ctx = batch::Context {
                        platform: self.platform,
                        log: self.log,
                        started,
                        movement,
                        home,
                        source,
                        dir: &dir,
                        root,
                        device: &device,
                        dataset,
                        settings: &settings,
                        key: &comparison,
                        valid: &current,
                        archive,
                        check,
                        dry,
                        paths,
                    };
                    let mut report =
                        ctx.execute(&mut store, Some(prior), ids, answer, redaction, || {
                            Some(client)
                        })?;
                    if let Some(reason) = report["error"].as_str() {
                        report["error"] =
                            json!(format!("本机枚举缺少已保存会话，无法判断删除。{reason}"));
                    }
                    return Some(report);
                }
                return gap(
                    "本机枚举缺少已保存会话，无法判断删除，保留原基线。",
                    Some(threads.len()),
                );
            }
        }
        let scope = || Scope {
            dataset,
            device: id,
            sync_id: sync,
            native_project: native,
            threads: &threads,
        };
        let mut uploads = uploads::Selected {
            platform,
            sync: check.map(|guard| (guard.images, root, dir.as_path())),
            histories: &captured.threads,
            archived: None,
            paths,
            client: &client,
            excluded: [source, root, &dir, &home.join(".codex")],
            live: &current,
        };
        let media =
            media_preview::with_uploads(self.platform, &captured.threads, &mut uploads).ok()?;
        let (issues, missing_media) = review_media_locations(&captured.threads, &media)?;
        let captured_slot = media.inventory();
        let request = |snapshot| Request {
            scope: scope(),
            device: &device,
            destination: target,
            snapshot,
            comparison_key: &comparison,
            expected: (!versions.is_empty()).then_some(versions.len() as u64),
        };
        let allow = |e: &crate::media_restore::Expected| {
            (e.position.kind == crate::assets::Kind::Inline
                || (git.is_none() && redaction == Some("original")))
                && captured_slot(e)
        };
        let Review::Pending(p) = confirmation::review_at(
            &mut store,
            request(Uuid::new_v4()),
            &captured,
            (self.platform, &mut uploads),
            allow,
            (redaction, &closed, true),
            Action::Preview,
        )
        .ok()?
        else {
            return None;
        };
        current()?;
        // The keyed review ID already binds the catalog generation, target,
        // policy and captured content. Only the matching durable batch may
        // answer a replay of --confirm without authorizing another write.
        let batch = |token: &str| {
            let task = Task {
                action: contracts::Action::Backup,
                selected: p
                    .candidates
                    .iter()
                    .map(|&i| contracts::Item {
                        operation_id: sync.into(),
                        revision: Revision {
                            logical_thread_id: LogicalThreadId(threads[i].into()),
                            source_revision: token.into(),
                        },
                        target_thread_id: None,
                    })
                    .collect(),
            };

            Intent::new(token, target, token, &task).ok()
        };
        let auto_mask = check.is_some_and(|g| g.auto_mask);
        if check.is_some()
            && (!p.skipped.is_empty()
                || auto_mask == p.query_only.is_empty()
                || !missing_media.is_empty())
        {
            return gap("同步需要完整原文。", None);
        }
        let mut version = p.reused.clone();
        let mut changed = false;
        if let Some(review_id) = p.id.as_deref() {
            // Failed or rejected attempts advance the journal even when CAS
            // generation stays fixed. Require a fresh confirmation in that case.
            let policy_epoch = if policy == "original" {
                restore::epoch(platform, &dir, "original")?
            } else {
                Value::Null
            };
            let ticket = tag(
                &comparison,
                &bytes(&("local-confirm-v1", epoch, review_id, policy_epoch)).ok()?,
            )
            .map(|b| format!("{b:02x}"))
            .concat();
            let token = ticket.as_str();
            if !auto_mask && answer != [(token, policy)] {
                if matches!(answer,[(given,"cancel"|"defer")] if *given==token) {
                    if allow_reading {
                        offline::discard(platform, &dir, sync, token)?;
                    }
                    if policy == "original" {
                        restore::advance(platform, &dir, "original")?;
                    }
                    let reason = if answer[0].1 == "cancel" {
                        "已取消，未发布。"
                    } else {
                        "已暂缓，未发布。"
                    };
                    return Some(
                        json!({"success":false,"error":reason,"data":{"published":false}}),
                    );
                }
                let options = p
                    .options
                    .iter()
                    .map(|(value, label)| json!({"value":value,"label":label}))
                    .collect::<Vec<_>>();
                let mut report = json!({"success":false,"error":"请核对当前范围和风险后确认。","confirmations":[{"id":token,"subject":sync,"question":p.question,"options":options}],
                    "data":{"published":false,"warning":p.warning,"risks":format!("{:?}",p.notice.risks.counts),"unchecked":format!("{:?}",p.notice.risks.unchecked),"resources":media.resources().len()-usize::from(!missing_media.is_empty()),"missing":missing_media.len(),"missingMedia":missing_media,"mediaIssues":issues,"gaps":media.gaps().len(),"selected":p.candidates.len(),"skipped":p.skipped.len(),"queryOnly":p.query_only.len()}});
                if let Some(q) = allow_reading
                    .then(|| offline::offer(platform, &dir, sync, token, bound.is_some()))
                    .flatten()
                {
                    report["confirmations"].as_array_mut()?.push(q)
                }
                return Some(report);
            }
            if let Some(second) = reading {
                approval = offline::approve(platform, &dir, sync, token, bound.is_some(), second);
            } else if allow_reading {
                offline::discard(platform, &dir, sync, token);
            }
            let intent = batch(token)?;
            if git.is_none() && !versions.is_empty() {
                store
                    .track_marker(&publication::marker(&intent.snapshot().to_string()))
                    .ok()?;
            }
            let Review::Ready(approved) = confirmation::review_at(
                &mut store,
                request(intent.snapshot()),
                &captured,
                (self.platform, &mut uploads),
                allow,
                (redaction, &closed, true),
                Action::Answer(&[(review_id, policy)]),
            )
            .ok()?
            else {
                return None;
            };
            current()?;
            started.set(true);
            if missing {
                self.log.create(&journal).ok()?;
            }
            (platform.files.ensure_file)(&journal).ok()?;
            let mut residual = false;
            let publication = self.log.run_at(
                &journal,
                &intent,
                git_base,
                |_| None,
                |_, before_push| {
                    current().ok_or_else(|| Failure::Rejected(String::new()))?;
                    if inherited {
                        let mut live = client
                            .preview_project(native, &|_| current().ok_or(CaptureGap::InvalidScope))
                            .map_err(|_| Failure::Rejected(String::new()))?;
                        if extend(&mut live) != Some(true) || live != captured {
                            return Err(Failure::Rejected(String::new()));
                        }
                    }
                    let result = approved.commit().map_err(|e| match e {
                        Error::Unknown(_) | Error::Storage(Storage::Unknown) => {
                            Failure::Unknown(String::new())
                        }
                        _ => Failure::Failed(String::new()),
                    })?;
                    version = result.version;
                    changed = result.changed;
                    if let Some(g) = &git {
                        let failed = || Failure::Failed(String::new());
                        let mut staged = platform.open(g.view()).map_err(|_| failed())?;
                        staged
                            .configured(marker_lock, &object, &data)
                            .map_err(|_| failed())?;
                        publication::complete(
                            &mut staged,
                            &local,
                            &name,
                            version.as_ref().ok_or_else(failed)?,
                        )
                        .ok_or_else(failed)?;
                        current().ok_or_else(failed)?;
                        g.publish_with(&id.to_string(), before_push)
                            .inspect_err(|e| {
                                residual = backend == "s3"
                                    && matches!(e, Failure::Rejected(msg) if msg == crate::s3::RESIDUAL);
                            })?;
                    }
                    Ok(version
                        .as_ref()
                        .ok_or_else(|| Failure::Unknown(String::new()))?
                        .manifest
                        .sha256)
                },
            );
            if let Err(e) = publication {
                if git.is_none() && !versions.is_empty() {
                    if let Some(warning) = discard_failed(&mut store, &e) {
                        return Some(warning);
                    }
                }
                if residual {
                    return Some(
                        json!({"success":false,"error":crate::s3::RESIDUAL,"data":{"storage":"s3","published":false}}),
                    );
                }
                let label = match backend {
                    "s3" => "S3",
                    "git" => "Git",
                    _ => "Local",
                };
                let reason = match e {
                    crate::journal::Error::Rejected => "拒绝发布，请重新读取仓库并确认计划。",
                    crate::journal::Error::Failed => "候选准备失败，未发布。",
                    _ => "发布回执未确认，请先核对原批次，禁止重发。",
                };
                let status = match e {
                    crate::journal::Error::Rejected => "rejected",
                    crate::journal::Error::Failed => "failed",
                    _ => "unknown",
                };
                return Some(
                    json!({"success":false,"data":{"storage":backend,"publicationStatus":status},"error":format!("{label} {reason}")}),
                );
            }
        } else if !answer.is_empty() {
            let [(token, choice)] = answer else {
                return None;
            };
            if *choice != policy
                || version.as_ref()?.snapshot != batch(token)?.snapshot().to_string()
            {
                return None;
            }
        }
        let mut results = vec![];
        let mut total = 0usize;
        for (i, reason) in &p.skipped {
            results.push(json!({"threadId":threads[*i],"projectId":sync,"success":false,"error":format!("未备份：{reason:?}")}));
        }
        if let Some(v) = &version {
            let snapshot = load(&store, &scope(), v).ok()?;
            let live = || current().is_some();
            let view = published::Published::new(&store, scope(), &threads, &live);
            for &i in &p.candidates {
                let thread = threads[i];
                let (_, history) = view.open(thread, &v.snapshot).ok()?;
                let original = snapshot.member(thread)?.original.is_some();
                let grant = locate(&store, &scope(), v, thread).ok()?;
                let Pin::Receipt(pin) = grant.pin else {
                    return None;
                };
                let count = crate::redaction::reopen(&store, &pin, &grant.source)
                    .ok()?
                    .masked_count();
                total = total.checked_add(count)?;
                results.push(json!({"threadId":thread,"projectId":sync,"success":true,
                    "published":true,"publication":snapshot.publication,"direction":"publish","maskedCount":count,
                    "queryOnly":history.reading.masked,"originalVerified":original,"snapshotId":v.snapshot,
                    "restorable":if history.reading.masked{Some(false)}else{None}}));
            }
        }
        current()?;
        let ok = version.is_some() && p.skipped.is_empty();
        let mut report = json!({"success":ok,"results":results,"data":{"projectId":sync,"projects":1,"mediaIssues":issues,"missing":missing_media.len(),"missingMedia":missing_media,"threads":threads.len(),"maskedCount":total,"redacted":total>0,"published":changed,"changed":changed,"snapshotId":version.as_ref().map(|v|&v.snapshot),"manifest":version.as_ref().map(|v|&v.manifest),"skipped":p.skipped.len(),"complete":false,"enumeration":"unknown"}});
        if version.is_some() {
            report["data"]["publicationStatus"] =
                json!(if changed { "published" } else { "verified" });
        }
        if git.is_some() {
            report["data"]["storage"] = json!(backend);
        }
        if !ok {
            report["error"] = json!("部分或全部会话未备份，请检查历史与媒体。")
        }
        if reading.is_some_and(|a| a.1 == "grant") {
            if ok && approval.is_some_and(|apply| apply()) {
                report["data"]["offlineRead"] = json!("granted")
            } else {
                report["data"]["offlineRead"] = json!("failed");
                report["success"] = json!(false);
                report["error"] = json!("未确认阅读许可，请核对发布结果并单独授权。")
            }
        }
        Some(report)
    }
}

// Never remove a locator when the CAS or its durable receipt may have succeeded.
fn discard_failed(store: &mut Local, error: &crate::journal::Error) -> Option<Value> {
    if matches!(
        error,
        crate::journal::Error::Failed | crate::journal::Error::Rejected
    ) && store.discard_markers().is_err()
    {
        return Some(
            json!({"success":false,"data":{"publicationStatus":"unknown"},"error":"未确认候选标记清理结果，请保留仓库并核对发布日志和引用，禁止直接重试。"}),
        );
    }
    None
}

// Each explicitly failed pre-CAS attempt keeps its immutable seal. Follow
// only a complete chain of verified single-version catalogs with matching
// Failed journal records. A lost published ref never supplies this proof.
fn retry_slot(store: &Local, scope: &Scope, mut failed: HashSet<String>) -> Option<String> {
    if failed.is_empty() {
        return None;
    }
    let mut markers = vec![Key::Named(INTENT.into())];
    let mut slot = CLOSED.to_owned();
    loop {
        let key = Key::Named(slot.clone());
        let raw = match store.get(&key) {
            Err(Storage::Missing) => break,
            Ok(raw) => raw,
            _ => return None,
        };
        let root: ObjectRef = decode(&raw).ok()?;
        crate::objects::read(store, &root).ok()?;
        let head = crate::storage::Reference {
            object: root.key(),
            version: 1,
        };
        let catalog = catalog_at(store, scope, &head).ok()?;
        let [version] = catalog.versions.as_slice() else {
            return None;
        };
        if !failed.remove(&version.snapshot) {
            return None;
        }
        verify(store, scope, version)?;
        let marker = publication::marker(&version.snapshot);
        if !matches!(store.get(&marker), Err(Storage::Missing)) {
            publication::check_marker(store, &catalog, version)?;
            markers.push(marker);
        }
        markers.push(key);
        slot = format!("{CLOSED}:{}", version.snapshot);
    }
    store.check_staging(&markers).ok()?;
    Some(slot)
}

fn root_grants(native: &str, roots: &[String]) -> Vec<Candidate> {
    roots
        .iter()
        .map(|path| Candidate {
            native_id: native.into(),
            name: String::new(),
            target: path.into(),
        })
        .collect()
}
fn verify_binding(
    platform: Platform,
    identity: &Path,
    dataset: &str,
    grants: &[Candidate],
    roots: &[String],
    (sync, id): (&str, Uuid),
    binding: &Value,
) -> Option<()> {
    let live = Settings::open(platform, identity, dataset, grants).ok()?;
    for path in roots {
        let key = Root {
            sync_id: sync,
            source: id,
            path,
        };
        if !matches!(live.resolve(key,"",Policy::ExplicitOnly).ok()?,Choice::Bound(c) if c.target==Path::new(path))
        {
            return None;
        }
    }
    live.bindings().contains(binding).then_some(())
}

#[cfg(test)]
#[test]
fn quota_join_after_failed_cas() {
    let platform = macaron_adapters::PLATFORM;
    use crate::journal::{Error, Point};
    use crate::local::LockMode;
    use std::fs;
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(Uuid::new_v4().to_string());
    (platform.files.create_dir)(&root).unwrap();
    let (meta, raw) = crate::local::checks::metadata(Uuid::new_v4());
    let open = || {
        let mut store = platform.open(&root).unwrap();
        let lock = (platform.files.try_directory_lock)(&root, LockMode::Exclusive).unwrap();
        store.configured(lock, &meta, &raw).unwrap();
        store
    };
    let device = "device:source";
    let old = publication::marker("old");
    let failed = publication::marker("failed");
    let retry = publication::marker("retry");
    let first = ObjectRef::seal(b"first").key();
    let next = ObjectRef::seal(b"next").key();
    let move_cas = |store: &mut Local, ticket: &str, expected: Storage| {
        let path = root.with_extension(ticket);
        Journal(&macaron_adapters::journal::Disk)
            .create(&path)
            .unwrap();
        let task = Task {
            action: contracts::Action::Backup,
            selected: vec![contracts::Item {
                operation_id: "new-project".into(),
                revision: Revision {
                    logical_thread_id: LogicalThreadId("thread".into()),
                    source_revision: ticket.into(),
                },
                target_thread_id: None,
            }],
        };
        let tx = Intent::new(ticket, device, ticket, &task).unwrap();
        let error = Journal(&macaron_adapters::journal::Disk)
            .run_move(&path, &tx, [1; 32], || {
                let result = store.compare_exchange(device, Some(1), &next);
                assert_eq!(result, Err(expected));
                result?;
                Ok([2; 32])
            })
            .unwrap_err();
        assert_eq!(
            Journal(&macaron_adapters::journal::Disk)
                .inspect(&path, &tx)
                .unwrap(),
            Some(Point::MoveIntent([1; 32]))
        );
        fs::remove_file(path).unwrap();
        assert!(discard_failed(store, &error).is_none());
        error
    };
    {
        let mut store = platform.open(&root).unwrap();
        store.put(&meta, &raw).unwrap();
        store.compare_exchange("repository", None, &meta).unwrap();
        store.put(&first, b"first").unwrap();
        store.put(&old, b"published").unwrap();
        store.compare_exchange(device, None, &first).unwrap();
    }
    {
        let mut store = open();
        store.put(&next, b"next").unwrap();
        for (key, body) in [(&old, b"published".as_slice()), (&failed, b"candidate")] {
            store.track_marker(key).unwrap();
            put_checked(&mut store, key.clone(), body).unwrap();
        }
        store.fill_next_write();
        assert_eq!(
            move_cas(&mut store, "full", Storage::Capacity),
            Error::Failed
        );
    }
    {
        let mut store = open();
        assert_eq!(store.read_ref(device).unwrap().object, first);
        assert_eq!(store.get(&old).unwrap(), b"published");
        assert_eq!(store.get(&failed), Err(Storage::Missing));
        store.track_marker(&retry).unwrap();
        put_checked(&mut store, retry.clone(), b"complete").unwrap();
        store.lose_next_ack();
        assert_eq!(
            move_cas(&mut store, "lost", Storage::Unknown),
            Error::Unknown
        );
    }
    {
        let mut store = open();
        assert_eq!(store.read_ref(device).unwrap().object, next);
        assert_eq!(store.get(&retry).unwrap(), b"complete");
        let joined = "device:joined";
        store
            .select_branch(joined.into(), &[device.into()], &[old, retry])
            .unwrap();
        bootstrap(&store, joined, b"intent", CLOSED).unwrap();
        store.compare_exchange(joined, None, &next).unwrap();
    }
    assert_eq!(open().read_ref("device:joined").unwrap().object, next);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn project_mask_scope() {
    for fields in [
        json!({"title":"password=RISK_TEST_VALUE"}),
        json!({"roots":[{"path":"/tmp/password=RISK_TEST_VALUE"}]}),
        json!({"roots":["/tmp/password=RISK_TEST_VALUE"]}),
    ] {
        let project = Project {
            metadata: fields,
            requested_sources: &[],
            threads: vec![],
        };
        assert_eq!(needs_mask(&project), Some(true));
        assert_eq!(
            project_risks(&project).unwrap().counts[&risk::Category::Password],
            1
        );
    }
}
