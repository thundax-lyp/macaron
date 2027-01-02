use super::*;
use macaron_core::storage::local::Platform;
pub(super) struct Readback {
    pub fields: BTreeMap<String, Field>,
    pub titles: BTreeMap<String, TitleState>,
    pub data: Project,
}
impl Readback {
    pub(super) fn verify<T: Native>(
        self,
        platform: Platform,
        task: &Sync,
        check: &Check,
        mut report: Value,
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let Self {
            fields,
            mut titles,
            data,
        } = self;
        let recovering = check.batch.action() == BatchAction::Repair;
        let dir = task.request.home.join(".macaron");
        let policy = &check.policy;
        let root = policy.root()?;
        let b = &check.binding["project"];
        let sync = b["syncId"].as_str()?;
        let incomplete = |mut outcome: Value, reason: &str| {
            outcome["success"] = json!(false);
            outcome["data"]["reason"] = json!(reason);
            outcome["error"] = json!("发布结果已返回，共同版本未全部核实，请重新核对。");
            Some(outcome)
        };
        let _home = (platform.files.lock)(task.request.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let repo = (platform.files.lock)(root).ok()?;
        let mut store = platform.repository(root, &dir)?;
        let c = own(platform, &store, policy, &dir, task.request.source)??
            .projects
            .into_iter()
            .find(|c| c.sync_id == sync)?;
        let masked = report["data"]["maskedPublication"] == true;
        let (ref v, snapshot) = if masked {
            let at = |i| {
                Some(candidates::selected(&store, policy, policy.device(), c.clone(), i, true)?.0)
            };
            let last = c.versions.len().checked_sub(1)?;
            let head = at(last)?;
            // Reuse may select the mask directly preceding a same-business original.
            if head.1.publication == Some(Publication::Original)
                && report["data"]["changed"] == false
            {
                let (prior, mask) = at(last.checked_sub(1)?)?;
                (
                    prior,
                    head.1
                        .companion(Publication::Mask, || Ok::<_, ()>(mask))
                        .ok()??,
                )
            } else {
                head
            }
        } else {
            archived(&store, policy, policy.device(), &c)?
        };
        if report["data"]["snapshotId"] != v.snapshot
            && report["data"]["versions"][0]["snapshot"] != v.snapshot
            && report["data"]["projectVersions"][0]["reusedSnapshot"] != v.snapshot
        {
            if !masked
                && report["data"]["publicationStatus"] == "verified"
                && report["data"]["changed"] == false
            {
                return Some(report);
            }
            return incomplete(report, "verifyCurrentBatch");
        }
        if !check.sides.is_empty() {
            if snapshot.sides != check.sides
                || check.current(platform, &dir).is_none()
                || crate::repository::verification::verify_sides(&store, &snapshot.sides).is_none()
            {
                return incomplete(report, "verificationFailed");
            }
            report["data"]["verifiedSides"] = json!(snapshot.sides.len());
        }
        let client = connect(false)?;
        let mut after = live(platform, &client, &dir, task.request.source, policy, b)?;
        let links = check.project(platform, &dir, &client, &mut after)?;
        if after != data
            || snapshot.skipped != 0
            || (!recovering && snapshot.members().len() != after.threads.len())
        {
            return incomplete(report, "historyChanged");
        }
        let Some(histories) = index_threads(&after, Some) else {
            return incomplete(report, "historyChanged");
        };
        // Never enter the original coordination loop for a query-only publication.
        if masked {
            check.current(platform, &dir)?;
            if snapshot.publication != Some(Publication::Mask)
                || !links.is_empty()
                || !report["data"]["batchItems"].is_null()
            {
                return incomplete(report, "verificationFailed");
            }
            let project_risks = formal::project_risks(&after)?;
            let mut restrictions = BTreeMap::new();
            let mut items = vec![];
            for m in snapshot.members() {
                let history = histories.get(&m.thread)?;
                let copy = verification::reopen_member(&store, &v.snapshot, m)?;
                let count = copy.masked_count();
                if !copy.degraded().is_empty() || (count > 0) != m.original.is_none() {
                    return incomplete(report, "verificationFailed");
                }
                if count > 0 {
                    let risks = formal::restriction_risks(history, &project_risks);
                    restrictions.insert(
                        &m.thread,
                        json!({"maskedCount":count,"risks":format!("{:?}",risks.counts)}),
                    );
                }
                items.push(json!({
                    "threadId":m.thread, "projectId":sync, "success":true, "direction":"publish",
                    "published":true, "snapshotId":v.snapshot,"publication":snapshot.publication,
                    "queryOnly":count>0,"originalVerified":false,"maskedCount":count,
                    "restorable":(count>0).then_some(false)
                }));
            }
            if restrictions.is_empty() {
                return incomplete(report, "verificationFailed");
            }
            check.current(platform, &dir)?;
            report["results"] = json!(items);
            let d = &mut report["data"];
            d["snapshotId"] = json!(v.snapshot);
            d["projectId"] = json!(sync);
            d["publicationStatus"] = json!("verified");
            d["queryOnly"] = json!(restrictions.len());
            d["restrictions"] = json!(restrictions);
            d["restrictionKey"] = json!(relationship::digest(&(
                "mask-v1",
                root,
                &policy.version,
                v,
                &d["sourceDeviceIds"],
                &restrictions
            ))?);
            d["restrictionAlert"] = json!(true);
            d["notice"] = json!("遮盖副本仅供查询，未推进原文协调基线。");
            return Some(report);
        }
        let mut identity = platform.open(dir.join("identity")).ok()?;

        let mut rows = vec![];
        let mut writes = vec![];
        for m in snapshot.members() {
            let id = &m.thread;
            if !check.batch.accepts(id) {
                continue;
            }
            let Some(&history) = histories.get(id) else {
                return incomplete(report, "historyChanged");
            };
            let (copy, media) = verification::original(&store, &v.snapshot, m)?;
            let records = copy.query();
            if links.contains_key(id)
                && !handoff::rendition(platform, &store, id, records, media)
                    .is_some_and(|(_, images)| images.is_empty())
            {
                return incomplete(report, "verificationFailed");
            }
            let info = thread_info(history).ok()?;
            let verified = if recovering {
                let prefix = m.info.turns.as_deref()?;
                let events = increment::original_events(&copy, m)?;
                info.metadata() == m.info.metadata()
                    && crate::lineage::strict_extension(
                        prefix,
                        info.turns.as_deref()?,
                        &events,
                        &history.entries.concat(),
                    )
            } else {
                info == m.info
                    && records
                        .iter()
                        .map(|r| &r.event)
                        .eq(history.entries.iter().flatten())
            };
            if !verified || history.metadata["cwd"] != m.original.as_ref()?.cwd {
                return incomplete(report, "verificationFailed");
            }
            let name = baseline(platform, &dir, policy.dataset(), sync, id)?;
            let (prior, old) = identity
                .baseline(&name, (policy.dataset(), sync, id))
                .ok()?
                .unzip();
            let row = Baseline::published(sync, id, v.clone(), m.business, &m.info.name);
            let Some(mut row) = check.batch.advance(
                row,
                old,
                &c.versions,
                titles.remove(id),
                links.get(id).map(String::as_str),
                check.peer.as_ref(),
            ) else {
                return incomplete(report, "historyChanged");
            };
            if let Some(f) = fields.get(id) {
                if f.confirm(&mut row, m.info.archived?, None).is_none() {
                    return incomplete(report, "archiveChanged");
                }
            }
            let raw = identity.baseline_bytes(&row).ok()?;
            let object = ObjectRef::seal(&raw).key();
            rows.push(json!({"threadId":id,"targetThreadId":links.get(id),"snapshotId":v.snapshot,"verified":true}));
            writes.push((name, prior, object, raw));
        }
        if !recovering && task.request.recover_thread.is_none() && check.moved_from.is_none() {
            let org = organization::Organization {
                platform,
                dir: &dir,
                check,
                lock: &repo,
                version: v,
                links: &links,
            };
            let mut items = vec![];
            match org.apply(&mut store, &rows, &client, &mut connect, &mut items) {
                Some(Ok(Value::Null)) => {}
                Some(Ok(result)) => report["data"]["organization"] = result,
                other => {
                    report["success"] = json!(false);
                    report["data"]["organization"] = json!({"items":items});
                    report["data"]["reason"] =
                        json!(other.and_then(|r| r.err()).unwrap_or("organizationUnknown"));
                    report["error"] = json!("组织偏好存在冲突或无法核实，请核对置顶和分组后重试。");
                    return Some(report);
                }
            }
        }
        for (name, prior, object, raw) in writes {
            if prior.as_ref().is_none_or(|r| r.object != object) {
                check.current(platform, &dir)?;
                identity
                    .commit_record(&name, prior.map(|r| r.version), &raw)
                    .ok()?;
                report["data"]["baselineAdvanced"] = json!(true);
            } else if identity.read_ref(&name).ok()?.object != object
                || identity.get(&object).ok()? != raw
            {
                return None;
            }
        }
        report["data"]["commonVersions"] = json!(rows);
        // Refresh only after the common-version refs and objects were read back.
        // Observation failures cannot turn a verified sync into a failure.
        if !recovering {
            let refresh = || {
                let (version, remote) = check.peer.as_ref()?;
                let tip = check.tip.as_ref()?;
                check.current(platform, &dir)?;
                let entries = index(&store, remote)?;
                let current = live(platform, &client, &dir, task.request.source, policy, b)?;
                let deps = restore::dependencies::Index::load(platform, &dir)?;
                let counts = observed_live(&current).and_then(|live| {
                    classification::observe_members(
                        platform,
                        &dir,
                        (task.request.source, root),
                        &store,
                        &client,
                        (&current, &live),
                        &deps,
                        Some((&c, &(v.clone(), snapshot))),
                        (version, remote),
                        &entries,
                        None,
                    )
                });
                Observation::capture(tip, remote, counts)?.save(platform, &dir)
            };
            let _ = refresh();
        }
        Some(report)
    }
}
