use super::*;

pub(super) struct Transfer<'a> {
    pub check: Check<'a>,
    pub data: Project,
    pub published: Option<(VersionRef, Snapshot)>,
    pub observation: Option<Observation>,
}

impl<'a> Sync<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan_transfer<T: Native>(
        &self,
        locked: &Locked<'_>,
        prior: Option<&directory::Directory>,
        binding: Value,
        relation: &relationship::Relation,
        group: Option<candidates::Group>,
        client: &T,
        answers: &[(&str, &str)],
        record: &mut bool,
    ) -> Option<std::result::Result<Transfer<'a>, Value>> {
        let platform = locked.platform;
        let dir = self.request.home.join(".macaron");
        let store = &locked.store;
        let policy = &locked.policy;
        let selected = &locked.selected;
        let root = policy.root()?;
        let b = &binding["project"];
        let sync = b["syncId"].as_str()?;
        let old = prior.and_then(|d| d.project(sync));

        let data = live(platform, client, &dir, self.request.source, policy, b)?;
        if group.is_some()
            && (old.is_some() || !data.threads.is_empty() || self.request.recover_thread.is_some())
        {
            return Some(Err(pause("ambiguousSources")));
        }
        let current = if selected.is_empty() {
            BTreeMap::new()
        } else {
            observed_live(&data)?
        };
        let mut published = None;
        let mut missing = BTreeSet::new();
        if let Some(c) = old {
            let absent = if selected.is_empty() {
                relationship::missing(store, policy, c, &data)
            } else {
                let index = c.versions.len().checked_sub(1)?;
                candidates::selected(store, policy, policy.device(), c.clone(), index, false)
                    .and_then(|(head, original)| {
                        let absent = head.1.missing(|id| current.contains_key(id))?;
                        published = Some(original.unwrap_or(head));
                        Some(absent)
                    })
            };
            let Some(absent) = absent else {
                return Some(Err(pause("incompleteOrArchived")));
            };
            missing = absent;
        }
        let mut images = ReusedImages::new();
        let deps = restore::dependencies::Index::load(platform, &dir)?;
        let mut returned = BTreeMap::new();
        let mut prepared = BTreeMap::new();
        let mut named = BTreeMap::new();
        let mut field_targets = BTreeMap::new();
        let mut unverified = BTreeSet::new();
        let mut ordered = vec![];
        let mut observation = None;
        let mut tip = None;
        let mut sides = vec![];
        let representative = match &group {
            Some(g) => Some(g.version.device.parse::<Uuid>().ok()?),
            None => selected.first().copied(),
        };
        let peer = if let Some(id) = representative {
            let d = branch(store, policy, id)?;
            let mapped = relation.project(id)?;
            let Some(c) = d.project(mapped) else {
                return Some(Err(pause("mappingRequired")));
            };
            tip = c.versions.last().cloned();
            let (v, mut s) = archived(store, policy, id, c)?;
            if let Some(g) = &group {
                if let Some(prev) = g.original() {
                    c.versions.contains(prev).then_some(())?;
                    prepared.insert(g.thread.clone()?, prev.clone());
                }
                if g.version != v {
                    return None;
                }
                g.current(platform, &dir)?;
            }
            if !d.moves_settled() || !s.syncable_project() {
                return Some(Err(pause("incompleteOrArchived")));
            }
            let Some(mut entries) = index(store, &s) else {
                // Segment verification can fail on a missing blob before sync_images.
                for m in s.members() {
                    if let Some(MediaIndex::V1(grants)) = m.original.as_ref().map(|o| &o.media) {
                        if !grants.is_empty()
                            && verification::reopen_member(store, &s.snapshot, m).is_none()
                        {
                            let mut r = pause("mediaReview");
                            r["error"] =
                                json!("来源会话记录或图片对象缺失或校验失败，已暂停同步。");
                            r["data"]["paused"] = json!([m.thread]);
                            *record = answers.is_empty();
                            // Only expose ordinal positions from the selected sealed manifest.
                            let failed = grants
                                .iter()
                                .enumerate()
                                .filter_map(|(slot, g)| {
                                    let blob = &g.0.expected().blob;
                                    crate::objects::read(store, blob).is_err().then_some(slot)
                                })
                                .collect::<Vec<_>>();
                            if !failed.is_empty() {
                                r["error"]=json!(format!("来源会话 {} 的图片缺失或损坏，按出现顺序从 0 计数，位置 {:?}。",m.thread,failed));
                                r["data"]["mediaIssues"] =
                                    json!([{"thread":m.thread,"slots":failed}]);
                            }
                            return Some(Err(r));
                        }
                    }
                }
                return Some(Err(pause("sourceUnavailable")));
            };
            let mut observed = BTreeMap::new();
            if !group.as_ref().is_some_and(|g| g.planning) {
                let counts = classification::observe_members(
                    platform,
                    &dir,
                    (self.request.source, root),
                    store,
                    client,
                    (&data, &current),
                    &deps,
                    old.zip(published.as_ref()),
                    (&v, &s),
                    &entries,
                    Some(&mut observed),
                );
                observation = Observation::capture(tip.as_ref()?, &s, counts);
            }
            let focus = group.as_ref().and_then(|g| g.thread.as_ref());
            if let Some(id) = focus {
                entries.retain(|(m, _)| &m.thread == id);
            }
            if group.is_none() {
                let Some(verified) =
                    deps.sides(platform, &dir, self.request.source, &binding, (&v, &s))
                else {
                    return Some(Err(pause("dependencyReview")));
                };
                if verified.iter().any(|side| {
                    !current.contains_key(&side.main)
                        || !c.versions.contains(&side.version)
                        || published
                            .as_ref()
                            .and_then(|(_, s)| s.member(&side.main))
                            .is_none()
                }) {
                    return Some(Err(pause("dependencyReview")));
                }
                sides = verified;
            }
            for &(peer, content) in &entries {
                let thread = &peer.thread;
                if sides.iter().any(|side| side.member.thread == *thread) {
                    continue;
                }
                if content == Content::QueryOnly {
                    if answers.is_empty() {
                        let _ = observation.and_then(|row| row.save(platform, &dir));
                    }
                    return Some(Err(pause("queryOnly")));
                }
                if content == Content::Media
                    && restore::chain::sync_images(
                        platform,
                        &restore::Replica {
                            connection: self.connection.clone(),
                            root,
                            snapshot: &v.snapshot,
                            thread,
                        },
                        &dir,
                        &v,
                    )
                    .is_none()
                {
                    return Some(Err(pause("mediaReview")));
                }
                let native = current.get(thread).map(|(h, _)| *h);
                // One locked observation for append, echo and prior-handoff planning.
                // The write path independently reopens the baseline before applying.
                let facts = observed.remove(thread.as_str());
                let checked = facts.is_some();
                let mut facts = facts.unwrap_or_default();
                if !checked && published.is_some() {
                    facts.row =
                        increment::read_row(platform, &dir, policy.dataset(), sync, thread)?;
                }
                let local = published
                    .as_ref()
                    .and_then(|(lv, s)| Some((lv, s, s.member(thread)?)));

                if let Some(local @ (_, _, m)) = local {
                    // A missing handed marker makes the dependency index uncertain.
                    // Only the native route can validate a ready receipt for that exact operation.
                    if Increment::eligible(content, &m.info, &peer.info, native) {
                        if let Some(i) = facts.plan.take().or_else(|| {
                            increment::plan(
                                platform,
                                client,
                                &dir,
                                store,
                                local,
                                (&v, &s),
                                (facts.row.as_ref(), &data),
                            )
                        }) {
                            ordered.push((thread.clone(), Some(i)));
                            continue;
                        } else if m.info.turns.as_ref()?.len() != peer.info.turns.as_ref()?.len() {
                            // A first publication can already have a longer echo.
                            unverified.insert(thread.clone());
                            continue;
                        }
                    }
                }
                let row = facts.plan.map(|i| i.row).or(facts.row);
                if let Some(h) = native {
                    let n = peer.info.turns.as_ref()?.len();
                    let appended = h.turns.len() > n;
                    let proof = facts.echo.or_else(|| {
                        let (lv, prior, m) = local?;
                        let confirmed =
                            row.as_ref().and_then(|row| row.echo_title(lv, m, peer, &v));
                        returned_digest(platform, store, old?, (&s, peer), (prior, m), confirmed)
                            .map(|(p, _)| p)
                    });
                    if let Some(proof) = proof.filter(|p| {
                        (!appended || h.archived != peer.info.archived)
                            && p.matches_native(archive_prefix(h, n))
                    }) {
                        if appended {
                            field_targets.insert(thread.clone(), thread.clone());
                        }
                        images.extend(proof.into_images());
                        returned.insert(thread.clone(), current.get(thread)?.1);
                    } else if content == Content::Media {
                        return Some(Err(pause("mediaReview")));
                    }
                    continue;
                }
                if deps.check(policy.dataset(), thread)? {
                    // A newer project publication can still carry the exact member
                    // we prepared. Keep the native handoff bound to its original version.
                    if let (Some(local @ (_, _, member)), Some(row)) = (local, row.as_ref()) {
                        if let Some((prev, target)) = row.handoff() {
                            if !checked && row.needs_history(local.0, member)? {
                                verify_span(platform, store, old?, row, local)?;
                            }
                            if current.get(target).is_some_and(|(h, _)| {
                                !h.turns.is_empty() && peer.info.archived != h.archived
                            }) {
                                field_targets.insert(thread.clone(), target.to_owned());
                            }
                            let confirmed = row.confirmed_title(member, peer, &v);
                            if confirmed.is_some() {
                                named.insert(thread.clone(), row.clone());
                            }
                            if prev != &v && c.versions.contains(prev) {
                                let source = (Scope::project(c, policy.dataset(), id), prev);
                                let (latest, _) =
                                    verified_history(platform, store, &s, peer, None)?;
                                let (same, project) = compare_handoff(
                                    platform, store, source, peer, confirmed, &latest,
                                )?;
                                if same && project.roots == s.project.roots {
                                    prepared.insert(thread.clone(), prev.clone());
                                }
                            }
                        }
                    }
                    missing.remove(thread);
                } else if row.is_none() || !missing.contains(thread) {
                    ordered.push((thread.clone(), None));
                }
            }
            if let Some(thread) = focus {
                s.select(thread)?;
            }
            Some((v, s))
        } else {
            None
        };
        use macaron_core::sync::coordination::RecoveryError::*;
        let recoverable = |id: &str| {
            let s = &peer.as_ref()?.1;
            let prior = &published.as_ref()?.1;
            let local = (prior, prior.member(id)?);
            returned_digest(platform, store, old?, (s, s.member(id)?), local, None)
        };
        let batch = match Recovery::resolve(
            self.request.recover_thread,
            ordered,
            missing,
            &unverified,
            prepared,
            |id| recoverable(id).is_some(),
            |increments| {
                let local = published.as_ref()?;
                let remote = &peer.as_ref()?.1;
                recovery::new_members(locked, &dir, old?, &current, local, remote, increments)
            },
        ) {
            Ok(batch) => batch,
            Err(NoCommonVersion) => return Some(Err(pause("noCommonVersion"))),
            Err(DependencyReview) => return Some(Err(pause("dependencyReview"))),
            Err(RecheckMissing(missing)) => {
                let mut r = pause("recheckMissing");
                r["data"]["paused"] = json!(missing);
                r["data"]["snapshotId"] = json!(peer.as_ref().map(|(v, _)| &v.snapshot));
                return Some(Err(r));
            }
        };
        let pin = Value::String(relationship::digest(&(
            "sync-v1",
            group.as_ref().map(|g| &g.pin),
            &sides,
            &batch,
            &self.request.channel,
            batch.missing().and_then(|_| old?.versions.last()),
            &policy.version,
            b,
            peer.as_ref().map(|p| &p.0),
            &tip,
            (platform.files.fingerprint)(self.request.source).ok()?,
        ))?);
        let check = Check {
            sides,
            moved_from: None,
            group,
            batch,
            policy: policy.clone(),
            binding,
            source: self.request.source,
            tip,
            images,
            field_targets,
            named,
            returned,
            peer,
            pin,
        };
        let action = check.batch.action();
        let receiving = matches!(action, BatchAction::Receive(_));
        if (receiving || data.threads.is_empty())
            && settled(locked, self.log, &dir, prior).is_none()
        {
            return Some(Err(pause("verifyCurrentBatch")));
        }

        // A pending choice must not record its preview representative.
        if answers.is_empty() && check.group.as_ref().is_none_or(|g| g.thread.is_none()) {
            let _ = observation
                .as_ref()
                .and_then(|row| row.save(platform, &dir));
        }
        if action == BatchAction::Pause {
            *record = answers.is_empty();
            let mut r = pause("localMissingWithoutBaseline");
            r["data"]["snapshotId"] = json!(check.peer.as_ref().map(|(v, _)| &v.snapshot));
            r["data"]["paused"] = json!(check.batch.absent());
            return Some(Err(r));
        }
        if !receiving
            && check
                .projection()
                .any(|(m, i, ..)| i.is_none() && current.contains_key(&m.thread))
        {
            return Some(Err(pause("noCommonVersion")));
        }
        Some(Ok(Transfer {
            check,
            data,
            published,
            observation,
        }))
    }
}
