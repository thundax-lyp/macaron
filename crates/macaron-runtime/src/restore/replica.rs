use super::*;
// The binding scopes the decision to one installation and dataset. A
// revocation rotates only that source, even if its UUID later returns.
pub(super) fn generation(dir: &Path, binding: &Value, v: &VersionRef) -> Option<Uuid> {
    let setup = &binding["setup"];
    if setup["dataset"] != v.dataset || setup.get("git").is_some() || setup.get("s3").is_some() {
        return Some(Uuid::nil());
    }
    let policy = sources::Policy::load(dir)?;
    (policy.dataset() == v.dataset).then_some(policy.generation(v.device.parse().ok()?))
}
pub(super) fn current_grant(dir: &Path, grant: &Value) -> Option<()> {
    let proof: Completion = serde_json::from_value(grant["selection"][1].clone()).ok()?;
    (grant["sourceEpoch"] == json!(generation(dir, &grant["binding"], &proof.version)?))
        .then_some(())
}
impl Replica<'_> {
    pub(super) fn open(&self, dir: &Path) -> Option<(Local, Option<crate::remote::Store>)> {
        let c = read_setup(&dir.join("setup.json")).ok()?;
        if c["target"].as_str().map(Path::new) == Some(self.root) {
            if let Some(g) = crate::remote::Store::configured(&c, self.vault.clone()).ok()? {
                if !crate::remote::identical(
                    &Local::open(self.root).ok()?,
                    &Local::open(g.view()).ok()?,
                ) {
                    return None;
                }
                return Some((g.snapshot(self.snapshot)?, Some(g)));
            }
        }
        Some((Local::repository(self.root, dir)?, None))
    }
    pub(super) fn verify(&self, dir: &Path, purpose: Purpose) -> Option<Verified> {
        self.verify_with_scan(dir, purpose, None, None)
    }
    pub(super) fn verify_with_scan(
        &self,
        dir: &Path,
        purpose: Purpose,
        scan: Option<&RepositoryScan>,
        batch: Option<&Batch>,
    ) -> Option<Verified> {
        let root = self.root;
        private(root).ok()?;
        if let Some(checked) = scan {
            checked.check(root).ok()?;
        } else {
            ensure_files(root).ok()?;
        }
        let stamp = fingerprint(root).ok()?;
        Uuid::parse_str(self.snapshot).ok()?;
        let (store, _git) = self.open(dir)?;
        let store = store.check_restore_reads(scan)?;
        let p: Completion = decode(&store.get(&marker(self.snapshot)).ok()?).ok()?;
        let v = &p.version;
        if v.snapshot != self.snapshot || p.generation == 0 {
            return None;
        }
        let dataset = Uuid::parse_str(&v.dataset).ok()?;
        let (k, b) = crate::local::checks::metadata(dataset);
        let r = store.read_ref("repository").ok()?;
        if r.version != 1 || r.object != k || store.get(&k).ok()? != b {
            return None;
        }
        let scope = Scope {
            dataset: &v.dataset,
            device: Uuid::parse_str(&v.device).ok()?,
            sync_id: &p.sync,
            native_project: &p.native,
            threads: &[self.thread],
        };
        let reference = store.read_ref(&scope.name().ok()?).ok()?;
        let directory = directory::read(&store, scope.dataset, scope.device, &reference).ok()?;
        // A prior restore from another project is not a grant to create a
        // second target after a move. Stay paused until it can be reconciled.
        if !matches!(purpose, Purpose::Read | Purpose::GrantedRead) {
            for other in directory.projects.iter().filter(|c| c.sync_id != p.sync) {
                for version in &other.versions {
                    if !absent(&dir.join(format!("restore-{}", self.operation_key(version))))
                        .ok()?
                    {
                        return None;
                    }
                }
            }
        }
        let mut c = directory
            .projects
            .into_iter()
            .find(|c| c.sync_id == p.sync && c.native_project == p.native)?;
        if c.versions.get(p.generation - 1) != Some(v) {
            return None;
        }
        let head = ObjectRef::seal(&bytes(&c).ok()?);
        // A later disappearance cannot be interpreted as permission to resurrect.
        for entry in &c.versions[p.generation - 1..] {
            let (archived, present, skipped) = if let Some(batch) = batch {
                let m = batch.manifest(&store, &scope, entry)?;
                (
                    m.snapshot.project.archived,
                    m.member(self.thread).is_some(),
                    m.snapshot.skipped,
                )
            } else {
                let s = load(&store, &scope, entry).ok()?;
                (
                    s.project.archived,
                    s.members.iter().any(|m| m.thread == self.thread),
                    s.skipped,
                )
            };
            if !visible(
                archived == Some(true) && !matches!(purpose, Purpose::IncludeArchived),
                present,
                skipped,
                purpose,
            ) {
                return None;
            }
        }
        c.versions.truncate(p.generation);
        let prefix = bytes(&c).ok()?;
        if ObjectRef::seal(&prefix) != p.catalog || store.get(&p.catalog.key()).ok()? != prefix {
            return None;
        }
        let (project, member) = if let Some(batch) = batch {
            if !scope.threads.contains(&self.thread) || !versions(&store, &scope).ok()?.contains(v)
            {
                return None;
            }
            let m = batch.manifest(&store, &scope, v)?;
            (m.snapshot.project.clone(), m.member(self.thread)?.clone())
        } else {
            resolve(&store, &scope, v, self.thread).ok()?
        };
        let data =
            crate::redaction::reopen(&store, &member.receipt, &source(self.thread, self.snapshot))
                .ok()?;
        let selection = json!([stamp, p, self.thread]);
        Some(Verified {
            proof: p,
            head,
            selection,
            project,
            member,
            data,
        })
    }

    pub(super) fn operation_key(&self, version: &VersionRef) -> String {
        association_key(version, self.thread)
    }
    pub(super) fn read_key(&self, dir: &Path) -> Option<PathBuf> {
        crate::setup::state_path(
            dir,
            &read_setup(&dir.join("setup.json")).ok()?,
            &format!(
                "reading-{:x}",
                Sha256::digest(json!([self.snapshot, self.thread]).to_string())
            ),
        )
    }

    pub fn read(&self, dir: &Path) -> Option<(published::History, String, Uuid)> {
        self.read_media(dir).map(|(h, s, d, _)| (h, s, d))
    }
    pub fn read_media(&self, dir: &Path) -> Option<(published::History, String, Uuid, Value)> {
        let path = self.read_key(dir)?;
        let auth = read_setup(&path).ok()?;
        current_grant(dir, &auth)?;
        let sync = auth["binding"]["project"]["syncId"].as_str()?;
        let selected = &auth["selection"];
        let proof: Completion = serde_json::from_value(selected[1].clone()).ok()?;
        let setup = &auth["binding"]["setup"];
        let device = Uuid::parse_str(&proof.version.device).ok()?;
        // Local source permission and the exact reading grant are independent.
        // Exclusion controls coordination only. Never fall back after revocation.
        let policy = if setup["dataset"] == proof.version.dataset
            && setup.get("git").is_none()
            && setup.get("s3").is_none()
        {
            let current = sources::Policy::load(dir)?;
            if current.dataset() != proof.version.dataset || !current.allows(device) {
                return None;
            }
            Some(current)
        } else {
            None
        };
        let live = || {
            policy.as_ref().is_none_or(|p| p.current(dir))
                && offline::scope(dir, sync).as_ref() == Some(&auth["binding"])
                && read_setup(&path).ok().as_ref() == Some(&auth)
        };
        if !live() {
            return None;
        }
        let path = dir.join(format!("restore-{}", self.operation_key(&proof.version)));
        if !absent(&path).ok()? {
            let intent = read_setup(&path).ok()?;
            if intent.get("side").is_some() {
                let a = &intent["association"];
                if policy.is_none()
                    || a[0] != selected[1]
                    || a[1] != auth["binding"]
                    || intent["selection"] != *selected
                    || selected[0] != auth["root"]
                    || selected[2] != self.thread
                    || proof.version.snapshot != self.snapshot
                    || intent["replica"] != json!(self.root)
                {
                    return None;
                }
                if a[4] != self.thread {
                    return None;
                }
                let (history, media) = succession::read_side(dir, a, || {
                    live() && read_setup(&path).ok().as_ref() == Some(&intent)
                })?;
                return Some((history, proof.sync, device, media));
            }
        }
        if !live() || auth["root"] != json!(fingerprint(self.root).ok()?) {
            return None;
        }
        let verified = self.verify(dir, Purpose::GrantedRead)?;
        if verified.selection != auth["selection"] {
            return None;
        }
        let (store, git) = self.open(dir)?;
        let (resources, _) = resources(&verified, &store)?;
        let resources = if git.is_some() { json!([]) } else { resources };
        let p = verified.proof;
        let device = Uuid::parse_str(&p.version.device).ok()?;
        let ids = [self.thread];
        let scope = Scope {
            dataset: &p.version.dataset,
            device,
            sync_id: &p.sync,
            native_project: &p.native,
            threads: &ids,
        };
        let view = published::Published::new(&store, scope, &ids, &live);
        let report = (
            history::open(&view, self.thread, self.snapshot)?,
            p.sync,
            device,
            resources,
        );
        (live() && self.verify(dir, Purpose::GrantedRead)?.selection == verified.selection)
            .then_some(report)
    }
}
