use super::*;
use macaron_core::storage::local::Platform;
use macaron_core::sync::baseline::TitleUpdate;
enum Edit<'a> {
    Archive(&'a Field),
    Title(String, TitleUpdate),
}
pub(super) struct Update<'a, 's> {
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
        connect: &mut impl FnMut(bool) -> Option<T>,
    ) -> Option<std::result::Result<BTreeMap<String, TitleState>, Value>> {
        let (check, pause) = (&*self.check, self.pause);
        let mut titles = BTreeMap::new();
        for (id, plan) in check.batch.increments() {
            let (version, peer) = check.peer.as_ref()?;
            let old = self.published.as_ref()?.1.member(id)?;
            let remote = peer.member(id)?;
            let projected = self.data.thread(id)?;
            let (chosen, state) = match plan.title(
                &old.info,
                &remote.info,
                |pending| increment::title_adopted(pending, store, (version, peer), old),
                projected.archived,
                version,
                check.tip.as_ref(),
            ) {
                Ok(name) => name,
                Err(TitleError::Evidence) => return None,
                Err(TitleError::Unknown) => return Some(Err(pause("titleUnknown"))),
                Err(TitleError::Conflict) => return Some(Err(pause("titleConflict"))),
            };
            let linked = self.links.get(id);
            let (_, (source, _)) = check.batch.source(id, version);
            let update = plan.rename(
                source,
                linked.unwrap_or(id),
                || Some(thread_info(projected).ok()?.name),
                chosen,
                state,
            );
            if let Some(TitleUpdate::Unchanged(state)) = update {
                titles.insert(id.clone(), state);
                continue;
            }
            let Some(name) = chosen else {
                return Some(Err(pause("titleUnknown")));
            };
            let Some(update) = update.filter(|_| self.answers.is_empty()) else {
                return Some(Err(pause("titleChanged")));
            };
            let edit = Edit::Title(name.clone(), update);
            let id = id.clone();
            return self
                .apply(&id, linked.unwrap_or(&id), edit, connect)
                .map(Err);
        }
        Some(Ok(titles))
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
                    TitleUpdate::Handoff(_, _, current) => h.metadata["name"] != json!(current),
                    _ => crate::session::check_stamp(&h, &plan.stamp).is_none(),
                } {
                    return Some(report("Changed"));
                }
                *self.record = true;
                (writer.set_name(target, name), Some(h))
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
        let advanced = !matches!(edit, Edit::Title(_, TitleUpdate::Handoff(..)));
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
