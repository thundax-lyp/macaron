use super::*;
use crate::capture::UNASSIGNED;

type Captures = BTreeMap<String, Project>;

impl Context<'_> {
    fn check(&self, sync: &str, native: &str, roots: &[String]) -> Option<()> {
        let platform = self.platform;
        (self.valid)()?;
        if sync == DEFAULT {
            return (native == UNASSIGNED).then_some(());
        }
        let binding = self.settings.iter().find(|b| b["syncId"] == sync)?;
        let identity = self.dir.join("identity");
        let dataset = self.dataset;
        let id = self.device.source().id();
        if native == UNASSIGNED
            || binding["nativeProject"] != native
            || binding["roots"] != json!(roots)
            || roots.iter().any(|p| {
                [self.dir, self.source, self.root]
                    .iter()
                    .any(|r| (platform.files.overlap)(r, Path::new(p)))
            })
            || crate::setup::project_id(platform, dataset, id, native, self.source, roots).ok()?
                != sync
        {
            return None;
        }
        let grants = root_grants(native, roots);
        verify_binding(
            platform,
            &identity,
            dataset,
            &grants,
            roots,
            (sync, id),
            binding,
        )
    }

    pub(super) fn capture<T: Native>(
        &self,

        client: &T,
        ids: &BTreeSet<&str>,
        all: bool,
    ) -> Option<(Captures, Vec<Value>)> {
        let mut captures = BTreeMap::new();
        let mut gaps = vec![];
        let mut members = HashSet::new();
        for &sync in ids {
            let (native, roots): (&str, Vec<String>) = if sync == DEFAULT {
                (UNASSIGNED, vec![DEFAULT.into()])
            } else {
                let b = self.settings.iter().find(|b| b["syncId"] == sync)?;
                (
                    b["nativeProject"].as_str()?,
                    serde_json::from_value(b["roots"].clone()).ok()?,
                )
            };
            let check = |row: &Value| {
                if crate::setup::live_roots(row).as_ref() != Some(&roots) {
                    return Err(CaptureGap::WrongIdentity);
                }
                self.check(sync, native, &roots)
                    .ok_or(CaptureGap::InvalidScope)
            };
            let observed = if sync == DEFAULT {
                client.unassigned(&check)
            } else {
                client.preview_project(native, &check)
            };
            match observed {
                Ok(mut p) => {
                    if let Some(check) = self.check {
                        check.project(self.platform, self.dir, client, &mut p)?;
                    } else {
                        restore::extend(
                            self.platform,
                            client,
                            self.dir,
                            self.source,
                            sync,
                            &mut p,
                        )?;
                    }
                    if p.threads
                        .iter()
                        .any(|h| !members.insert(h.metadata["id"].clone()))
                    {
                        return None;
                    }
                    captures.insert(sync.into(), p);
                }
                Err(e) if all && !matches!(e, CaptureGap::Attached | CaptureGap::InvalidScope) => {
                    gaps.push(json!({"projectId":sync,"reason":format!("{e:?}")}))
                }
                Err(_) => return None,
            }
        }
        Some((captures, gaps))
    }

    pub(super) fn signature(&self, captures: &Captures, gaps: &[Value]) -> Option<[u8; 32]> {
        let mut digest = tag(self.key, &bytes(&gaps).ok()?);
        for (id, p) in captures {
            digest = tag(self.key, &bytes(&(digest, id, &p.metadata)).ok()?);
            for h in &p.threads {
                digest = tag(
                    self.key,
                    &bytes(&(
                        digest,
                        h.archived,
                        &h.metadata,
                        &h.turns,
                        &h.entries,
                        h.raw_entries.as_ref().map(|f| f.entries()),
                    ))
                    .ok()?,
                );
            }
        }
        Some(digest)
    }
}
