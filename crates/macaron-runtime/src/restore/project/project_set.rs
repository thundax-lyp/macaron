use super::*;

impl ProjectRestore<'_> {
    fn paired_projects(
        &self,
        ids: &[&str],
        selected: &BTreeMap<String, Selection>,
        dir: &Path,
        local: &Path,
        config: &Value,
    ) -> Option<bool> {
        // Preserve the ordinary project-set workflow unless an in-scope
        // member has a prior handoff in the other selected project.
        let linked = |from: &Selection, to: &Selection| {
            from.catalog.versions.iter().any(|v| {
                to.snapshot.members().iter().any(|m| {
                    let key = association_key(v, &m.thread);
                    (self.platform.files.absent)(&dir.join(format!("restore-{key}"))).ok()
                        == Some(false)
                })
            })
        };
        Some(match ids {
            [a, b]
                if a != b
                    && self.snapshot.is_none()
                    && self.root == local
                    && config.get("git").is_none()
                    && config.get("s3").is_none() =>
            {
                let (a, b) = (selected.get(*a)?, selected.get(*b)?);
                linked(a, b) || linked(b, a)
            }
            _ => false,
        })
    }

    pub(super) fn run_projects<T: Native>(
        &self,

        ids: &[&str],
        maps: &[(&str, Option<&str>, &str)],
        answers: &[(&str, &str)],
        (dry, include): (bool, bool),
        mut connect: impl FnMut() -> Option<T>,
        started: &mut bool,
    ) -> Option<Value> {
        let platform = self.platform;
        let dir = self.home.join(".macaron");
        let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
        let local = configured_root(platform, self.home)?;
        if (self.from_default && local != self.root)
            || (local != self.root && (platform.files.overlap)(&local, self.root))
            || (platform.files.overlap)(self.host, self.root)
            || (platform.files.overlap)(&dir, self.root)
        {
            return None;
        }
        if ids.is_empty()
            && maps.is_empty()
            && (self.project.is_some() || !self.map.is_empty() || self.source_scope.is_some())
        {
            return self.apply(answers, dry, include, &mut connect, (None, None), started);
        }
        let list = self.discover(platform, &config)?;
        let mut selected = BTreeMap::new();
        let mut devices = HashSet::new();
        for row in list {
            let id = row.catalog.sync_id.clone();
            if !ids.is_empty() && !ids.contains(&id.as_str()) {
                continue;
            }
            devices.insert(row.catalog.versions[row.index].device.clone());
            if selected.insert(id, row).is_some() {
                return None;
            }
        }
        if devices.len() != 1
            || ids.iter().any(|id| !selected.contains_key(*id))
            || maps.iter().any(|m| !selected.contains_key(m.0))
        {
            return None;
        }
        let mut plans = vec![];
        let mut previews = vec![];
        let mut roots = HashSet::new();
        let groups: Vec<_> = selected
            .keys()
            .map(|id| {
                maps.iter()
                    .copied()
                    .filter(|m| m.0 == id)
                    .collect::<Vec<_>>()
            })
            .collect();
        let paired = self.paired_projects(ids, &selected, &dir, &local, &config)?;
        let counterpart = |id: &str| {
            if !paired {
                return None;
            }
            selected.values().find(|s| s.catalog.sync_id != id)
        };
        for (id, map) in selected.keys().zip(&groups) {
            let plan = ProjectRestore {
                connection: self.connection.clone(),
                project: Some(id),
                map,
                ..*self
            };
            if selected.len() == 1 && !ids.is_empty() {
                return plan.apply(answers, dry, include, &mut connect, (None, None), started);
            }
            let other = counterpart(id);
            let preview = plan.apply(&[], dry, include, &mut connect, (None, other), &mut false)?;
            if let Some(target) = preview["data"]["targetProject"].as_str() {
                if !roots.insert(target.to_owned()) {
                    return None;
                }
            }
            previews.push(preview);
            plans.push(plan);
        }
        if plans.len() == 1 {
            // Single implicit selection still binds the complete current scope.
            if !answers.is_empty() {
                return plans[0].apply(answers, dry, include, &mut connect, (None, None), started);
            }
            return previews.pop();
        }
        let scope_key = digest(json!(["restore-set", self.device, self.snapshot, ids]));
        let token = digest(json!([
            "restore-set",
            epoch(platform, &dir, &scope_key)?,
            ids.is_empty(),
            include,
            &previews
        ]));
        let moved = previews
            .iter()
            .any(|p| p["data"]["verifiedMoves"].as_u64().unwrap_or(0) > 0);
        let mut report = json!({"success":(dry||moved)&&previews.iter().all(|p|p["success"]==true),"data":{"projects":plans.len()},"results":previews});
        if dry {
            report["data"]["preview"] = json!(true);
        }
        if report["success"] != true {
            report["error"] = json!("请核对各项目映射、跳过项与恢复确认。")
        }
        for p in report["results"].as_array_mut()? {
            p.as_object_mut()?.remove("confirmations");
        }
        if dry || !previews.iter().any(|p| p["confirmations"].is_array()) {
            return answers.is_empty().then_some(report);
        }
        if answers.is_empty() {
            report["confirmations"] = json!([{"id":token,"subject":"restoreProjects","question":"确认逐项目恢复已核实的成员并保存已核实的目录映射？未绑定和受限项跳过。","options":[{"value":"restore","label":"确认恢复"},{"value":"cancel","label":"取消"}]}]);
            return Some(report);
        }
        if answers == [(token.as_str(), "cancel")] {
            advance(platform, &dir, &scope_key)?;
            report["error"] = json!("已取消恢复");
            return Some(report);
        }
        if answers != [(token.as_str(), "restore")] {
            return None;
        }
        advance(platform, &dir, &scope_key)?;
        *started = true;
        for (i, (plan, p)) in plans.iter().zip(&previews).enumerate() {
            if let Some(permit) = p["confirmations"][0]["id"].as_str() {
                report["results"][i] = plan
                    .apply(
                        &[(permit, "restore")],
                        false,
                        include,
                        &mut connect,
                        (None, counterpart(plan.project?)),
                        &mut false,
                    )
                    .unwrap_or_else(
                        || json!({"success":false,"error":"计划变化或执行中断，请重新预览。"}),
                    )
            }
        }
        report["success"] = json!(report["results"]
            .as_array()?
            .iter()
            .all(|p| p["success"] == true));
        if report["success"] == true {
            report.as_object_mut()?.remove("error");
        }
        Some(report)
    }
}
