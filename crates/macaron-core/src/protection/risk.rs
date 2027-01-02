//! Read-only preflight for backup and export.
//! A zero count is never proof of safety. No OCR or semantic analysis.
use crate::{capture::History, objects::ObjectRef};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Category {
    ApiKey,
    Token,
    PrivateKey,
    Password,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Gap {
    Missing,
    Unauthorized,
    Integrity,
    Unknown,
    NonText,
    InconsistentHistory,
    Depth,
}

/// Supply one slot per planned object. Never fetch denied data for scanning.
/// Display permission is independent of permission to scan.
pub enum Input<'a> {
    Denied,
    Missing,
    Unknown,
    Authorized { display: bool, source: Source<'a> },
}

pub enum Source<'a> {
    History(&'a History),
    Text(&'a ObjectRef, &'a [u8]),
    Media,
}

#[derive(Default, Debug, Eq, PartialEq)]
pub struct Summary {
    pub counts: BTreeMap<Category, usize>,
    /// Zero-based input positions only. Resolve labels under caller permissions.
    pub affected: Vec<usize>,
    /// Occurrences of coverage gaps, without object identities.
    pub unchecked: BTreeMap<Gap, usize>,
}

pub fn scan(inputs: &[Input<'_>]) -> Summary {
    let mut result = Summary::default();
    if inputs.is_empty() {
        result.gap(Gap::Missing);
    }
    for (index, input) in inputs.iter().enumerate() {
        let before = result.counts.clone();
        match input {
            Input::Denied => result.gap(Gap::Unauthorized),
            Input::Missing => result.gap(Gap::Missing),
            Input::Unknown => result.gap(Gap::Unknown),
            Input::Authorized { display, source } => {
                match source {
                    Source::History(h) => result.history(h),
                    Source::Media => result.gap(Gap::NonText),
                    Source::Text(reference, bytes) => {
                        if reference.verify(bytes).is_err() {
                            result.gap(Gap::Integrity);
                        } else if let Ok(text) = std::str::from_utf8(bytes) {
                            result.text(text);
                        } else {
                            result.gap(Gap::NonText);
                        }
                    }
                }
                if *display && before != result.counts {
                    result.affected.push(index);
                }
            }
        }
    }
    result
}

impl Summary {
    fn gap(&mut self, gap: Gap) {
        *self.unchecked.entry(gap).or_default() += 1;
    }

    fn hit(&mut self, category: Category) {
        *self.counts.entry(category).or_default() += 1;
    }

    fn history(&mut self, h: &History) {
        self.value(&h.metadata, 0);
        if h.entries.len() != h.turns.len() {
            self.gap(Gap::InconsistentHistory);
        }
        for (i, turn) in h.turns.iter().enumerate() {
            if let Some(fields) = turn.as_object() {
                for (name, value) in fields {
                    if name != "items" {
                        self.field(name, value, 0);
                    }
                }
            }
            let Some(items) = turn["items"].as_array() else {
                self.gap(Gap::Missing);
                continue;
            };
            let page = h.entries.get(i).map(Vec::as_slice).unwrap_or_default();
            if items.len() != page.len() {
                self.gap(Gap::InconsistentHistory);
            }
            for (j, item) in items.iter().enumerate() {
                self.check_item(item);
                self.value(item, 0);
                if let Some(entry) = page.get(j) {
                    if entry.get("item") != Some(item)
                        || entry["turnId"] != turn["id"]
                        || entry.get("outputDeferred").is_some_and(|v| v != false)
                    {
                        self.gap(Gap::InconsistentHistory);
                    }
                    if let Some(fields) = entry.as_object() {
                        for (name, value) in fields {
                            if name != "item" && name != "turnId" {
                                self.field(name, value, 0);
                            }
                        }
                    }
                }
            }
        }
    }

    fn check_item(&mut self, item: &Value) {
        match item["type"].as_str() {
            Some("userMessage") => {
                if let Some(parts) = item["content"].as_array() {
                    if parts.is_empty() {
                        self.gap(Gap::Missing);
                    }
                    for part in parts {
                        if !matches!(
                            part["type"].as_str(),
                            Some("text" | "image" | "localImage" | "inputImage" | "audio")
                        ) {
                            self.gap(Gap::Unknown);
                        }
                    }
                } else {
                    self.gap(Gap::Missing);
                }
            }
            _ if crate::capture::plain_history(item) => {}
            Some("agentMessage") if item["text"].is_string() => {}
            Some("commandExecution") if item["command"].is_string() => {
                if !item["aggregatedOutput"].is_string() {
                    self.gap(Gap::Missing);
                }
            }
            Some("imageGeneration") if item["result"].is_string() => {}
            Some("mcpToolCall" | "dynamicToolCall") => {
                if item["result"].is_null() && item["contentItems"].is_null() {
                    self.gap(Gap::Missing);
                }
            }
            _ => self.gap(Gap::Unknown),
        }
    }

    /// Scan each sealed envelope once, including tool output and portable metadata.
    /// The caller verifies the receipt and turn order before scanning.
    pub fn archived(metadata: &Value, records: &[crate::objects::Record]) -> Self {
        let mut summary = Self::default();
        summary.value(metadata, 0);
        for record in records {
            summary.check_item(&record.event["item"]);
            summary.value(&record.event, 0);
            for asset in &record.assets {
                summary.text(&asset.location);
            }
            if record
                .event
                .get("outputDeferred")
                .is_some_and(|v| v != false)
            {
                summary.gap(Gap::InconsistentHistory);
            }
        }
        summary
    }

    fn field(&mut self, name: &str, value: &Value, depth: usize) {
        if let (Some(kind), Some(s)) = (label(name), value.as_str()) {
            if plausible(s, kind) {
                self.hit(kind);
                return;
            }
        }
        self.value(value, depth + 1);
    }

    fn value(&mut self, v: &Value, depth: usize) {
        if depth > 64 {
            self.gap(Gap::Depth);
            return;
        }
        match v {
            Value::String(s) => self.text(s),
            Value::Array(rows) => {
                for row in rows {
                    self.value(row, depth + 1);
                }
            }
            Value::Object(fields) => {
                match v["type"].as_str() {
                    Some("image" | "localImage" | "inputImage" | "audio") => {
                        self.gap(Gap::NonText);
                    }
                    Some("text") if !v["text"].is_string() => self.gap(Gap::Missing),
                    _ => {}
                }
                for (name, child) in fields {
                    self.field(name, child, depth);
                }
            }
            _ => {}
        }
    }

    // Consume a recognized assignment and its value together, so a prefixed
    // literal is counted once. Never join distinct fields or history items.
    fn text(&mut self, s: &str) {
        locate("", s, |kind, _| self.hit(kind));
    }
}
pub fn locate<'a>(name: &str, mut s: &'a str, mut hit: impl FnMut(Category, &'a str)) {
    if let Some(kind) = label(name).filter(|k| plausible(s, *k)) {
        hit(kind, s);
        return;
    }
    while !s.is_empty() {
        if let Some(rest) = s.strip_prefix("-----BEGIN ") {
            if let Some(end) = rest
                .get(..rest.floor_char_boundary(rest.len().min(48)))
                .and_then(|r| r.find("-----"))
            {
                if matches!(
                    &rest[..end],
                    "PRIVATE KEY"
                        | "RSA PRIVATE KEY"
                        | "EC PRIVATE KEY"
                        | "OPENSSH PRIVATE KEY"
                        | "ENCRYPTED PRIVATE KEY"
                        | "DSA PRIVATE KEY"
                ) {
                    hit(Category::PrivateKey, &s[..11 + end + 5]);
                    s = &rest[end + 5..];
                    continue;
                }
            }
        }
        let n = s
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            .count();
        if n == 0 {
            s = &s[s.chars().next().unwrap().len_utf8()..];
            continue;
        }
        let word = &s[..n];
        s = &s[n..];
        let key = word.strip_prefix("--").unwrap_or(word);
        let bearer = key.eq_ignore_ascii_case("bearer");
        let rest = s
            .strip_prefix(['\'', '"'])
            .unwrap_or(s)
            .trim_start_matches([' ', '\t']);
        let rhs = if (bearer || word.starts_with("--")) && s.starts_with([' ', '\t']) {
            Some(rest)
        } else {
            rest.strip_prefix(['=', ':'])
        };
        if let (Some(kind), Some(rhs)) = (label(key), rhs) {
            let rhs = rhs.trim_start_matches([' ', '\t']);
            let value = if let Some(inner) = rhs.strip_prefix(['\'', '"']) {
                inner
                    .split([rhs.chars().next().unwrap(), '\n'])
                    .next()
                    .unwrap()
            } else {
                rhs.split(|c: char| c.is_whitespace() || ",;'\"&)]}".contains(c))
                    .next()
                    .unwrap()
            };
            if plausible(value, kind)
                && !value.starts_with(['=', '>'])
                && !value
                    .split_once('=')
                    .is_some_and(|(k, _)| label(k).is_some())
            {
                hit(kind, value);
                s = &rhs[usize::from(rhs.starts_with(['\'', '"'])) + value.len()..];
                continue;
            }
        }
        if prefixed(word, &["sk-", "AIza", "AKIA"]) {
            hit(Category::ApiKey, word);
        } else if prefixed(
            word,
            &["ghp_", "gho_", "github_pat_", "glpat-", "xoxb-", "xoxp-"],
        ) {
            hit(Category::Token, word);
        }
    }
}

fn label(name: &str) -> Option<Category> {
    match name.to_ascii_lowercase().as_str() {
        "password" | "passwd" | "db_password" => Some(Category::Password),
        "api_key" | "apikey" | "api-key" | "x-api-key" | "openai_api_key" => Some(Category::ApiKey),
        "token" | "access_token" | "access-token" | "accesstoken" | "bearer" | "github_token" => {
            Some(Category::Token)
        }
        _ => None,
    }
}

fn prefixed(word: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| {
        word.strip_prefix(prefix).is_some_and(|tail| {
            tail.len() >= 16
                && tail.contains(|c: char| c.is_ascii_digit())
                && tail.contains(|c: char| c.is_ascii_alphabetic())
        })
    })
}

fn plausible(value: &str, kind: Category) -> bool {
    !value.trim().is_empty()
        && !value.starts_with(['$', '<', '{', '*', '%', '[', '`'])
        && !matches!(
            value.to_ascii_lowercase().as_str(),
            "null" | "none" | "true" | "false" | "redacted" | "changeme" | "password"
        )
        && !value.starts_with("--")
        && (kind == Category::Password
            || (value.len() >= 12 && !value.contains(char::is_whitespace)))
}
