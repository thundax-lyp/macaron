use serde_json::Value;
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
pub type Checked<T> = Result<T, Gap>;

#[derive(Debug, PartialEq)]
pub struct Project {
    pub metadata: Value,
    /// Requested filters, not proof of discovery of every native source.
    pub requested_sources: &'static [&'static str],
    pub threads: Vec<History>,
}
impl Project {
    pub fn thread(&self, id: &str) -> Option<&History> {
        self.threads.iter().find(|h| h.metadata["id"] == id)
    }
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
    /// Flattened thread/items/list fragments. Value-only fixtures have no wire bytes.
    pub raw_entries: Option<Fragments>,
}

impl History {
    /// Only a directly reopened, empty target can be absent from the active listing.
    pub fn active_target(mut self, id: &str, listed: bool) -> Option<Self> {
        if self.metadata["id"] != id
            || self.archived != listed.then_some(false)
            || (!listed && (!self.turns.is_empty() || !self.entries.is_empty()))
        {
            return None;
        }
        self.archived = Some(false);
        Some(self)
    }
}

#[derive(PartialEq)]
pub struct Fragments(pub(crate) Vec<String>);
impl Fragments {
    pub fn entries(&self) -> &[String] {
        &self.0
    }
    pub fn prepend(&mut self, mut prior: Vec<String>) {
        prior.append(&mut self.0);
        self.0 = prior;
    }
    pub fn from_wire(entries: Vec<String>) -> Self {
        Self(entries)
    }
}
impl std::fmt::Debug for Fragments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Fragments").field(&self.0.len()).finish()
    }
}

pub fn terminal_status(turn: &Value) -> Option<&str> {
    turn["status"]
        .as_str()
        .filter(|s| matches!(*s, "completed" | "failed" | "interrupted"))
}
pub fn id(row: &Value) -> Checked<&str> {
    row["id"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Gap::WrongIdentity)
}
/// Codex 0.180.0 ThreadItem. Opaque, encrypted and mixed outputs
/// require separate dependency checks. A marker has no summary payload.
pub fn plain_history(item: &Value) -> bool {
    let Some(fields) = item.as_object() else {
        return false;
    };
    if id(item).is_err() {
        return false;
    }
    if ["startedAtMs", "completedAtMs"]
        .iter()
        .any(|k| !item[*k].is_null() && !item[*k].is_i64())
    {
        return false;
    }
    match item["type"].as_str() {
        Some("contextCompaction") => fields
            .keys()
            .all(|k| matches!(k.as_str(), "id" | "type" | "startedAtMs" | "completedAtMs")),
        Some("functionCallOutput") => {
            fields.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "type"
                        | "id"
                        | "name"
                        | "namespace"
                        | "isSteer"
                        | "kind"
                        | "output"
                        | "startedAtMs"
                        | "completedAtMs"
                )
            }) && item["name"].is_string()
                && (item["namespace"].is_null() || item["namespace"].is_string())
                && item.get("isSteer").is_none_or(Value::is_boolean)
                && (item["kind"].is_null()
                    || matches!(
                        item["kind"].as_str(),
                        Some("toolResult" | "delegation" | "automation")
                    ))
                && (item["output"].is_string()
                    || item["output"].as_array().is_some_and(|parts| {
                        !parts.is_empty()
                            && parts.iter().all(|p| {
                                p["type"] == "input_text"
                                    && p["text"].is_string()
                                    && p.as_object().is_some_and(|m| m.len() == 2)
                            })
                    }))
        }
        _ => false,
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

pub const UNASSIGNED: &str = "macaron:unassigned";
