use super::*;
use macaron_core::storage::local::Platform;
pub(super) struct Update<'a, 's> {
    pub check: &'a mut Check<'s>,
    pub dir: &'a Path,
    pub b: &'a Value,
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
        platform: Platform,
        (id, field): (&String, &Field),
        map: &[(&str, Option<&str>, &str)],
        mut connect: impl FnMut(bool) -> Option<T>,
    ) -> Option<Value> {
        let Self {
            check,
            dir,
            b,
            links,
            data,
            published,
            pause,
            answers,
            record,
        } = self;
        let policy = &check.policy;
        let sync = b["syncId"].as_str()?;
        let target = links.get(id).unwrap_or(id);
        let (action, label) = if field.remote {
            ("archive", "归档")
        } else {
            ("unarchive", "解档")
        };
        let key = crate::setup::comparison_key(
            platform,
            dir,
            (platform.files.effective_uid)(),
            false,
            &policy.scope["setup"],
        )?;
        let token = crate::protection::comparison::tag(
            &key,
            &bytes(&(
                "sync-archive",
                &check.pin,
                id,
                target,
                action,
                observed(data)?,
                &data.metadata,
                &field.checkpoint,
                &field.prior,
                published.as_ref().map(|p| &p.0),
                restore::epoch(platform, dir, "sync-archive")?,
            ))
            .ok()?,
        )
        .map(|b| format!("{b:02x}"))
        .concat();
        if answers != [(token.as_str(), action)] {
            if matches!(answers,[(given,"cancel")] if *given==token) {
                restore::advance(platform, dir, "sync-archive")?;
                return Some(pause("archiveCancelled"));
            }
            if !answers.is_empty() {
                return Some(pause("archiveChanged"));
            }
            let mut r = pause("archiveConfirmation");
            r["confirmations"] = json!([{"id":token,"subject":id,"question":format!("是否{label}本机原生会话 {target}？"),"options":[{"value":action,"label":label},{"value":"cancel","label":"取消"}]}]);
            return Some(r);
        }
        restore::advance(platform, dir, "sync-archive")?;
        let mut writer = connect(true)?;
        let mut fresh = live(platform, &writer, dir, check.source, policy, b)?;
        if check.project_with_map(platform, dir, &writer, &mut fresh, map)? != *links
            || fresh != *data
        {
            return Some(pause("archiveChanged"));
        }
        check.current(platform, dir)?;
        *record = true;
        let receipt = writer.set_archived(target, field.remote);
        writer.close();
        if receipt.is_none() {
            return Some(pause("archiveReceiptUnknown"));
        }
        let mut reader = connect(false)?;
        let mut after = live(platform, &reader, dir, check.source, policy, b)?;
        if check.returned.contains_key(id) {
            check
                .returned
                .insert(id.clone(), *observed(&after)?.get(id)?);
        }
        if check.project_with_map(platform, dir, &reader, &mut after, map)? != *links
            || !archive_only(data, &after, id, field.remote)
        {
            return Some(pause("archiveVerificationFailed"));
        }
        reader.close();
        check.current(platform, dir)?;
        field.save(
            platform,
            dir,
            policy.dataset(),
            sync,
            id,
            &published.as_ref()?.0,
        )?;
        let mut r = pause("archiveVerified");
        r["data"]["archiveBaselineAdvanced"] = json!(true);
        r["error"] = json!("已核实本机归档状态，请重新运行同步核对发布。");
        r["data"]["next"] = json!("sync");
        Some(r)
    }
    // Compare the live name against a common field, independent of the
    // inherited history offset. A sent name is not yet an acknowledgement.

    pub(super) fn titles<T: Native>(
        self,
        platform: Platform,
        store: &Local,
        connect: &mut impl FnMut(bool) -> Option<T>,
    ) -> Option<std::result::Result<BTreeMap<String, Value>, Value>> {
        let Self {
            check,
            dir,
            b,
            links,
            data,
            published,
            pause,
            answers,
            record,
        } = self;
        let policy = &check.policy;
        let mut titles = BTreeMap::new();
        for (id, plan) in &check.increments {
            let (version, peer) = check.peer.as_ref()?;
            let old = published
                .as_ref()?
                .1
                .members()
                .iter()
                .find(|m| m.thread == *id)?;
            let remote = peer.members().iter().find(|m| m.thread == *id)?;
            let projected = data.threads.iter().find(|h| h.metadata["id"] == *id)?;
            let local = if plan.active == *id {
                plan.name.clone()
            } else {
                plan.name.clone().or_else(|| old.info.name.clone())
            };
            let incoming = &remote.info.name;
            let base = &plan.title_base(store, (version, peer), &old.info)?;
            let chosen = match fields::title(
                &local,
                incoming,
                base,
                old.info.title == remote.info.title,
                projected.archived,
                check.tip.as_ref() == Some(version),
            ) {
                Ok(name) => name,
                Err(fields::TitleError::Unknown) => return Some(Err(pause("titleUnknown"))),
                Err(fields::TitleError::Conflict) => return Some(Err(pause("titleConflict"))),
            };
            titles.insert(
                id.clone(),
                if chosen == incoming {
                    json!([title_key(incoming), null])
                } else {
                    json!([base, version])
                },
            );
            let target = links.get(id).unwrap_or(id);
            let current = if plan.receive {
                thread_info(projected).ok()?.name
            } else {
                plan.name.clone()
            };
            if current == *chosen {
                continue;
            }
            let Some(name) = chosen else {
                return Some(Err(pause("titleUnknown")));
            };
            // A successor is not the active target until publication. Only
            // update a nonempty name we wrote and verified on this handoff.
            let source = plan
                .consumed
                .as_ref()
                .map(|x| &x.0)
                .or_else(|| check.prepared.get(id))
                .unwrap_or(version);
            let receipt = |value| json!([source, target, title_key(value)]);
            if !answers.is_empty()
                || (plan.receive
                    && match plan.row.get(9) {
                        Some(saved) => *saved != receipt(&current),
                        None => current.is_some(),
                    })
            {
                return Some(Err(pause("titleChanged")));
            }
            let verified = receipt(chosen);
            let mut writer = connect(true)?;
            let mut fresh = live(platform, &writer, dir, check.source, policy, b)?;
            let listed = fresh
                .threads
                .iter()
                .find(|h| h.metadata["id"] == *target)
                .map(|h| h.metadata.clone());
            if check.project(platform, dir, &writer, &mut fresh).as_ref() != Some(links)
                || fresh != *data
            {
                return Some(Err(pause("titleChanged")));
            }
            check.current(platform, dir)?;
            plan.unchanged(platform, dir, policy.dataset())?;
            let native = b["nativeProject"].as_str()?;
            let mut before = writer
                .history(
                    native,
                    target,
                    false,
                    listed.as_ref().map(|v| (false, v)),
                    None,
                )
                .ok()?;
            before.archived = Some(false);
            if plan.receive {
                if before.metadata["name"] != json!(current) {
                    return Some(Err(pause("titleChanged")));
                }
            } else if plan.check(&before).is_none() {
                return Some(Err(pause("titleChanged")));
            }
            *record = true;
            let receipt = writer.set_name(target, name);
            writer.close();
            if receipt.is_none() {
                return Some(Err(pause("titleReceiptUnknown")));
            }
            let mut reader = connect(false)?;
            let mut live_after = live(platform, &reader, dir, check.source, policy, b)?;
            before.metadata["name"] = json!(name);
            let key = id.clone();
            let prior = plan.row.clone();
            let apply = !plan.receive;
            if apply {
                check.increments.get_mut(&key)?.stamp = increment::stamp(&before)?;
            }
            data.threads
                .iter_mut()
                .find(|h| h.metadata["id"] == key)?
                .metadata["name"] = json!(name);
            if check
                .project(platform, dir, &reader, &mut live_after)
                .as_ref()
                != Some(links)
                || observed(&live_after)? != observed(data)?
            {
                return Some(Err(pause("titleVerificationFailed")));
            }
            reader.close();
            check.current(platform, dir)?;
            let mut r = pause("titleVerified");
            if apply {
                save_field(
                    platform,
                    dir,
                    policy.dataset(),
                    prior,
                    8,
                    titles.remove(&key)?,
                    None,
                )?;
                r["data"]["titleBaselineAdvanced"] = json!(true);
            } else {
                save_field(platform, dir, policy.dataset(), prior, 9, verified, None)?;
            }
            r["error"] = json!("已核实本机标题，请重新运行同步核对发布。");
            r["data"]["next"] = json!("sync");
            return Some(Err(r));
        }

        Some(Ok(titles))
    }
}
