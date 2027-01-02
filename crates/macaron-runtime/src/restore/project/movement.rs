//! Observe an already completed native move. The device directory is the
//! authority for membership. Never rewrite the original handoff or its grants.
use super::*;
use macaron_core::storage::local::Platform;

impl ProjectRestore<'_> {
    pub(crate) fn verify_move<T: Native>(
        &self,
        platform: Platform,

        policy: &sources::Policy,
        ids: &[&str; 2],
        answers: &[(&str, &str)],
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        if !answers.is_empty() || !policy.access().participates(self.device?.parse().ok()?) {
            return None;
        }
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        if !policy.current(platform, &dir) {
            return None;
        }
        let mut report = self.run_projects(ids, &[], &[], (true, false), connect, &mut false)?;
        if !policy.current(platform, &dir) {
            return None;
        }
        let rows = report["results"].as_array()?;
        if !rows
            .iter()
            .any(|p| p["data"]["verifiedMoves"].as_u64().unwrap_or(0) > 0)
            || rows
                .iter()
                .flat_map(|p| p["results"].as_array().into_iter().flatten())
                .any(|r| {
                    !matches!(
                        r["decision"].as_str(),
                        Some("moveVerified" | "unchangedVerified")
                    )
                })
            || report["success"] != true
        {
            report["success"] = json!(false);
            report["error"] =
                json!("移动暂停，请通过 Restore 核对两侧映射和已有目标，未改写原生归属。");
            report["data"]["reason"] = json!("nativeMoveRequired");
        }
        report["data"]["published"] = json!(false);
        Some(report)
    }
}

impl Restore<'_> {
    pub(super) fn moved_target<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        client: &T,
        (old, new): (&Selection, &Selection),
        binding: &Value,
        existing: &Inventory,
    ) -> Option<Option<Value>> {
        let id = self.replica.thread;
        let mut prior = None;
        for source in [old, new] {
            for v in &source.catalog.versions {
                let key = self.replica.operation_key(v);
                let path = dir.join(format!("restore-{key}"));
                if (platform.files.absent)(&path).ok()? {
                    continue;
                }
                if let Some((previous, _, _, _)) = prior.replace((source, v, key, path)) {
                    if previous.catalog.sync_id == new.catalog.sync_id {
                        return Some(None);
                    }
                    return Some(Some(
                        json!({"threadId":id,"decision":"dependencyReview","prepared":false}),
                    ));
                }
            }
        }
        let Some((source, version, key, path)) = prior else {
            return Some(None);
        };
        let moved = source.catalog.sync_id != new.catalog.sync_id;
        let verify = || -> Option<Value> {
            let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
            let (store, remote) = self.replica.open(platform, dir)?;
            let device = version.device.parse().ok()?;
            let head = store.read_ref(&reference(&version.dataset, device)).ok()?;
            let d = directory::read(&store, &version.dataset, device, &head).ok()?;
            let from = &source.catalog.sync_id;
            let to = &new.catalog.sync_id;
            if remote.is_some()
                || !d.pending_moves.is_empty()
                || d.owners.get(id) != Some(to)
                || ![old, new].iter().all(|side| {
                    side.snapshot.syncable_project()
                        && d.project(&side.catalog.sync_id) == Some(&side.catalog)
                })
            {
                return None;
            }
            let history = if moved {
                let scope = Scope::project(&old.catalog, &version.dataset, device);
                let left = version.after_departure(&old.catalog.versions, |v| {
                    Some(scope.syncable(&store, v)?.member(id).is_some())
                })?;
                let (_, _, history) = d.arrival(left.first()?, to)?;
                history
            } else {
                // A sibling moved. Verify this member from its existing handoff.
                version.suffix(&new.catalog.versions)?
            };
            let target_scope = Scope::project(&new.catalog, &version.dataset, device);
            for v in history {
                target_scope.syncable(&store, v)?.member(id)?;
            }
            let saved = (platform.files.read_setup)(&path).ok()?;
            let a = &saved["association"];
            let proof: Completion = decode(&store.get(&marker(&version.snapshot)).ok()?).ok()?;
            let link = succession::receipt(platform, &path, &saved, true, &key, &version.snapshot)?;
            let target = link[0].as_str()?;
            dependencies::Index::load(platform, dir)?.unique_target(
                &version.dataset,
                id,
                target,
            )?;
            let previous = &a[1]["project"];
            project_matches(
                previous["nativeProject"].as_str()?,
                &previous["roots"],
                |cursor| client.projects(self.host.to_str()?, 100, cursor).ok(),
            )?;
            let v = self.replica.verify(
                platform,
                dir,
                if moved {
                    Purpose::Read
                } else {
                    Purpose::Restore
                },
            )?;
            let (cwd, project, current, stamp, _) = self.target(platform, dir, &config, &v)?;
            let media = chain::complete_media(platform, &self.replica, dir, &v)?;
            let items = messages(&v, &media, true)?;
            if proof.version != *version
                || proof.sync != *from
                || proof.native != source.catalog.native_project
                || saved["registered"] != true
                || saved["fromDefault"] != true
                || saved["replica"] != json!(self.replica.root)
                || a[0] != json!(proof)
                || a[1] != offline::scope(platform, dir, a[1]["project"]["syncId"].as_str()?)?
                || (moved && previous["nativeProject"] == project)
                || (!moved && a[1] != current)
                || a[2] != stamp
                || a[3] != json!((platform.files.fingerprint)(&cwd).ok()?)
                || a[4] != id
                || current != *binding
                || v.proof.sync != *to
                || v.proof.version.device != version.device
                || v.member.info.archived == Some(true)
                || items == json!([])
                || saved["turnHashes"] != succession::history(&v)?
                || saved["cross"] != digest(json!([a, items]))
                || target == id
            {
                return None;
            }
            let check = single::reuse(client, &link, &project, &cwd, json!({}))?;
            // A prepared zero-turn thread can be readable by ID but unlisted.
            if check["data"]["listed"] != existing.contains_key(target)
                || store.read_ref(&reference(&version.dataset, device)).ok()? != head
            {
                return None;
            }
            Some(
                json!({"threadId":id,"targetThreadId":target,"decision":if moved{"moveVerified"}else{"unchangedVerified"},"from":from,"to":to,"prepared":true,"reused":true,"listed":check["data"]["listed"],"nativeChanged":false}),
            )
        };
        if !moved {
            return Some(verify());
        }
        Some(Some(verify().unwrap_or_else(||json!({"threadId":id,"decision":"nativeMoveRequired","prepared":false,"error":"无法核实目标已移动及新项目目录授权，未更改原生归属、目录或基线。"}))))
    }
}

impl Restore<'_> {
    pub(crate) fn receive_moved<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        check: &dyn ReceiveGuard,
        answers: &[(&str, &str)],
        mut connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let id = self.replica.thread;
        let p = self.move_plan(platform, dir, check)?;
        if p.items == json!([]) || p.sensitive || !p.local_text {
            return None;
        }
        let q = self.native::<T>(
            platform,
            dir,
            &[],
            (false, false),
            || None,
            NativeMode::ProjectPreview(&p, None, Some(check), false),
        )?;
        let ticket = q["confirmations"][0]["id"].as_str()?;
        let retry = chain::prepared(platform, dir, &p.proof.version, id)?;
        let mut r = if retry && answers.is_empty() {
            // A completed receipt only grants readback. Never synthesize
            // confirmation or repair a missing target on a retry.
            let path = dir.join(format!("restore-{}", p.key));
            let saved = (platform.files.read_setup)(&path).ok()?;
            let link =
                succession::receipt(platform, &path, &saved, true, &p.key, self.replica.snapshot)?;
            let client = connect()?;
            project_matches(&p.project, &p.binding["project"]["roots"], |cursor| {
                client.projects(self.host.to_str()?, 100, cursor).ok()
            })?;
            let target = NativeThreadId(link[0].as_str()?.into());
            let t = client.read(&target).ok()?;
            let result = if t["thread"]["turns"] == json!([]) {
                single::reuse(&client, &link, &p.project, &p.cwd, p.preview)?
            } else {
                let attached = recovery::Link {
                    id: &target,
                    key: link[1].as_str()?,
                    payload: link[2].as_str()?.into(),
                };
                if !recovery::same_target(&t["thread"], &target, &p.project, &p.cwd, false)
                    || !attached.inspect(&client).ok()?
                {
                    return None;
                }
                let n = check.moved_tail(platform, dir, &client, id, &target.0, &p.cwd)?;
                if t["thread"]["turns"].as_array()?.len() != n
                    || client.read(&target).ok()?["thread"]["turns"] != t["thread"]["turns"]
                    || !attached.inspect(&client).ok()?
                {
                    return None;
                }
                let mut data = p.preview;
                data["targetThreadId"] = json!(target.0);
                data["prepared"] = json!(true);
                data["reused"] = json!(true);
                data["localTurns"] = json!(n);
                json!({"success":true,"data":data})
            };
            check.before_receive(platform, dir, id)?;
            result
        } else if answers.is_empty() {
            let mut q = q;
            q["confirmations"].as_array_mut()?.truncate(1);
            q["confirmations"][0]["question"] =
                json!("确认将对端严格续写交接到已移动的项目？原线程和原项目映射保持不变。");
            q
        } else {
            if !matches!(answers,[(t,"restore"|"cancel")] if *t==ticket) {
                return None;
            }
            self.native(
                platform,
                dir,
                answers,
                (false, false),
                &mut connect,
                NativeMode::ProjectWrite(None, Some(check), None),
            )?
        };
        r["data"]["published"] = json!(false);
        r["data"]["baselineAdvanced"] = json!(false);
        r["results"] = json!([{"threadId":id,"targetThreadId":r["data"]["targetThreadId"],"prepared":r["data"]["prepared"],"reused":r["data"]["reused"],"from":check.moved_from()?["project"]["syncId"],"to":p.binding["project"]["syncId"]}]);
        Some(r)
    }
}

// Reuse only the exact handed target. The live destination grants the cwd;
// provenance remains the old publication even though the source has moved.
impl Restore<'_> {
    pub(crate) fn project_moved<T: Native>(
        &self,
        platform: Platform,
        client: &T,
        project: &mut Project,
        parent: &VersionRef,
        target: &str,
        bindings: (&Value, &Value),
    ) -> Option<()> {
        let dir = self.home.join(".macaron");
        let id = self.replica.thread;
        let (old, new) = bindings;
        let native = new["project"]["nativeProject"].as_str()?;
        let key = self.replica.operation_key(parent);
        let path = dir.join(format!("restore-{key}"));
        let saved = (platform.files.read_setup)(&path).ok()?;
        let a = &saved["association"];
        let link = succession::receipt(platform, &path, &saved, true, &key, &parent.snapshot)?;
        let (store, remote) = self.replica.open(platform, &dir)?;
        let proof: Completion = decode(&store.get(&marker(&parent.snapshot)).ok()?).ok()?;
        let v = self.replica.verify(platform, &dir, Purpose::Read)?;
        let media = chain::complete_media(platform, &self.replica, &dir, &v)?;
        let items = messages(&v, &media, true)?;
        dependencies::Index::load(platform, &dir)?.unique_target(&parent.dataset, id, target)?;
        if remote.is_some()
            || link[0] != target
            || id == target
            || proof.version != *parent
            || saved["registered"] != true
            || saved["fromDefault"] != true
            || saved["replica"] != json!(self.replica.root)
            || a[0] != json!(proof)
            || a[1] != *old
            || a[4] != id
            || a[2] != json!((platform.files.fingerprint)(self.host).ok()?)
            || old["setup"] != new["setup"]
            || project.metadata["id"] != native
            || old["project"]["nativeProject"] == native
            || items == json!([])
            || saved["turnHashes"] != succession::history(&v)?
            || saved["cross"] != digest(json!([a, items]))
            || v.member.info.archived != Some(false)
            || project.thread(id).is_some()
        {
            return None;
        }
        let mut h = client.history(native, target, false, None, None).ok()?;
        let cwd = Path::new(h.metadata["cwd"].as_str()?);
        if !new["project"]["roots"]
            .as_array()?
            .iter()
            .any(|r| r.as_str().is_some_and(|root| cwd.starts_with(root)))
            || a[3] != json!((platform.files.fingerprint)(cwd).ok()?)
            || !h.turns.is_empty()
            || !h.metadata["name"].is_null()
            || !h.metadata["title"].is_null()
            || single::reuse(client, &link, native, cwd, json!({}))?["data"]["listed"]
                != project.thread(target).is_some()
        {
            return None;
        }
        project.threads.retain(|t| t.metadata["id"] != target);
        h.metadata["id"] = json!(id);
        h.metadata["name"] = json!(v.member.info.name);
        h.metadata["title"] = json!(v.member.info.title);
        h.archived = Some(false);
        chain::prepend(&mut h, &v, &media, parent)?;
        project.threads.push(h);
        Some(())
    }
}
