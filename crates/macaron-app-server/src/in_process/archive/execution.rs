use super::*;
pub(super) fn execute(
    req: &Request,
    guard: &mut Option<fs::File>,
    decide: impl FnOnce(&Notice) -> Decision,
    warn: impl Fn(&str),
) -> Option<Value> {
    let platform = req.platform?;
    let publish = matches!(
        req.command,
        "backup" | "project archive" | "project unarchive"
    );
    let verify = req.command == "verify";
    let list = matches!(req.command, "snapshot list" | "thread list");
    for (name, values) in &req.options {
        match *name {
            "json" | "non-interactive" => (),
            "confirm" | "offline-read" | "allow-image" | "dry-run" if publish => (),
            "project" | "thread" | "snapshot" if verify && values.len() == 1 => (),
            _ if verify => return None,
            "project" | "limit" | "cursor" | "title" | "since" | "until" if list => (),
            "dataset" | "project" | "from"
                if matches!(req.command, "thread read" | "thread turns" | "thread items")
                    && !req.options.contains_key("replica") => {}
            "project" | "from" if req.command == "thread search" => (),
            "project" if publish && !values.is_empty() => (),
            "redaction" if publish && matches!(values.as_slice(), ["mask" | "original"]) => (),
            "compare" if req.command == "thread read" && !req.options.contains_key("replica") => (),
            "replica" if req.command == "thread read" => (),
            "snapshot" | "revision" | "since" | "until" | "limit" | "cursor" if !publish => (),
            _ => return None,
        }
    }
    let home = crate::in_process::home_dir()?;
    let owner = (platform.files.effective_uid)();
    (platform.files.private_path)(&home, owner, true)?;
    let dir = home.join(".macaron");
    let path = dir.join("local.json");
    (platform.files.private_path)(&dir, owner, true)?;
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if publish && dir.join("setup.json").symlink_metadata().is_ok() {
        return configured(req, &home);
    }
    if publish && req.options.get("project").is_none_or(|ids| ids.len() != 1) {
        return None;
    }
    if req.options.contains_key("confirm")
        || req.options.contains_key("offline-read")
        || req
            .options
            .get("redaction")
            .is_some_and(|v| v[0] == "original")
    {
        return None;
    }
    // Provisioners take the exclusive directory lock before changing grants.
    let mode = if publish {
        LockMode::Exclusive
    } else {
        LockMode::Shared
    };
    let lock = (platform.files.try_directory_lock)(&dir, mode)?;
    if !publish {
        *guard = Some(lock);
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if !publish && dir.join("setup.json").symlink_metadata().is_ok() {
        if req.command == "thread search" && !req.options.contains_key("snapshot") {
            return macaron_runtime::query::offline::search(
                platform,
                &dir,
                None,
                &history::query(req),
            );
        }
        if req.command != "snapshot list" && !req.options.contains_key("snapshot") {
            return None;
        }
        if let Some(root) = req.options.get("replica") {
            let source = macaron_runtime::restore::Replica {
                connection: req.connection.clone(),
                root: Path::new(root[0]),
                snapshot: req.options.get("snapshot")?[0],
                thread: req.positional[0],
            };
            if req
                .options
                .get("revision")
                .is_some_and(|v| v != &[source.snapshot])
            {
                return None;
            }
            let (history, sync, device, media) = source.read_media(platform, &dir)?;
            let mut value = detail(history, source.thread, source.snapshot, &sync, device)?;
            if req.options.contains_key("json") && media != json!([]) {
                value["data"]["versions"][0]["resources"] = media;
            }
            return Some(value);
        }
        if verify {
            return macaron_runtime::query::offline::fixed(
                platform,
                &dir,
                &history::query(req),
                |view, _, _, _| verify_report(req, view),
            );
        }
        if !list {
            return macaron_runtime::query::offline::fixed(
                platform,
                &dir,
                &history::query(req),
                |view, c, device, epoch| render(req, view, c, device, Some(epoch)),
            );
        }
        return macaron_runtime::query::offline::read_project(
            platform,
            &dir,
            req.options.get("project").map(|p| p[0]),
            |view, c, device, epoch| {
                if req
                    .options
                    .get("project")
                    .is_some_and(|ids| ids.iter().any(|id| c["syncId"] != *id))
                {
                    return None;
                }
                let report = render(req, view, c, device, Some(epoch))?;
                if report["data"]["gaps"]
                    .as_array()
                    .is_some_and(|g| g.iter().any(|x| x["reason"] == "unavailable"))
                {
                    return None;
                }
                Some(report)
            },
        );
    }
    if req.options.contains_key("replica") {
        return None;
    }
    legacy_only(&dir)?;
    (platform.files.private_path)(&path, owner, false)?;
    let raw = fs::read(&path).ok()?;
    let c: Value = serde_json::from_slice(&raw).ok()?;
    validate_config(&c, &raw)?;
    let dataset = c["dataset"].as_str()?;
    let sync = c["syncId"].as_str()?;
    let project = c["nativeProject"].as_str()?;
    let target = c["target"].as_str()?;
    let threads = ids(&c["threads"])?;
    let images = ids(&c["inlineImages"])?;
    if publish {
        if req.options.get("project")?[0] != sync {
            return None;
        }
    } else if (!list
        && !verify
        && req.command != "thread search"
        && !threads.contains(req.positional.first()?))
        || (req.command != "snapshot list" && req.options.get("snapshot")?.len() != 1)
    {
        return None;
    }
    let root = Path::new(target);
    let state = dir.join("identity");
    let separate = |a: &Path, b: &Path| !(platform.files.overlap)(a, b);
    if !separate(root, &dir) {
        return None;
    }
    (platform.files.private_path)(root, owner, true)?;
    (platform.files.private_path)(&state, owner, true)?;
    let source = crate::in_process::codex_home(&home);
    if !source.is_absolute() || !separate(root, &source) || !separate(&dir, &source) {
        return None;
    }
    if publish {
        (platform.files.private_path)(&source, owner, true)?;
    }
    let current = || {
        (platform.files.private_path)(&path, owner, false).is_some()
            && fs::read(&path).ok().as_ref() == Some(&raw)
    };
    let collect = || {
        let client = crate::in_process::projects::launch(
            req,
            &source,
            macaron_core::provider::Access::Restricted(&threads),
        )?;
        let capture = match client.capture(&[capture::Scope {
            project,
            known: &threads,
        }]) {
            Ok(capture) => capture,
            Err(capture::Gap::EmptyProject(probe)) => {
                let reason = match probe.as_deref() {
                    None => "已知会话元数据可读，但未列出",
                    Some(capture::Gap::Attached) => "已知会话为不支持的附属线程",
                    Some(capture::Gap::WrongIdentity) => "已知会话归属冲突",
                    Some(_) => "已知会话元数据无法核实，请检查权限与服务",
                };
                return Some(Err(
                    json!({"success":false,"data":{"projectId":sync,"threads":0,"complete":false,"enumeration":"unknown","published":false},"error":format!("本机所选项目观察到 0 条，覆盖未知，未发布。{reason}。")}),
                ));
            }
            Err(gap) => {
                match gap {
                    capture::Gap::Attached => warn("附属持久线程不支持，已停止采集。"),
                    _ => warn("本机项目归属、权限或历史无法确认，已停止采集。"),
                }
                return None;
            }
        };
        if capture
            .iter()
            .flat_map(|p| &p.threads)
            .any(|h| h.archived.is_none())
        {
            warn("已知会话未列出，覆盖未知，已停止发布。");
            return None;
        }
        drop(client);
        if !current() {
            return None;
        }

        Some(Ok(capture))
    };
    let blank = empty(platform, root, owner)?;
    let new = empty(platform, &state, owner)?;
    let identity = platform.open(&state).ok()?;
    let mut store = platform.open(root).ok()?;
    let mut initial = None;
    let device = if new {
        if !publish || !blank || dir.join("comparison").symlink_metadata().is_ok() {
            return None;
        }
        initial = Some(match collect()? {
            Ok(c) => c,
            Err(report) => return Some(report),
        });
        Device::initialize(identity).ok()?
    } else {
        Device::open(identity).ok()?
    };
    let bound = || backup::Scope {
        dataset,
        device: device.source().id(),
        sync_id: sync,
        native_project: project,
        threads: &threads,
    };
    let scope = bound();
    if !publish {
        let view = Published::new(&store, scope, &images, &current);
        if verify {
            return verify_report(req, &view);
        }
        let report = render(req, &view, &c, device.source().id(), None)?;
        return current().then_some(report);
    }

    let comparison = key(
        platform,
        &dir,
        owner,
        new,
        &json!([scope.device, dataset, target, sync, project]),
    )?;
    let expected = match macaron_runtime::repository::versions(&store, &scope) {
        Ok(v) => Some(v.len() as u64),
        Err(backup::Error::Storage(storage::Error::Missing)) => None,
        _ => return None,
    };
    let capture = match initial {
        Some(c) => c,
        None => match collect()? {
            Ok(c) => c,
            Err(report) => return Some(report),
        },
    };
    let mut cancelled = false;
    let result = backup::publish(
        platform,
        &mut store,
        backup::Request {
            scope: bound(),
            device: &device,
            destination: target,
            snapshot: Uuid::new_v4(),
            comparison_key: &comparison,
            expected,
        },
        capture.first()?,
        &mut NoFiles,
        |e| e.position.kind == Kind::Inline && images.contains(&e.position.thread.as_str()),
        |notice| {
            let action = decide(notice);
            cancelled = action == Decision::Cancel;
            if current() {
                action
            } else {
                Decision::Cancel
            }
        },
    );
    if matches!(result, Err(backup::Error::Cancelled)) {
        let error = if cancelled {
            "已取消备份，未发布快照。"
        } else {
            "授权已变化，已停止备份，未发布快照。"
        };
        return Some(json!({"success":false,"error":error,"data":{"published":false}}));
    }
    let result = result.ok()?;
    let mut results = vec![];
    let mut total = 0usize;
    for (thread, reason) in &result.skipped {
        results.push(json!({"threadId":thread,"projectId":sync,"success":false,
            "error":format!("未备份：{reason:?}")}));
    }
    if let Some(v) = &result.version {
        for t in threads
            .iter()
            .filter(|t| !result.skipped.iter().any(|(id, _)| id == **t))
        {
            if !current() {
                return None;
            }
            let grant = macaron_runtime::repository::locate(&store, &scope, v, t).ok()?;
            let reader::Pin::Receipt(pin) = grant.pin else {
                return None;
            };
            let copy = macaron_runtime::redaction::reopen(&store, &pin, &grant.source).ok()?;
            let count = copy.masked_count();
            total = total.checked_add(count)?;
            results.push(json!({"threadId":t,"projectId":sync,"success":true,"published":true,
                "direction":"publish","queryOnly":count>0,"maskedCount":count,"restorable":if count>0{Some(false)}else{None}}));
        }
    }
    let mut report = json!({
        "success":result.exit_code()==0,"results":results,
        "data":{"projects":1,"threads":threads.len(),"changed":result.changed,
                "skipped":result.skipped.len(),"redacted":total>0,"maskedCount":total}
    });
    if let Some(v) = result.version {
        report["data"]["snapshotId"] = json!(v.snapshot)
    } else {
        report["data"]["published"] = json!(false);
    }
    if !result.skipped.is_empty() {
        report["error"] = json!("有会话未备份，请检查授权、历史完整性和媒体支持。");
    }
    Some(report)
}

fn verify_report(req: &Request, view: &Published<'_>) -> Option<Value> {
    let snapshot = req.options.get("snapshot")?[0];
    let thread = req.options.get("thread").map(|v| v[0]);
    let project = req.options.get("project").map(|v| v[0]);
    let results = view.verify(snapshot, project, thread)?;
    let complete = results.iter().all(|r| r["success"] == true);
    Some(json!({
        "success":complete,
        "data":{"scope":if thread.is_some(){"thread"}else{"snapshot"},
            "snapshotId":snapshot,"complete":complete,"checks":results.len()},
        "results":results
    }))
}
