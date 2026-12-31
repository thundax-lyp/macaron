use super::*;
use macaron_core::storage::local::Platform;

// An operator-supplied upper bound, never inferred from a model name. The
// reserve includes system instructions, tools, framing and response headroom.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Budget {
    pub model: String,
    pub provider: String,
    window: u64,
    reserve: u64,
    tokens_per_byte: u64,
    tokens_per_image: u64,
}

pub(super) fn budget<T: Native>(
    platform: Platform,
    client: &T,
    dir: &Path,
    cwd: &Path,
    items: &Value,
) -> Option<(Budget, u64, u64)> {
    let path = dir.join("context-budget.json");
    (platform.files.ensure_file)(&path).ok()?;
    let b: Budget = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let response = client
        .inspect("config/read", json!({"cwd":cwd,"includeLayers":false}))
        .ok()?;
    let config = &response["config"];
    if config["model"] != b.model
        || config["model_provider"] != b.provider
        || config["model_context_window"] != b.window
        || b.model.trim().is_empty()
        || b.provider.trim().is_empty()
        || b.reserve == 0
        || b.tokens_per_byte == 0
    {
        return None;
    }
    let images = items
        .as_array()?
        .iter()
        .filter_map(|i| i["content"].as_array())
        .flatten()
        .filter(|p| p["type"] == "input_image")
        .count() as u64;
    if images > 0 && b.tokens_per_image == 0 {
        return None;
    }
    let bytes = serde_json::to_vec(items).ok()?.len() as u64;
    let needed = bytes
        .checked_mul(b.tokens_per_byte)?
        .checked_add(b.reserve)?
        .checked_add(images.checked_mul(b.tokens_per_image)?)?;
    let limit = match &config["model_auto_compact_token_limit"] {
        Value::Null => b.window,
        threshold => threshold.as_u64()?.min(b.window),
    };
    Some((b, needed, limit))
}

// A native attachment is only a locator. A private matching handoff and a
// current, version-specific reading grant must independently authorize reuse.
pub(crate) fn extend<T: Native>(
    platform: Platform,
    client: &T,
    dir: &Path,
    host: &Path,
    sync: &str,
    project: &mut Project,
) -> Option<bool> {
    let mut created = std::collections::HashMap::new();
    for entry in std::fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        if path.file_name()?.to_str()?.starts_with("restore-")
            && path.extension().is_some_and(|e| e == "created")
        {
            let id = (platform.files.read_setup)(&path).ok()?;
            if created
                .insert(id.as_str()?.to_owned(), path.with_extension(""))
                .is_some()
            {
                return None;
            }
        }
    }
    let mut changed = false;
    for h in &mut project.threads {
        for t in &mut h.turns {
            t.as_object_mut()?.remove("macaronInherited");
        }
        let id = NativeThreadId(h.metadata["id"].as_str()?.into());
        let links = recovery::attachments(client, &id.0)?;
        let Some(path) = created.get(&id.0) else {
            if links.iter().any(|a| a["attachmentType"] == recovery::KIND) {
                return None;
            }
            continue;
        };
        let setup = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        if setup.get("git").is_some() || setup.get("s3").is_some() {
            return None;
        }
        let intent = (platform.files.read_setup)(path).ok()?;
        let a = &intent["association"];
        let proof: Completion = serde_json::from_value(a[0].clone()).ok()?;
        let replica = Replica {
            connection: None,
            root: Path::new(intent["replica"].as_str()?),
            snapshot: &proof.version.snapshot,
            thread: a[4].as_str()?,
        };
        let binding = offline::scope(platform, dir, sync)?;
        let cwd = Path::new(h.metadata["cwd"].as_str()?);
        let ready = json!([intent, id.0]);
        let link = recovery::Link {
            id: &id,
            key: intent["key"].as_str()?,
            payload: digest(ready.clone()),
        };
        if intent["v"] != 2
            || *path != dir.join(format!("restore-{}", replica.operation_key(&proof.version)))
            || (platform.files.read_setup)(&path.with_extension("ready")).ok()? != ready
            || (platform.files.read_setup)(&path.with_extension("handed")).ok()? != link.payload
            || !link.inspect(client).ok()?
            || !recovery::listed(client, &id)?
            || a[1] != binding
            || a[2] != json!((platform.files.fingerprint)(host).ok()?)
            || a[3] != json!((platform.files.fingerprint)(cwd).ok()?)
            || h.metadata["projectId"] != binding["project"]["nativeProject"]
            || !h.metadata["forkedFromId"].is_null()
            || h.turns.is_empty()
        {
            return None;
        }
        let auth = (platform.files.read_setup)(&replica.read_key(platform, dir)?).ok()?;
        crate::restore::replica::current_grant(platform, dir, &auth)?;
        if auth["binding"] != binding
            || auth["root"] != json!((platform.files.fingerprint)(replica.root).ok()?)
        {
            return None;
        }
        let v = replica.verify(platform, dir, Purpose::Restore)?;
        if auth["selection"] != v.selection
            || a[0] != json!(v.proof)
            || v.member.info.archived == Some(true)
        {
            return None;
        }
        let restore = Restore {
            home: dir.parent()?,
            host,
            replica,
            from_default: intent["fromDefault"].as_bool()?,
            map: &[],
        };

        let (mapped, _, current, stamp, mapping) = restore.target(platform, dir, &setup, &v)?;
        if mapped != cwd
            || current != binding
            || intent["pin"]
                != digest(json!([
                    restore.from_default,
                    v.selection,
                    current,
                    stamp,
                    (platform.files.fingerprint)(cwd).ok()?,
                    mapping.pin
                ]))
        {
            return None;
        }
        let (store, remote) = restore.replica.open(platform, dir)?;
        if remote.is_some() {
            return None;
        }
        let (media, unindexed) = resources(platform, &v, &store)?;
        if unindexed || intent["cross"] != digest(json!([a, messages(&v, &media, true)?])) {
            return None;
        }
        // Bind the confirmation to the currently authorized catalog as well as
        // the exact immutable source. Never expose local paths in the archive.
        h.metadata["macaronParentHead"] = json!(v.head);
        prepend(h, &v, &media)?;
        changed = true;
    }
    Some(changed)
}

fn prepend(h: &mut History, v: &Verified, media: &Value) -> Option<()> {
    let source = &v.proof.version;
    let mut turns = vec![];
    let mut entries = vec![];
    let mut fragments = vec![];
    let mut records = v
        .data
        .native_candidate()
        .ok()?
        .iter()
        .enumerate()
        .peekable();
    let mut resources = media.as_array()?.iter();
    let mut seen: HashSet<_> = h.turns.iter().map(|t| t["id"].clone()).collect();
    for t in v.member.info.turns.as_ref()? {
        if !seen.insert(json!(t.id)) {
            return None;
        }
        let origin = t.inherited.clone().unwrap_or_else(|| OriginTurn {
            dataset: source.dataset.clone(),
            device: source.device.clone(),
            snapshot: source.snapshot.clone(),
            thread: v.member.thread.clone(),
            turn: t.id.clone(),
        });
        let mut turn = serde_json::to_value(t).ok()?;
        turn["macaronInherited"] = json!(origin);
        let mut page = vec![];
        while records
            .peek()
            .is_some_and(|(_, r)| r.event["turnId"] == t.id)
        {
            let (ordinal, r) = records.next()?;
            let mut event = r.event.clone();
            if event.get("threadId").is_some() {
                event["threadId"] = h.metadata["id"].clone();
            }
            if event["item"]["type"] == "userMessage" {
                for part in event["item"]["content"].as_array_mut()? {
                    if matches!(part["type"].as_str(), Some("image" | "localImage")) {
                        let asset = resources.next()?;
                        if asset["record"] != ordinal {
                            return None;
                        }
                        if asset["missing"].as_bool()? {
                            if part["type"] != "localImage" {
                                return None;
                            }
                            // Keep the original locator as inert history. Selected
                            // regenerates the verified placeholder without file I/O.
                        } else {
                            *part = json!({"type":"image","url":asset["url"]});
                        }
                    }
                }
            }
            fragments.push(event.to_string());
            page.push(event);
        }
        turn["items"] = Value::Array(page.iter().map(|e| e["item"].clone()).collect());
        turns.push(turn);
        entries.push(page);
    }
    if records.next().is_some() || resources.next().is_some() {
        return None;
    }
    if let Some(raw) = &mut h.raw_entries {
        raw.prepend(fragments);
    }
    turns.append(&mut h.turns);
    entries.append(&mut h.entries);
    h.turns = turns;
    h.entries = entries;
    Some(())
}

pub(crate) fn sync_images(
    platform: Platform,
    replica: &Replica<'_>,
    dir: &Path,
    version: &VersionRef,
) -> Option<()> {
    let v = replica.verify(platform, dir, Purpose::Restore)?;
    if v.proof.version != *version {
        return None;
    }
    let media = complete_media(platform, replica, dir, &v)?;
    (!media.as_array()?.is_empty() && !messages(&v, &media, true)?.as_array()?.is_empty())
        .then_some(())
}

pub(super) fn complete_media(
    platform: Platform,
    replica: &Replica<'_>,
    dir: &Path,
    v: &Verified,
) -> Option<Value> {
    let (store, remote) = replica.open(platform, dir)?;
    let (media, unindexed) = resources(platform, v, &store)?;
    if remote.is_some() || unindexed || media.as_array()?.iter().any(|r| r["missing"] != false) {
        return None;
    }
    // Restore consumes slots in content order. Refuse a reordered or duplicated grant.
    let records = v.data.native_candidate().ok()?;
    if let MediaIndex::V1(index) = v.member.original.as_ref()?.verified_media(records)? {
        let mut grants = index.iter();
        for record in records {
            if record.assets.is_empty() {
                continue;
            }
            let mut slots = 0;
            for (i, part) in record.event["item"]["content"]
                .as_array()?
                .iter()
                .enumerate()
            {
                let field = match part["type"].as_str()? {
                    "image" => "url",
                    "localImage" => "path",
                    _ => continue,
                };
                if grants.next()?.0.expected().position.pointer != format!("/content/{i}/{field}") {
                    return None;
                }
                slots += 1;
            }
            if slots != record.assets.len() {
                return None;
            }
        }
    }
    Some(media)
}

// Only a verified, uncontinued native handoff can represent a remote member.
// The projection is in memory. No native ID or native history is written.
pub(crate) fn project_member<T: Native>(
    platform: Platform,
    item: &Restore,
    client: &T,
    version: &VersionRef,
    project: &mut Project,
    field_target: Option<&str>,
) -> Option<String> {
    project_sync(
        platform,
        item,
        client,
        version,
        project,
        field_target,
        (false, None),
    )
}

pub(crate) fn prepared(
    platform: Platform,
    dir: &Path,
    version: &VersionRef,
    id: &str,
) -> Option<bool> {
    let key = association_key(version, id);
    // A reservation alone cannot prove injection. Only a handed receipt
    // can enter projection, where the attachment and exact target are read back.
    Some(!(platform.files.absent)(&dir.join(format!("restore-{key}.handed"))).ok()?)
}

pub(crate) fn project_sync<T: Native>(
    platform: Platform,
    item: &Restore,
    client: &T,
    version: &VersionRef,
    project: &mut Project,
    field_target: Option<&str>,
    (continued, confirmed_name): (bool, Option<(&str, &str)>),
) -> Option<String> {
    let dir = item.home.join(".macaron");

    let p = item.plan(platform, &dir, false)?;
    let thread = item.replica.thread;
    if p.proof.version != *version
        || project.metadata["id"] != p.project
        || p.items == json!([])
        || p.preview["missing"] != 0
    {
        return None;
    }
    let path = dir.join(format!("restore-{}", p.key));

    let saved = (platform.files.read_setup)(&path).ok()?;
    let a = json!([
        p.proof,
        p.binding,
        (platform.files.fingerprint)(item.host).ok()?,
        (platform.files.fingerprint)(&p.cwd).ok()?,
        thread
    ]);
    if saved["registered"] != true
        || saved["fromDefault"] != true
        || saved["replica"] != json!(item.replica.root)
        || saved["association"] != a
        || saved["pin"] != p.identity
        || saved["turnHashes"] != p.hashes
        || saved["cross"] != digest(json!([a, p.items]))
    {
        return None;
    }
    let link = succession::receipt(platform, &path, &saved, true, &p.key, item.replica.snapshot)?;
    let id = NativeThreadId(link[0].as_str()?.into());
    let association = recovery::Link {
        id: &id,
        key: link[1].as_str()?,
        payload: link[2].as_str()?.into(),
    };
    let archived = association.sync_archive(client)?;
    let read = client.read(&id).ok()?;
    if !recovery::same_target(&read["thread"], &id, &p.project, &p.cwd, false) {
        return None;
    }
    let target = link[0].as_str()?;
    let mut history = if field_target.is_some()
        || continued
            && project
                .threads
                .iter()
                .any(|h| h.metadata["id"] == target && !h.turns.is_empty())
    {
        // The project scan already verified both pagination directions. A
        // continued target must be positively listed, even when archived.
        let pos = project.threads.iter().position(|h| {
            h.metadata["id"] == target && h.archived == Some(archived) && !h.turns.is_empty()
        })?;
        project.threads.remove(pos)
    } else {
        client.history(&p.project, target, false, None, None).ok()?
    };
    // A prepared zero-turn target starts unnamed. Never hide a local rename.
    if field_target.is_some_and(|t| t != target)
        || (field_target.is_none()
            && ((!continued && !history.turns.is_empty())
                || (history.turns.is_empty() && read["thread"]["turns"] != json!([]))))
        || target == thread
        || match confirmed_name {
            Some((expected, name)) => expected != target || history.metadata["name"] != name,
            None => !continued && !history.metadata["name"].is_null(),
        }
        || !history.metadata["title"].is_null()
    {
        return None;
    }
    let v = item.replica.verify(platform, &dir, Purpose::Restore)?;
    if v.selection != p.selection {
        return None;
    }

    if continued {
        for t in &mut history.turns {
            t.as_object_mut()?.remove("macaronInherited");
            if t["status"] != "completed" {
                return None;
            }
        }
        for e in history.entries.iter_mut().flatten() {
            if let Some(id) = e.get_mut("threadId") {
                if *id != target {
                    return None;
                }
                *id = json!(thread);
            }
        }
        if let Some(raw) = &mut history.raw_entries {
            *raw = crate::capture::Fragments::from_wire(
                history
                    .entries
                    .iter()
                    .flatten()
                    .map(Value::to_string)
                    .collect(),
            );
        }
    }
    history.metadata["id"] = json!(thread);
    if !continued && confirmed_name.is_none() {
        history.metadata["name"] = json!(v.member.info.name);
    }
    history.metadata["title"] = json!(v.member.info.title);
    if project
        .threads
        .iter()
        .any(|h| h.metadata["id"] == target && h.archived != Some(archived))
    {
        return None;
    }
    project.threads.retain(|h| h.metadata["id"] != target);
    history.archived = Some(archived);
    let media = complete_media(platform, &item.replica, &dir, &v)?;
    if messages(&v, &media, true)? != p.items {
        return None;
    }
    prepend(&mut history, &v, &media)?;
    project.threads.push(history);
    Some(target.to_owned())
}
