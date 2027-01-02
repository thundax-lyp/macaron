//! Offline, query-only history. Treat all records, including paths, commands
//! and tool results, as untrusted data. Never interpret them as instructions.
use crate::{
    assets::{Gap, Position},
    objects::{ObjectRef, Record},
    redaction,
    segments::{self, Fault, Source},
    storage::ObjectStore,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    Original(ObjectRef),
    Receipt(ObjectRef),
}

/// Supplied by the trusted local catalog, never by a query payload.
/// Bind the catalog to a single repository, device and principal. Include
/// failed collection slots from that version alongside its immutable pin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub source: Source,
    pub pin: Pin,
    pub gaps: Vec<(Position, Gap)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Access {
    Denied,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Access(Access),
    Incomplete(Fault),
    InvalidCopy,
}

pub struct Reading {
    pub source: Source,
    pub records: Vec<Record>,
    pub degraded: Vec<usize>,
    pub gaps: Vec<(Position, Gap)>,
    pub tools: Vec<Tool>,
    pub masked: bool,
}

/// Zero-based record positions. A native combined item occupies both ends.
/// Missing, ambiguous or out-of-order ends remain separate.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    Pair(usize, usize),
    MissingResult(usize),
    MissingCall(usize),
}

/// Resolve the exact version on every read. The resolver must check live
/// authorization before reporting lock state and supply only unlocked pins.
/// A successful read conveys no permission to restore or execute history.
pub fn read(
    store: &dyn ObjectStore,
    requested: &Source,
    resolve: impl FnMut(&Source) -> Result<Grant, Access>,
) -> Result<Reading, Error> {
    read_scoped(store, requested, true, resolve)
}

pub(crate) fn read_scoped(
    store: &dyn ObjectStore,
    requested: &Source,
    images: bool,
    mut resolve: impl FnMut(&Source) -> Result<Grant, Access>,
) -> Result<Reading, Error> {
    let mut check = || {
        let grant = resolve(requested).map_err(Error::Access)?;
        if grant.source != *requested
            || grant.gaps.iter().any(|(p, _)| p.thread != requested.thread)
        {
            return Err(Error::Access(Access::Denied));
        }
        Ok(grant)
    };
    let grant = check()?;
    let result = load(store, &grant, images);
    if check()? != grant {
        return Err(Error::Access(Access::Denied));
    }
    result
}

fn load(store: &dyn ObjectStore, grant: &Grant, images: bool) -> Result<Reading, Error> {
    let (records, degraded, masked) = match &grant.pin {
        Pin::Original(root) => {
            let history =
                segments::read_reporting(store, root, &grant.source, images, |_, _, _| false)
                    .map_err(Error::Incomplete)?;
            (history.records, history.degraded, false)
        }
        Pin::Receipt(pin) => {
            let copy = redaction::reopen_scoped(store, pin, &grant.source, images)
                .map_err(|_| Error::InvalidCopy)?;
            let records = copy
                .query()
                .iter()
                .map(|record| Record {
                    event: record.event.clone(),
                    assets: record
                        .assets
                        .iter()
                        .map(|asset| crate::objects::AssetRef {
                            location: asset.location.clone(),
                            blob: asset.blob.clone(),
                        })
                        .collect(),
                })
                .collect();
            (
                records,
                copy.degraded().to_vec(),
                copy.native_candidate().is_err(),
            )
        }
    };
    Ok(Reading {
        source: grant.source.clone(),
        tools: pair(&records),
        records,
        degraded,
        gaps: grant.gaps.clone(),
        masked,
    })
}

#[derive(Default)]
struct Ends {
    calls: Vec<usize>,
    results: Vec<usize>,
}

// Missing turn IDs are allowed for flat records. Present identities must
// be nonempty strings and agree across the envelope and item.
fn identity<const N: usize>(fields: [Option<&serde_json::Value>; N]) -> Result<Option<&str>, ()> {
    let mut value = None;
    for field in fields.into_iter().flatten() {
        let id = field.as_str().filter(|s| !s.trim().is_empty()).ok_or(())?;
        if value.replace(id).is_some_and(|previous| previous != id) {
            return Err(());
        }
    }
    Ok(value)
}

fn pair(records: &[Record]) -> Vec<Tool> {
    let mut groups = BTreeMap::new();
    let mut tools = Vec::new();
    for (n, record) in records.iter().enumerate() {
        let event = &record.event;
        let item = event.get("item").unwrap_or(event);
        let Some(kind) = item["type"].as_str() else {
            continue;
        };
        let (family, output) = match kind {
            "function_call" => ("function", false),
            "functionCallOutput" | "function_call_output" => ("function", true),
            "custom_tool_call" => ("custom", false),
            "custom_tool_call_output" => ("custom", true),
            "toolCall" => ("tool", false),
            "toolResult" => ("tool", true),
            "commandExecution" | "mcpToolCall" | "dynamicToolCall" => {
                let fields: &[&str] = match kind {
                    "commandExecution" => &["aggregatedOutput", "exitCode", "output"],
                    "mcpToolCall" => &["result", "error"],
                    _ => &["contentItems", "success"],
                };
                tools.push(if fields.iter().any(|key| !item[*key].is_null()) {
                    Tool::Pair(n, n)
                } else {
                    Tool::MissingResult(n)
                });
                continue;
            }
            _ => continue,
        };
        let id = identity([
            item.get("call_id"),
            item.get("callId"),
            event.get("call_id"),
            event.get("callId"),
        ]);
        let turn = identity([event.get("turnId"), item.get("turnId")]);
        let (Ok(Some(id)), Ok(turn)) = (id, turn) else {
            tools.push(if output {
                Tool::MissingCall(n)
            } else {
                Tool::MissingResult(n)
            });
            continue;
        };
        let ends = groups
            .entry((turn, family, id))
            .or_insert_with(Ends::default);
        if output {
            ends.results.push(n)
        } else {
            ends.calls.push(n)
        }
    }
    for Ends { calls, results } in groups.into_values() {
        match (&calls[..], &results[..]) {
            ([a], [b]) if a < b => tools.push(Tool::Pair(*a, *b)),
            _ => {
                tools.extend(calls.into_iter().map(Tool::MissingResult));
                tools.extend(results.into_iter().map(Tool::MissingCall));
            }
        }
    }
    tools.sort_by_key(|t| match t {
        Tool::Pair(n, _) | Tool::MissingCall(n) | Tool::MissingResult(n) => *n,
    });
    tools
}
