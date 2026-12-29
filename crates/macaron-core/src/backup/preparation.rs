use super::*;
pub(super) fn prepare(
    store: &dyn ObjectStore,
    request: &Request,
    project: &Project,
    uploads: &mut dyn Uploads,
    allow_image: impl Fn(&Expected) -> bool,
    (closed, preserve, protection): (&str, bool, Protection),
    batch: Option<(Catalog, &[Member])>,
) -> Result<Prepared> {
    let scope = &request.scope;
    let name = if batch.is_some() && project.threads.is_empty() {
        scope.project_name()?
    } else {
        scope.name()?
    };
    check_device(request, &name)?;
    if request.destination.trim().is_empty() {
        return Err(Error::Invalid);
    }
    let caps = store.capabilities();
    if !caps.conditional || !caps.write || !caps.read {
        return Err(Storage::Unsupported.into());
    }
    let mut seen = HashSet::new();
    if project.metadata["id"] != scope.native_project
        || request.snapshot.is_nil()
        || project.threads.len() != scope.threads.len()
        || project.threads.iter().any(|h| {
            h.metadata["projectId"] != scope.native_project
                || h.metadata["id"]
                    .as_str()
                    .is_none_or(|id| !scope.threads.contains(&id) || !seen.insert(id))
        })
    {
        return Err(Error::Denied);
    }
    let snapshot = request.snapshot.to_string();
    let intent = tag(
        request.comparison_key,
        &bytes(&(
            INTENT,
            &name,
            scope.sync_id,
            scope.native_project,
            request.destination,
        ))?,
    );
    if batch.is_none() && request.expected.is_none() {
        bootstrap(store, &name, &intent, closed)?;
    }
    let mut coverage = scope.threads.to_vec();
    let c = if let Some((c, carry)) = batch {
        if project.threads.is_empty() {
            coverage.clear()
        }
        coverage.extend(carry.iter().map(|m| m.thread.as_str()));
        c
    } else {
        match request.expected {
            None => Catalog {
                format: FORMAT,
                sync_id: scope.sync_id.into(),
                native_project: scope.native_project.into(),
                versions: vec![],
            },
            Some(n) => {
                if store.get(&Key::Named(INTENT.into()))? != intent {
                    return Err(Error::Denied);
                }
                // Legacy writers must never flatten a multi-project head,
                // even when a project's length happens to equal the CAS counter.
                let head = store.read_ref(&name)?;
                decode::<Catalog>(&store.get(&head.object)?).map_err(|_| Error::Invalid)?;
                let c = catalog_at(store, scope, &head)?;
                if c.versions.len() as u64 != n || c.versions.iter().any(|v| v.snapshot == snapshot)
                {
                    return Err(Storage::Conflict.into());
                }
                c
            }
        }
    };
    let mut outcome = Outcome {
        version: None,
        changed: false,
        skipped: vec![],
    };
    let previous = c
        .versions
        .last()
        .map(|v| load(store, scope, v))
        .transpose()?;
    let prior: std::collections::HashMap<_, _> = previous
        .iter()
        .flat_map(|s| &s.members)
        .map(|m| (m.thread.as_str(), m.business))
        .collect();
    coverage.sort_unstable();
    let m = &project.metadata;
    let mut info = ProjectInfo {
        name: field(m, "name")?,
        title: field(m, "title")?,
        roots: match m["roots"].as_array() {
            Some(rows) if rows.iter().all(|r| r.is_object()) => Some(
                rows.iter()
                    .map(|r| r["path"].as_str().map(str::to_owned).ok_or(Error::Invalid))
                    .collect::<Result<_>>()?,
            ),
            _ => field(m, "roots")?,
        },
        archived: field(m, "archived")?,
    };
    let context = tag(
        request.comparison_key,
        &bytes(&("backup:business", &intent, &coverage, info.business()))?,
    );
    let pristine_info = bytes(&info)?;
    let mut project_risks = risk::Summary::default();
    let project_hits: usize = info
        .name
        .iter_mut()
        .chain(&mut info.title)
        .map(|s| mask(s, &mut project_risks))
        .sum();
    let root_hits: usize = info
        .roots
        .iter_mut()
        .flatten()
        .map(|s| mask(s, &mut project_risks))
        .sum();
    if preserve {
        info = decode(&pristine_info).map_err(|_| Error::Invalid)?;
    }
    let mut staged = vec![];
    for history in &project.threads {
        let id = history.metadata["id"].as_str().ok_or(Error::Denied)?;
        let mut thread = match thread_info(history) {
            Ok(t) => t,
            Err(reason) => {
                outcome.skipped.push((id.into(), reason));
                continue;
            }
        };
        let (scratch, report) = match collect(history, uploads, &allow_image, preserve) {
            Ok(collected) => collected,
            Err(reason) => {
                outcome.skipped.push((id.into(), reason));
                continue;
            }
        };
        // Compare the authorized input and verified media before transforming
        // it. Even a match must pass review and representation integrity checks.
        let cwd = history.metadata["cwd"].as_str();
        let media = if report.grants.is_empty() {
            MediaIndex::Absent
        } else {
            MediaIndex::V1(
                report
                    .grants
                    .iter()
                    .cloned()
                    .map(media_a::ArchivedGrant)
                    .collect(),
            )
        };
        let records = media.seal(&report.records)?;
        let pristine_thread = thread.clone();
        let original = match &history.raw_entries {
            Some(raw) => bytes(&(&context, id, &thread, &report.records, cwd, &raw.0))?,
            None => bytes(&(&context, id, &thread, &report.records, cwd))?,
        };
        let business = tag(request.comparison_key, &original);
        let same_business = prior.get(id) == Some(&business);
        let mut hits = project_hits
            + thread
                .name
                .iter_mut()
                .chain(&mut thread.title)
                .map(|s| mask(s, &mut risk::Summary::default()))
                .sum::<usize>();
        for turn in thread.turns.iter_mut().flatten() {
            for time in turn.started_at.iter_mut().chain(&mut turn.completed_at) {
                if let TurnTime::Text(text) = time {
                    hits += mask(text, &mut risk::Summary::default());
                }
            }
        }
        if preserve {
            thread = pristine_thread;
            hits = 0;
        }
        match stage(
            source(id, &snapshot),
            scratch,
            report,
            preserve,
            history.raw_entries.as_ref(),
        ) {
            Ok(mut copy) => {
                let business_masked = copy.masked + hits;
                if !preserve {
                    hits += root_hits;
                }
                if hits > 0 {
                    // The query reader derives the whole version's native
                    // eligibility from this receipt, even for clean messages.
                    let mut receipt: serde_json::Value =
                        decode(&copy.receipt).map_err(|_| Error::Invalid)?;
                    copy.masked += hits;
                    receipt["masked"] = copy.masked.into();
                    copy.receipt = bytes(&receipt)?;
                }
                let mut text = copy.archive.segments.concat();
                text.extend(bytes(&(info.business(), &thread))?);
                let content = ObjectRef::seal(&text);
                // Review the full representation, including masked source paths.
                text.extend(bytes(&info.roots)?);
                let provenance = cwd
                    .filter(|path| {
                        copy.masked == 0
                            && (preserve
                                || mask(&mut path.to_string(), &mut risk::Summary::default()) == 0)
                    })
                    .map(|path| Original {
                        media,
                        cwd: path.into(),
                        records,
                    });
                let member = Member {
                    original: provenance,
                    updated_at: history.metadata["updatedAt"].as_i64(),
                    thread: id.into(),
                    business,
                    info: thread,
                    receipt: ObjectRef::seal(&copy.receipt),
                    content,
                    masked: business_masked,
                };
                staged.push(Staged {
                    copy,
                    text,
                    original,
                    member,
                    same_business,
                });
            }
            Err(reason) => outcome.skipped.push((id.into(), reason)),
        }
    }
    let inputs: Vec<_> = project.threads.iter().map(input).collect();
    let mut risks = risk::scan(&inputs);
    for (category, count) in project_risks.counts {
        *risks.counts.entry(category).or_default() += count;
    }
    let selected = select(
        staged,
        request.destination,
        &mut outcome,
        preserve,
        protection,
    )?;
    Ok(Prepared {
        local_pair: false,
        publication: if preserve {
            Publication::Original
        } else {
            Publication::Mask
        },
        notice: Notice {
            risks,
            mode: Mode::Interactive,
            protection,
        },
        selected,
        outcome,
        info,
        catalog: c,
        previous,
        intent,
        closed: closed.into(),
    })
}

pub(super) fn stage_project(
    store: &mut dyn ObjectStore,
    request: &Request,
    prepared: Prepared,
    bootstrap_first: bool,
    carried: Vec<Member>,
) -> Result<(Outcome, VersionRef, Catalog, ObjectRef)> {
    let scope = &request.scope;
    let Prepared {
        selected,
        outcome,
        info,
        catalog: mut c,
        intent,
        closed,
        ..
    } = prepared;
    let snapshot = request.snapshot.to_string();
    let mut members: Vec<_> = selected.iter().map(|s| s.member.clone()).collect();
    members.extend(carried);
    members.sort_by(|a, b| a.thread.cmp(&b.thread));
    if bootstrap_first && request.expected.is_none() {
        let name = scope.name()?;
        bootstrap(store, &name, &intent, &closed)?;
        put_checked(store, Key::Named(INTENT.into()), &intent)?;
    }
    for item in &selected {
        let copy = &item.copy;
        let archive = &copy.archive;
        for data in copy
            .images
            .iter()
            .chain(&archive.segments)
            .chain(&archive.messages)
        {
            put(store, data)?;
        }
        put(store, &archive.index.bytes().map_err(|_| Error::Invalid)?)?;
        put(store, &copy.receipt)?;
    }
    let manifest = Snapshot {
        publication: Some(prepared.publication),
        created_at_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|d| d.as_millis().try_into().ok()),
        dataset: scope.dataset.into(),
        origin: request.device.source().clone(),
        sync_id: scope.sync_id.into(),
        native_project: scope.native_project.into(),
        snapshot: snapshot.clone(),
        skipped: outcome.skipped.len(),
        project: info,
        members,
    };
    let v = VersionRef {
        dataset: scope.dataset.into(),
        device: scope.device.to_string(),
        snapshot,
        manifest: put(store, &bytes(&manifest)?)?,
    };
    c.versions.push(v.clone());
    let root = put(store, &bytes(&c)?)?;
    Ok((outcome, v, c, root))
}

pub(super) fn thread_info(h: &History) -> std::result::Result<ThreadInfo, Skip> {
    Ok(ThreadInfo {
        name: field(&h.metadata, "name").map_err(|_| Skip::InvalidMetadata)?,
        title: field(&h.metadata, "title").map_err(|_| Skip::InvalidMetadata)?,
        archived: h.archived,
        turns: Some(turns(h).map_err(|_| Skip::InvalidTurns)?),
    })
}
