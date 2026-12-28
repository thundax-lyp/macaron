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
    let limit = arg("limit").unwrap_or("20").parse().ok()?;
    if term.trim().is_empty()
        || !(1..=100).contains(&limit)
        || matches!((req.since,req.until),(Some(a),Some(b)) if a>=b)
        || req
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
    let mut groups = Groups::default();
    let mut out = Results {
        limit,
        budget: 48000,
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
        membership.push((pin.epoch, scan.run(&mut out, Some(&mut groups))?));
        coverage.push(json!({"projectId":sync,"source":device,"snapshotId":snapshot}));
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
        Some(token) => match position(&scope, token)? {
            (i, 0) if i > 0 => i,
            _ => return None,
        },
    };
    out.skip = offset;
    out.budget = out
        .budget
        .min(63000usize.checked_sub(serde_json::to_vec(&coverage).ok()?.len())?);
    for group in groups.0.into_values() {
        // Do not split a thread or silently skip some of its versions.
        if group.row.to_string().len() > out.budget {
            return None;
        }
        out.push(|| group.row);
        if out.more {
            break;
        }
    }
    if offset > 0 && out.items.is_empty() {
        return None;
    }
    let next = out
        .more
        .then(|| cursor(&scope, offset + out.items.len(), 0));
    let mut gaps = vec![];
    for (missing, reason) in [
        (out.unknown, "unknownTime"),
        (out.unavailable, "unreadableHistory"),
        (out.oversized, "locatorTooLarge"),
    ] {
        if missing {
            gaps.push(json!({"reason":reason}));
        }
    }
    let mut report = json!({"success":gaps.is_empty(),"data":{"items":out.items,"nextCursor":next,
        "coverage":coverage,"gaps":gaps,"timeCoverageIncomplete":out.unknown,"messageIndexDegraded":out.degraded}});
    if !gaps.is_empty() {
        report["error"] = json!("查询不完整，请核对归档及查询范围。");
    }
    Some(report)
}
