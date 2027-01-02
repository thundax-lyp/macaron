use super::*;
use macaron_core::storage::local::Platform;
fn parse_restore_answers(
    answers: &[(&str, &str)],
    token: &str,
    read: &str,
    granted: bool,
    side: bool,
    items: &Value,
) -> Option<(bool, bool)> {
    let mut apply = false;
    let mut allow = false;
    let mut read_answered = false;
    for &(id, choice) in answers {
        if id == token && !apply && choice == "restore" && *items != json!([]) {
            apply = true
        } else if id == read && !granted && !read_answered && matches!(choice, "grant" | "cancel") {
            read_answered = true;
            allow = choice == "grant"
        } else {
            return None;
        }
    }
    if side && !granted && !allow {
        return None;
    }
    if !apply && !allow {
        return None;
    }
    Some((apply, allow))
}

impl Restore<'_> {
    pub fn continuation<T: Native>(
        &self,
        platform: Platform,
        include: bool,
        target: &str,
        turn: &str,
        connect: impl FnMut() -> Option<T>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let _home = (platform.files.lock)(self.home).ok()?;
        let _config = (platform.files.lock)(&dir).ok()?;
        if self.from_default && configured_root(platform, self.home)? != self.replica.root {
            return None;
        }
        self.native(
            platform,
            &dir,
            &[],
            (true, include),
            connect,
            NativeMode::Status(target, turn),
        )
    }

    pub(super) fn native<T: Native>(
        &self,
        platform: Platform,
        dir: &Path,
        answers: &[(&str, &str)],
        (dry, include): (bool, bool),
        mut connect: impl FnMut() -> Option<T>,
        mode: NativeMode<'_>,
    ) -> Option<Value> {
        let Ok(_host) = (platform.files.lock)(self.host) else {
            return Some(
                json!({"success":false,"error":"目标宿主被占用或不可用。","data":{"frozen":true}}),
            );
        };
        // Only a read-only preview can reuse the candidate. Recompute under
        // both locks below. A confirmed write always starts with a fresh plan.
        let owned;
        let (p, batch, sync) = match mode {
            NativeMode::ProjectPreview(plan, batch, sync, _) if answers.is_empty() => {
                (plan, batch, sync)
            }
            NativeMode::ProjectPreview(..) => return None,
            NativeMode::Recover(Some(plan), _) if answers.is_empty() => (plan, None, None),
            NativeMode::Recover(Some(_), _) => return None,
            NativeMode::Status(..) | NativeMode::Single(_) | NativeMode::Recover(None, _) => {
                owned = self.plan(platform, dir, include)?;
                (&owned, None, None)
            }
            NativeMode::ProjectWrite(batch, sync, _) => {
                owned = if let Some(check) = sync.filter(|c| c.moved_from().is_some()) {
                    self.move_plan(platform, dir, check)?
                } else {
                    self.plan_in(platform, dir, include, batch)?
                };
                (&owned, batch, sync)
            }
        };
        let Ok(_cwd) = (platform.files.lock)(&p.cwd) else {
            return Some(
                json!({"success":false,"error":"工作目录被占用或不可用。","data":{"frozen":true}}),
            );
        };
        let current = || {
            if let NativeMode::ProjectWrite(_, _, Some(group)) = mode {
                group.current(platform, dir)?;
            }
            if let Some(check) = sync.filter(|c| c.moved_from().is_some()) {
                let live = self.move_plan(platform, dir, check)?;
                return (live.pin == p.pin && live.mapping == p.mapping).then_some(());
            }
            self.current(platform, dir, include, p, batch)
        };
        current()?;
        let reservation = dir.join(format!("restore-{}", p.key));
        let created = reservation.with_extension("created");
        let receipt = reservation.with_extension("ready");
        let handed = reservation.with_extension("handed");
        let fresh = (platform.files.absent)(&reservation).ok()?;
        let mut data = p.preview.clone();
        data["newThread"] = json!(fresh && p.items != json!([]));
        let frozen = || json!({"success":false,"error":"结果未知或关联已变化，已冻结写入，请核对原目标。","data":{"operationId":p.key,"frozen":true}});
        if fresh
            && (!(platform.files.absent)(&handed).ok()?
                || !(platform.files.absent)(&created).ok()?
                || !(platform.files.absent)(&receipt).ok()?)
        {
            return Some(frozen());
        }
        let association = json!([
            p.proof,
            p.binding,
            (platform.files.fingerprint)(self.host).ok()?,
            (platform.files.fingerprint)(&p.cwd).ok()?,
            self.replica.thread
        ]);
        let cross = digest(json!([association, p.items]));
        let lookup = || {
            self.route_with_move(
                platform,
                dir,
                &association,
                &p.hashes,
                &cross,
                (false, sync.and_then(|c| c.moved_from())),
            )
        };
        let Some(route) = lookup() else {
            return Some(frozen());
        };
        // Sync has already proved the entire returned history against the local
        // backup under the repository lock. Never use this for a successor.
        let sync = match sync {
            Some(check) => Some((
                check,
                check.before_receive(platform, dir, self.replica.thread)?,
            )),
            None => None,
        };
        let branch = if matches!(mode, NativeMode::Status(..)) {
            if fresh {
                return Some(frozen());
            }
            None
        } else if let NativeMode::Recover(_, version) = mode {
            if p.proof.version != *version
                || !fresh
                || !route.peer.is_null()
                || !route.prior.is_empty()
                || !route.sides.is_empty()
            {
                return Some(frozen());
            }
            None
        } else if let Some((_, plan)) = sync {
            if !p.local_text
                || !route.sides.is_empty()
                || !route.peer.is_null()
                || !route.known_prior(plan)
            {
                return Some(frozen());
            }
            None
        } else {
            self.branch(platform, dir, p, &route, include)?
        };
        let side = branch.as_ref();
        let side_pin = side.map_or(Some(Value::Null), succession::Branch::pin)?;
        if let Some(b) = side {
            data["newThread"] = json!(false);
            data["targetThreadId"] = json!(b.main.member.thread);
            data["logicalThreadId"] = side_pin[0]["logical"].clone();
            data["sideThreads"] = json!(1);
            if !matches!(mode, NativeMode::Single(_)) {
                return Some(frozen());
            }
        } else if !route.sides.is_empty() && fresh && route.peer.is_null() {
            return Some(frozen());
        }
        let peer = &route.peer;
        if !peer.is_null() {
            if !fresh {
                return Some(frozen());
            }
            data["newThread"] = json!(false);
        }
        let receive = self.replica.root != Path::new(p.binding["setup"]["target"].as_str()?)
            && (matches!(mode, NativeMode::Single(_)) || !route.prior.is_empty());
        let pin = &p.identity;
        let intent = if fresh || side.is_some() {
            json!({"registered":true,"received":receive,"turnHashes":p.hashes,"fromDefault":self.from_default,"replica":self.replica.root,"cross":cross,"v":2,"association":association,"pin":pin,"key":route.native})
        } else {
            let Ok(saved) = (platform.files.read_setup)(&reservation) else {
                return Some(frozen());
            };
            // Sync can only complete a proven injection. Unknown creation or
            // injection outcomes stay frozen instead of starting another thread.
            if sync.is_some()
                && (saved["registered"] != true
                    || saved["turnHashes"] != p.hashes
                    || saved["replica"] != json!(self.replica.root)
                    || saved["fromDefault"] != true
                    || saved["key"] != json!(route.native))
            {
                return Some(frozen());
            }
            if (platform.files.read_setup)(&receipt).is_err()
                || (saved != association
                    && (saved["v"] != 2
                        || saved["association"] != association
                        || saved["pin"] != *pin
                        || saved["key"]
                            .as_str()
                            .and_then(|k| Uuid::parse_str(k).ok())
                            .is_none()))
            {
                return Some(frozen());
            }
            saved
        };
        let legacy = intent == association;
        let save_mapping = || {
            if matches!(mode, NativeMode::Single(_))
                && !legacy
                && p.proof.sync != directory::DEFAULT
                && !self.map.is_empty()
            {
                p.mapping.save(platform, dir)?;
            }
            Some(())
        };
        let operation = &p.key;
        data["operationId"] = json!(operation);
        let access = self.replica.read_key(platform, dir)?;
        let source_epoch = replica::generation(platform, dir, &p.binding, &p.proof.version)?;
        let grant = json!({"selection":p.selection,"binding":p.binding,"root":(platform.files.fingerprint)(self.replica.root).ok()?,"sourceEpoch":source_epoch});
        let existing = !(platform.files.absent)(&access).ok()?;
        let granted = if existing {
            let mut saved = (platform.files.read_setup)(&access).ok()?;
            let old = saved["sourceEpoch"].take();
            saved["sourceEpoch"] = json!(source_epoch);
            if saved != grant {
                return None;
            }
            old == json!(source_epoch)
        } else {
            false
        };
        data["readGranted"] = json!(granted);
        if let NativeMode::Status(target, turn) = mode {
            if legacy
                || !granted
                || intent["cross"] != cross
                || intent["turnHashes"] != p.hashes
                || target == self.replica.thread
                || Uuid::parse_str(target).is_err()
                || turn.is_empty()
                || (platform.files.read_setup)(&created).ok()? != json!(target)
                || (platform.files.read_setup)(&receipt).ok()? != json!([intent, target])
            {
                return Some(frozen());
            }
            let id = NativeThreadId(target.into());
            let link = recovery::Link::for_intent(&id, intent["key"].as_str()?, &intent);
            if (platform.files.read_setup)(&handed).ok()? != json!(link.payload) {
                return Some(frozen());
            }
            let observed = connect().and_then(|client| {
                link.inspect(&client).ok()?.then_some(())?;
                let read = client.read(&id).ok()?;
                let t = &read["thread"];
                recovery::same_target(t, &id, &p.project, &p.cwd, false).then_some(())?;
                continuation_status(&t["turns"], turn)
            });
            current()?;
            let mut result = json!({"success":false,"data":{"archiveVerified":true,"prepared":true,"targetThreadId":target,"turnId":turn,"contextVerified":null,"continuation":observed.unwrap_or("unknown")}});
            match observed {
                Some("rejected") => {
                    result["data"]["reason"] = json!("contextWindowExceeded");
                    result["error"]=json!("续聊失败，模型拒绝了超出窗口的上下文。归档已核实并保留，请排除原因后手动重试。");
                }
                Some("completed") => result["success"] = json!(true),
                _ => {
                    result["error"] =
                        json!("续聊结果未知，归档已核实并保留。请核对目标和提问轮次。")
                }
            }
            return Some(result);
        }
        let independent = matches!(mode, NativeMode::ProjectPreview(_, _, _, true))
            || matches!(mode,NativeMode::ProjectWrite(_,_,Some(g)) if g.thread.is_some());
        let token = digest(json!([
            "restore-v2",
            side_pin,
            include,
            route,
            operation,
            (!fresh).then_some(&intent),
            p.pin,
            granted,
            fresh,
            p.mapping.consent_prior(independent),
            epoch(platform, dir, &p.key)?
        ]));
        let read = digest(json!(["read-v1", token, source_epoch]));
        if dry {
            return answers
                .is_empty()
                .then(|| json!({"success":true,"data":data,"dryRun":true}));
        }
        let mut questions = vec![
            json!({"id":token,"subject":"restore","question":"确认来源设备和版本，接收外部 Local 单会话归档并准备专属续聊线程？旧轮仅在 Macaron 阅读。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}),
        ];
        if side.is_some() {
            questions[0]["question"] = json!("确认恢复所选来源设备和版本？本机主会话保持不变。");
        } else if !peer.is_null() {
            questions[0]["question"] = json!("只读复核已包含所选历史的目标和关联？");
        } else if fresh && !route.prior.is_empty() {
            questions[0]["question"] = json!("确认独占核验旧线程、接收续写归档并另建目标？");
        } else if !fresh {
            questions[0]["question"] = json!(if legacy {
                "确认只读复核旧回执和原目标？"
            } else {
                "确认复核原目标，必要时独占未交接线程并补关联？不会再次注入。"
            });
        }
        if p.items == json!([]) {
            questions.clear();
        }
        if !granted {
            questions.push(json!({"id":read,"subject":"offlineRead","question":"另行授权本机阅读此副本的指定会话版本？","options":[{"value":"grant","label":"允许阅读"},{"value":"cancel","label":"暂不授权"}]}))
        }
        if answers.is_empty() {
            return Some(
                json!({"success":false,"data":data,"confirmations":questions,"error":"请核对来源、目标和风险。"}),
            );
        }
        if matches!(answers,[(id,"cancel")] if *id==token) {
            advance(platform, dir, &p.key)?;
            return Some(json!({"success":false,"error":"已取消恢复。","data":data}));
        }
        let (apply, allow) =
            parse_restore_answers(answers, &token, &read, granted, side.is_some(), &p.items)?;
        if allow {
            current()?;
            if existing {
                let stage = dir.join(format!(".reading-{}", Uuid::new_v4()));
                persist(platform, &stage, &grant)?;
                (platform.files.publish_record)(&stage, &access).ok()?;
                ((platform.files.read_setup)(&access).ok()? == grant).then_some(())?;
            } else {
                persist(platform, &access, &grant)?;
            }
            data["readGranted"] = json!(true);
        }
        if !apply {
            return Some(json!({"success":false,"data":data,"error":"仅授权阅读，未恢复。"}));
        }
        if p.sensitive {
            return Some(
                json!({"success":false,"data":data,"error":"原文含风险，暂停向模型提供上下文。"}),
            );
        }
        // Preflight refusals and read-only receipt checks are not executions.
        let start = || {
            if let NativeMode::Single(flag) = mode {
                flag.set(true);
            }
        };
        let Some(mut client) = connect() else {
            start();
            return None;
        };
        let verify_project = |client: &T| {
            project_matches(&p.project, &p.binding["project"]["roots"], |cursor| {
                client.projects(self.host.to_str()?, 100, cursor).ok()
            })?;
            if p.proof.version.device == p.binding["setup"]["device"] {
                if p.proof.sync == directory::DEFAULT {
                    if p.proof.native != crate::capture::UNASSIGNED {
                        return None;
                    }
                    return client.verify_unassigned(self.replica.thread).ok();
                }
                let live = client
                    .inspect(
                        "thread/read",
                        json!({"threadId":self.replica.thread,"includeTurns":false}),
                    )
                    .ok()?;
                let original = &live["thread"];
                if original["id"] != self.replica.thread
                    || original["projectId"] != p.proof.native
                    || !original["attachedToThreadId"].is_null()
                {
                    return None;
                }
            }
            Some(())
        };
        verify_project(&client)?;
        current()?;
        if lookup()? != route {
            return Some(frozen());
        }
        if let Some(b) = side {
            let validate = || {
                current()?;
                let id = NativeThreadId(b.main.member.thread.clone());
                let t = client.read(&id).ok()?;
                let t = &t["thread"];
                if t["id"] != id.0
                    || t["projectId"] != p.project
                    || t["cwd"] != json!(p.cwd)
                    || !b.policy.current(platform, dir)
                    || self.branch(platform, dir, p, &route, include)??.pin()? != side_pin
                {
                    return None;
                }
                if !t["forkedFromId"].is_null() || !t["attachedToThreadId"].is_null() {
                    return None;
                }
                b.live_main(t)?;
                if let Some(link) = route.prior.last() {
                    let link = recovery::Link {
                        id: &id,
                        key: link[1].as_str()?,
                        payload: link[2].as_str()?.into(),
                    };
                    link.inspect(&client).ok()?.then_some(())?;
                }
                Some(())
            };
            validate()?;
            let (store, _) = self.replica.open(platform, dir)?;
            start();
            let saved = route.preserve(
                platform,
                dir,
                &b.fork(),
                &association,
                &cross,
                (&store, self.replica.root),
            )?;
            let after = lookup()?;
            if !after.sides.contains(&saved) {
                return Some(frozen());
            }
            validate()?;
            self.replica.read(platform, dir)?;
            let readable = |s: &Value| {
                let snap = s["association"][0]["version"]["snapshot"].as_str()?;
                let read = Replica {
                    connection: self.replica.connection.clone(),
                    root: self.replica.root,
                    snapshot: snap,
                    thread: self.replica.thread,
                }
                .read_key(platform, dir)?;
                let permission = (platform.files.read_setup)(&read).ok()?;
                replica::current_grant(platform, dir, &permission)?;
                if permission["binding"] != p.binding
                    || permission["selection"] != s["selection"]
                    || permission["root"] != s["selection"][0]
                {
                    return None;
                }
                let a = &s["association"];
                if a[0]["version"]["dataset"] != b.policy.dataset()
                    || !b
                        .policy
                        .access()
                        .allows(Uuid::parse_str(a[0]["version"]["device"].as_str()?).ok()?)
                {
                    return None;
                }
                Some(
                    json!({"threadId":a[4],"snapshotId":snap,"deviceId":a[0]["version"]["device"],"replica":s["replica"]}),
                )
            };
            data["sideVersions"] = Value::Array(after.sides.iter().filter_map(readable).collect());
            b.policy.current(platform, dir).then_some(())?;
            save_mapping()?;
            data["reused"] = json!(true);
            data["association"] = json!("verified");
            let mut item = data.clone();
            item["success"] = json!(true);
            return Some(json!({"success":true,"data":data,"results":[item]}));
        }
        if !peer.is_null() {
            let result = single::reuse(&client, peer, &p.project, &p.cwd, data);
            current()?;
            if lookup()? != route {
                return Some(frozen());
            }
            // A package owns this handoff. A cross-entry verification is read-only.
            return result.or_else(|| Some(frozen()));
        }
        if fresh && !route.available(&client) {
            return Some(frozen());
        }
        let pending = |mut data: Value| {
            data["pendingApply"] = json!(true);
            data["prepared"] = json!(false);
            Some(
                json!({"success":false,"data":data,"error":"无法独占或核实旧目标，保留归档待应用。"}),
            )
        };
        let held = if let Some((check, plan)) = sync {
            let c = connect()?;
            if route.hold_sync(&c, plan, check.moved_from(), p).is_none() {
                return pending(data);
            }
            Some(c)
        } else {
            None
        };
        let Some(guard) = route.hold(
            held.is_none() && (platform.files.absent)(&handed).ok()?,
            &mut connect,
            &p.project,
            &p.cwd,
            &p.binding["project"]["roots"],
        ) else {
            return pending(data);
        };
        let validate = current;
        let current = || {
            if let (Some(c), Some((check, plan))) = (&held, sync) {
                route.check_sync(c, plan, check.moved_from(), p)?;
                check.before_receive(platform, dir, self.replica.thread)?;
            }
            route.check(&guard, &p.project, &p.cwd)?;
            if guard.is_some() && lookup()?.prior != route.prior {
                return None;
            }
            validate()
        };
        current()?;
        let trust_warning = "无法确认原生项目信任保持不变，已暂停该项并保留归档。请在 Codex 核对项目根和信任设置，或改用已授权的安全目录。";
        if p.proof.sync == directory::DEFAULT {
            // Do not pin the first destination until the user can safely use it.
            if fresh && !client.restore_trust_safe(&p.cwd) {
                data["prepared"] = json!(false);
                return Some(json!({"success":false,"data":data,"error":trust_warning}));
            }
            p.mapping.pin_default(platform)?;
            current()?;
        }
        let pause = |reason: &str| json!({"success":false,"error":reason,"data":{"operationId":operation,"frozen":true,"prepared":false}});
        let check = |client: &T, id: &NativeThreadId, owned: bool| {
            let thread = &client.read(id).ok()?["thread"];
            recovery::unchanged(thread, id, &p.project, &p.cwd, owned).then_some(())
        };
        let ready = || {
            let id = NativeThreadId(
                (platform.files.read_setup)(&created)
                    .ok()?
                    .as_str()?
                    .to_owned(),
            );
            Uuid::parse_str(&id.0).ok()?;
            if id.0 == self.replica.thread
                || (platform.files.read_setup)(&reservation).ok()? != intent
                || (platform.files.read_setup)(&receipt).ok()? != json!([intent, id.0])
            {
                return None;
            }
            Some(id)
        };
        if fresh {
            current()?;
            let Some(checked) = chain::budget(platform, &client, dir, &p.cwd, &p.items) else {
                return Some(
                    json!({"success":false,"data":data,"error":"容量未知，未创建线程。请核对 ~/.macaron/context-budget.json 与目标模型、提供方和显式 model_context_window，详见 restore --help。归档保留。"}),
                );
            };
            let (budget, needed, limit) = &checked;
            data["capacity"] = json!({"upperBound":needed,"limit":limit});
            if needed > limit {
                return Some(
                    json!({"success":false,"data":data,"error":"上下文容量超限，未创建线程。请核对预算、窗口和压缩阈值，或选择容量足够的模型。归档保留。"}),
                );
            }
            if !client.restore_trust_safe(&p.cwd) {
                data["prepared"] = json!(false);
                return Some(json!({"success":false,"data":data,"error":trust_warning}));
            }
            start();
            let manifest = if receive {
                let v = self
                    .replica
                    .verify(platform, dir, restore_purpose(include))?;
                if v.selection != p.selection {
                    return None;
                }
                let (store, remote) = self.replica.open(platform, dir)?;
                if remote.is_some() {
                    return None;
                }
                let bytes = succession::receive(
                    platform,
                    dir,
                    &v,
                    &single::closure(&store, &v.project, &v.member, &v.data)?,
                )?;
                current()?;
                Some(bytes)
            } else {
                None
            };

            let mut staged = None;
            if let NativeMode::ProjectWrite(_, _, Some(group)) = mode {
                group.remember(platform, self.host, &p.binding["project"])?;
                if group.choice.is_some() {
                    staged = Some(dir.join(format!("primary-{}.scope", p.key)));
                }
            }
            // A standalone restore scope is treated as a broken registration.
            // Keep the choice scope private until the registration exists.
            let scope_path = reservation.with_extension("scope");
            let scope = json!([p.proof.version, self.replica.thread]);
            if let Some(path) = &staged {
                let tmp = path.with_extension(format!("{}.stage", Uuid::new_v4()));
                if !(platform.files.absent)(path).ok()? {
                    (platform.files.ensure_file)(path).ok()?;
                }
                persist(platform, &tmp, &scope)?;
                (platform.files.publish_record)(&tmp, path).ok()?;
                ((platform.files.read_setup)(path).ok()? == scope).then_some(())?;
            } else {
                persist(platform, &scope_path, &scope)?;
            }
            route.reserve(platform, &reservation, &intent, manifest)?;
            if let Some(path) = staged {
                (platform.files.absent)(&scope_path).ok()?.then_some(())?;
                (platform.files.publish_record)(&path, &scope_path).ok()?;
                ((platform.files.read_setup)(&scope_path).ok()? == scope).then_some(())?;
            }
            let mut write = || {
                current()?;
                let (id, policy) = client
                    .start_checked(
                        &p.cwd,
                        Some(&p.project),
                        &p.binding["project"]["roots"],
                        Some((&budget.model, &budget.provider)),
                    )
                    .ok()?;
                recovery::check_new_target(&id, self.replica.thread, &route)?;
                data["targetPolicy"] = policy;
                persist(platform, &created, &json!(id.0))?;
                verify_project(&client)?;
                current()?;
                if (platform.files.read_setup)(&reservation).ok()? != intent
                    || (platform.files.read_setup)(&created).ok()? != id.0
                    || !(platform.files.absent)(&receipt).ok()?
                    || !(platform.files.absent)(&handed).ok()?
                {
                    return None;
                }
                if !client.restore_trust_safe(&p.cwd)
                    || chain::budget(platform, &client, dir, &p.cwd, &p.items).as_ref()
                        != Some(&checked)
                    || recovery::inject(&client, &id, &p.items).is_none()
                {
                    return None;
                }
                persist(platform, &receipt, &json!([intent, id.0]))?;
                Some(())
            };
            if write().is_none() {
                return Some(frozen());
            }
        }
        let Some(id) = ready() else {
            return Some(frozen());
        };
        let valid = |c: &T, owned| {
            current()?;
            verify_project(c)?;
            check(c, &id, owned)?;
            (ready()?.0 == id.0).then_some(())
        };
        if valid(&client, fresh).is_none() {
            return Some(pause("目标有新增、活动写入或身份无法核实。"));
        }
        if recovery::listed(&client, &id).is_none() {
            return Some(pause("目标归档或列表状态不可核实。"));
        }
        if !legacy {
            let link = recovery::Link::for_intent(&id, intent["key"].as_str()?, &intent);
            let committed = !(platform.files.absent)(&handed).ok()?;
            let multiple = || pause("同一关联键对应多个目标，已冻结写入，请核对原目标。");
            let present = match link.inspect(&client) {
                Ok(value) => value,
                Err(recovery::LinkError::MultipleTargets) => return Some(multiple()),
                Err(recovery::LinkError::Unknown) => {
                    return Some(pause("关联载荷、归属或分页无法核实。"));
                }
            };
            if committed {
                if !present
                    || (platform.files.read_setup)(&handed).ok() != Some(json!(link.payload))
                {
                    return Some(frozen());
                }
            } else {
                // Only acquire a writer for an explicitly confirmed unfinished handoff.
                // notLoaded alone says nothing about writers in other processes.
                if !fresh {
                    if !client.restore_trust_safe(&p.cwd) {
                        return Some(pause(trust_warning));
                    }
                    start();
                    let Ok(resumed) = client.restore_rpc(
                        "thread/resume",
                        json!({"threadId":id.0,"projectId":p.project,"cwd":p.cwd,"runtimeWorkspaceRoots":p.binding["project"]["roots"]}),
                    ) else {
                        return Some(pause("无法独占目标，请先释放会话。"));
                    };
                    if resumed["runtimeWorkspaceRoots"] != p.binding["project"]["roots"]
                        || !recovery::unchanged(&resumed["thread"], &id, &p.project, &p.cwd, true)
                    {
                        return Some(pause("目标已有变化，停止交接。"));
                    }
                }
                if recovery::listed(&client, &id).is_none() {
                    return Some(frozen());
                }
                let mismatch = |client: &T, expected| match link.inspect(client) {
                    Err(recovery::LinkError::MultipleTargets) => Some(multiple()),
                    Ok(value) if value == expected => None,
                    _ => Some(frozen()),
                };
                if let Some(error) = mismatch(&client, present) {
                    return Some(error);
                }
                if valid(&client, true).is_none() || !(platform.files.absent)(&handed).ok()? {
                    return Some(frozen());
                }
                if !present && link.add(&client).is_none() {
                    return Some(pause("关联结果未知，请重新确认并复核。"));
                }
                if let Some(error) = mismatch(&client, true) {
                    return Some(error);
                }
                if valid(&client, true).is_none() {
                    return Some(frozen());
                }
                persist(platform, &handed, &json!(link.payload))?;
                client.close();
                let Some(reopened) = connect() else {
                    return Some(pause("关联已记录，独立重连失败，请重新核验。"));
                };
                client = reopened;
                if let Some(error) = mismatch(&client, true) {
                    return Some(error);
                }
                if valid(&client, false).is_none()
                    || (platform.files.read_setup)(&handed).ok() != Some(json!(link.payload))
                {
                    return Some(frozen());
                }
            }
        } else if !(platform.files.absent)(&handed).ok()? {
            return Some(frozen());
        }
        let Some(listed) = recovery::listed(&client, &id) else {
            return Some(pause("目标归档或列表状态不可核实。"));
        };
        if valid(&client, false).is_none() {
            return Some(frozen());
        }
        save_mapping()?;
        data["listed"] = json!(listed);
        data["association"] = json!(if legacy { "legacyReadOnly" } else { "verified" });
        data["targetThreadId"] = json!(id.0);
        data["prepared"] = json!(true);
        data["reused"] = json!(!fresh);
        data["discovery"] = json!("readById");
        Some(json!({"success":true,"data":data}))
    }
}

// Handoff requires an empty native turn list. Injected context has no visible turns.
fn continuation_status(turns: &Value, id: &str) -> Option<&'static str> {
    let mut matching = turns.as_array()?.iter().filter(|t| t["id"] == id);
    let t = matching.next()?;
    if matching.next().is_some()
        || !t["items"]
            .as_array()?
            .iter()
            .any(|i| i["type"] == "userMessage")
    {
        return None;
    }
    match t["status"].as_str()? {
        "failed" if t["error"]["codexErrorInfo"] == "contextWindowExceeded" => Some("rejected"),
        "completed"
            if t["error"].is_null()
                && t["items"].as_array()?.iter().any(|i| {
                    i["type"] == "agentMessage"
                        && i["text"].as_str().is_some_and(|v| !v.trim().is_empty())
                }) =>
        {
            Some("completed")
        }
        _ => None,
    }
}

#[test]
fn continuation_requires_unique_user_turn_and_structured_result() {
    let failed = json!({"id":"requested","items":[{"type":"userMessage"}],"status":"failed","error":{"codexErrorInfo":"contextWindowExceeded"}});
    let classify = |turn: Value| continuation_status(&json!([turn]), "requested");
    assert_eq!(classify(failed.clone()), Some("rejected"));
    assert_eq!(
        continuation_status(&json!([failed, failed]), "requested"),
        None
    );
    for (key, value) in [
        ("error", json!({"message":"contextWindowExceeded"})),
        ("error", json!({"codexErrorInfo":"other"})),
        ("error", Value::Null),
        ("status", json!("inProgress")),
        ("status", json!("completed")),
        ("id", json!("other")),
        ("items", json!([{"type":"agentMessage","text":"rejected"}])),
    ] {
        let mut uncertain = failed.clone();
        uncertain[key] = value;
        assert_eq!(classify(uncertain), None);
    }
    let mut done = failed;
    done["status"] = json!("completed");
    done["error"] = Value::Null;
    assert_eq!(classify(done.clone()), None);
    done["items"] =
        json!([{"type":"userMessage"},{"type":"agentMessage","text":"contextWindowExceeded"}]);
    assert_eq!(classify(done), Some("completed"));
}
