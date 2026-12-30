//! Local-only identity receipts. Never consumed as restore or publication grants.
use super::*;
mod handoff;

pub struct Repair<'a> {
    pub home: &'a Path,
    pub host: &'a Path,
    pub project: &'a str,
    pub thread: Option<&'a str>,
    pub register: bool,
    pub inspect: bool,
    pub dry: bool,
    pub answers: &'a [&'a str],
}

fn uuid(s: &str) -> Option<&str> {
    (Uuid::parse_str(s).ok()?.to_string() == s).then_some(s)
}

impl Repair<'_> {
    fn observe<T: Transport>(&self, c: &Client<T>, id: &str, reverse: bool) -> Option<Value> {
        let mut cursor = None;
        let mut roots = None;
        let mut seen = HashSet::new();
        loop {
            let page = c
                .projects(self.host.to_str()?, 100, cursor.as_deref())
                .ok()?;
            for project in page.items {
                if project.id == self.project && roots.replace(project.roots).is_some() {
                    return None;
                }
            }
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
            if !seen.insert(cursor.clone()) {
                return None;
            }
        }
        let roots = roots?;
        let mut candidate = None;
        let mut others = HashSet::new();
        for archived in [false, true] {
            let rows=c.pages("thread/list",json!({"archived":archived,"modelProviders":[],"sourceKinds":crate::capture::SOURCES})).ok()?;
            for row in rows {
                if row["forkedFromId"] == id || (row["id"] != id && row["sessionId"] == id) {
                    return None;
                }
                if row["id"] != id {
                    others.insert(digest(row.get("preview")?.clone()));
                }
                if row["id"] == id
                    && (row["projectId"] != self.project
                        || !matches!(row["status"]["type"].as_str(), Some("idle" | "notLoaded"))
                        || candidate.replace((archived, row)).is_some())
                {
                    return None;
                }
            }
        }
        let (archived, row) = candidate?;
        // A paginated fork can omit lineage in list. A shared preview only vetoes, never identifies.
        if others.contains(&digest(row.get("preview")?.clone())) {
            return None;
        }
        let cwd = row["cwd"].as_str()?;
        if roots
            .iter()
            .filter(|r| Path::new(cwd).starts_with(r))
            .count()
            != 1
            || !recovery::attachments(c, id)?.is_empty()
        {
            return None;
        }
        let h = c
            .history(self.project, id, reverse, Some((archived, &row)), None)
            .ok()?;
        let media = media::preview::preview(std::slice::from_ref(&h)).ok()?;
        if !media.gaps().is_empty() || !media.missing.is_empty() {
            return None;
        }
        let m = &h.metadata;
        if m["cwd"] != cwd
            || m["ephemeral"] != false
            || m.get("forkedFromId") != Some(&Value::Null)
            || m.get("attachedToThreadId") != Some(&Value::Null)
            || m["createdAt"].as_i64().is_none()
            || h.turns.is_empty()
            || h.turns.iter().any(|t| t["status"] != "completed")
        {
            return None;
        }
        Some(
            json!({"archived":archived,"resources":media.resources().len(),"host":fingerprint(self.host).ok()?,"project":self.project,"roots":roots,
            "cwd":fingerprint(Path::new(cwd)).ok()?,"target":id,
            "revision":digest(json!([m["createdAt"],m["updatedAt"],m["sessionId"],m["name"],h.turns,h.entries]))}),
        )
    }

    fn records(&self, dir: &Path) -> Option<Vec<Value>> {
        if absent(dir).ok()? {
            return Some(vec![]);
        }
        private(dir).ok()?;
        let mut records = vec![];
        let mut targets = HashSet::new();
        for entry in std::fs::read_dir(dir).ok()? {
            let path = entry.ok()?.path();
            if path.extension().is_none_or(|e| e != "proof") {
                continue;
            }
            let record = read_setup(&path).ok()?;
            let key = uuid(path.file_stem()?.to_str()?)?;
            let target = uuid(record["target"].as_str()?)?;
            if record.get("handoff").is_some()
                || record["logical"] != key
                || !targets.insert((record["host"].to_string(), target.to_owned()))
            {
                return None;
            }
            records.push(record);
        }
        records.sort_by_key(|r| r["logical"].to_string());
        Some(records)
    }

    pub fn run<T: Transport>(&self, c: &Client<T>) -> Option<Value> {
        let dir = self.home.join(".macaron-repair");
        fingerprint(self.home).ok()?;
        if overlap(&dir, self.host)
            || overlap(&self.home.join(".macaron"), self.host)
            || self.project.is_empty()
        {
            return None;
        }
        let _host = lock(self.host).ok()?;
        let host = fingerprint(self.host).ok()?;
        let mut records = self.records(&dir)?;
        if self.register {
            let id = uuid(self.thread?)?;
            if records
                .iter()
                .any(|r| r["host"] == host && r["target"] == id)
            {
                return None;
            }
            records = vec![json!({"target":id})];
        } else {
            records.retain(|r| {
                r["host"] == host
                    && r["project"] == self.project
                    && self.thread.is_none_or(|s| r["logical"] == s)
            });
        }
        let config = self.home.join(".macaron");
        if !self.register {
            records.extend(self.handoffs(&config)?);
            records.sort_by(|a, b| a["logical"].as_str().cmp(&b["logical"].as_str()));
        }
        let mut results = vec![];
        let mut actions = vec![];
        let mut ok = true;
        let mut pending = vec![];
        let mut answers = std::collections::BTreeMap::new();
        for answer in self.answers {
            let (token, value) = answer.split_once('=')?;
            if self.dry || self.inspect || answers.insert(token, value).is_some() {
                return None;
            }
        }
        let mut records = records.into_iter().peekable();
        while let Some(record) = records.next() {
            if records
                .next_if(|r| r["logical"] == record["logical"])
                .is_some()
            {
                while records
                    .next_if(|r| r["logical"] == record["logical"])
                    .is_some()
                {}
                ok = false;
                results.push(json!({"logicalThreadId":record["logical"],"status":"unverified","reason":"存在多个历史关联，不能确定唯一目标。"}));
                continue;
            }
            let mut item = json!({"logicalThreadId":record["logical"],"status":"unverified","reason":"缺少可信映射、候选不唯一、目标忙，或无法复核归属、版本及必要依赖。"});
            let plan = if record.get("handoff").is_some() {
                self.handoff_plan(c, &config, &record)
            } else {
                self.plan(c, &dir, &record)
            };
            if let Some((result, action)) = plan {
                item = result;
                if let Some(a) = action {
                    match answers.remove(a["id"].as_str()?) {
                        Some("cancel") => item["status"] = json!("cancelled"),
                        Some(value) if value == a["value"].as_str()? => {
                            pending.push((results.len(), record, a))
                        }
                        Some(_) => return None,
                        None => actions.push(a),
                    }
                }
            } else {
                ok = false
            }
            results.push(item);
        }
        if !answers.is_empty() {
            return None;
        }
        for (index, record, action) in pending {
            let saved = if record.get("handoff").is_some() {
                self.repair_handoff(c, &config, &record, &action)
            } else {
                self.apply(c, &dir, &record, &action)
            };
            if let Some(saved) = saved {
                ok &= saved["status"] == "saved";
                results[index] = saved
            } else {
                ok = false;
                results[index]["status"] = json!("unverified");
                results[index]["reason"] = json!("提交未核实，请先 inspect 复查。")
            }
        }
        let confirmations:Vec<_>=actions.iter().map(|a|json!({"id":a["id"],"subject":a["targetThreadId"],"question":"确认本机登记或重绑到此目标？","options":[{"value":a["value"],"label":"确认"},{"value":"cancel","label":"取消"}]})).collect();
        if results.is_empty() {
            results.push(json!({"logicalThreadId":self.thread,"status":"unverified","reason":"本机授权范围内没有可核实的登记或交接凭据。"}));
            ok = false;
        }
        let success = ok && (self.dry || actions.is_empty());
        Some(
            json!({"schemaVersion":1,"success":success,"confirmations":confirmations,"data":{"count":results.len(),"results":results,"actions":actions}}),
        )
    }

    fn plan<T: Transport>(
        &self,
        c: &Client<T>,
        dir: &Path,
        r: &Value,
    ) -> Option<(Value, Option<Value>)> {
        let id = uuid(r["target"].as_str()?)?;
        let mut observed = self.observe(c, id, false)?;
        let mut previous = Value::Null;
        if !self.register {
            observed["logical"] = r["logical"].clone();
            if observed != *r {
                return None;
            }
            let path = dir.join(format!("{}.map", r["logical"].as_str()?));
            if !absent(&path).ok()? {
                previous = read_setup(&path).ok()?;
                if previous == json!({"target":id,"proof":digest(r.clone())}) {
                    return Some((
                        json!({"logicalThreadId":r["logical"],"targetThreadId":previous["target"],"status":"verified"}),
                        None,
                    ));
                }
                if previous["target"] != id {
                    return None;
                }
            }
            if self.inspect {
                return None;
            }
        }
        let op = if self.register { "register" } else { "rebind" };
        let token = digest(json!([
            fingerprint(self.home).ok()?,
            self.thread,
            op,
            observed,
            previous
        ]));
        Some((
            json!({"logicalThreadId":r["logical"],"status":"pending","candidate":id}),
            Some(
                json!({"id":token,"value":op,"project":self.project,"targetThreadId":id,"logicalThreadId":r["logical"],"revision":observed["revision"],"archived":observed["archived"],"resources":observed["resources"],"risk":"仅本机关联，不恢复或写入原文。"}),
            ),
        ))
    }

    fn apply<T: Transport>(
        &self,
        c: &Client<T>,
        dir: &Path,
        r: &Value,
        a: &Value,
    ) -> Option<Value> {
        if absent(dir).ok()? && self.register {
            crate::local::create_dir(dir).ok()?
        }
        let _guard = lock(dir).ok()?;
        let records = self.records(dir)?;
        let id = r["target"].as_str()?;
        let mut proof = if self.register {
            let host = fingerprint(self.host).ok()?;
            if records
                .iter()
                .any(|e| e["host"] == host && e["target"] == id)
            {
                return None;
            }
            self.observe(c, id, true)?
        } else {
            if !records.contains(r) {
                return None;
            }
            let mut checked = self.observe(c, id, true)?;
            checked["logical"] = r["logical"].clone();
            if checked != *r {
                return None;
            }
            checked
        };
        if self.plan(c, dir, r)?.1.as_ref() != Some(a)
            || proof["revision"] != a["revision"]
            || (self.register && self.observe(c, id, false)? != proof)
        {
            return None;
        }
        if self.register {
            proof["logical"] = json!(Uuid::new_v4());
            let path = dir.join(format!("{}.proof", proof["logical"].as_str()?));
            absent(&path).ok()?.then_some(())?;
            publish(dir, &path, &proof)?;
        }
        let path = dir.join(format!("{}.map", proof["logical"].as_str()?));
        let value = json!({"target":id,"proof":digest(proof.clone())});
        publish(dir, &path, &value)?;
        let mut result =
            json!({"status":"saved","logicalThreadId":proof["logical"],"targetThreadId":id});
        let logical = proof.as_object_mut()?.remove("logical")?;
        if self.observe(c, id, false).as_ref() != Some(&proof) {
            result = json!({"status":"savedUnverified","logicalThreadId":logical,
            "reason":"映射已写入，但宿主复验失败。请先 inspect 核对，不要重放确认。"});
        }
        Some(result)
    }
}

fn publish(dir: &Path, path: &Path, value: &Value) -> Option<()> {
    let tmp = dir.join(format!(".repair-{}", Uuid::new_v4()));
    persist(&tmp, value)?;
    #[cfg(windows)]
    crate::local::ntfs::replace(&tmp, path).ok()?;
    #[cfg(unix)]
    {
        std::fs::rename(tmp, path).ok()?;
        File::open(dir).ok()?.sync_all().ok()?;
    }
    (read_setup(path).ok()? == *value).then_some(())
}
