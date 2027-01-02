use super::*;
use macaron_core::storage::local::Platform;
use macaron_core::sync::baseline::TitleUpdate;
enum Decision {
    Name(String),
    History,
    Pause(Value),
}
enum Edit<'a> {
    Archive(&'a Field),
    Title(String, TitleUpdate),
}
pub(super) struct Update<'a, 's> {
    pub prior_names: BTreeMap<String, Option<String>>,
    pub platform: Platform,
    pub check: &'a mut Check<'s>,
    pub dir: &'a Path,
    pub links: &'a BTreeMap<String, String>,
    pub data: &'a mut Project,
    pub published: &'a Option<(VersionRef, Snapshot)>,
    pub pause: &'a dyn Fn(&str) -> Value,
    pub answers: &'a [(&'a str, &'a str)],
    pub record: &'a mut bool,
}
impl Update<'_, '_> {
    pub(super) fn archive<T: Native>(
        self,
        (id, field): (&String, &Field),
        connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let (platform, dir, pause) = (self.platform, self.dir, self.pause);
        let target = self.links.get(id).unwrap_or(id);
        let (checkpoint, prior) = field.evidence();
        let (action, label) = if checkpoint.common {
            ("archive", "归档")
        } else {
            ("unarchive", "解档")
        };
        let key = crate::setup::comparison_key(
            platform,
            dir,
            (platform.files.effective_uid)(),
            false,
            &self.check.policy.scope["setup"],
        )?;
        let token = crate::protection::comparison::tag(
            &key,
            &bytes(&(
                "sync-archive",
                &self.check.pin,
                id,
                target,
                action,
                observed(self.data)?,
                &self.data.metadata,
                checkpoint,
                prior,
                self.published.as_ref().map(|p| &p.0),
                restore::epoch(platform, dir, "sync-archive")?,
            ))
            .ok()?,
        )
        .map(|b| format!("{b:02x}"))
        .concat();
        if self.answers != [(token.as_str(), action)] {
            if matches!(self.answers,[(given,"cancel")] if *given==token) {
                restore::advance(platform, dir, "sync-archive")?;
                return Some(pause("archiveCancelled"));
            }
            if !self.answers.is_empty() {
                return Some(pause("archiveChanged"));
            }
            let mut r = pause("archiveConfirmation");
            r["confirmations"] = json!([{"id":token,"subject":id,"question":format!("是否{label}本机原生会话 {target}？"),"options":[{"value":action,"label":label},{"value":"cancel","label":"取消"}]}]);
            return Some(r);
        }
        restore::advance(platform, dir, "sync-archive")?;
        self.apply(id, target, Edit::Archive(field), connect)
    }
    // Compare the live name against a common field, independent of the
    // inherited history offset. A sent name is not yet an acknowledgement.

    pub(super) fn titles<T: Native>(
        self,
        store: &Local,
        pending: &mut BTreeSet<String>,
        connect: &mut impl FnMut(bool) -> Option<T>,
    ) -> Option<std::result::Result<BTreeMap<String, TitleState>, Value>> {
        let (check, pause) = (&*self.check, self.pause);
        let mut titles = BTreeMap::new();
        // A prompt is valid only after all independent automatic renames.
        // A write ends this run and discards any question from the old scan.
        let mut question = None;
        // Increment planning has already verified the original event prefix.
        let extension = check.batch.increments().iter().any(|(id, p)| {
            let prefix = if p.reception.receives() {
                p.reception
                    .consumed()
                    .map(|x| x.1)
                    .or_else(|| Some(check.peer.as_ref()?.1.turns(id)?.len()))
            } else {
                Some(p.previous.len())
            };
            self.data
                .thread(id)
                .is_some_and(|h| prefix.is_some_and(|n| h.turns.len() > n))
        });
        for (id, plan) in check.batch.increments() {
            let (version, peer) = check.peer.as_ref()?;
            let old = self.published.as_ref()?.1.member(id)?;
            let remote = peer.member(id)?;
            let projected = self.data.thread(id)?;
            let current = thread_info(projected).ok()?.name;
            let target = self.links.get(id).unwrap_or(id);
            let (_, (source, _)) = check.batch.source(id, version);
            let handoff = plan.reception.receives();
            let result = plan.title(
                &old.info,
                &remote.info,
                |pending| increment::title_adopted(pending, store, (version, peer), old),
                projected.archived,
                version,
                check.tip.as_ref(),
            );
            let incoming = &remote.info.name;
            if matches!(result, Err(TitleError::Unknown)) {
                return Some(Err(pause("titleUnknown")));
            }
            if handoff
                && plan
                    .row
                    .reviewed_title(source, target, &current, version, &plan.stamp)
            {
                titles.insert(
                    id.clone(),
                    TitleState::selected(&current, incoming, version),
                );
                continue;
            }
            let uncertain = matches!(result, Err(TitleError::Evidence));
            let automatic = result
                .ok()
                .filter(|_| plan.row.deferred_titles().is_empty())
                .and_then(|(name, state)| {
                    plan.rename(source, target, || Some(current.clone()), name, state)
                        .map(|update| (name, update))
                });
            let edit = match automatic {
                Some((_, TitleUpdate::Unchanged(state))) => {
                    titles.insert(id.clone(), state);
                    continue;
                }
                Some((name, update)) => {
                    if !self.answers.is_empty() {
                        return Some(Err(pause("titleChanged")));
                    }
                    let Some(name) = name else {
                        return Some(Err(pause("titleUnknown")));
                    };
                    Edit::Title(name.clone(), update)
                }
                None if question.is_some() => continue,
                None => {
                    if check.tip.as_ref() != Some(version)
                        || handoff == (target == plan.row.active())
                    {
                        return Some(Err(pause("titleUnknown")));
                    }
                    let active = if plan.name.is_none() && plan.row.active() != id {
                        &old.info.name
                    } else {
                        &plan.name
                    };
                    let reason = if uncertain {
                        "titleEvidenceRequired"
                    } else if handoff {
                        "titleChanged"
                    } else {
                        "titleConflict"
                    };
                    let name = match self.choose(
                        id,
                        target,
                        reason,
                        [active, incoming, &current],
                        extension && (handoff || current == *active),
                        pending.is_empty(),
                    )? {
                        Decision::Name(name) => name,
                        Decision::History => {
                            pending.insert(id.clone());
                            // No title entry: Baseline::inherit retains the prior field.
                            continue;
                        }
                        Decision::Pause(r) if self.answers.is_empty() => {
                            question = Some(r);
                            continue;
                        }
                        Decision::Pause(r) => return Some(Err(r)),
                    };
                    let update = if handoff {
                        TitleUpdate::Reviewed(
                            source.clone(),
                            target.clone(),
                            current,
                            Box::new((version.clone(), plan.stamp.clone())),
                        )
                    } else {
                        TitleUpdate::Active(TitleState::selected(
                            &Some(name.clone()),
                            incoming,
                            version,
                        ))
                    };
                    Edit::Title(name, update)
                }
            };
            let id = id.clone();
            let target = target.clone();
            return self.apply(&id, &target, edit, connect).map(Err);
        }
        Some(question.map_or(Ok(titles), Err))
    }

    fn choose(
        &self,
        id: &str,
        target: &str,
        reason: &str,
        values: [&Option<String>; 3],
        history: bool,
        first: bool,
    ) -> Option<Decision> {
        let (version, _) = self.check.peer.as_ref()?;
        let plan = self.check.batch.increments().get(id)?;
        let key = crate::setup::comparison_key(
            self.platform,
            self.dir,
            (self.platform.files.effective_uid)(),
            false,
            &self.check.policy.scope["setup"],
        )?;
        let token = crate::protection::comparison::tag(
            &key,
            &bytes(&(
                "sync-title",
                reason,
                &self.check.pin,
                id,
                target,
                version,
                plan,
                &values,
                &self.prior_names,
                observed(self.data)?,
                &self.data.metadata,
                self.published.as_ref().map(|p| &p.0),
                restore::epoch(self.platform, self.dir, "sync-title")?,
            ))
            .ok()?,
        )
        .map(|b| format!("{b:02x}"))
        .concat();
        let mut options = vec![];
        let [active, remote, current] = values;
        let mut candidates = Vec::new();
        for prior in plan.row.deferred_titles() {
            candidates.push((prior.as_str(), self.prior_names.get(prior)?));
        }
        if candidates.is_empty() || plan.reception.receives() {
            candidates.push((plan.row.active(), active));
        }
        let (first_id, first_name) = candidates.remove(0);
        let mut choices = vec![
            ("titleLocal".to_owned(), "原活动会话", first_id, first_name),
            ("titleRemote".to_owned(), "来源会话", id, remote),
        ];
        if first_id != target {
            choices.push(("titleTarget".to_owned(), "后继会话", target, current));
        }
        for (prior, name) in candidates {
            choices.push((format!("titlePrior-{prior}"), "先前后继会话", prior, name));
        }
        for (value, label, thread, name) in choices {
            let Some(name) = name.as_ref().filter(|s| !s.trim().is_empty()) else {
                continue;
            };
            // Keep title content out of Sync responses. Resolve by pinned provenance.
            let suffix = if value == "titleRemote" {
                format!(" · 设备 {} · 快照 {}", version.device, version.snapshot)
            } else {
                String::new()
            };
            options.push(json!({"value":value,"label":format!("{label} {thread}{suffix}")}));
            if self.answers == [(token.as_str(), value.as_str())] {
                return Some(Decision::Name(name.clone()));
            }
        }
        let pause = self.pause;
        if self.answers == [(token.as_str(), "defer")] {
            restore::advance(self.platform, self.dir, "sync-title")?;
            return Some(Decision::Pause(pause("titleDeferred")));
        }
        if history {
            if !first
                || self.answers == [(token.as_str(), "titleHistory")]
                || matches!(self.answers, [(_, "original" | "cancel" | "defer")])
            {
                return Some(Decision::History);
            }
            options.push(
                json!({"value":"titleHistory","label":"保留双方标题，另行确认原文发布以同步续写"}),
            );
        }
        if !self.answers.is_empty() {
            return Some(Decision::Pause(pause("titleChanged")));
        }
        options.push(json!({"value":"defer","label":"暂缓"}));
        let mut r = pause(reason);
        r["data"]["paused"] = json!([id]);
        r["data"]["next"] = json!("sync");
        r["confirmations"] = json!([{"id":token,"subject":id,"question":format!("为本机会话 {target} 选择标题，来源设备 {}",version.device),"options":options}]);
        Some(Decision::Pause(r))
    }

    fn apply<T: Native>(
        self,
        id: &str,
        target: &str,
        edit: Edit<'_>,
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let (platform, dir, check, data) = (self.platform, self.dir, self.check, self.data);
        let b = &check.binding["project"];
        let sync = b["syncId"].as_str()?;
        let (kind, label) = match edit {
            Edit::Archive(_) => ("archive", "归档状态"),
            Edit::Title(..) => ("title", "标题"),
        };
        let report = |reason: &str| (self.pause)(&format!("{kind}{reason}"));
        let capture = |client: &T| live(platform, client, dir, check.source, &check.policy, b);
        let linked = |client: &T, p: &mut Project, check: &Check| match check
            .project(platform, dir, client, p)
        {
            Some(links) => Some(links == *self.links),
            None if matches!(edit, Edit::Title(..)) => Some(false),
            None => None,
        };
        let mut writer = connect(true)?;
        let mut fresh = capture(&writer)?;
        let listed = match edit {
            Edit::Title(..) => match fresh.thread(target) {
                Some(h) if h.archived != Some(false) => return Some(report("Changed")),
                h => h.map(|h| h.metadata.clone()),
            },
            Edit::Archive(_) => None,
        };
        if !linked(&writer, &mut fresh, check)? || fresh != *data {
            return Some(report("Changed"));
        }
        check.current(platform, dir)?;
        let dataset = check.policy.dataset();
        let (receipt, before) = match &edit {
            Edit::Archive(field) => {
                *self.record = true;
                (writer.set_archived(target, field.evidence().0.common), None)
            }
            Edit::Title(name, update) => {
                let plan = check.batch.increments().get(id)?;
                increment::unchanged(platform, dir, dataset, id, &plan.row)?;
                let native = b["nativeProject"].as_str()?;
                let listed = listed.as_ref().map(|v| (false, v));
                let h = writer.history(native, target, false, listed, None).ok()?;
                let Some(h) = h.active_target(target, listed.is_some()) else {
                    return Some(report("Changed"));
                };
                if match update {
                    TitleUpdate::Handoff(_, _, current)
                    | TitleUpdate::Reviewed(_, _, current, ..) => {
                        h.metadata["name"] != json!(current)
                    }
                    _ => crate::session::check_stamp(&h, &plan.stamp).is_none(),
                } {
                    return Some(report("Changed"));
                }
                *self.record = true;
                let written = if h.metadata["name"] == json!(name) {
                    Some(())
                } else {
                    writer.set_name(target, name)
                };
                (written, Some(h))
            }
        };
        writer.close();
        if receipt.is_none() {
            return Some(report("ReceiptUnknown"));
        }
        let mut reader = connect(false)?;
        let mut after = capture(&reader)?;
        let verified = match &edit {
            Edit::Archive(field) => {
                if let Some(digest) = check.returned.get_mut(id) {
                    *digest = *observed(&after)?.get(id)?;
                }
                linked(&reader, &mut after, check)?
                    && archive_only(data, &after, id, field.evidence().0.common) == Some(true)
            }
            Edit::Title(name, update) => {
                data.threads
                    .iter_mut()
                    .find(|h| h.metadata["id"] == id)?
                    .metadata["name"] = json!(name);
                if matches!(update, TitleUpdate::Active(_)) {
                    let mut h = before?;
                    h.metadata["name"] = json!(name);
                    check.batch.restamp(id, crate::session::stamp(&h)?)?;
                }
                linked(&reader, &mut after, check)? && observed(&after)? == observed(data)?
            }
        };
        if !verified {
            return Some(report("VerificationFailed"));
        }
        reader.close();
        check.current(platform, dir)?;
        let mut row = match &edit {
            Edit::Archive(field) => field.evidence().1?,
            Edit::Title(..) => &check.batch.increments().get(id)?.row,
        }
        .clone();
        row.matches(dataset, sync, id).then_some(())?;
        let mut identity = platform.open(dir.join("identity")).ok()?;
        let key = baseline(platform, dir, dataset, sync, id)?;
        let head = identity.read_ref(&key).ok()?;
        let previous = ObjectRef::seal(&identity.baseline_bytes(&row).ok()?);
        (previous.key() == head.object).then_some(())?;
        let advanced = !matches!(
            edit,
            Edit::Title(_, TitleUpdate::Handoff(..) | TitleUpdate::Reviewed(..))
        );
        match edit {
            Edit::Archive(field) => field.confirm(
                &mut row,
                field.evidence().0.common,
                Some((&self.published.as_ref()?.0, previous)),
            )?,
            Edit::Title(_, update) => {
                row.record_title(update, &thread_info(after.thread(id)?).ok()?.name)?
            }
        }
        let raw = identity.baseline_bytes(&row).ok()?;
        identity
            .commit_record(&key, Some(head.version), &raw)
            .ok()?;
        let mut r = report("Verified");
        if advanced {
            r["data"][format!("{kind}BaselineAdvanced")] = json!(true);
        }
        r["error"] = json!(format!("已核实本机{label}，请重新运行同步核对发布。"));
        r["data"]["next"] = json!("sync");
        Some(r)
    }
}
