//! Read-only observations of effective App Server history. No observation
//! establishes deletion or global completeness outside the supplied scope.
use crate::provider::{Client, Transport};
use serde_json::{json, Value};
use std::collections::HashSet;

pub const SOURCES: &[&str] = &[
    "cli",
    "vscode",
    "exec",
    "appServer",
    "subAgent",
    "subAgentReview",
    "subAgentCompact",
    "subAgentThreadSpawn",
    "subAgentOther",
    "unknown",
];

/// Caller-authorized native identities, never inferred from filesystem paths.
pub struct Scope<'a> {
    pub project: &'a str,
    /// Previously authorized IDs, including threads missing from list results.
    pub known: &'a [&'a str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    InvalidScope,
    Unavailable(&'static str),
    Malformed(&'static str),
    Cursor(&'static str),
    Duplicate(&'static str),
    MissingProject,
    Attached,
    /// No listed threads. Preserve a failed metadata probe separately.
    EmptyProject(Option<Box<Gap>>),
    WrongIdentity,
    Changed,
    MissingHistory,
    PartialView,
    UnsupportedSource,
}
type Checked<T> = Result<T, Gap>;

#[derive(Debug, PartialEq)]
pub struct Project {
    pub metadata: Value,
    /// Requested filters, not proof of discovery of every native source.
    pub requested_sources: &'static [&'static str],
    pub threads: Vec<History>,
}
#[derive(Debug, PartialEq)]
pub enum Verification {
    LegacyFullRead,
    /// Opposite scans agree. No independent total count is available.
    BidirectionalPages,
}
#[derive(Debug, PartialEq)]
pub struct History {
    pub verification: Verification,
    /// None only for an independently read, unlisted zero-turn thread.
    pub archived: Option<bool>,
    pub metadata: Value,
    /// Native effective sequence, including inherited turns exactly as returned.
    pub turns: Vec<Value>,
    /// Parallel to turns. Retains additional fields on item envelopes.
    pub entries: Vec<Vec<Value>>,
}

fn id(row: &Value) -> Checked<&str> {
    row["id"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Gap::WrongIdentity)
}
fn member(row: &Value, project: &str) -> Checked<()> {
    if !row["attachedToThreadId"].is_null() {
        return Err(Gap::Attached);
    }
    if row["projectId"] != project {
        return Err(Gap::WrongIdentity);
    }
    Ok(())
}
fn items(row: &Value) -> Checked<&Vec<Value>> {
    row["items"].as_array().ok_or(Gap::MissingHistory)
}

impl<T: Transport> Client<T> {
    fn pages(&self, method: &'static str, args: Value) -> Checked<Vec<Value>> {
        self.guarded_pages(method, args, &|| Ok(()), |_, _, _| Ok(()))
    }
    fn guarded_pages(
        &self,
        method: &'static str,
        mut args: Value,
        check: &dyn Fn() -> Checked<()>,
        mut validate: impl FnMut(usize, &[Value], bool) -> Checked<()>,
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
            validate(rows.len(), data, more)?;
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
            .all(|field| other[*field] == metadata[*field])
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
            |_, data, _| {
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
        for turn in &turns {
            let tid = id(turn)?;
            let expected = items(turn)?;
            let page = self.guarded_pages(
                "thread/items/list",
                json!({
                    "threadId":key,"turnId":tid,"sortDirection":"asc","deferImages":false
                }),
                &check,
                |offset, data, more| {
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
        })
    }
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Candidate {
    pub id: String,
    pub name: String,
    pub roots: Vec<String>,
}

pub struct Candidates {
    pub items: Vec<Candidate>,
    pub next: Option<String>,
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
        let current = || {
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
                        "projectId":project,"archived":archived,"modelProviders":[],
                        "sourceKinds":SOURCES
                    }),
                    &check,
                    |_, data, _| {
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
        let threads = scan(false)?;
        if discover()? != rows || scan(true)? != threads || discover()? != rows {
            return Err(Gap::Changed);
        }
        check()?;
        Ok(Project {
            metadata,
            requested_sources: SOURCES,
            threads,
        })
    }
}
