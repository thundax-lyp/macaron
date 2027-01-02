//! Combine already selected, fixed publications under the caller's configuration lock.
use super::{
    search::{Results, Scan},
    *,
};
use std::collections::BTreeMap;

pub struct SearchSnapshot<'a> {
    pub view: &'a Published<'a>,
    pub snapshot: &'a str,
    pub epoch: Uuid,
}

#[derive(Default)]
pub(super) struct Groups(BTreeMap<String, Group>);
struct Group {
    row: Value,
    versions: HashMap<[u8; 32], usize>,
}
impl Groups {
    pub(super) fn add(&mut self, id: &str, key: Option<[u8; 32]>, mut row: Value, device: Uuid) {
        let project = row["projectId"].clone();
        let mut version = row["versions"][0].take();
        let group = self.0.entry(id.into()).or_insert_with(|| {
            row["versions"] = json!([]);
            Group {
                row,
                versions: HashMap::new(),
            }
        });
        let versions = group.row["versions"].as_array_mut().unwrap();
        let index = match key {
            Some(key) => *group.versions.entry(key).or_insert(versions.len()),
            None => {
                version["equivalence"] = json!("unknown");
                versions.len()
            }
        };
        version["projectId"] = json!(project);
        let location =
            json!({"projectId":project,"source":device,"snapshotId":version["snapshotId"]});
        if index == versions.len() {
            version["locations"] = json!([location]);
            versions.push(version);
        } else {
            let current = &mut versions[index];
            if current["originalSource"] != version["originalSource"] {
                current["originalSource"] = json!("unknown");
            }
            let sources = current["sources"].as_array_mut().unwrap();
            if !sources.contains(&json!(device)) {
                sources.push(json!(device));
            }
            current["locations"].as_array_mut().unwrap().push(location);
        }
    }
}

/// The caller must reselect and revalidate the pinned sources on every page.
/// Neither a pin nor an offset grants access. No partial result on loss of a grant.
pub fn search_snapshots(req: &Request, pins: &[SearchSnapshot]) -> Option<Value> {
    let [term] = req.positional else { return None };
    let arg = |k| {
        req.options
            .get(k)
            .and_then(|values| values.first().copied())
    };
    let limit = search::validate(req, term)?;
    if req
        .options
        .keys()
        .any(|k| !matches!(*k, "limit" | "cursor" | "project" | "since" | "until"))
    {
        return None;
    }
    let projects = req.options.get("project");
    let mut ordered = BTreeMap::new();
    let dataset = pins.first()?.view.search_source().0;
    for pin in pins {
        let (source_dataset, sync, device) = pin.view.search_source();
        if projects.is_some_and(|p| !p.contains(&sync)) {
            continue;
        }
        if source_dataset != dataset {
            return None;
        }
        if ordered.insert((sync, device, pin.snapshot), pin).is_some() {
            return None;
        }
    }
    if ordered.is_empty() {
        return None;
    }
    let mut snapshots = ordered.keys().map(|k| k.2).collect::<Vec<_>>();
    snapshots.sort_unstable();
    let suffix = format!(":{}", snapshots.join(","));
    let mut groups = Groups::default();
    let mut out = Results {
        limit,
        budget: 64999,
        ..Default::default()
    };
    let mut coverage = vec![];
    let mut membership = vec![];
    for ((sync, device, snapshot), pin) in ordered {
        let scan = Scan {
            req,
            view: pin.view,
            sync,
            device,
            snapshot,
            epoch: Some(pin.epoch),
            only: None,
            term,
        };
        let (members, incomplete) = scan.run(&mut out, Some(&mut groups))?;
        membership.push((pin.epoch, members));
        let mut entry = json!({"projectId":sync,"source":device,"snapshotId":snapshot});
        if incomplete {
            entry["captureIncomplete"] = json!(true);
        }
        coverage.push(entry);
    }
    let scope = json!([
        "search-groups-v1",
        dataset,
        coverage,
        membership,
        projects,
        term,
        limit,
        req.since.map(utc),
        req.until.map(utc)
    ]);
    let offset = match arg("cursor") {
        None => 0,
        Some(token) => match position(&scope, token.strip_suffix(&suffix)?)? {
            (i, 0) if i > 0 => i,
            _ => return None,
        },
    };
    out.skip = offset;
    for group in groups.0.into_values() {
        // Do not split a thread or silently skip some of its versions.
        if group.row.to_string().len() > out.budget {
            return Some(Results::too_large());
        }
        out.push(|| group.row);
        if out.more {
            break;
        }
    }
    out.finish(Value::Array(coverage), &scope, offset, None, &suffix)
}
