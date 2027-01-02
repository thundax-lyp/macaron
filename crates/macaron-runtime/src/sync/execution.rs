use super::baseline::key as baseline;
use super::relationship::{self, Locked, Request};
use macaron_core::sync::baseline::{ArchiveUpdate as Field, Baseline, TitleState};
// Local project coordination. Every write reopens the authorized Local pair.
use super::sources::{
    archived, attachments, branch, candidates, describe_sources, digest_history, index,
    index_threads, live, observed, own, signature, Content, Policy,
};
use crate::{
    backup::formal,
    capture::Project,
    local::Local,
    objects::{ObjectRef, VersionRef},
    provider::Native,
    query::offline,
    repository::*,
    restore,
    session::{thread_info, ThreadInfo},
    snapshot::model::*,
    storage::{Error as Storage, ObjectStore},
};
use crate::{config::recent::Observation, restore::ReceiveGuard};
use macaron_core::storage::local::Platform;
use macaron_core::sync::coordination::TitleError;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use uuid::Uuid;

mod archive;
mod classification;
type Live<'a> = BTreeMap<String, (&'a crate::capture::History, [u8; 32])>;
fn observed_live(p: &Project) -> Option<Live<'_>> {
    index_threads(p, |h| Some((h, digest_history(h)?)))
}
pub(super) mod handoff;
mod increment;
mod metadata;
mod movement;
mod organization;
pub(super) mod ownership;

mod readback;
mod recovery;
mod revalidation;
mod saving;
mod transfer;

use archive::{archive_only, archive_prefix};
use handoff::{compare_handoff, returned_digest, verified_history, verify_span, ReusedImages};
use macaron_core::sync::coordination::{BatchAction, Increment, Recovery};

pub struct Sync<'a> {
    unattended: bool,
    log: crate::journal::Journal,
    connection: Option<crate::remote::Connection>,
    request: Request<'a>,
}

struct Check<'a> {
    sides: Vec<Side>,
    moved_from: Option<Value>,
    group: Option<candidates::Group>,
    batch: Recovery,
    policy: Policy,
    binding: Value,
    source: &'a Path,
    peer: Option<(VersionRef, Snapshot)>,
    returned: BTreeMap<String, [u8; 32]>,
    images: ReusedImages,
    field_targets: BTreeMap<String, String>,
    named: BTreeMap<String, Baseline>,
    tip: Option<VersionRef>,
    pin: Value,
}
fn scope<'a>((v, s): (&'a VersionRef, &'a Snapshot), threads: &'a [&'a str]) -> Option<Scope<'a>> {
    Some(Scope {
        dataset: &v.dataset,
        device: v.device.parse().ok()?,
        sync_id: &s.sync_id,
        native_project: &s.native_project,
        threads,
    })
}

fn settled(
    locked: &Locked<'_>,
    log: crate::journal::Journal,
    dir: &Path,
    prior: Option<&directory::Directory>,
) -> Option<()> {
    let (platform, policy, store) = (locked.platform, &locked.policy, &locked.store);
    let journal = crate::setup::state_path(dir, &policy.scope["setup"], "publication.journal")?;
    let Some(d) = prior else {
        return (platform.files.absent)(&journal).ok()?.then_some(());
    };
    (platform.files.ensure_file)(&journal).ok()?;
    for c in &d.projects {
        let scope = Scope::project(c, policy.dataset(), policy.device());
        for v in &c.versions {
            verification::verify(store, &scope, v)?;
        }
        publication::check_marker(store, c, c.versions.last()?)?;
    }
    log.reconcile(&journal, &d.receipts, None).ok()?;
    Some(())
}

fn pause(reason: &str) -> Value {
    json!({"success":false,"error":"同步暂停，请逐项核对来源、映射和历史。","data":{"reason":reason,"baselineAdvanced":false,"published":false}})
}

impl<'a> Sync<'a> {
    fn selection<'s>(&'s self, platform: Platform, sync: &'s str) -> formal::Selection<'s> {
        formal::Selection {
            platform,
            log: self.log,
            connection: self.connection.clone(),
            home: self.request.home,
            source: self.request.source,
            key: crate::setup::comparison_key,
            sync,
        }
    }
    pub fn record_failure(locked: &Locked, report: Value) -> Option<Value> {
        crate::config::recent::finish(
            locked.platform,
            &locked.request.home.join(".macaron"),
            crate::config::recent::Operation::Sync,
            Some(report),
            || None,
        )
    }
    pub fn unattended<T: Native>(
        locked: Locked<'a>,
        log: crate::journal::Journal,
        connection: Option<crate::remote::Connection>,
        connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        Self {
            request: locked.request,
            log,
            connection,
            unattended: true,
        }
        .execute_selected(locked, &[], connect)
    }
    pub fn execute<T: Native>(
        locked: Locked<'a>,
        log: crate::journal::Journal,
        connection: Option<crate::remote::Connection>,
        answers: &[(&str, &str)],
        connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        Self {
            unattended: false,
            request: locked.request,
            log,
            connection,
        }
        .execute_selected(locked, answers, connect)
    }
    fn execute_selected<T: Native>(
        &self,
        locked: Locked<'a>,
        answers: &[(&str, &str)],
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let platform = locked.platform;
        let dir = self.request.home.join(".macaron");
        let setup = dir.join("setup.json");
        let initial = (platform.files.read_setup)(&setup).ok()?;
        let mut record = false;
        let report = if let Some(other) = self.request.second {
            let sync = self.request.project?;
            let verify_only = locked.verify_only();
            if !verify_only && !locked.pending().ok()?.ready() {
                return None;
            }
            let ownership = if !verify_only && locked.selected.len() == 1 {
                let ctx = ownership::Context {
                    platform,
                    dir: &dir,
                    host: self.request.source,
                    policy: &locked.policy,
                    store: &locked.store,
                    peer: *locked.selected.first()?,
                };
                ctx.discover([sync, other])?
            } else {
                None
            };
            let Locked {
                selected,
                policy,
                store,
                guards,
                ..
            } = locked;
            let root = policy.root()?;
            let known = policy.discovered(&store)?;
            drop((store, guards));
            let mut r = if let Some(plan) = ownership {
                let result =
                    self.apply_owner(platform, &policy, &plan, answers, || connect(false))?;
                record = result["success"] == true && result["data"]["published"] == true;
                result
            } else if selected.is_empty() {
                let selection = self.selection(platform, sync);
                let started = std::cell::Cell::new(false);
                let result =
                    selection.sync_move(&policy, other, None, || connect(false), answers, &started);
                record = result.is_some() || started.get();
                result?
            } else {
                if selected.len() != 1 {
                    return Some(pause("ambiguousSources"));
                }
                if !verify_only {
                    if let Some(mut result) = self.receive_move(
                        platform,
                        &policy,
                        [sync, other],
                        *selected.first()?,
                        answers,
                        &mut connect,
                    )? {
                        describe_sources(&mut result["data"], &policy, &selected, Some(&known));
                        return Some(result);
                    }
                }
                let device = selected.first()?.to_string();
                let plan = restore::ProjectRestore {
                    platform,
                    connection: self.connection.clone(),
                    source_scope: None,
                    home: self.request.home,
                    host: self.request.source,
                    from_default: true,
                    root,
                    map: &[],
                    snapshot: None,
                    project: None,
                    device: Some(&device),
                };
                plan.verify_move(platform, &policy, &[sync, other], answers, || {
                    connect(false)
                })?
            };
            describe_sources(&mut r["data"], &policy, &selected, Some(&known));
            r["data"]["baselineAdvanced"] = json!(false);
            Some(r)
        } else {
            self.run_sync(locked, answers, &mut connect, &mut record, None)
        };
        let mut report = report;
        if let (Some(id), Some(r)) = (self.request.run_id, report.as_mut()) {
            r["run"] = json!({"id":id,"project":self.request.project,"sources":self.request.from});
        }
        if !record
            || answers
                .iter()
                .any(|(_, v)| matches!(*v, "cancel" | "defer"))
        {
            return report;
        }
        let Ok(_guard) = (platform.files.lock)(&dir) else {
            return crate::config::recent::warn(report);
        };
        if (platform.files.read_setup)(&setup).ok().as_ref() != Some(&initial) {
            return crate::config::recent::warn(report);
        }
        crate::config::recent::finish(
            platform,
            &dir,
            crate::config::recent::Operation::Sync,
            report,
            || None,
        )
    }
    fn run_sync<T: Native>(
        &self,
        locked: Locked<'_>,
        answers: &[(&str, &str)],
        mut connect: &mut impl FnMut(bool) -> Option<T>,
        record: &mut bool,
        part: Option<candidates::Group>,
    ) -> Option<Value> {
        let dir = self.request.home.join(".macaron");
        let binding = locked.binding(locked.project()?)?;
        let relation = locked.relation(&binding["project"])?;
        relation.ready().then_some(())?;
        let platform = locked.platform;
        let policy = locked.policy.clone();
        let selected = locked.selected.clone();
        let root = policy.root()?;
        let known = policy.discovered(&locked.store)?;
        let describe =
            |r: &mut Value| describe_sources(&mut r["data"], &policy, &selected, Some(&known));
        let pause = |reason: &str| {
            let mut r = pause(reason);
            describe(&mut r);
            r
        };
        let group = if let Some(g) = part {
            if !g.matches_sources(&selected) {
                return None;
            }
            g.current(platform, &dir)?;
            Some(g.select(platform, &dir, answers)?)
        } else if selected.len() > 1 {
            let Some(mapped) = relation.common_project(&selected) else {
                return Some(pause("ambiguousSources"));
            };
            match candidates::Group::observe(&locked.store, &policy, &selected, mapped, true) {
                Some(Ok(g)) if !g.parts.is_empty() => {
                    if self.request.channel != "cli" || self.request.recover_thread.is_some() {
                        return Some(pause("ambiguousSources"));
                    }
                    drop(locked);
                    return g.dispatch(answers, |part, replies| {
                        let mut started = false;
                        let planning = part.planning;
                        let r = self.run_sync(
                            self.request.open(platform)?,
                            replies,
                            connect,
                            &mut started,
                            Some(part),
                        );
                        *record |= started && !planning;
                        r
                    });
                }
                Some(Ok(g)) => Some(g.select(platform, &dir, answers)?),
                Some(Err(mut r)) => {
                    describe(&mut r);
                    return Some(r);
                }
                None => return Some(pause("ambiguousSources")),
            }
        } else {
            None
        };
        if group.as_ref().is_some_and(|g| g.choice.is_some()) && self.request.channel != "cli" {
            return Some(pause("ambiguousSources"));
        }
        let mut client = connect(false)?;
        let prior = own(platform, &locked.store, &policy, &dir, self.request.source)?;
        let (source, paused) = super::sources::observe_source(
            platform,
            &client,
            &dir,
            self.request.source,
            &policy,
            &binding["project"],
            self.unattended,
        )?;
        let cutoffs = if self.unattended {
            let catalog = prior
                .as_ref()
                .and_then(|d| d.project(binding["project"]["syncId"].as_str()?));
            let rows = saving::cutoffs(&source, &locked, &dir, catalog, &paused)?;
            if !paused.is_empty() {
                let mut report = pause("unstableTail");
                // Independent new originals still need confirmation. Queue
                // them separately without ever planning from a truncated project.
                let pending = rows.as_array()?.iter()
                    .filter(|row| row["unstableTail"] == false && row["candidate"].is_object())
                    .map(|row| {
                        json!({"decision":"deferred","next":"sync","threadId":row["threadId"]})
                    })
                    .collect();
                report["data"]["pending"] = Value::Array(pending);
                report["data"]["cutoffs"] = rows;
                report["data"]["paused"] = json!(paused);
                report["error"] = json!("仅核实稳定前缀，未完成轮次暂缓，请在写入结束后重试。");
                return Some(report);
            }
            Some(rows)
        } else {
            None
        };
        let transfer::Transfer {
            mut check,
            mut data,
            published,
            observation,
        } = match self.plan_transfer(
            source,
            &locked,
            prior.as_ref(),
            binding,
            &relation,
            group,
            &client,
            answers,
            record,
        )? {
            Ok(plan) => plan,
            Err(mut r) => {
                if let Some(rows) = cutoffs {
                    r["data"]["cutoffs"] = rows;
                }
                describe(&mut r);
                return Some(r);
            }
        };
        let observe = || observation.as_ref()?.save(platform, &dir);
        let b = &check.binding["project"];
        let sync = b["syncId"].as_str()?;
        let action = check.batch.action();
        let recovering = action == BatchAction::Repair;
        let prior = prior.filter(|_| recovering);
        let receiving = matches!(action, BatchAction::Receive(_));
        if receiving && check.mapping()?.is_none() {
            return Some(pause("mappingRequired"));
        }
        // Projection removes retired targets. Keep only names checked against
        // the original stamp; project() checks the same targets again at write.
        let mut prior_names = BTreeMap::new();
        for plan in check.batch.increments().values() {
            for id in plan.row.deferred_titles() {
                let hidden;
                let h = if let Some(h) = data.thread(id) {
                    h
                } else {
                    hidden = client
                        .history(b["nativeProject"].as_str()?, id, false, None, None)
                        .ok()?
                        .active_target(id, false)?;
                    &hidden
                };
                crate::session::check_stamp(h, plan.row.retired().get(id)?)?;
                prior_names.insert(id.clone(), thread_info(h).ok()?.name);
            }
        }
        let Some(links) = check.project(platform, &dir, &client, &mut data) else {
            return Some(pause("dependencyReview"));
        };
        if !check.sides.is_empty() {
            let (_, previous) = published.as_ref()?;
            for id in check.sides.iter().map(|s| &s.main).collect::<BTreeSet<_>>() {
                let prior = previous.member(id)?;
                let live = data.thread(id)?;
                let (copy, _) = verification::original(&locked.store, &previous.snapshot, prior)?;
                let turns = thread_info(live).ok()?.turns?;
                if !turns.starts_with(prior.info.turns.as_deref()?)
                    || !live
                        .entries
                        .concat()
                        .iter()
                        .take(copy.query().len())
                        .eq(copy.query().iter().map(|r| &r.event))
                {
                    return Some(pause("historyChanged"));
                }
            }
        }
        client.close();
        // Reopened handoffs prove receipt, not a common publication. Do not
        // publish on behalf of multiple peers or choose one as the baseline.
        if let Some(group) = check.group.as_ref().filter(|_| !receiving) {
            if !answers.is_empty() || links.len() != check.peer.as_ref()?.1.members().len() {
                return None;
            }
            group.current(platform, &dir)?;
            if let Some(c) = &group.choice {
                group.bound(self.request.source, b)?;
                let target = json!(links.values().next()?);
                let pending = c.pending_for(&target)?;
                if pending && group.planning {
                    return Some(pause("pendingAdoption"));
                }
                c.save(platform, &group.version, &target)?;
                if pending {
                    let _ = observe();
                }
            }
            let mut r = pause("received");
            r["error"] = json!("已核实接收目标，多来源共同版本尚未建立。");
            r["data"]["changed"] = json!(0);
            r["results"]=Value::Array(links.iter().map(|(id,target)|json!({"threadId":id,"targetThreadId":target,"decision":"unchangedVerified"})).collect());
            return Some(r);
        }
        // Explicit recovery is receive-only. Automatic recovery still resolves existing archive changes.
        let fields = if recovering || self.request.recover_thread.is_some() {
            BTreeMap::new()
        } else if let Some(fields) =
            check.archive_fields(platform, &dir, sync, &data, &links, published.as_ref())
        {
            fields
        } else {
            return Some(pause("archiveUnknown"));
        };
        let update = metadata::Update {
            prior_names,
            platform,
            check: &mut check,
            dir: &dir,
            links: &links,
            data: &mut data,
            published: &published,
            pause: &pause,
            answers,
            record,
        };
        if let Some(change) = fields.iter().find(|(_, field)| field.apply()) {
            return update.archive(change, connect);
        }
        if !update.check.field_targets.is_empty() {
            return Some(pause("noCommonVersion"));
        }
        if matches!(answers, [(_, "archive" | "unarchive")]) {
            return Some(pause("archiveChanged"));
        }
        if let BatchAction::Receive(queue) = update.check.batch.action() {
            let (check, record) = (&*update.check, update.record);
            let (v, s) = check.peer.as_ref()?;
            let receive = queue.iter().chain(links.keys());
            let threads = receive.map(String::as_str).collect::<Vec<_>>();
            let scope = scope((v, s), &threads)?;
            let mapping = check.mapping()?;
            let request = restore::ProjectRestore {
                platform,
                connection: self.connection.clone(),
                home: self.request.home,
                host: self.request.source,
                root,
                from_default: true,
                device: Some(&v.device),
                project: Some(&s.sync_id),
                snapshot: None,
                map: mapping.as_slice(),
                source_scope: Some(&scope),
            };
            let mut r = request.sync_locked(check, answers, || connect(true), record)?;
            if let Some(rows) = cutoffs {
                r["data"]["cutoffs"] = rows;
                if r["confirmations"].is_array() {
                    for row in r["results"].as_array_mut().into_iter().flatten() {
                        if row["decision"] == "prepare" && row["prepared"] == false {
                            row["pendingApply"] = json!(true);
                        }
                    }
                }
            }
            if *record {
                let _ = observe();
            }
            if check.batch.missing().is_some() {
                r["data"]["reason"] = json!("localMissingWithoutBaseline");
            }
            r["data"]["baselineAdvanced"] = json!(false);
            r["data"]["paused"] = json!(check.batch.absent());
            describe(&mut r);
            r["data"]["next"] = json!("sync");
            if r["success"] == true {
                r["success"] = json!(false);
                r["error"] = json!("已接收，请重新运行同步核对本机原文发布。");
            }
            return Some(r);
        }
        if update.data.threads.is_empty() {
            *record = answers.is_empty();
            let mut r = json!({"success":true,"data":{"threads":0,"published":false,"changed":0,"baselineAdvanced":false}});
            describe(&mut r);
            return answers.is_empty().then_some(r);
        }

        let (mut report, titles, pending) = if recovering {
            if !answers.is_empty() || settled(&locked, self.log, &dir, prior.as_ref()).is_none() {
                return Some(pause("verifyCurrentBatch"));
            }
            let (v, local) = published.as_ref()?;
            let (_, remote) = check.peer.as_ref()?;
            let pending = check.batch.pending(
                local,
                remote,
                data.threads
                    .iter()
                    .map(|h| Some((h.metadata["id"].as_str()?, thread_info(h).ok()?))),
            )?;
            drop(prior);
            drop(locked);
            (
                json!({"success":true,"data":{"snapshotId":v.snapshot,"published":false,"changed":0,"next":"sync"}}),
                BTreeMap::new(),
                Some(pending),
            )
        } else {
            let mut pending = BTreeSet::new();
            let titles = match update.titles(&locked.store, &mut pending, &mut connect)? {
                Ok(t) => t,
                Err(report) => return Some(report),
            };
            drop(locked);
            let selection = self.selection(platform, check.binding["project"]["syncId"].as_str()?);
            let started = std::cell::Cell::new(false);
            let history_pin;
            let pin = if pending.is_empty() {
                &check.pin
            } else {
                history_pin = json!([
                    "titleHistory",
                    check.pin,
                    pending,
                    restore::epoch(platform, &dir, "sync-title")?
                ]);
                &history_pin
            };
            let auto_mask = self.unattended
                && answers.is_empty()
                && self.request.recover_thread.is_none()
                && matches!(check.batch.action(), BatchAction::Publish)
                && pending.is_empty()
                && check.sides.is_empty()
                && check.group.is_none()
                && check.batch.increments().is_empty()
                && links.is_empty()
                && check.returned.is_empty()
                && formal::needs_mask(&data)?;
            let guard = formal::PublicationGuard {
                auto_mask,
                sides: &check.sides,
                ownership: None,
                pin,
                images: &check.images,
                current: &|| check.current(platform, &dir),
                project: &|client, p| {
                    check.project(platform, &dir, client, p)?;
                    // A later capture cannot silently change the reported scope.
                    (!self.unattended || *p == data).then_some(())
                },
            };
            let approval = if !pending.is_empty() && matches!(answers, [(_, "titleHistory")]) {
                &[][..]
            } else {
                answers
            };
            let result = selection.sync(&guard, || connect(false), approval, &started);
            *record = answers.is_empty() || started.get();
            let mut result = result?;
            if auto_mask {
                result["data"]["maskedPublication"] = json!(true);
            }
            (result, titles, (!pending.is_empty()).then_some(pending))
        };
        *record = true;
        describe(&mut report);
        if let Some(rows) = cutoffs {
            report["data"]["cutoffs"] = rows;
        }
        report["data"]["baselineAdvanced"] = json!(false);
        if report["success"] != true {
            return Some(report);
        }
        let mut report = readback::Readback {
            fields,
            titles,
            data,
        }
        .verify(platform, self, &check, report, connect)?;
        if let Some(pending) = pending {
            if report["success"] == true && !pending.is_empty() {
                report["success"] = json!(false);
                if !check.batch.absent().is_empty() {
                    report["data"]["reason"] = json!("localMissingWithoutBaseline");
                }
                if recovering {
                    report["error"] = json!("已恢复可核实的共同版本，仍有会话待处理，请再次同步。");
                } else {
                    report["data"]["reason"] = json!("titlePending");
                    report["data"]["next"] = json!("sync");
                    report["error"] = json!("已核实续写发布，标题仍待选择。");
                }
            }
            report["data"]["paused"] = json!(pending);
        }
        Some(report)
    }
}
