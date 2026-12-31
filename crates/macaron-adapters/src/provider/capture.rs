//! Read-only observations of effective App Server history. No observation
//! establishes deletion or global completeness outside the supplied scope.
use super::{failed, restore_roots_trusted, unavailable, unknown};
use crate::provider::{Client, Failure, Native, NativeThreadId, Reply, Transport};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;

pub use macaron_core::capture::*;
#[derive(serde::Deserialize)]
struct Frame {
    result: Page,
}
#[derive(serde::Deserialize)]
struct Page {
    data: Vec<Box<serde_json::value::RawValue>>,
}

// Internal selector only. Never accepted as a native project ID.

#[derive(Debug, PartialEq)]
pub(crate) enum Assignment<'a> {
    Assigned(&'a str),
    Unassigned,
    Unknown,
}
fn assignment<'a>(row: &'a Value, filtered: bool) -> Assignment<'a> {
    match row.get("projectId") {
        Some(Value::String(id)) if !id.trim().is_empty() && id != UNASSIGNED => {
            Assignment::Assigned(id)
        }
        Some(Value::Null) if filtered => Assignment::Unassigned,
        _ => Assignment::Unknown,
    }
}
fn member(row: &Value, project: &str) -> Checked<()> {
    if !row["attachedToThreadId"].is_null() {
        return Err(Gap::Attached);
    }
    if assignment(row, project == UNASSIGNED)
        != if project == UNASSIGNED {
            Assignment::Unassigned
        } else {
            Assignment::Assigned(project)
        }
    {
        return Err(Gap::WrongIdentity);
    }
    Ok(())
}
fn items(row: &Value) -> Checked<&Vec<Value>> {
    row["items"].as_array().ok_or(Gap::MissingHistory)
}

impl<T: Transport> Client<T> {
    fn guarded_pages(
        &self,
        method: &'static str,
        mut args: Value,
        check: &dyn Fn() -> Checked<()>,
        mut validate: impl FnMut(usize, &[Value], bool, Option<String>) -> Checked<()>,
    ) -> Checked<Vec<Value>> {
        let mut cursors = HashSet::new();
        let mut rows = Vec::new();
        let mut ids = HashSet::new();
        args["limit"] = json!(50);
        for _ in 0..10000 {
            check()?;
            let page = self
                .inspect(method, args.clone())
                .map_err(|_| Gap::Unavailable(method))?;
            let data = page["data"].as_array().ok_or(Gap::Malformed(method))?;
            let more = match page.get("nextCursor") {
                Some(Value::Null) => false,
                Some(Value::String(next))
                    if !next.is_empty() && !data.is_empty() && cursors.insert(next.clone()) =>
                {
                    true
                }
                _ => return Err(Gap::Cursor(method)),
            };
            validate(rows.len(), data, more, self.take_frame())?;
            for row in data {
                let entity = if method == "thread/items/list" {
                    &row["item"]
                } else {
                    row
                };
                if !ids.insert(id(entity)?.to_owned()) {
                    return Err(Gap::Duplicate(method));
                }
                rows.push(row.clone());
            }
            if !more {
                return Ok(rows);
            }
            args["cursor"] = page["nextCursor"].clone();
        }
        Err(Gap::Cursor(method))
    }

    /// Returns only selected project metadata. Requires connect_capture.
    /// An unavailable experimental method is a gap even after a valid handshake.
    pub fn capture(&self, scopes: &[Scope<'_>]) -> Checked<Vec<Project>> {
        let mut projects = HashSet::new();
        let mut known = HashSet::new();
        if scopes.is_empty()
            || scopes.iter().any(|s| {
                s.project.trim().is_empty()
                    || s.project == UNASSIGNED
                    || !projects.insert(s.project)
                    || s.known
                        .iter()
                        .any(|k| k.trim().is_empty() || !known.insert(*k))
            })
        {
            return Err(Gap::InvalidScope);
        }
        let first = self.scan(scopes, false)?;
        if first != self.scan(scopes, true)? {
            return Err(Gap::Changed);
        }
        Ok(first)
    }

    fn scan(&self, scopes: &[Scope<'_>], reverse: bool) -> Checked<Vec<Project>> {
        let listed = self.pages("project/list", json!({}))?;
        let mut output = Vec::new();
        let mut seen = HashSet::new();
        for scope in scopes {
            let metadata = listed
                .iter()
                .find(|p| p["id"] == scope.project)
                .ok_or(Gap::MissingProject)?;
            if !metadata["updatedAt"].is_i64() {
                return Err(Gap::Malformed("project/list"));
            }
            let mut threads = Vec::new();
            let mut local = HashSet::new();
            for archived in [false, true] {
                let rows = self.pages(
                    "thread/list",
                    json!({
                        "projectId":scope.project,"archived":archived,"modelProviders":[],
                        "sourceKinds":SOURCES
                    }),
                )?;
                for row in rows {
                    let key = id(&row)?;
                    member(&row, scope.project)?;
                    if !seen.insert(key.to_owned())
                        || scopes
                            .iter()
                            .any(|s| s.project != scope.project && s.known.contains(&key))
                    {
                        return Err(Gap::WrongIdentity);
                    }
                    local.insert(key.to_owned());
                    threads.push(self.history(
                        scope.project,
                        key,
                        reverse,
                        Some((archived, &row)),
                        None,
                    )?);
                }
            }
            // Both list partitions are exhausted. Known IDs can explain a gap,
            // but cannot turn a zero observation into evidence of coverage.
            if local.is_empty() {
                let probe = scope.known.iter().try_for_each(|key| {
                    if seen.contains(*key) {
                        return Err(Gap::WrongIdentity);
                    }
                    self.read_member(scope.project, key, false).map(|_| ())
                });
                return Err(Gap::EmptyProject(probe.err().map(Box::new)));
            }
            for &key in scope.known {
                if !local.contains(key) {
                    if !seen.insert(key.to_owned()) {
                        return Err(Gap::WrongIdentity);
                    }
                    threads.push(self.history(scope.project, key, reverse, None, None)?);
                }
            }
            output.push(Project {
                metadata: metadata.clone(),
                requested_sources: SOURCES,
                threads,
            });
        }
        Ok(output)
    }

    fn read_member(&self, project: &str, key: &str, full: bool) -> Checked<Value> {
        let reply = self
            .inspect("thread/read", json!({"threadId":key,"includeTurns":full}))
            .map_err(|_| Gap::Unavailable("thread/read"))?;
        let thread = &reply["thread"];
        member(thread, project)?;
        if id(thread)? != key {
            return Err(Gap::WrongIdentity);
        }
        if !thread["updatedAt"].is_i64()
            || !thread["turns"].is_array()
            || (!full && thread["turns"] != json!([]))
        {
            return Err(Gap::Malformed("thread/read"));
        }
        Ok(thread.clone())
    }
}

impl<T: Transport> Client<T> {
    /// Local candidates only. Never infer bindings or thread read grants.
    pub fn projects(
        &self,
        source: &str,
        limit: usize,
        cursor: Option<&str>,
    ) -> Checked<Candidates> {
        use sha2::{Digest, Sha256};
        if !(1..=100).contains(&limit) || source.is_empty() {
            return Err(Gap::InvalidScope);
        }
        let method = "project/list";
        let rows = self.pages(method, json!({}))?;
        let bad = Gap::Malformed(method);
        let mut items = Vec::new();
        for row in &rows {
            let name = row["name"]
                .as_str()
                .filter(|n| !n.trim().is_empty())
                .ok_or(Gap::Malformed(method))?;
            let mut roots = Vec::new();
            for root in row["roots"].as_array().ok_or(Gap::Malformed(method))? {
                let path = root["path"]
                    .as_str()
                    .filter(|p| std::path::Path::new(p).is_absolute() && !p.contains('\0'))
                    .ok_or(Gap::Malformed(method))?;
                roots.push(path.to_owned());
            }
            if !row["updatedAt"].is_i64() || !row["createdAt"].is_i64() {
                return Err(bad);
            }
            items.push(Candidate {
                id: id(row)?.to_owned(),
                name: name.to_owned(),
                roots,
            });
        }
        if rows != self.pages(method, json!({}))? {
            return Err(Gap::Changed);
        }
        // Bind each continuation to this source, page size and observed ordered set.
        let digest = Sha256::digest(json!([source, limit, rows]).to_string());
        let token = |offset| format!("{digest:x}.{offset}");
        let start = match cursor {
            None => 0,
            Some(c) => (limit..items.len())
                .step_by(limit)
                .find(|i| token(*i) == c)
                .ok_or(Gap::Changed)?,
        };
        let next = (start + limit < items.len()).then(|| token(start + limit));
        Ok(Candidates {
            items: items.into_iter().skip(start).take(limit).collect(),
            next,
        })
    }
}

impl<T: Transport> Client<T> {
    /// Only the observed set is checked. A stable omission is undetectable.
    pub fn preview_project(
        &self,
        project: &str,
        authorize: impl Fn(&Value) -> Checked<()>,
    ) -> Checked<Project> {
        if project == UNASSIGNED {
            return Err(Gap::InvalidScope);
        }
        self.observed(project, authorize)
    }
    // Only query the original member's assignment, never its target history.

    // Same-device restore only checks membership. Never fetch other histories.

    fn observed(
        &self,
        project: &str,
        authorize: impl Fn(&Value) -> Checked<()>,
    ) -> Checked<Project> {
        let current = || {
            if project == UNASSIGNED {
                return Ok(
                    json!({"id":project,"name":"Default","roots":[{"path":"default"}],"updatedAt":0}),
                );
            }
            self.pages("project/list", json!({}))?
                .into_iter()
                .find(|p| p["id"] == project)
                .ok_or(Gap::MissingProject)
        };
        let metadata = current()?;
        if !metadata["updatedAt"].is_i64() || project.trim().is_empty() {
            return Err(Gap::InvalidScope);
        }
        authorize(&metadata)?;
        let check = || {
            if current()? != metadata {
                return Err(Gap::Changed);
            }
            authorize(&metadata)
        };
        let discover = || {
            let mut seen = HashSet::new();
            let mut result = Vec::new();
            for archived in [false, true] {
                let rows = self.guarded_pages(
                    "thread/list",
                    json!({
                        "projectId":if project==UNASSIGNED {Value::Null}else{json!(project)},"archived":archived,"modelProviders":[],
                        "sourceKinds":SOURCES
                    }),
                    &check,
                    |_, data, _, _| {
                        for row in data {
                            member(row, project)?;
                            if !seen.insert(id(row)?.to_owned()) {
                                return Err(Gap::WrongIdentity);
                            }
                        }
                        Ok(())
                    },
                )?;
                result.extend(rows.into_iter().map(|row| (archived, row)));
            }
            Ok(result)
        };
        let rows = discover()?;
        let scan = |reverse| {
            rows.iter()
                .map(|(archived, row)| {
                    check()?;
                    self.history(
                        project,
                        id(row)?,
                        reverse,
                        Some((*archived, row)),
                        Some(&check),
                    )
                })
                .collect::<Checked<Vec<_>>>()
        };
        let mut threads = scan(false)?;
        if discover()? != rows || scan(true)? != threads || discover()? != rows {
            return Err(Gap::Changed);
        }
        check()?;
        // A positive hit on the explicit unassigned filter AND matching thread/read
        // are required. Normalise only the internal capture after both scans.
        if project == UNASSIGNED {
            for t in &mut threads {
                t.metadata["projectId"] = json!(project);
            }
        }
        Ok(Project {
            metadata,
            requested_sources: SOURCES,
            threads,
        })
    }
}

impl<T: Transport> Native for Client<T> {
    fn close(&mut self) {
        Client::close(self)
    }
    fn start_restore(&mut self, cwd: &Path) -> Result<NativeThreadId, Failure> {
        Client::start_restore(self, cwd)
    }
    fn start_in_project(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
    ) -> Result<NativeThreadId, Failure> {
        self.start_checked(cwd, project, roots, None)
            .map(|(id, _)| id)
    }
    fn restore_trust_safe(&self, cwd: &Path) -> bool {
        self.inspect("config/read", json!({"cwd":cwd,"includeLayers":false}))
            .is_ok_and(|reply| restore_roots_trusted(cwd, &reply["config"]) == Some(true))
    }
    fn start_checked(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
        model: Option<(&str, &str)>,
    ) -> Result<(NativeThreadId, Value), Failure> {
        let mut params =
            json!({"cwd":cwd,"ephemeral":false,"approvalPolicy":"never","sandbox":"read-only"});
        if let Some((name, provider)) = model {
            if !self.restore_trust_safe(cwd) {
                return Err(unavailable());
            }
            // Use the host policy resolved for the destination cwd. Never copy the source policy.
            params = json!({"cwd":cwd,"ephemeral":false});
            params["modelProvider"] = json!(provider);
            params["model"] = json!(name);
        }
        if let Some(id) = project {
            params["projectId"] = json!(id);
            params["runtimeWorkspaceRoots"] = roots.clone();
        }
        let res = self
            .0
            .get_mut()
            .batch("thread/start", vec![params], true)
            .pop()
            .unwrap()?;
        if let Some(project) = project {
            let t = &res["thread"];
            if model.is_some_and(|(name, provider)| {
                res["model"] != name || res["modelProvider"] != provider
            }) || res["runtimeWorkspaceRoots"] != *roots
                || t["projectId"] != project
                || t["cwd"] != json!(cwd)
                || !t["attachedToThreadId"].is_null()
                || t["turns"] != json!([])
            {
                return Err(unknown());
            }
        }
        Ok((
            NativeThreadId(
                res["thread"]["id"]
                    .as_str()
                    .filter(|v| !v.is_empty())
                    .ok_or_else(failed)?
                    .to_owned(),
            ),
            json!({"approvalPolicy":res["approvalPolicy"],"sandbox":res["sandbox"]["type"]}),
        ))
    }
    fn set_name(&self, id: &str, name: &str) -> Option<()> {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject || name.trim().is_empty() {
            return None;
        }
        let reply = conn
            .batch(
                "thread/name/set",
                vec![json!({"threadId":id,"name":name})],
                true,
            )
            .pop()?
            .ok()?;
        (reply == json!({})).then_some(())
    }
    fn set_archived(&self, id: &str, archive: bool) -> Option<()> {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject {
            return None;
        }
        let method = if archive {
            "thread/archive"
        } else {
            "thread/unarchive"
        };
        let reply = conn
            .batch(method, vec![json!({"threadId":id})], true)
            .pop()?
            .ok()?;
        (if archive {
            reply == json!({})
        } else {
            reply["thread"]["id"] == id
        })
        .then_some(())
    }
    fn restore_rpc(&self, method: &str, params: Value) -> Reply {
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.caps.inject {
            return Err(unavailable());
        }
        let write = match method {
            "thread/attachment/list" | "thread/attachmentOwner/list" => false,
            "thread/resume" | "thread/attachment/add" | "thread/inject_items" => true,
            _ => return Err(unavailable()),
        };
        conn.batch(method, vec![params], write).pop().unwrap()
    }
    fn upload(&self, path: &str, limit: usize) -> Result<Vec<u8>, crate::assets::ReadFailure> {
        use crate::assets::ReadFailure::*;
        use base64::{engine::general_purpose::STANDARD, Engine};
        let mut conn = self.0.borrow_mut();
        if !conn.experimental || !conn.transport.local_capture() || conn.caps.inject {
            return Err(Denied);
        }
        match conn
            .batch("fs/readFile", vec![json!({"path":path})], false)
            .pop()
            .unwrap()
        {
            Err(Failure::Rejected(s)) if s == "confirmed absent" => Err(ConfirmedAbsent),
            Err(Failure::Rejected(s)) if s == "upload denied" => Err(Denied),
            Err(_) => Err(Unavailable),
            Ok(v) => {
                let data = v["dataBase64"].as_str().ok_or(Unavailable)?;
                if data.len() > limit.div_ceil(3) * 4 {
                    return Err(TooLarge);
                }
                STANDARD.decode(data).map_err(|_| Unavailable)
            }
        }
    }
    fn inspect(&self, method: &str, params: Value) -> Reply {
        let mut conn = self.0.borrow_mut();
        match method {
            "project/list"
            | "config/read"
            | "thread/attachment/list"
            | "thread/attachmentOwner/list"
                if conn.experimental => {}
            "thread/list" | "thread/read" | "thread/turns/list" | "thread/items/list" => (),
            _ => return Err(unavailable()),
        }
        conn.batch(method, vec![params], false).pop().unwrap()
    }
    fn read_many(&self, ids: &[NativeThreadId]) -> Vec<Reply> {
        Client::read_many(self, ids)
    }
    fn pages(&self, method: &'static str, args: Value) -> Checked<Vec<Value>> {
        self.guarded_pages(method, args, &|| Ok(()), |_, _, _, _| Ok(()))
    }
    fn capture(&self, scopes: &[Scope<'_>]) -> Checked<Vec<Project>> {
        Client::capture(self, scopes)
    }
    fn history(
        &self,
        project: &str,
        key: &str,
        reverse: bool,
        listed: Option<(bool, &Value)>,
        authorize: Option<&dyn Fn() -> Checked<()>>,
    ) -> Checked<History> {
        let read = |full| self.read_member(project, key, full);
        let metadata = read(false)?;
        if !matches!(
            metadata["status"]["type"].as_str(),
            Some("idle" | "notLoaded")
        ) {
            return Err(Gap::PartialView);
        }
        let source = &metadata["source"];
        if !source.as_str().is_some_and(|s| SOURCES.contains(&s))
            && !matches!(&source["subAgent"], Value::String(_) | Value::Object(_))
        {
            return Err(Gap::UnsupportedSource);
        }
        let stable = |other: &Value| {
            [
                "updatedAt",
                "source",
                "historyMode",
                "forkedFromId",
                "sessionId",
            ]
            .iter()
            .all(|field| {
                other[*field] == metadata[*field] ||
                // 0.180.0 lists a paginated fork with null lineage. Its read
                // must still agree across both scans. Never fetch a parent.
                (*field=="forkedFromId" && metadata["historyMode"]=="paginated"
                 && other.get(*field)==Some(&Value::Null)
                 && metadata[*field].as_str().is_some_and(|v|!v.trim().is_empty() && v!=key))
            })
        };
        if listed.is_some_and(|(_, row)| !stable(row)) {
            return Err(Gap::Changed);
        }
        // Cross-check the opposite pagination boundary on the second scan.
        let reverse = reverse && metadata["historyMode"] == "paginated";
        let check = || {
            if let Some(authorize) = authorize {
                authorize()?;
                if read(false)? != metadata {
                    return Err(Gap::Changed);
                }
            }
            Ok(())
        };
        let mut turns = self.guarded_pages(
            "thread/turns/list",
            json!({
                "threadId":key,"sortDirection":if reverse {"desc"}else{"asc"},"itemsView":"full","deferImages":false
            }),
            &check,
            |_, data, _, _| {
                for turn in data {
                    if turn.get("itemsView").is_some_and(|v| v != "full")
                        || !turn["metadata"]["nextCursor"].is_null()
                        || !matches!(
                            turn["status"].as_str(),
                            Some("completed" | "failed" | "interrupted")
                        )
                    {
                        return Err(Gap::PartialView);
                    }
                    items(turn)?;
                }
                Ok(())
            },
        )?;
        if reverse {
            turns.reverse()
        }
        if listed.is_none() && !turns.is_empty() {
            return Err(Gap::MissingHistory);
        }
        let mut entries = Vec::new();
        let mut raw = Vec::new();
        let mut wire = None;
        for turn in &turns {
            let tid = id(turn)?;
            let expected = items(turn)?;
            let page = self.guarded_pages(
                "thread/items/list",
                json!({
                    "threadId":key,"turnId":tid,"sortDirection":"asc","deferImages":false
                }),
                &check,
                |offset, data, more, frame| {
                    if wire
                        .replace(frame.is_some())
                        .is_some_and(|prev| prev != frame.is_some())
                    {
                        return Err(Gap::PartialView);
                    }
                    if let Some(frame) = frame {
                        let page: Frame =
                            serde_json::from_str(&frame).map_err(|_| Gap::PartialView)?;
                        if page.result.data.len() != data.len() {
                            return Err(Gap::PartialView);
                        }
                        for (fragment, entry) in page.result.data.into_iter().zip(data) {
                            if !crate::segments::matches_entry(fragment.get(), entry) {
                                return Err(Gap::PartialView);
                            }
                            raw.push(fragment.get().to_owned());
                        }
                    }
                    let end = offset + data.len();
                    if end > expected.len() || more != (end < expected.len()) {
                        return Err(Gap::MissingHistory);
                    }
                    for (entry, item) in data.iter().zip(&expected[offset..end]) {
                        if entry["turnId"] != tid
                            || &entry["item"] != item
                            || !item["type"].is_string()
                        {
                            return Err(Gap::MissingHistory);
                        }
                        if entry.get("outputDeferred").is_some_and(|v| v != false) {
                            return Err(Gap::PartialView);
                        }
                    }
                    Ok(())
                },
            )?;
            entries.push(page);
        }
        let legacy = match metadata.get("historyMode").map(Value::as_str) {
            None | Some(Some("legacy")) => true,
            Some(Some("paginated")) => false,
            _ => return Err(Gap::PartialView),
        };
        check()?;
        let mut end = read(legacy)?;
        let hydrated = std::mem::replace(&mut end["turns"], json!([]));
        if end != metadata {
            return Err(Gap::Changed);
        }
        if legacy {
            let reference = hydrated.as_array().ok_or(Gap::MissingHistory)?;
            if turns.len() != reference.len() {
                return Err(Gap::MissingHistory);
            }
            for (a, b) in turns.iter().zip(reference) {
                if id(a)? != id(b)?
                    || a["status"] != b["status"]
                    || b.get("itemsView").is_some_and(|v| v != "full")
                    || items(a)?.len() != items(b)?.len()
                    || items(a)?.iter().zip(items(b)?).any(|(x, y)| {
                        !y.as_object().is_some_and(|fields| {
                            fields.contains_key("id")
                                && fields.contains_key("type")
                                && fields.iter().all(|(k, v)| x.get(k) == Some(v))
                        })
                    })
                {
                    return Err(Gap::MissingHistory);
                }
            }
        }
        Ok(History {
            verification: if legacy {
                Verification::LegacyFullRead
            } else {
                Verification::BidirectionalPages
            },
            archived: listed.map(|p| p.0),
            metadata,
            turns,
            entries,
            raw_entries: wire.unwrap_or(false).then_some(Fragments::from_wire(raw)),
        })
    }
    fn projects(&self, source: &str, limit: usize, cursor: Option<&str>) -> Checked<Candidates> {
        Client::projects(self, source, limit, cursor)
    }
    fn preview_project(
        &self,
        project: &str,
        authorize: &dyn Fn(&Value) -> Checked<()>,
    ) -> Checked<Project> {
        Client::preview_project(self, project, authorize)
    }
    fn moved_from(&self, thread: &str, prior: &str) -> Checked<Option<bool>> {
        let mut rows = Vec::new();
        for archived in [false, true] {
            rows.extend(self.pages("thread/list",json!({"includedThreadIds":[thread],"archived":archived,"modelProviders":[],"sourceKinds":SOURCES}))?.into_iter().map(|r|(r,archived)));
        }
        if rows.is_empty() {
            return Ok(None);
        }
        let [(row, archived)] = rows.as_slice() else {
            return Err(Gap::WrongIdentity);
        };
        if id(row)? != thread || !row["attachedToThreadId"].is_null() {
            return Err(Gap::WrongIdentity);
        }
        match assignment(row, false) {
            Assignment::Assigned(project) => Ok(Some(project != prior)),
            _ if row.get("projectId") == Some(&Value::Null) => {
                let matches=self.pages("thread/list",json!({"includedThreadIds":[thread],"projectId":null,"archived":archived,"sourceKinds":SOURCES,"modelProviders":[]}))?;
                let [only] = matches.as_slice() else {
                    return Err(Gap::WrongIdentity);
                };
                member(only, UNASSIGNED)?;
                if id(only)? != thread {
                    return Err(Gap::WrongIdentity);
                }
                Ok(Some(prior != UNASSIGNED))
            }
            _ => Err(Gap::WrongIdentity),
        }
    }
    fn verify_unassigned(&self, thread: &str) -> Checked<()> {
        let mut found = false;
        for archived in [false, true] {
            let filter = json!({
                "projectId": null, "includedThreadIds": [thread],
                "archived": archived, "modelProviders": [], "sourceKinds": SOURCES
            });
            for row in self.pages("thread/list", filter)? {
                if id(&row)? == thread {
                    member(&row, UNASSIGNED)?;
                    if found {
                        return Err(Gap::WrongIdentity);
                    }
                    found = true;
                }
            }
        }
        if !found {
            return Err(Gap::WrongIdentity);
        }
        self.read_member(UNASSIGNED, thread, false)?;
        Ok(())
    }
    fn unassigned(&self, authorize: &dyn Fn(&Value) -> Checked<()>) -> Checked<Project> {
        self.observed(UNASSIGNED, authorize)
    }
}
#[cfg(test)]
mod assignment_tests {
    use super::*;
    #[test]
    fn missing_or_null_without_positive_filter_is_unknown() {
        for row in [
            json!({}),
            json!({"projectId":null}),
            json!({"projectId":""}),
            json!({"projectId":UNASSIGNED}),
        ] {
            assert_eq!(assignment(&row, false), Assignment::Unknown);
        }
        assert_eq!(assignment(&json!({}), true), Assignment::Unknown);
        assert_eq!(
            assignment(&json!({"projectId":null}), true),
            Assignment::Unassigned
        );
        assert_eq!(
            assignment(&json!({"projectId":"Default"}), true),
            Assignment::Assigned("Default")
        );
        assert_eq!(
            member(&json!({"projectId":"other"}), UNASSIGNED),
            Err(Gap::WrongIdentity)
        );
    }
}
