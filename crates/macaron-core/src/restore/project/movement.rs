//! Observe an already completed native move. The device directory is the
//! authority for membership. Never rewrite the original handoff or its grants.
use super::*;

impl ProjectRestore<'_> {
    pub(crate) fn verify_move<T: Transport>(
        &self,
        policy: &sources::Policy,
        ids: &[&str; 2],
        answers: &[(&str, &str)],
        connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        if !answers.is_empty() || !policy.participates(self.device?.parse().ok()?) {
            return None;
        }
        let dir = self.home.join(".macaron");
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        if !policy.current(&dir) {
            return None;
        }
        let mut report = self.run_projects(ids, &[], &[], (true, false), connect, &mut false)?;
        if !policy.current(&dir) {
            return None;
        }
        let rows = report["results"].as_array()?;
        if !rows
            .iter()
            .any(|p| p["data"]["verifiedMoves"].as_u64().unwrap_or(0) > 0)
            || rows
                .iter()
                .any(|p| p["data"]["actions"].as_u64().unwrap_or(0) > 0)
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
    pub(super) fn moved_target<T: Transport>(
        &self,
        dir: &Path,
        client: &Client<T>,
        old: &Selection,
        new: &Selection,
        binding: &Value,
        existing: &Inventory,
    ) -> Option<Option<Value>> {
        let id = self.replica.thread;
        let mut prior = None;
        for v in &old.catalog.versions {
            let key = self.replica.operation_key(v);
            let path = dir.join(format!("restore-{key}"));
            if !absent(&path).ok()? && prior.replace((v, key, path)).is_some() {
                return Some(Some(
                    json!({"threadId":id,"decision":"dependencyReview","prepared":false}),
                ));
            }
        }
        let Some((version, key, path)) = prior else {
            return Some(None);
        };
        let verify = || -> Option<Value> {
            let config = read_setup(&dir.join("setup.json")).ok()?;
            let (store, remote) = self.replica.open(dir)?;
            let device = version.device.parse().ok()?;
            let head = store.read_ref(&reference(&version.dataset, device)).ok()?;
            let d = directory::read(&store, &version.dataset, device, &head).ok()?;
            let from = &old.catalog.sync_id;
            let to = &new.catalog.sync_id;
            if remote.is_some()
                || !d.pending_moves.is_empty()
                || d.owners.get(id) != Some(to)
                || ![old, new].iter().all(|side| {
                    side.snapshot.skipped == 0
                        && side.snapshot.project.archived != Some(true)
                        && d.projects.iter().any(|c| {
                            c.sync_id == side.catalog.sync_id && c.versions == side.catalog.versions
                        })
                })
            {
                return None;
            }
            // Verify one transition from the registered source to the selected
            // destination, not two unrelated project revisions.
            let index = old.catalog.versions.iter().position(|v| v == version)?;
            let scope = old.catalog.scope(&version.dataset, device);
            let mut outgoing = None;
            for v in &old.catalog.versions[index..] {
                let s = load(&store, &scope, v).ok()?;
                if s.skipped != 0 || s.project.archived == Some(true) {
                    return None;
                }
                if s.members.iter().any(|m| m.thread == id) {
                    if outgoing.is_some() {
                        return None;
                    }
                } else {
                    if v == version {
                        return None;
                    }
                    outgoing.get_or_insert(v);
                }
            }
            let left = outgoing?;
            let batch = d.batches.iter().find(|b| b.changed.contains(left))?;
            let entered = batch
                .changed
                .iter()
                .find(|v| new.catalog.versions.contains(v))?;
            let target_scope = new.catalog.scope(&version.dataset, device);
            for v in new.catalog.versions.iter().skip_while(|v| *v != entered) {
                let s = load(&store, &target_scope, v).ok()?;
                if s.skipped != 0
                    || s.project.archived == Some(true)
                    || !s.members.iter().any(|m| m.thread == id)
                {
                    return None;
                }
            }
            let saved = read_setup(&path).ok()?;
            let a = &saved["association"];
            let proof: Completion = decode(&store.get(&marker(&version.snapshot)).ok()?).ok()?;
            let link = succession::receipt(&path, &saved, true, &key, &version.snapshot)?;
            let target = link[0].as_str()?;
            dependencies::Index::load(dir)?.unique_target(&version.dataset, id, target)?;
            let previous = &a[1]["project"];
            project_matches(
                previous["nativeProject"].as_str()?,
                &previous["roots"],
                |cursor| client.projects(self.host.to_str()?, 100, cursor).ok(),
            )?;
            let v = self.replica.verify(dir, Purpose::Read)?;
            let (cwd, project, current, stamp, _) = self.target(dir, &config, &v)?;
            let media = chain::complete_media(&self.replica, dir, &v)?;
            let items = messages(&v, &media, true)?;
            if proof.version != *version
                || proof.sync != *from
                || proof.native != old.catalog.native_project
                || saved["registered"] != true
                || saved["fromDefault"] != true
                || saved["replica"] != json!(self.replica.root)
                || a[0] != json!(proof)
                || a[1] != offline::scope(dir, a[1]["project"]["syncId"].as_str()?)?
                || previous["nativeProject"] == project
                || a[2] != stamp
                || a[3] != json!(fingerprint(&cwd).ok()?)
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
                json!({"threadId":id,"targetThreadId":target,"decision":"moveVerified","from":from,"to":to,"prepared":true,"reused":true,"listed":check["data"]["listed"],"nativeChanged":false}),
            )
        };
        Some(Some(verify().unwrap_or_else(||json!({"threadId":id,"decision":"nativeMoveRequired","prepared":false,"error":"无法核实目标已移动及新项目目录授权，未更改原生归属、目录或基线。"}))))
    }
}
