use super::*;
impl Restore<'_> {
    pub(super) fn target(
        &self,
        dir: &Path,
        c: &Value,
        v: &Verified,
    ) -> Option<(PathBuf, String, Value, Value, Mapping)> {
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        let mapping = mapping(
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
            mapped(Path::new(source_root), Path::new(cwd), Path::new(target))?
        };
        let dataset = c["dataset"].as_str()?;
        let row = &mapping.row;
        let project = row["nativeProject"].as_str()?.to_owned();
        let sync = row["syncId"].as_str()?;
        let binding = offline::scope(dir, sync)?;
        let roots: Vec<String> = serde_json::from_value(row["roots"].clone()).ok()?;
        let grants: Vec<_> = roots
            .iter()
            .map(|path| Candidate {
                native_id: project.clone(),
                name: String::new(),
                target: path.into(),
            })
            .collect();
        let current = Settings::open(&dir.join("identity"), dataset, &grants).ok()?;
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
                .any(|p| overlap(root, p))
                || !matches!(current.resolve(assigned,"",Policy::ExplicitOnly).ok()?,Choice::Bound(c) if c.target==root)
            {
                return None;
            }
        }
        let host = fingerprint(self.host).ok()?;
        if crate::setup::project_id(dataset, device, &project, self.host, &roots).ok()? != sync
            || binding["project"] != *row
        {
            return None;
        }
        Some((cwd, project, binding, host, mapping))
    }
    pub(super) fn plan(&self, dir: &Path, include: bool) -> Option<Plan> {
        private(self.host).ok()?;
        let c = read_setup(&dir.join("setup.json")).ok()?;
        let local = Path::new(c["target"].as_str()?);
        let replica = self.replica.root;
        if [dir, self.host]
            .iter()
            .any(|p| overlap(p, replica) || overlap(p, local))
            || replica != local && overlap(local, replica)
        {
            return None;
        }
        let purpose = restore_purpose(include);
        let v = self.replica.verify(dir, purpose)?;
        if !include && v.member.info.archived == Some(true) {
            return None;
        }
        let (cwd, project, binding, host, mapping) = self.target(dir, &c, &v)?;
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
        let (store, git) = self.replica.open(dir)?;
        let (media, unindexed) = resources(&v, &store)?;
        let resources = media.as_array()?;
        let missing = resources.iter().filter(|r| r["missing"] == true).count();
        // Unsupported mixtures (including compaction markers) can still be
        // inspected under a separate version grant. Never inject a subset.
        let items = if unindexed || (git.is_some() && !resources.is_empty()) {
            json!([])
        } else {
            messages(&v, &media, git.is_none())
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
                .verify(dir, purpose)
                .is_some_and(|live| live.selection == v.selection && live.head == v.head)
        };
        let view = published::Published::new(&store, scope, &ids, &authorized);
        history::open(&view, self.replica.thread, self.replica.snapshot)?;
        let payload = items.to_string();
        let risks = risk::scan(&[risk::Input::Authorized {
            display: false,
            source: risk::Source::Text(&ObjectRef::seal(payload.as_bytes()), payload.as_bytes()),
        }]);
        // A later eligible publication invalidates a confirmation, not the
        // immutable version and target identity in an existing receipt.
        let identity = digest(json!([
            self.from_default,
            v.selection,
            binding,
            host,
            fingerprint(&cwd).ok()?,
            mapping.pin
        ]));
        let pin = json!([identity, v.head]);
        let key = self.replica.operation_key(&v.proof.version);
        let preview = json!({"snapshotId":self.replica.snapshot,"threadId":self.replica.thread,"sourceDevice":v.proof.version.device,"dataset":v.proof.version.dataset,"projectId":v.proof.sync,"targetProject":project,"cwd":cwd,"resources":resources.len(),"missing":missing,"archiveOnly":items==json!([]),"messages":items.as_array()?.len(),"risks":format!("{:?}",risks.counts),"prepared":false,"discovery":"unknown","history":"Macaron","newThread":items!=json!([])});
        let mut preview = preview;

        preview["runtimeWorkspaceRoots"] = binding["project"]["roots"].clone();
        preview["mappings"] = json!(mapping.pairs);
        preview["previousMappings"] = mapping.previous["pairs"].clone();
        Some(Plan {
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
