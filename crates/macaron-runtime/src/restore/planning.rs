use super::*;
use macaron_core::storage::local::Platform;

struct Inputs {
    scan: Option<RepositoryScan>,
    v: Verified,
    cwd: PathBuf,
    project: String,
    binding: Value,
    mapping: Mapping,
    host: Value,
}

impl Inputs {
    fn pin(&self, platform: Platform, from_default: bool) -> Option<(String, Value)> {
        let Self {
            v,
            cwd,
            binding,
            host,
            mapping,
            ..
        } = self;
        // A later eligible publication invalidates a confirmation, not the
        // immutable version and target identity in an existing receipt.
        let identity = digest(json!([
            from_default,
            v.selection,
            binding,
            host,
            (platform.files.fingerprint)(cwd).ok()?,
            mapping.pin
        ]));
        let pin = json!([identity, v.head]);
        Some((identity, pin))
    }
}

impl Restore<'_> {
    pub(super) fn target(
        &self,
        platform: Platform,
        dir: &Path,
        c: &Value,
        v: &Verified,
    ) -> Option<(PathBuf, String, Value, Value, Mapping)> {
        self.target_with_scan(platform, dir, c, v, None)
    }
    fn target_with_scan(
        &self,
        platform: Platform,
        dir: &Path,
        c: &Value,
        v: &Verified,
        scan: Option<&RepositoryScan>,
    ) -> Option<(PathBuf, String, Value, Value, Mapping)> {
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        let mapping = mapping(
            platform,
            dir,
            c,
            &v.proof.version,
            &v.proof.sync,
            v.project.roots.as_ref()?,
            self.map,
        )?;
        let cwd = if v.proof.sync == directory::DEFAULT {
            PathBuf::from(mapping.pairs.get(directory::DEFAULT)?)
        } else {
            let cwd = &v.member.original.as_ref()?.cwd;
            let (source_root, target) = deepest(&mapping.pairs, cwd)?;
            mapped(
                platform,
                Path::new(source_root),
                Path::new(cwd),
                Path::new(target),
            )?
        };
        let dataset = c["dataset"].as_str()?;
        let row = &mapping.row;
        let project = row["nativeProject"].as_str()?.to_owned();
        let sync = row["syncId"].as_str()?;
        let binding = offline::restore_scope(platform, dir, sync, scan)?;
        let roots: Vec<String> = serde_json::from_value(row["roots"].clone()).ok()?;
        let grants: Vec<_> = roots
            .iter()
            .map(|path| Candidate {
                native_id: project.clone(),
                name: String::new(),
                target: path.into(),
            })
            .collect();
        let current = Settings::open(platform, &dir.join("identity"), dataset, &grants).ok()?;
        let device = Uuid::parse_str(c["device"].as_str()?).ok()?;
        for path in &roots {
            let root = Path::new(path);
            let assigned = Root {
                sync_id: sync,
                source: device,
                path,
            };
            if [dir, self.host, replica, local]
                .iter()
                .any(|p| (platform.files.overlap)(root, p))
                || !matches!(current.resolve(assigned,"",Policy::ExplicitOnly).ok()?,Choice::Bound(c) if c.target==root)
            {
                return None;
            }
        }
        let host = (platform.files.fingerprint)(self.host).ok()?;
        if crate::setup::project_id(platform, dataset, device, &project, self.host, &roots).ok()?
            != sync
            || binding["project"] != *row
        {
            return None;
        }
        Some((cwd, project, binding, host, mapping))
    }
    fn inputs(
        &self,
        platform: Platform,
        dir: &Path,
        include: bool,
        batch: Option<&Batch>,
    ) -> Option<Inputs> {
        (platform.files.private)(self.host).ok()?;
        let c = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        if [dir, self.host]
            .iter()
            .any(|p| (platform.files.overlap)(p, replica) || (platform.files.overlap)(p, local))
            || replica != local && (platform.files.overlap)(local, replica)
        {
            return None;
        }
        let purpose = restore_purpose(include);
        // A batch is bound to one configured Local store. Never carry it
        // into a different store or remote view after a setup change.
        let scan = if replica == local && c.get("git").is_none() && c.get("s3").is_none() {
            Some(match batch {
                Some(b) => b.scan(platform, replica)?,
                None => (platform.files.scan)(replica).ok()?,
            })
        } else if batch.is_some() {
            return None;
        } else {
            None
        };
        let v = self
            .replica
            .verify_with_scan(platform, dir, purpose, scan.as_ref(), batch)?;
        if !include && v.member.info.archived == Some(true) {
            return None;
        }
        let (cwd, project, binding, host, mapping) =
            self.target_with_scan(platform, dir, &c, &v, scan.as_ref())?;
        let dataset = c["dataset"].as_str()?;
        let sync = binding["project"]["syncId"].as_str()?;
        if replica == local {
            let own = v.proof.version.device == c["device"];
            if v.proof.version.dataset != dataset
                || (own && v.proof.sync != sync && v.proof.sync != directory::DEFAULT)
            {
                return None;
            }
        }
        Some(Inputs {
            scan,
            v,
            cwd,
            project,
            binding,
            mapping,
            host,
        })
    }

    pub(super) fn current(
        &self,
        platform: Platform,
        dir: &Path,
        include: bool,
        plan: &Plan,
        batch: Option<&Batch>,
    ) -> Option<()> {
        // Only reuse derived text for the configured Local repository. Media and
        // remote objects have separate dependencies outside the pinned receipt.
        if !plan.local_text {
            let live = self.plan_in(platform, dir, include, batch)?;
            return (live.pin == plan.pin && live.mapping == plan.mapping).then_some(());
        }
        let live = self.inputs(platform, dir, include, batch)?;
        if !live.v.data.degraded().is_empty() || live.mapping != plan.mapping {
            return None;
        }
        // Reopen the receipt after checking the target. Never carry a grant
        // across RPCs, even if the host and working directory are locked.
        let end = self.replica.verify_with_scan(
            platform,
            dir,
            restore_purpose(include),
            live.scan.as_ref(),
            batch,
        )?;
        (end.data.degraded().is_empty()
            && end.selection == live.v.selection
            && end.head == live.v.head
            && live.pin(platform, self.from_default)?.1 == plan.pin)
            .then_some(())
    }

    pub(super) fn plan(&self, platform: Platform, dir: &Path, include: bool) -> Option<Plan> {
        self.plan_in(platform, dir, include, None)
    }
    pub(super) fn plan_in(
        &self,
        platform: Platform,
        dir: &Path,
        include: bool,
        batch: Option<&Batch>,
    ) -> Option<Plan> {
        let inputs = self.inputs(platform, dir, include, batch)?;
        let v = &inputs.v;
        let purpose = restore_purpose(include);
        let (store, git) = self.replica.open(platform, dir)?;
        let store = store.check_restore_reads(inputs.scan.as_ref())?;
        let (media, unindexed) = resources(platform, v, &store)?;
        let resources = media.as_array()?;
        let missing = resources.iter().filter(|r| r["missing"] == true).count();
        // Unsupported mixtures (including compaction markers) can still be
        // inspected under a separate version grant. Never inject a subset.
        let items = if unindexed || (git.is_some() && !resources.is_empty()) {
            json!([])
        } else {
            messages(v, &media, git.is_none())
                .or_else(|| (!resources.is_empty()).then(|| json!([])))?
        };
        // Native writes require a version that also opens in the archive reader.
        let ids = [self.replica.thread];
        let scope = Scope {
            dataset: &v.proof.version.dataset,
            device: Uuid::parse_str(&v.proof.version.device).ok()?,
            sync_id: &v.proof.sync,
            native_project: &v.proof.native,
            threads: &ids,
        };
        let authorized = || {
            self.replica
                .verify_with_scan(platform, dir, purpose, inputs.scan.as_ref(), batch)
                .is_some_and(|live| live.selection == v.selection && live.head == v.head)
        };
        let view = published::Published::new(&store, scope, &ids, &authorized);
        let opened = history::open(
            &view.with_origins(platform, dir),
            self.replica.thread,
            self.replica.snapshot,
        )?;
        let payload = items.to_string();
        let risks = risk::scan(&[risk::Input::Authorized {
            display: false,
            source: risk::Source::Text(&ObjectRef::seal(payload.as_bytes()), payload.as_bytes()),
        }]);
        let (identity, pin) = inputs.pin(platform, self.from_default)?;
        let Inputs {
            v,
            cwd,
            project,
            binding,
            mapping,
            ..
        } = inputs;
        let local_text = self.from_default
            && git.is_none()
            && resources.is_empty()
            && !unindexed
            && binding["setup"].get("git").is_none()
            && binding["setup"].get("s3").is_none();
        let key = self.replica.operation_key(&v.proof.version);
        let preview = json!({"snapshotId":self.replica.snapshot,"threadId":self.replica.thread,"sourceDevice":v.proof.version.device,"dataset":v.proof.version.dataset,"projectId":v.proof.sync,"targetProject":project,"cwd":cwd,"resources":resources.len(),"missing":missing,"archiveOnly":items==json!([]),"messages":items.as_array()?.len(),"risks":format!("{:?}",risks.counts),"prepared":false,"discovery":"unknown","history":"Macaron","newThread":items!=json!([])});
        let mut preview = preview;
        chain::describe_source(&mut preview, &v.proof.version, opened.origin);

        preview["runtimeWorkspaceRoots"] = binding["project"]["roots"].clone();
        preview["mappings"] = json!(mapping.pairs);
        preview["previousMappings"] = mapping.previous["pairs"].clone();
        Some(Plan {
            local_text,
            hashes: succession::history(&v).unwrap_or(Value::Null),
            mapping,
            binding,
            cwd,
            project,
            items,
            identity,
            pin,
            key,
            selection: v.selection,
            proof: v.proof,
            sensitive: !risks.counts.is_empty() || !risks.unchecked.is_empty(),
            preview,
        })
    }
}

impl Restore<'_> {
    pub(super) fn move_plan(
        &self,
        platform: Platform,
        dir: &Path,
        check: &dyn ReceiveGuard,
    ) -> Option<Plan> {
        let old = check.moved_from()?;
        check.before_receive(platform, dir, self.replica.thread)?;
        let mut p = self.plan(platform, dir, false)?;
        let (b, pin) = check.destination();
        if p.binding != *old
            || old["setup"] != b["setup"]
            || old["project"]["nativeProject"] == b["project"]["nativeProject"]
            || !b["project"]["roots"].as_array()?.iter().any(|root| {
                root.as_str()
                    .is_some_and(|s| Path::new(s).is_absolute() && p.cwd.starts_with(s))
            })
        {
            return None;
        }
        p.project = b["project"]["nativeProject"].as_str()?.into();
        p.binding = b.clone();
        p.identity = digest(json!(["move-v1", p.identity, b, pin]));
        p.pin[0] = json!(p.identity);
        p.preview["targetProject"] = json!(p.project);
        p.preview["runtimeWorkspaceRoots"] = b["project"]["roots"].clone();
        Some(p)
    }
}
