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
impl Context<'_> {
    pub(super) fn apply(
        &self,
        platform: Platform,
        selection: &Selection<'_>,
        pairs: &[(&str, &str)],
        review: Option<&std::cell::Cell<Value>>,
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
        let sync = scope()?;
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
        if let Some(review) = review {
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
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| STALE)?
            .as_secs();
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
        let Some(answer) = selection.answer else {
            let id = token(now, &Uuid::new_v4().simple().to_string())?;
            let mut file = (platform.files.create_file)(&pending).map_err(|_| STATE)?;
            file.write_all(id.as_bytes()).map_err(|_| STATE)?;
            file.sync_all().map_err(|_| STATE)?;
            #[cfg(unix)]
            File::open(&dir)
                .and_then(|d| d.sync_all())
                .map_err(|_| STATE)?;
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
