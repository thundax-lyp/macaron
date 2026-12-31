use super::*;

impl Restore<'_> {
    pub fn import<T: Native>(
        &self,
        platform: Platform,
        pack: &Checked,
        answer: Option<(&str, &str)>,
        dry: bool,
        mut connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let v = &pack.v;
        let mut report = pack.report.clone();
        let pause = |reason: &str| Some(json!({"success":false,"error":reason,"data":pack.report}));
        if report["queryOnly"] == true {
            return pause("遮盖副本仅供查询，不建立关联。");
        }
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        let _host = (platform.files.lock)(self.host).ok()?;
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let source = self.replica.root;
        let origin = &v.proof.version;
        if [self.host, &dir, Path::new(config["target"].as_str()?)]
            .iter()
            .any(|p| (platform.files.overlap)(p, source))
            || (platform.files.overlap)(self.host, &dir)
            || (platform.files.overlap)(self.host, Path::new(config["target"].as_str()?))
            || config["device"] == origin.device
            || self.replica.thread != v.member.thread
            || self.replica.snapshot != origin.snapshot
        {
            return None;
        }
        let target = || {
            self.target(
                platform,
                &dir,
                &(platform.files.read_setup)(&dir.join("setup.json")).ok()?,
                v,
            )
        };
        let selected = target()?;
        let (cwd, project, binding, host, mapping) = &selected;
        let _cwd = (platform.files.lock)(cwd).ok()?;
        let identity = json!([
            origin.device,
            v.proof.sync,
            v.proof.native,
            binding,
            host,
            (platform.files.fingerprint)(cwd).ok()?
        ]);

        let association = json!([v.proof, binding, host, identity[5], v.member.thread]);
        let cross = digest(json!([association, pack.items]));
        let hashes = succession::history(v)?;
        let lookup = || self.route(platform, &dir, &association, &hashes, &cross, true);
        let Some(route) = lookup() else {
            return pause("先前写入未决或无法证明追加，保留原线程。");
        };
        let peer = &route.peer;
        let key = &route.key;
        let path = dir.join(format!("single-{key}"));
        let ready = path.with_extension("ready");
        let receipt = path.with_extension(&origin.snapshot);
        let fresh = (platform.files.absent)(&path).ok()?;
        let history = v
            .data
            .query()
            .iter()
            .map(|r| encode(r).ok().map(|b| hash(&b)))
            .collect::<Option<Vec<_>>>()?;
        let intent = if fresh {
            if !(platform.files.absent)(&path.with_extension("created")).ok()?
                || !(platform.files.absent)(&ready).ok()?
                || !(platform.files.absent)(&receipt).ok()?
            {
                return None;
            }
            json!({"registered":true,"received":true,"turnHashes":hashes,"association":association,"cross":cross,"identity":identity,"history":history,"version":origin.snapshot,"sha256":report["sha256"]})
        } else {
            let old = (platform.files.read_setup)(&path).ok()?;
            if old["identity"] != identity || (platform.files.absent)(&ready).ok()? {
                return pause("来源或目标变化，或先前写入未决，暂停恢复。");
            }
            let records = serde_json::from_value::<Vec<String>>(old["history"].clone()).ok()?;
            if !records.starts_with(&history) {
                return pause("已有目标，无法安全追加新轮次或合并分叉，保留原线程。");
            }
            if old["version"] == origin.snapshot && old["sha256"] != report["sha256"] {
                return None;
            }
            old
        };
        let previous = if fresh {
            Value::Null
        } else {
            (platform.files.read_setup)(&ready).ok()?
        };
        let stamp = chrono::Utc::now().timestamp();
        let token = |time| {
            digest(json!([
                time,
                self.map,
                "single-restore",
                route,
                source,
                pack.report,
                (cwd, project, binding, host),
                mapping.previous,
                mapping.pairs,
                intent,
                previous
            ]))
        };
        report["cwd"] = json!(cwd);
        report["runtimeWorkspaceRoots"] = binding["project"]["roots"].clone();
        report["mappings"] = json!(mapping.pairs);
        report["previousMappings"] = mapping.previous["pairs"].clone();
        report["targetProject"] = json!(project);
        report["newThread"] = json!(fresh && peer.is_null());
        if dry {
            return Some(json!({"success":true,"data":report,"dryRun":true}));
        }
        if answer.is_none() {
            let question = if !fresh || !peer.is_null() {
                "确认核验已有目标与关联？"
            } else {
                "确认来源、摘要、目标并将包内容存入本机接收归档？较新版将独占核验旧目标并另建线程。未核对远端后续变化。"
            };
            return Some(
                json!({"success":false,"data":report,"confirmations":[{"id":token(stamp),"choice":"restore","question":question}]}),
            );
        }
        if !(0..300).any(|i| answer == Some((token(stamp - i).as_str(), "restore"))) {
            return None;
        }
        if report["riskCount"] != 0 || report["unchecked"] != 0 {
            return pause("原文有风险或未检查，不向模型提供。");
        }
        let Some(guard) = route.hold(
            fresh,
            &mut connect,
            project,
            cwd,
            &binding["project"]["roots"],
        ) else {
            return pause("无法独占或核实旧目标，保留归档待应用。");
        };
        let current = |cli: &T| {
            route.check(&guard, project, cwd)?;
            if guard.is_some() && lookup()?.prior != route.prior {
                return None;
            }
            (platform.files.ensure_file)(source).ok()?;
            if ((platform.files.absent)(&path).ok()? && lookup()? != route)
                || target()? != selected
                || ObjectRef::seal(&std::fs::read(source).ok()?) != v.head
                || (platform.files.fingerprint)(cwd).ok()? != identity[5]
            {
                return None;
            }
            project_matches(project, &binding["project"]["roots"], |cursor| {
                cli.projects(self.host.to_str()?, 100, cursor).ok()
            })
        };
        let mut client = connect()?;
        if fresh && peer.is_null() && !route.available(&client) {
            return pause("目标已有原生关联或归属不明，请核对回执。");
        }
        current(&client)?;
        if !peer.is_null() {
            let result = reuse(&client, peer, project, cwd, report);
            current(&client)?;
            if route.reverse
                && result.is_some()
                && route.base_owned
                && peer[1] == digest(json!(["single-v1", origin.dataset, v.member.thread]))
            {
                let p = dir
                    .join(format!("single-{}", peer[1].as_str()?))
                    .with_extension(&origin.snapshot);
                let row = json!([{"target":peer[0],"payload":peer[2]},pack.report["sha256"]]);
                if (platform.files.absent)(&p).ok()? {
                    persist(platform, &p, &row)?;
                }
                if (platform.files.read_setup)(&p).ok()? != row {
                    return None;
                }
            }
            return result.or_else(|| pause("正式恢复的目标或关联无法核实，暂停导入。"));
        }
        let check = |cli: &T, id: &NativeThreadId, owned| {
            current(cli)?;
            let t = cli.read(id).ok()?;
            ((platform.files.read_setup)(&path).ok()? == intent
                && (platform.files.read_setup)(&path.with_extension("created")).ok()? == id.0
                && recovery::unchanged(&t["thread"], id, project, cwd, owned))
            .then_some(())
        };
        let id = if fresh {
            let manifest = Some(succession::receive(platform, &dir, v, &pack.objects)?);
            current(&client)?;
            persist(
                platform,
                &path.with_extension("scope"),
                &json!([origin, v.member.thread]),
            )?;
            route.reserve(platform, &path, &intent, manifest)?;
            let id = client
                .start_in_project(cwd, Some(project), &binding["project"]["roots"])
                .ok()?;
            recovery::check_new_target(&id, &v.member.thread, &route)?;
            persist(platform, &path.with_extension("created"), &json!(id.0))?;
            current(&client)?;
            if (platform.files.read_setup)(&path).ok()? != intent
                || !(platform.files.absent)(&ready).ok()?
            {
                return None;
            }
            recovery::inject(&client, &id, &pack.items)?;
            id
        } else {
            NativeThreadId(previous["target"].as_str()?.into())
        };
        let link = recovery::Link::for_intent(&id, key, &intent);
        let success = json!({"target":id.0,"payload":link.payload});
        if fresh {
            check(&client, &id, true)?;
            if link.inspect(&client).ok()? {
                return None;
            }
            link.add(&client)?;
            if !link.inspect(&client).ok()? {
                return None;
            }
            client.close();
            client = connect()?;
        }
        if check(&client, &id, false).is_none() {
            return pause("目标已有新增、身份无法核实或原回执变化，暂停恢复。");
        }
        if !link.inspect(&client).ok()? {
            return None;
        }
        report["listed"] = json!(recovery::listed(&client, &id)?);
        if fresh {
            persist(platform, &ready, &success)?;
        }
        if (platform.files.read_setup)(&ready).ok()? != success {
            return None;
        }
        let result = json!([success, report["sha256"]]);
        if (platform.files.absent)(&receipt).ok()? {
            persist(platform, &receipt, &result)?;
        }
        if (platform.files.read_setup)(&receipt).ok()? != result {
            return None;
        }
        if !self.map.is_empty() {
            current(&client)?;
            mapping.save(platform, &dir)?;
        }
        report["targetThreadId"] = json!(id.0);
        report["reused"] = json!(!fresh);
        report["association"] = json!("verified");
        report["prepared"] = json!(true);
        Some(json!({"success":true,"data":report}))
    }
}
