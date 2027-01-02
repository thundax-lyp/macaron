use super::*;

pub(super) fn configure_inner(
    Access {
        platform,
        connection,
    }: Access<'_>,
    (home, source): (&Path, &Path),
    requested: Option<&Path>,
    answer: Option<&str>,
    key: Comparison,
    selection: Option<LockedSelection<'_>>,
    preview: Option<&mut Preview>,
) -> Result<Outcome> {
    let _task = requested
        .map(|_| writer::configuration(platform, home))
        .transpose()?;
    let home_lock = (platform.files.lock)(home).map_err(|error| match error {
        UNSAFE => "HOME 须为当前用户所有的规范绝对目录，Unix 权限为 0700，Windows 须有私有且可继承的 NTFS ACL。请使用独立的私有 HOME。",
        other => other,
    })?;
    let dir = home.join(".macaron");
    if !source.is_absolute() || (platform.files.overlap)(source, &dir) || home.to_str().is_none() {
        return Err(UNSAFE);
    }
    // A missing leaf cannot be canonicalized. Under HOME reserve all
    // ASCII case variants and fail closed on unknown Unicode equivalences.
    if source.parent() == Some(home) {
        let leaf = source.file_name().and_then(|n| n.to_str()).ok_or(UNSAFE)?;
        if leaf.eq_ignore_ascii_case(".macaron")
            || (!leaf.is_ascii() && (platform.files.absent)(source)?)
        {
            return Err(UNSAFE);
        }
    }
    let mut config_lock = if let Some((_, guard, _, _)) = &selection {
        Some(guard.try_clone().map_err(|_| STATE)?)
    } else if (platform.files.absent)(&dir)? {
        None
    } else {
        Some(lock_config(platform, &dir)?)
    };
    let path = dir.join("setup.json");
    let identity = dir.join("identity");
    let owner = (platform.files.owner_field)(&home_lock.metadata().map_err(|_| ACCESS)?);
    let open = |p: &Path| platform.open(p).map_err(|_| STATE);
    if config_lock.is_some() && !(platform.files.absent)(&dir.join("local.json"))? {
        if requested.is_some() || !(platform.files.absent)(&path)? {
            return Err(STATE);
        }
        return Ok(Outcome::Legacy);
    }
    let saved = if config_lock.is_some() && !(platform.files.absent)(&path)? {
        Some((platform.files.read_setup)(&path)?)
    } else {
        if config_lock.is_some() && !open(&dir)?.is_empty().map_err(|_| STATE)? {
            return Err(STATE);
        }
        None
    };
    let previous = if let Some(c) = &saved {
        let p = Path::new(c["target"].as_str().ok_or(STATE)?);
        let dataset = uuid(&c["dataset"]).ok_or(STATE)?;
        let device = uuid(&c["device"]).ok_or(STATE)?;
        let recorded: [u64; 2] =
            serde_json::from_value(c["directory"].clone()).map_err(|_| STATE)?;
        if expected(c, p, recorded, dataset, device).as_ref() != Some(c) {
            return Err(STATE);
        }
        Some((p, dataset, device))
    } else {
        None
    };
    let Some(target) = requested.or_else(|| previous.map(|v| v.0)) else {
        return Ok(Outcome::Empty);
    };
    let switching = previous.is_some_and(|v| v.0.as_os_str() != target.as_os_str());
    if switching && preview.is_none() {
        return Err(STALE);
    }
    let endpoint = preview.as_ref().and_then(|p| p.remote.as_ref()).cloned();
    if requested.is_some()
        && target.parent() == Some(home)
        && endpoint.is_none()
        && target.file_name().is_some_and(|n| {
            let name = n.to_string_lossy();
            name.strip_prefix(".macaron-git-")
                .or_else(|| name.strip_prefix(".macaron-s3-"))
                .is_some_and(|suffix| {
                    suffix.len() == 64 && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
    {
        return Err(STATE);
    }
    if let Some(e) = &endpoint {
        if !e.separate(source, platform.files.overlap)
            || !e.separate(&dir, platform.files.overlap)
            || !e.separate(target, platform.files.overlap)
            || e.anchor(home) != target
        {
            return Err(STATE);
        }
    }
    let incoming = endpoint.is_some() && (previous.is_none() || switching);
    let git = if incoming {
        if (platform.files.overlap)(target, source) {
            return Err(STATE);
        }
        let conn = connection.ok_or(STATE)?;
        let g = conn
            .factory
            .connect(endpoint.as_ref().ok_or(STATE)?, conn.vault.clone())?;
        if !(platform.files.absent)(target)? {
            let (anchor, _) = (platform.files.checked_target)(home, source, target)?;
            if !crate::remote::identical(&anchor, &open(g.view())?) {
                return Err(STATE);
            }
        }
        Some(g)
    } else {
        None
    };
    let probe_root = git.as_ref().map_or(target, |g| g.view());
    let (mut local, guard) = (platform.files.checked_target)(home, source, probe_root)?;

    target.to_str().ok_or(UNSAFE)?;
    let target_id = (platform.files.handle_id)(&guard)?;
    let verify = |store: &Local, dataset: Uuid, id: Uuid, c: &Value| -> Result<Outcome> {
        (platform.files.ensure_files)(target)?;
        let _identity_lock = (platform.files.lock)(&identity)?;
        (platform.files.ensure_file)(&comparison_path(&dir, c).ok_or(STATE)?)?;
        (platform.files.ensure_files)(&identity)?;
        let device = Device::open(open(&identity)?).map_err(|_| STATE)?;
        let (object, bytes) = metadata(dataset);
        let reference = store.read_ref("repository").map_err(|_| STATE)?;
        if reference.version != 1
            || reference.object != object
            || store.get(&object).map_err(|_| STATE)? != bytes
            || device.source().id() != id
        {
            return Err(STATE);
        }
        key(platform, &dir, owner, false, c).ok_or(STATE)?;
        drop(_identity_lock);
        let dataset_name = dataset.to_string();
        if let Some((choice, _, pairs, review)) = &selection {
            let context = Context {
                home,
                source,
                target,
                dataset: &dataset_name,
                device: id,
            };
            return context.apply(platform, choice, pairs, *review);
        }
        let bindings = crate::binding::Settings::open(platform, &identity, &dataset_name, &[])
            .map_err(|_| STATE)?
            .bindings();
        Ok(Outcome::Saved(
            json!({"configured":true,"storage":if c.get("s3").is_some(){"s3"}else if c.get("git").is_some(){"git"}else{"local"},"repository":dataset,"device":id,"bound":!bindings.is_empty(),"bindings":bindings,"redaction":"mask"}),
        ))
    };
    if let (Some(c), Some((_, dataset, id))) = (&saved, previous) {
        if !switching {
            if requested.is_some()
                && c.get("git").or_else(|| c.get("s3")).cloned()
                    != endpoint.as_ref().map(|e| json!(e))
            {
                return Err(STATE);
            }
            if c.get("git").is_some() || c.get("s3").is_some() {
                crate::remote::configured(c, connection)?;
            }
            if answer.is_some() || c["directory"] != json!(target_id) {
                return Err(STALE);
            }
            return verify(&local, dataset, id, c);
        }
        (platform.files.ensure_file)(&comparison_path(&dir, c).ok_or(STATE)?)?;
        key(platform, &dir, owner, false, c).ok_or(STATE)?;
        let _lock = (platform.files.lock)(&identity)?;
        (platform.files.ensure_files)(&identity)?;
        if Device::open(open(&identity)?)
            .map_err(|_| STATE)?
            .source()
            .id()
            != id
        {
            return Err(STATE);
        }
    }
    use crate::storage::{probe, Repository};
    let existing = match probe(&local).map_err(|_| ACCESS)? {
        Repository::Empty => None,
        Repository::Plain(id) if preview.is_some() => {
            (platform.files.ensure_files)(probe_root)?;
            if previous.is_some_and(|v| v.1 == id) {
                return Err(STALE);
            }
            Some(id)
        }
        _ => return Err("目录非空，无法确认已有仓库，禁止初始化。"),
    };
    if let Some(p) = preview {
        p.existing = existing;
        p.previous = previous.map(|v| v.1);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| STALE)?
        .as_secs();
    let token = |time: u64| -> Result<String> {
        let mut plan = json!([
            "local-mask-v3",
            false,
            saved,
            existing,
            time,
            home,
            stamp(platform, home)?,
            stamp(platform, &dir)?,
            source.to_str().ok_or(UNSAFE)?,
            stamp(platform, source)?,
            target,
            stamp(platform, target)?
        ]);
        if let Some(g) = &git {
            plan = json!(["git-v1", plan, g.base(), endpoint]);
        }
        Ok(format!("{time}-{:x}", Sha256::digest(plan.to_string())))
    };
    let Some(answer) = answer else {
        return Ok(Outcome::Candidate(token(now)?));
    };
    let id = answer.strip_suffix("=save").ok_or(STALE)?;
    let (issued, digest) = id.split_once('-').ok_or(STALE)?;
    let time = issued.parse::<u64>().map_err(|_| STALE)?;
    if !(now.saturating_sub(300)..=now).contains(&time)
        || issued != time.to_string()
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(STALE);
    }
    if id != token(time)? {
        return Ok(Outcome::Candidate(token(now)?));
    }
    let dataset = existing.unwrap_or_else(Uuid::new_v4);
    let (object, bytes) = metadata(dataset);
    let (mut local, guard, target_id, existing) = if let Some(g) = git.as_ref() {
        if existing.is_none() {
            local
                .initialize_empty(&guard, &object, &bytes)
                .map_err(|_| STATE)?;
            g.initialize()?;
        }
        let new = (platform.files.absent)(target)?;
        if new {
            mkdir(platform, target)?;
        }
        let (mut anchor, file) = (platform.files.checked_target)(home, source, target)?;
        let stamp = (platform.files.handle_id)(&file)?;
        if new {
            anchor
                .initialize_empty(&file, &object, &bytes)
                .map_err(|_| STATE)?;
        }
        (anchor, file, stamp, Some(dataset))
    } else {
        (local, guard, target_id, existing)
    };
    if config_lock.is_none() {
        mkdir(platform, &dir)?;
        config_lock = Some(lock_config(platform, &dir)?);
        sync(&home_lock)?;
    }
    let config_lock = config_lock.ok_or(STATE)?;
    let (first, id) = if let Some(c) = &saved {
        (primary(c).ok_or(STATE)?, uuid(&c["device"]).ok_or(STATE)?)
    } else {
        mkdir(platform, &identity)?;
        let device = Device::initialize(open(&identity)?).map_err(|_| STATE)?;
        (dataset, device.source().id())
    };
    let mut c = config(first, target, target_id, dataset, id);
    if let Some(e) = endpoint {
        c[e.name()] = json!(e);
    }
    // Only the original dataset uses the unsuffixed v2 files.
    let comparison = comparison_path(&dir, &c).ok_or(STATE)?;
    let new = (platform.files.absent)(&comparison)?;
    if new
        && switching
        && (dataset == first
            || !(platform.files.absent)(
                &state_path(&dir, &c, "publication.journal").ok_or(STATE)?,
            )?
            || !(platform.files.absent)(&state_path(&dir, &c, "offline.json").ok_or(STATE)?)?)
    {
        return Err(STATE);
    }
    key(platform, &dir, owner, new, &c).ok_or(STATE)?;
    let pending = if switching {
        dir.join(format!("pending-{}", Uuid::new_v4()))
    } else {
        dir.join("pending")
    };
    let mut file = (platform.files.create_file)(&pending).map_err(|_| STATE)?;
    file.write_all(c.to_string().as_bytes())
        .map_err(|_| STATE)?;
    sync(&file)?;
    sync(&config_lock)?;
    if (platform.files.directory_id)(target)? != target_id {
        return Err(STALE);
    }
    (platform.files.private)(target)?;
    (platform.files.writable_local)(&guard, target)?;
    if existing.is_none() {
        local
            .initialize_empty(&guard, &object, &bytes)
            .map_err(|_| STATE)?;
    }
    let result = verify(&local, dataset, id, &c)?;
    drop(file);
    if (platform.files.read_setup)(&pending)? != c
        || (platform.files.directory_id)(target)? != target_id
    {
        return Err(STALE);
    }
    // Readers hold the configuration lock and resolve all files through this pointer.
    if let Some(old) = saved {
        if (platform.files.read_setup)(&path)? != old {
            return Err(STALE);
        }
        (platform.files.replace)(&pending, &path).map_err(|_| STATE)?;
    } else {
        (platform.files.rename_exclusive)(&pending, &path).map_err(|_| STATE)?;
    }
    sync(&config_lock).map_err(|_| "配置已提交，持久化未确认，请用 setup --json 核对。")?;
    Ok(result)
}
