use super::*;
use macaron_runtime::query as history;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Search {
    #[serde(default, rename = "projectIds", deserialize_with = "explicit_list")]
    projects: Option<Vec<String>>,
    #[serde(
        default,
        rename = "sourceDeviceIds",
        deserialize_with = "explicit_list"
    )]
    sources: Option<Vec<String>>,
    project: String,
    #[serde(alias = "snapshotId")]
    snapshot: Option<String>,
    #[serde(alias = "threadId")]
    thread: Option<String>,
    #[serde(rename = "searchTerm")]
    term: Option<String>,
    since: Option<String>,
    until: Option<String>,
    revision: Option<String>,

    limit: Option<u8>,
    cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Page {
    project: String,
    snapshot: Option<String>,
    thread: Option<String>,
    turn: Option<String>,
    limit: Option<u8>,
    cursor: Option<String>,
}
impl DataServer {
    pub(super) fn search(
        &self,
        frame_len: usize,
        dir: &Path,
        method: &str,
        p: Search,
    ) -> Option<Value> {
        let occurrences = matches!(method, "Occurrences" | "thread/searchOccurrences");
        if p.project != self.project
            || p.thread.is_some() != occurrences
            || (!occurrences && p.revision.is_some())
        {
            return None;
        }
        let size = p.limit.unwrap_or(20).to_string();
        let mut options = BTreeMap::from([("limit", vec![size.as_str()])]);

        if self.search_scope.is_empty() {
            if p.projects.is_some() || p.sources.is_some() {
                return None;
            }
            options.insert("snapshot", vec![p.snapshot.as_deref()?]);
        } else {
            if p.snapshot.is_some() || occurrences {
                return None;
            }
            for (name, values) in [("project", &p.projects), ("from", &p.sources)] {
                if let Some(ids) = values {
                    if ids.is_empty() {
                        return None;
                    }
                    options.insert(name, ids.iter().map(String::as_str).collect());
                }
            }
        }
        if let Some(cursor) = p.cursor.as_deref() {
            options.insert("cursor", vec![cursor]);
        }
        if let Some(revision) = p.revision.as_deref() {
            options.insert("revision", vec![revision]);
        }
        let mut ids = Vec::new();
        if let Some(thread) = p.thread.as_deref() {
            ids.push(thread)
        }
        ids.push(p.term.as_deref()?);
        let req = history::Request {
            positional: &ids,
            options: &options,
            since: match &p.since {
                Some(t) => Some(history::search_time(t)?),
                None => None,
            },
            until: match &p.until {
                Some(t) => Some(history::search_time(t)?),
                None => None,
            },
        };
        if !self.search_scope.is_empty() {
            let report = macaron_runtime::query::offline::search(
                self.local.host.platform,
                dir,
                Some(&self.search_scope),
                &req,
            )?;
            if let Some(next) = report["data"]["nextCursor"].as_str() {
                // Replace an old token, reserve the cursor field and up to 20 digits for the next RPC id.
                let old = p.cursor.as_deref().map_or(0, |c| c.len() + 12);
                if frame_len - old + next.len() + 12 > 65536 {
                    return Some(
                        json!({"success":false,"error":"续页请求超出帧限制，请缩小检索范围。"}),
                    );
                }
            }
            return Some(report);
        }
        self.binding.project()?.read_page(
            self.local.host.platform,
            dir,
            &self.project,
            &req,
            |view, c, device, epoch| {
                if c["syncId"] != self.project {
                    return None;
                }
                let report = history::search(&req, view, c, device, Some(epoch))?;
                (report.to_string().len() < 65000).then_some(report)
            },
        )
    }
    pub(super) fn page(&self, dir: &Path, method: &str, p: Page) -> Option<Value> {
        let limit = p.limit.unwrap_or(20);
        if !(1..=100).contains(&limit)
            || p.project != self.project
            || p.snapshot.is_some() != (method != "Snapshots")
            || p.thread.is_some() != matches!(method, "Turns" | "Items")
            || p.turn.is_some() != (method == "Items")
        {
            return None;
        }
        let size = limit.to_string();
        let mut opts = BTreeMap::from([("limit", vec![size.as_str()])]);
        for (name, value) in [
            ("cursor", p.cursor.as_deref()),
            ("snapshot", p.snapshot.as_deref()),
        ] {
            if let Some(v) = value {
                opts.insert(name, vec![v]);
            }
        }
        let ids: Vec<_> = p.thread.iter().chain(&p.turn).map(String::as_str).collect();
        let req = history::Request {
            positional: &ids,
            options: &opts,
            since: None,
            until: None,
        };
        self.binding.project()?.read_page(
            self.local.host.platform,
            dir,
            &self.project,
            &req,
            |view, c, device, epoch| {
                if c["syncId"] != self.project {
                    return None;
                }
                let report = if ids.is_empty() {
                    history::list(&req, view, c, device)?
                } else {
                    history::page(&req, view, &self.project, &device.to_string(), Some(epoch))?
                };
                (report["success"] == true).then_some(report)
            },
        )
    }
}
