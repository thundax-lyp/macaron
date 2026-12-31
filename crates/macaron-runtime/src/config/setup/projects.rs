use super::*;
use macaron_core::storage::local::Platform;
pub(super) struct Context<'a> {
    pub(super) home: &'a Path,
    pub(super) source: &'a Path,
    pub(super) target: &'a Path,
    pub(super) dataset: &'a str,
    pub(super) device: Uuid,
}

pub(crate) fn sorted(mut roots: Vec<String>) -> Option<Vec<String>> {
    roots.sort();
    (!roots.is_empty() && !roots.windows(2).any(|w| w[0] == w[1])).then_some(roots)
}
pub(crate) fn live_roots(row: &Value) -> Option<Vec<String>> {
    sorted(
        row["roots"]
            .as_array()?
            .iter()
            .map(|r| Some(r["path"].as_str()?.to_owned()))
            .collect::<Option<_>>()?,
    )
}
pub(crate) fn project_id(
    platform: Platform,
    dataset: &str,
    device: Uuid,
    id: &str,
    host: &Path,
    roots: &[String],
) -> Result<String> {
    let mut ids = roots
        .iter()
        .map(|p| {
            (platform.files.fingerprint)(Path::new(p))
                .map_err(|_| "项目目录不可用，请核对挂载和路径。")
        })
        .collect::<Result<Vec<_>>>()?;
    let scope = if ids.len() == 1 {
        json!([
            "local-project-v1",
            dataset,
            device,
            id,
            (platform.files.fingerprint)(host)?,
            ids.remove(0)
        ])
    } else {
        json!([
            "local-project-v2",
            dataset,
            device,
            id,
            (platform.files.fingerprint)(host)?,
            ids
        ])
    };
    Ok(format!("{:x}", Sha256::digest(scope.to_string())))
}
#[cfg(unix)]
const UNAVAILABLE: &str = "无法确认目标目录缺失，请检查挂载、已有映射和直接父目录的绑定。";
impl Context<'_> {
    pub(super) fn apply(
        &self,
        platform: Platform,
        selection: &Selection<'_>,
        pairs: &[(&str, &str)],
        review: Option<BindingReview<'_>>,
    ) -> Result<Outcome> {
        use crate::binding::{Candidate, Choice, Policy, Root, Settings};
        let p = selection.project;
        let roots = sorted(p.roots.clone()).ok_or(STALE)?;
        let dir = self.home.join(".macaron");
        (platform.files.private)(self.source)?;
        let identity = dir.join("identity");
        let pending = dir.join("bind.pending");
        if roots.iter().any(|root| {
            [&dir, self.source, self.target]
                .iter()
                .any(|other| (platform.files.overlap)(Path::new(root), other))
        }) {
            return Err(UNSAFE);
        }
        let digest = |v: Value| format!("{:x}", Sha256::digest(v.to_string()));
        let scope = || {
            project_id(
                platform,
                self.dataset,
                self.device,
                &p.id,
                self.source,
                &roots,
            )
        };

        let grants: Vec<_> = roots
            .iter()
            .map(|path| Candidate {
                native_id: p.id.clone(),
                name: p.name.clone(),
                target: path.into(),
            })
            .collect();
        let open = || Settings::open(platform, &identity, self.dataset, &grants).map_err(|_| STATE);
        let mut settings = open()?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| STALE)?
            .as_secs();

        let persist = |id: &str| -> Result<()> {
            let mut file = (platform.files.create_file)(&pending).map_err(|_| STATE)?;
            file.write_all(id.as_bytes()).map_err(|_| STATE)?;
            file.sync_all().map_err(|_| STATE)?;
            #[cfg(unix)]
            File::open(&dir)
                .and_then(|d| d.sync_all())
                .map_err(|_| STATE)?;
            Ok(())
        };
        let answer = selection.answer;
        #[cfg(unix)]
        let mut answer = answer;
        #[cfg(unix)]
        let volume_proof = |time: u64, nonce: &str| -> Result<String> {
            let parents = roots
                .iter()
                .map(|r| (platform.files.fingerprint)(Path::new(r).parent().ok_or(STALE)?))
                .collect::<Result<Vec<_>>>()?;
            Ok(digest(json!([
                "local-root-volume-v1",
                time,
                nonce,
                self.dataset,
                self.device,
                p.id,
                roots,
                parents,
                (platform.files.fingerprint)(self.source)?,
                settings.revision()
            ])))
        };
        #[cfg(unix)]
        if let (Some((prompt, previous)), None) = (review, selection.sync) {
            let mut missing = None;
            let mut existing = Vec::new();
            for path in &roots {
                let root = Path::new(path);
                if (platform.files.absent)(root)? {
                    if missing.replace(root).is_some() {
                        return Err(UNAVAILABLE);
                    }
                } else {
                    existing.push((platform.files.fingerprint)(root).map_err(|_| UNAVAILABLE)?);
                }
            }
            if let Some(path) = missing {
                if !pairs.is_empty()
                    && (sorted(pairs.iter().map(|p| p.1.to_owned()).collect()).as_ref()
                        != Some(&roots)
                        || pairs.iter().any(|p| !crate::restore::source_valid(p.0)))
                {
                    return Err(STALE);
                }
                let parent = path.parent().ok_or(UNAVAILABLE)?;
                let leaf = path.file_name().ok_or(UNAVAILABLE)?;
                if parent.join(leaf).as_os_str() != path.as_os_str() {
                    return Err(UNSAFE);
                }
                let files = platform.files;
                let stamp = (files.fingerprint)(parent).map_err(|_| UNAVAILABLE)?;
                let handle = File::open(parent).map_err(|_| UNAVAILABLE)?;
                let check = || -> Result<Value> {
                    let fingerprint = (files.fingerprint)(parent).map_err(|_| UNAVAILABLE)?;
                    if (files.directory_id)(parent)? != (files.handle_id)(&handle)?
                        || !(files.absent)(path)?
                    {
                        return Err(STALE);
                    }
                    (files.writable_local)(&handle, parent)?;
                    Ok(fingerprint)
                };
                if check()? != stamp {
                    return Err(STALE);
                }
                let bindings = settings.bindings();
                let mut trusted = false;
                for row in &bindings {
                    let native = row["nativeProject"].as_str().ok_or(STATE)?;
                    let saved = sorted(
                        row["roots"]
                            .as_array()
                            .ok_or(STATE)?
                            .iter()
                            .map(|v| v.as_str().map(str::to_owned))
                            .collect::<Option<_>>()
                            .ok_or(STATE)?,
                    )
                    .ok_or(STATE)?;
                    if native == p.id {
                        return Err(UNAVAILABLE);
                    }
                    // A missing component has no file ID. Revalidate saved descendants
                    // instead of assuming distinct spellings denote distinct entries.
                    if saved.iter().any(|r| Path::new(r).starts_with(parent)) {
                        if row["syncId"]
                            != project_id(
                                platform,
                                self.dataset,
                                self.device,
                                native,
                                self.source,
                                &saved,
                            )?
                        {
                            return Err(UNAVAILABLE);
                        }
                        trusted |= saved.iter().any(|r| Path::new(r) == parent);
                    }
                }
                if !trusted {
                    return Err(UNAVAILABLE);
                }
                let change = || {
                    Ok::<_, &'static str>((files.change_stamp)(
                        &handle.metadata().map_err(|_| STALE)?,
                    ))
                };
                let observed = change()?;
                let volume = (files.handle_id)(&handle)?[0];
                let token = |time: u64, nonce: &str| -> Result<String> {
                    let hash = digest(json!([
                        "create-root-v2",
                        parent,
                        volume,
                        time,
                        nonce,
                        self.dataset,
                        self.device,
                        p.id,
                        p.name,
                        roots,
                        pairs,
                        path,
                        stamp,
                        observed,
                        existing,
                        settings.revision(),
                        (files.fingerprint)(self.source)?,
                        (files.fingerprint)(self.target)?,
                        (files.fingerprint)(&identity)?
                    ]));
                    Ok(format!("{time}-{nonce}-{hash}"))
                };
                let Some(reply) = answer else {
                    // Only the preceding live bind preview can establish the lost
                    // root's expected volume. A trusted parent alone cannot.
                    let mut fields = previous.ok_or(UNAVAILABLE)?.split('-');
                    let issued = fields
                        .next()
                        .and_then(|v| v.parse().ok())
                        .ok_or(UNAVAILABLE)?;
                    let (nonce, proof) = fields
                        .next()
                        .and_then(|v| v.split_once('.'))
                        .ok_or(UNAVAILABLE)?;
                    if !(now.saturating_sub(300)..=now).contains(&issued)
                        || volume_proof(issued, nonce)? != proof
                    {
                        return Err(UNAVAILABLE);
                    }
                    let id = token(now, &Uuid::new_v4().simple().to_string())?;
                    persist(&id)?;
                    prompt.set(json!({"create":path,"parent":parent,"volume":volume}));
                    return Ok(Outcome::Candidate(id));
                };
                let id = reply.strip_suffix("=create").ok_or(STALE)?;
                let mut parts = id.split('-');
                let time = parts.next().ok_or(STALE)?.parse().map_err(|_| STALE)?;
                if !(now.saturating_sub(300)..=now).contains(&time)
                    || token(time, parts.next().ok_or(STALE)?)? != id
                    || check()? != stamp
                    || change()? != observed
                {
                    return Err(STALE);
                }
                (files.create_child)(&handle, Path::new(leaf))
                    .map_err(|_| "未能创建目标目录，请重新核对。")?;
                if (files.fingerprint)(parent)? != stamp
                    || (files.directory_id)(parent)? != (files.handle_id)(&handle)?
                {
                    return Err(STALE);
                }
                answer = None;
            }
        }
        let sync = scope()?;
        let previous = settings.aliases(&sync);
        let mut aliases = previous.clone();
        for &(from, to) in pairs {
            if !roots.iter().any(|p| p == to) || !crate::restore::source_valid(from) {
                return Err(STALE);
            }
            aliases.insert(from.into(), to.into());
        }
        if !pairs.is_empty()
            && !settings.bindings().iter().any(|b| b["syncId"] == sync)
            && sorted(pairs.iter().map(|p| p.1.to_owned()).collect()).as_ref() != Some(&roots)
        {
            return Err(STALE);
        }
        if let Some((review, _)) = review {
            review.set(json!({"previous":previous,"mappings":aliases,"roots":roots}));
        }
        let bound = |s: &Settings<'_>| -> Result<bool> {
            for path in &roots {
                let key = Root {
                    sync_id: &sync,
                    source: self.device,
                    path,
                };
                if !matches!(s.resolve(key,"",Policy::ExplicitOnly).map_err(|_|STATE)?,Choice::Bound(c) if c.target==Path::new(path))
                {
                    return Ok(false);
                }
            }
            Ok(s.aliases(&sync) == aliases)
        };
        let mut data = json!({"syncId":sync,"nativeProject":p.id,"roots":roots,"redaction":"mask","collectionAuthorized":false});
        if !aliases.is_empty() {
            data["mappings"] = json!(aliases);
        }
        if let Some(id) = selection.sync {
            if id != sync || !bound(&settings)? || selection.answer.is_some() {
                return Err(STALE);
            }
            return Ok(Outcome::Saved(data));
        }
        if bound(&settings)? {
            return if selection.answer.is_none() {
                Ok(Outcome::Saved(data))
            } else {
                Err(STALE)
            };
        }
        if settings
            .bindings()
            .iter()
            .any(|b| b["nativeProject"] == p.id && b["syncId"] != sync)
        {
            return Err(STALE);
        }
        let token = |time: u64, nonce: &str| -> Result<String> {
            let hash = digest(json!([
                "bind-mask-v1",
                nonce,
                time,
                data,
                p.name,
                settings.revision(),
                (platform.files.fingerprint)(self.target)?,
                (platform.files.fingerprint)(&identity)?
            ]));
            Ok(format!("{time}-{nonce}-{hash}"))
        };
        let Some(answer) = answer else {
            let nonce = Uuid::new_v4().simple().to_string();
            #[cfg(unix)]
            let nonce = {
                let on_parent_volume = |r: &String| {
                    let root = Path::new(r);
                    let Some(parent) = root.parent() else {
                        return false;
                    };
                    let id = platform.files.directory_id;
                    matches!((id(root), id(parent)), (Ok(child), Ok(base)) if child[0] == base[0])
                };
                if review.is_some() && roots.iter().all(on_parent_volume) && scope()? == sync {
                    match volume_proof(now, &nonce) {
                        Ok(proof) => format!("{nonce}.{proof}"),
                        Err(_) => nonce,
                    }
                } else {
                    nonce
                }
            };
            let id = token(now, &nonce)?;
            persist(&id)?;
            return Ok(Outcome::Candidate(id));
        };
        let id = answer.strip_suffix("=bind").ok_or(STALE)?;
        let time = id
            .split_once('-')
            .ok_or(STALE)?
            .0
            .parse()
            .map_err(|_| STALE)?;
        if !(now.saturating_sub(300)..=now).contains(&time)
            || token(time, id.split('-').nth(1).ok_or(STALE)?)? != id
            || scope()? != sync
        {
            return Err(STALE);
        }
        settings
            .local_roots(&sync, self.device, aliases.clone())
            .map_err(|_| STATE)?;
        if !bound(&open()?)? || scope()? != sync {
            return Err(STATE);
        }
        Ok(Outcome::Saved(data))
    }
}
