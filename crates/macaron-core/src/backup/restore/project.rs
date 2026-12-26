//! Project selection is read-only. Each write consumes an existing single-item
//! confirmation under the same home/config locks as the project preview.
use super::*;
use std::collections::BTreeMap;

pub struct ProjectRestore<'a> {
    /// Trusted caller's optional restriction on full-history access. Never
    /// derive this from the replica. Project metadata access is independent.
    pub source_scope: Option<&'a Scope<'a>>,
    pub home: &'a Path,
    pub host: &'a Path,
    pub root: &'a Path,
    pub from_default: bool,
    pub device: Option<&'a str>,
    pub project: Option<&'a str>,
    pub snapshot: Option<&'a str>,
    pub map: &'a [Pair<'a>],
}

struct Selection {
    catalog: Catalog,
    snapshot: Snapshot,
    index: usize,
}

impl ProjectRestore<'_> {
    fn select(&self, config: &Value) -> Option<Selection> {
        private(self.root).ok()?;
        ensure_files(self.root).ok()?;
        let dir = self.home.join(".macaron");
        let remote = if config["target"].as_str().map(Path::new) == Some(self.root) {
            crate::remote::Store::configured(config).ok()?
        } else {
            None
        };
        let (store, root) = if let Some(g) = &remote {
            if !crate::remote::identical(
                &Local::open(self.root).ok()?,
                &Local::open(g.view()).ok()?,
            ) {
                return None;
            }
            let store = if let Some(id) = self.snapshot {
                g.snapshot(id, &dir, config)?
            } else {
                let (mut local, _guard) = g.device(Uuid::parse_str(self.device?).ok()?).ok()?;
                local.attach(&dir, config).ok()?;
                local
            };
            (store, g.view())
        } else {
            (Local::repository(self.root, &dir)?, self.root)
        };
        let dataset = config["dataset"].as_str()?;
        let (key, bytes_expected) = metadata_key(dataset)?;
        let r = store.read_ref("repository").ok()?;
        if r.version != 1 || r.object != key || store.get(&key).ok()? != bytes_expected {
            return None;
        }
        let project = self.project.or(self.map.first().map(|m| m.0));
        if self.map.iter().any(|m| Some(m.0) != project) {
            return None;
        }
        let mut selection = None;
        // Local has no index of devices. Names are only discovery hints.
        // Reopen the hashed reference and validate its entire catalog.
        for entry in std::fs::read_dir(root).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let name = name.to_str()?;
            if !name.starts_with("ref-") {
                continue;
            }
            ensure_file(&entry.path()).ok()?;
            if name == format!("ref-{:x}", Sha256::digest("repository")) {
                continue;
            }
            let raw = std::fs::read(entry.path()).ok()?;
            let data = match &store.codec {
                Some(codec) => codec.decode(name, &raw).ok()?,
                None => raw,
            };
            let hint: Value = serde_json::from_slice(&data).ok()?;
            let reference = hint["name"].as_str()?;
            let file = format!("ref-{:x}", Sha256::digest(reference));
            let expected = store
                .codec
                .as_ref()
                .map_or_else(|| file.clone(), |c| c.address(&file));
            if name != expected {
                return None;
            }
            let id = reference.strip_prefix("device:")?.split_once(':')?.0;
            if self.device.is_some_and(|s| s != id) {
                continue;
            }
            let device = Uuid::parse_str(id).ok()?;
            let head = store.read_ref(reference).ok()?;
            let c: Catalog = decode(&store.get(&head.object).ok()?).ok()?;
            let scope = Scope {
                dataset,
                device,
                sync_id: &c.sync_id,
                native_project: &c.native_project,
                threads: &["selection"],
            };
            if scope.name().ok()? != reference {
                return None;
            }
            let mut catalog = catalog_at(&store, &scope, &head).ok()?;
            if project.is_some_and(|p| p != catalog.sync_id) {
                continue;
            }
            let index = match self.snapshot {
                Some(s) => match catalog.versions.iter().position(|v| v.snapshot == s) {
                    Some(i) => i,
                    None => continue,
                },
                None => catalog.versions.len().checked_sub(1)?,
            };
            if selection.is_some() {
                return None;
            }
            let mut verified = |i: usize| -> Option<Snapshot> {
                let v = catalog.versions[i].clone();
                let proof: Completion = decode(&store.get(&marker(&v.snapshot)).ok()?).ok()?;
                let tail = catalog.versions.split_off(i + 1);
                let prefix = bytes(&catalog).ok()?;
                catalog.versions.extend(tail);
                if proof.version != v
                    || proof.sync != catalog.sync_id
                    || proof.native != catalog.native_project
                    || proof.generation != i + 1
                    || ObjectRef::seal(&prefix) != proof.catalog
                    || store.get(&proof.catalog.key()).ok()? != prefix
                {
                    return None;
                }
                load(&store, &scope, &v).ok()
            };
            let snapshot = verified(index)?;
            let mut selected_index = index;
            let snapshot = if self.snapshot.is_none()
                && index > 0
                && snapshot.publication == Some(Publication::Mask)
            {
                if let Some(other) = verified(index - 1).filter(|other| {
                    pair_matches(&snapshot, other, Publication::Original)
                        && other
                            .members
                            .iter()
                            .all(|m| m.original.is_some() && m.masked == 0)
                }) {
                    selected_index = index - 1;
                    other
                } else {
                    snapshot
                }
            } else {
                snapshot
            };
            if snapshot
                .members
                .iter()
                .any(|m| Uuid::parse_str(&m.thread).is_err())
                || !clean(&c.sync_id)
            {
                return None;
            }
            if snapshot.publication.is_none() || snapshot.project.archived == Some(true) {
                return None;
            }
            selection = Some(Selection {
                catalog,
                snapshot,
                index: selected_index,
            });
        }
        if remote.is_some_and(|g| !g.still_current()) {
            return None;
        }
        selection
    }
}

fn metadata_key(dataset: &str) -> Option<(Key, Vec<u8>)> {
    Some(crate::local::checks::metadata(
        Uuid::parse_str(dataset).ok()?,
    ))
}

type Inventory = BTreeMap<String, String>;
fn inventory<T: Transport>(
    client: &Client<T>,
    host: &Path,
    project: &str,
    roots: &Value,
) -> Option<Inventory> {
    project_matches(project, roots, |cursor| {
        client.projects(host.to_str()?, 100, cursor).ok()
    })?;
    let mut rows = Inventory::new();
    for archived in [false, true] {
        let mut args = json!({"projectId":project,"archived":archived,"modelProviders":[],"sourceKinds":crate::capture::SOURCES,"limit":50});
        let mut cursors = HashSet::new();
        loop {
            let page = client.inspect("thread/list", args.clone()).ok()?;
            let data = page["data"].as_array()?;
            for row in data {
                let id = row["id"].as_str()?;
                if id.is_empty()
                    || row["projectId"] != project
                    || !row["attachedToThreadId"].is_null()
                    || rows
                        .insert(
                            id.into(),
                            digest(json!([
                                archived,
                                row["updatedAt"],
                                row["cwd"],
                                row["status"]
                            ])),
                        )
                        .is_some()
                {
                    return None;
                }
            }
            match page.get("nextCursor")? {
                Value::Null => break,
                Value::String(s)
                    if !s.is_empty()
                        && !data.is_empty()
                        && cursors.len() < 10000
                        && cursors.insert(s.clone()) =>
                {
                    args["cursor"] = json!(s)
                }
                _ => return None,
            }
        }
    }
    Some(rows)
}

// None is unverified evidence. A missing list member never supplies a deletion.
fn blocked(
    deleted: Option<bool>,
    present: bool,
    own: bool,
    other_version: bool,
) -> Option<&'static str> {
    match deleted {
        None => Some("deletionUnknown"),
        Some(true) => Some("deleted"),
        Some(false) if present || other_version => Some("relationshipUnknown"),
        Some(false) if own => Some("localMissing"),
        _ => None,
    }
}

impl ProjectRestore<'_> {
    fn item<'a>(&'a self, local: &Path, snapshot: &'a str, thread: &'a str) -> Restore<'a> {
        Restore {
            // One receipt identity for the configured repository, even when
            // explicitly selected. The project token still binds the spelling.
            from_default: self.root == local,
            home: self.home,
            host: self.host,
            map: self.map,
            replica: Replica {
                root: self.root,
                snapshot,
                thread,
            },
        }
    }
    pub fn execute<T: Transport>(
        &self,
        answers: &[(&str, &str)],
        dry: bool,
        mut connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        let dir = self.home.join(".macaron");
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let local = configured_root(self.home)?;
        if (self.from_default && local != self.root)
            || (local != self.root && overlap(&local, self.root))
            || overlap(self.host, self.root)
            || overlap(&dir, self.root)
        {
            return None;
        }
        let selected = self.select(&config)?;
        let s = &selected.snapshot;
        let versions = &selected.catalog.versions;
        let v = &versions[selected.index];
        if self.source_scope.is_some_and(|scope| {
            scope.dataset != v.dataset
                || scope.device.to_string() != v.device
                || scope.sync_id != s.sync_id
                || scope.native_project != s.native_project
        }) {
            return None;
        }
        let sources = s.project.roots.as_ref()?;
        let own = config["device"] == v.device;
        let mut data = json!({"snapshotId":v.snapshot,"sourceDevice":v.device,"dataset":v.dataset,"projectId":s.sync_id,"sourceRoots":sources,"skipped":s.skipped,"baselineAdvanced":false,"warning":"仅核对所选 Local 仓库，未核对远端后续删除或变化。"});
        if self.root == local && (config.get("git").is_some() || config.get("s3").is_some()) {
            data["storage"] = json!(if config.get("git").is_some() {
                "git"
            } else {
                "s3"
            });
            data["warning"] = json!("按选定远端来源复核，访问失败或版本变化时停止写入。");
        }
        if let [source] = sources.as_slice() {
            data["recommendedRoot"] = json!(source)
        }
        let Some(mapping) = mapping(&dir, &config, v, &s.sync_id, sources, self.map) else {
            return Some(
                json!({"success":false,"data":data,"error":"请用 --map 逐根核对已绑定目标。"}),
            );
        };
        let row = &mapping.row;
        data["mappings"] = json!(mapping.pairs);
        data["previousMappings"] = mapping.previous["pairs"].clone();
        let project = row["nativeProject"].as_str()?;
        let binding = offline::scope(&dir, row["syncId"].as_str()?)?;
        if binding["project"] != *row || (own && row["syncId"] != s.sync_id) {
            return None;
        }
        private(self.host).ok()?;
        let scan = |mut client: Client<T>| {
            let list = inventory(&client, self.host, project, &row["roots"]);
            client.close();
            list
        };
        let existing = scan(connect()?)?;
        data["targetProject"] = json!(project);
        data["targetRoots"] = row["roots"].clone();
        if let [source] = sources.as_slice() {
            data["targetRoot"] = json!(mapping.pairs.get(source)?);
        }
        data["localCount"] = json!(existing.len());
        let mut results = Vec::new();
        let mut actions = Vec::new();
        let expected_head = json!(ObjectRef::seal(&bytes(&selected.catalog).ok()?));
        for m in &s.members {
            let id = &m.thread;
            let mut result = json!({"threadId":id,"prepared":false});
            let item = self.item(&local, &v.snapshot, id);
            let mut decide = || -> Option<&'static str> {
                Uuid::parse_str(id).ok()?;
                if self
                    .source_scope
                    .is_some_and(|scope| !scope.threads.contains(&id.as_str()))
                {
                    return Some("sourceDenied");
                }
                let mut prior = false;
                for other in versions.iter().filter(|o| o.snapshot != v.snapshot) {
                    let replica = self.item(&local, &other.snapshot, id).replica;
                    let path = dir.join(format!("restore-{}", replica.operation_key(other)));
                    prior |= !absent(&path).ok()?;
                }
                // Current Local format has no deletion records. M4 owns ingestion.
                if let Some(reason) = blocked(Some(false), existing.contains_key(id), own, prior) {
                    return Some(reason);
                }
                if m.info.archived == Some(true) {
                    return Some("archived");
                }
                if m.original.is_none() {
                    return Some("queryOnly");
                }
                let Some(plan) = item.plan(&dir) else {
                    return Some(if item.replica.verify(&dir, Purpose::Restore).is_none() {
                        "missingOrUnverifiedSource"
                    } else {
                        "unsupportedContentOrMapping"
                    });
                };
                if plan.project != project
                    || plan.binding != binding
                    || plan.pin != json!([plan.identity, expected_head])
                {
                    return None;
                }
                // Read-only media has no native action, whether or not the
                // user has already granted access to this replica.
                if plan.items.as_array()?.is_empty() {
                    result["preview"] = plan.preview;
                    result["preview"]["newThread"] = json!(false);
                    return Some("archiveOnly");
                }
                if plan.sensitive {
                    return Some("risk");
                }
                let report = item.native::<T>(&dir, &[], false, || None, true)?;
                if report["data"]["frozen"] == true {
                    return Some("frozen");
                }
                result["preview"] = report["data"].clone();
                let mut permits = report["confirmations"]
                    .as_array()?
                    .iter()
                    .filter(|q| q["subject"] == "restore");
                let token = permits.next()?["id"].as_str()?;
                if permits.next().is_some() {
                    return None;
                }
                actions.push((results.len(), token.to_owned()));
                Some(if report["data"]["newThread"] == true {
                    "prepare"
                } else {
                    "verifyExisting"
                })
            };
            result["decision"] = json!(decide().unwrap_or("unverified"));
            results.push(result);
        }
        if existing != scan(connect()?)?
            || bytes(&self.select(&config)?.catalog).ok()? != bytes(&selected.catalog).ok()?
        {
            return None;
        }
        let complete = actions.len() == results.len() && s.skipped == 0;
        let key = digest(json!(["project-restore", s.sync_id, v.device, v.dataset]));
        let token = digest(json!([
            &key,
            epoch(&dir, &key)?,
            self.source_scope,
            self.snapshot,
            self.project,
            self.device,
            self.from_default,
            self.map,
            binding,
            existing,
            data,
            results,
            actions
        ]));
        let mut report = json!({"success":false,"data":data,"results":results});
        if !complete {
            report["error"] = json!("部分会话无法恢复，请逐项核对决定和未覆盖数量。");
        }
        if dry || actions.is_empty() {
            report["success"] = json!(dry && complete && answers.is_empty());
            return Some(report);
        }
        if answers.is_empty() {
            report["confirmations"] = json!([{"id":token,"subject":"restoreProject","question":"确认准备合格缺项并复核原目标？必要时独占未交接线程并补关联，已有回执不重复注入。跳过项不写入，不授权阅读。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            return Some(report);
        }
        let [(answer, choice)] = answers else {
            return None;
        };
        if *answer != token || !matches!(*choice, "cancel" | "restore") {
            return None;
        }
        advance(&dir, &key)?;
        if *choice == "cancel" {
            report["error"] = json!("已取消项目恢复。");
            return Some(report);
        }
        let mut ok = complete;
        let mut created = HashSet::<String>::new();
        for (index, permit) in actions {
            let result = &mut report["results"][index];
            let member = &s.members[index];
            let current = self.select(&config).is_some_and(|now| {
                now.catalog.versions == *versions && now.index == selected.index
            }) && connect().and_then(scan).is_some_and(|mut now| {
                now.retain(|id, _| !created.contains(id));
                now == existing
            });
            let response = current
                .then(|| {
                    self.item(&local, &v.snapshot, &member.thread).native(
                        &dir,
                        &[(&permit, "restore")],
                        false,
                        &mut connect,
                        true,
                    )
                })
                .flatten();
            if let Some(r) = response.as_ref().filter(|r| r["success"] == true) {
                result["association"] = r["data"]["association"].clone();
                result["listed"] = r["data"]["listed"].clone();
                result["prepared"] = json!(true);
                result["targetThreadId"] = r["data"]["targetThreadId"].clone();
                result["reused"] = r["data"]["reused"].clone();
                if result["reused"] == false {
                    created.insert(result["targetThreadId"].as_str()?.to_owned());
                }
            } else {
                if let Some(r) = response {
                    result["frozen"] = json!(r["data"]["frozen"] == true);
                    result["error"] = r["error"].clone();
                }
                result["decision"] = json!(if current {
                    "paused"
                } else {
                    "targetOrSourceChanged"
                });
                ok = false;
            }
        }
        if ok && !self.map.is_empty() {
            mapping.save(&dir)?;
        }
        report["success"] = json!(ok);
        Some(report)
    }
}

// macOS/Linux/Windows share the same eligibility and refusal decisions.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verified_deletion_and_uncertainty_stop_only_the_affected_member() {
        let decisions =
            [Some(true), None, Some(false)].map(|evidence| blocked(evidence, false, false, false));
        assert_eq!(decisions, [Some("deleted"), Some("deletionUnknown"), None]);
        assert_eq!(
            blocked(Some(false), false, true, false),
            Some("localMissing")
        );
        assert_eq!(
            blocked(Some(false), true, false, false),
            Some("relationshipUnknown")
        );
        assert_eq!(
            blocked(Some(false), false, false, true),
            Some("relationshipUnknown")
        );
    }
}
