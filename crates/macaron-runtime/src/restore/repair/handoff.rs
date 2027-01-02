//! Repair only the target locator. The immutable ready and handoff receipts,
//! registration, source version and native owner must agree independently.
use super::*;
use macaron_core::storage::local::Platform;

impl Repair<'_> {
    pub(super) fn handoffs(&self, platform: Platform, dir: &Path) -> Option<Vec<Value>> {
        if (platform.files.absent)(dir).ok()? {
            return Some(vec![]);
        }
        (platform.files.private)(dir).ok()?;
        let host = (platform.files.fingerprint)(self.host).ok()?;
        let mut rows = vec![];
        for entry in std::fs::read_dir(dir).ok()? {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?;
            if path.extension().is_some()
                || !(name.starts_with("restore-") || name.starts_with("single-"))
            {
                continue;
            }
            let intent = (platform.files.read_setup)(&path).ok()?;
            let a = &intent["association"];
            if a[2] != host
                || a[1]["project"]["nativeProject"] != self.project
                || intent.get("side").is_some()
            {
                continue;
            }
            let logical = a[4].as_str()?;
            if self.thread.is_none_or(|s| s == logical) {
                rows.push(json!({"handoff":name,"logical":logical,"seal":digest(intent)}));
            }
        }
        Some(rows)
    }

    fn verified<T: Native>(
        &self,
        platform: Platform,
        c: &T,
        dir: &Path,
        row: &Value,
    ) -> Option<Value> {
        let name = row["handoff"].as_str()?;
        let (kind, key) = name.split_once('-')?;
        let formal = kind == "restore";
        let path = dir.join(name);
        let intent = (platform.files.read_setup)(&path).ok()?;
        let a = &intent["association"];
        let logical = row["logical"].as_str()?;
        let proof: Completion = serde_json::from_value(a[0].clone()).ok()?;
        let v = &proof.version;
        let binding = &a[1];
        let sync = binding["project"]["syncId"].as_str()?;
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        if config.get("git").is_some()
            || config.get("s3").is_some()
            || intent["registered"] != true
            || digest(intent.clone()) != row["seal"]
            || a[4] != logical
            || a[2] != (platform.files.fingerprint)(self.host).ok()?
            || binding["project"]["nativeProject"] != self.project
            || !succession::matches_scope(formal, key, v, logical)
            || (platform.files.read_setup)(&path.with_extension("scope")).ok()?
                != json!([v, logical])
            || offline::scope(platform, dir, sync)? != *binding
        {
            return None;
        }
        if config["dataset"] == v.dataset
            && !sources::Policy::load(platform, dir)?
                .access()
                .allows(Uuid::parse_str(&v.device).ok()?)
        {
            return None;
        }
        let ready = (platform.files.read_setup)(&path.with_extension("ready")).ok()?;
        let id = uuid(if formal {
            ready[1].as_str()?
        } else {
            ready["target"].as_str()?
        })?;
        let payload = digest(json!([intent, id]));
        if id == logical {
            return None;
        }
        let snapshot = uuid(&v.snapshot)?;
        let owner = if formal {
            if intent["v"] != 2
                || ready != json!([intent, id])
                || (platform.files.read_setup)(&path.with_extension("handed")).ok()? != payload
            {
                return None;
            }
            uuid(intent["key"].as_str()?)?
        } else {
            if intent["received"] != true
                || intent["version"] != snapshot
                || ready != json!({"target":id,"payload":payload})
                || (platform.files.read_setup)(&path.with_extension(snapshot)).ok()?
                    != json!([ready, intent["sha256"]])
            {
                return None;
            }
            key
        };
        let root = Path::new(if formal {
            intent["replica"].as_str()?
        } else {
            config["target"].as_str()?
        });
        let restore = Restore {
            home: self.home,
            host: self.host,
            from_default: formal && intent["fromDefault"].as_bool()?,
            replica: Replica {
                connection: None,
                root,
                snapshot,
                thread: logical,
            },
            map: &[],
        };
        let route = restore.route(
            platform,
            dir,
            a,
            &intent["turnHashes"],
            intent["cross"].as_str()?,
            !formal,
        )?;
        if !route.peer.is_null() || !route.sides.is_empty() || !route.prior.is_empty() {
            return None;
        }
        let cwd = Path::new(a[3][0].as_str()?);
        if (platform.files.fingerprint)(cwd).ok()? != a[3] {
            return None;
        }
        let version = if formal {
            let grant =
                (platform.files.read_setup)(&restore.replica.read_key(platform, dir)?).ok()?;
            crate::restore::replica::current_grant(platform, dir, &grant)?;
            if grant["binding"] != *binding
                || grant["root"] != (platform.files.fingerprint)(root).ok()?
                || grant["selection"] != json!([grant["root"], proof, logical])
            {
                return None;
            }
            let p = restore.plan(platform, dir, false)?;
            if p.identity != intent["pin"]
                || p.key != key
                || p.project != self.project
                || p.cwd != cwd
                || p.binding != *binding
                || p.hashes != intent["turnHashes"]
                || p.preview["missing"] != 0
                || p.items == json!([])
                || digest(json!([a, p.items])) != intent["cross"]
            {
                return None;
            }
            p.pin
        } else {
            // route verified the complete private receiving archive (including media).
            if route.key != key || !succession::received_version(platform, dir, &proof, logical) {
                return None;
            }
            a[0].clone()
        };
        project_matches(self.project, &binding["project"]["roots"], |cursor| {
            c.projects(self.host.to_str()?, 100, cursor).ok()
        })?;
        let target = NativeThreadId(id.to_owned());
        let live = c.read(&target).ok()?.get("thread")?.clone();
        let link = recovery::Link {
            id: &target,
            key: owner,
            payload,
        };
        if !recovery::unchanged(&live, &target, self.project, cwd, false)
            || !link.inspect(c).ok()?
        {
            return None;
        }
        // An independently verified handoff may be unlisted. A conflicting
        // list response, however, invalidates the preceding read by ID.
        recovery::listed_if(c, &target, |listed| {
            recovery::unchanged(listed, &target, self.project, cwd, false)
                && ["sessionId", "createdAt", "updatedAt", "name"]
                    .iter()
                    .all(|key| listed[*key] == live[*key])
        })?;
        if c.read(&target).ok()?["thread"] != live {
            return None;
        }
        Some(
            json!({"target":id,"revision":digest(json!([row,version,ready,live["sessionId"],live["createdAt"],live["updatedAt"],live["name"]]))}),
        )
    }

    pub(super) fn handoff_plan<T: Native>(
        &self,
        platform: Platform,
        c: &T,
        dir: &Path,
        row: &Value,
    ) -> Option<(Value, Option<Value>)> {
        let candidate = self.verified(platform, c, dir, row)?;
        let target = &candidate["target"];
        let path = dir.join(row["handoff"].as_str()?).with_extension("created");
        let logical = &row["logical"];
        if !(platform.files.absent)(&path).ok()? {
            return ((platform.files.read_setup)(&path).ok()? == *target).then(|| {
                (
                    json!({"logicalThreadId":logical,"targetThreadId":target,"status":"verified"}),
                    None,
                )
            });
        }
        if self.inspect {
            return None;
        }
        let token = digest(json!([
            "repair-created",
            (platform.files.fingerprint)(dir).ok()?,
            self.thread,
            candidate
        ]));
        Some((
            json!({"status":"pending","logicalThreadId":logical,"candidate":target}),
            Some(
                json!({"id":token,"value":"rebind","project":self.project,"logicalThreadId":logical,"targetThreadId":target,"revision":candidate["revision"],"risk":"仅恢复已交接目标的本机 ID，不改写历史或附件。"}),
            ),
        ))
    }

    pub(super) fn repair_handoff<T: Native>(
        &self,
        platform: Platform,
        c: &T,
        dir: &Path,
        row: &Value,
        action: &Value,
    ) -> Option<Value> {
        let _guard = (platform.files.lock)(dir).ok()?;
        let path = dir.join(row["handoff"].as_str()?).with_extension("created");
        let target = &action["targetThreadId"];
        if self.handoff_plan(platform, c, dir, row)?.1.as_ref() != Some(action)
            || !(platform.files.absent)(&path).ok()?
        {
            return None;
        }
        publish(platform, dir, &path, target)?;
        let verified = self.verified(platform, c, dir, row);
        Some(
            if verified
                .is_some_and(|v| v["revision"] == action["revision"] && v["target"] == *target)
                && (platform.files.read_setup)(&path).ok()? == *target
            {
                json!({"status":"saved","logicalThreadId":row["logical"],"targetThreadId":target})
            } else {
                json!({"status":"savedUnverified","logicalThreadId":row["logical"],"reason":"已写入，宿主或回执未核实，请先 inspect 复查。"})
            },
        )
    }
}
