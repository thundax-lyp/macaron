//! Shared CLI and trusted search-only RPC path. The caller retains the directory
//! lock until delivery. A cursor may narrow a freshly validated set, never grant it.
use super::*;
use crate::storage::Reference;
use history::{Request, SearchSnapshot};
use macaron_core::storage::local::Platform;
use std::collections::{BTreeMap, BTreeSet};

// Device selection and project permission are checked by the caller.
// Keep one directory and its readable versions for this request only.
pub(super) fn branch(
    store: &Local,
    dataset: &str,
    device: Uuid,
) -> std::result::Result<
    (
        String,
        crate::storage::Reference,
        Vec<directory::CheckedProject>,
    ),
    Storage,
> {
    let name = crate::repository::reference(dataset, device);
    let head = store.read_ref(&name)?;
    let projects =
        directory::read_projects(store, dataset, device, &head).map_err(|_| Storage::Denied)?;
    Ok((name, head, projects))
}

pub(super) struct Readable {
    catalog: Catalog,
    device: Uuid,
    versions: Vec<(VersionRef, Snapshot)>,
}
impl Readable {
    pub(super) fn open(
        store: &Local,
        dataset: &str,
        device: Uuid,
        (catalog, mut tip): directory::CheckedProject,
        filter: impl Fn(&str) -> bool,
    ) -> Option<Self> {
        let mut versions = vec![];
        for version in catalog.versions.iter().filter(|v| filter(&v.snapshot)) {
            let snapshot = if tip.as_ref().is_some_and(|s| s.snapshot == version.snapshot) {
                tip.take()?
            } else {
                load(store, &Scope::project(&catalog, dataset, device), version).ok()?
            };
            if project_readable(store, &snapshot, &version.snapshot) {
                versions.push((version.clone(), snapshot));
            }
        }
        Some(Self {
            catalog,
            device,
            versions,
        })
    }
    pub(super) fn threads(&self) -> Vec<&str> {
        self.versions
            .iter()
            .flat_map(|(_, s)| s.members().iter().map(|m| m.thread.as_str()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub(super) fn view<'a>(
        &'a self,
        store: &'a Local,
        dataset: &'a str,
        threads: &'a [&'a str],
        current: &'a dyn Fn() -> bool,
    ) -> published::Published<'a> {
        let mut scope = Scope::project(&self.catalog, dataset, self.device);
        scope.threads = threads;
        published::Published::new(store, scope, threads, current).restricted(&self.versions)
    }
}

// Recheck one source during member reads, then all selected publications before delivery.
fn head_checks<'a>(
    heads: &'a BTreeMap<Uuid, (String, Reference)>,
    read: impl Fn(&str) -> Option<Reference> + std::marker::Copy + 'a,
) -> BTreeMap<Uuid, impl Fn() -> bool + 'a> {
    heads
        .iter()
        .map(|(&device, (name, head))| (device, move || read(name).as_ref() == Some(head)))
        .collect()
}

enum Mode {
    History,
    Verify,
    Projects,
}

pub fn projects(platform: Platform, dir: &Path, req: &Request) -> Option<Value> {
    let fixed = req.options.get("snapshot").map(|v| v[0]);
    selected(platform, dir, None, req, fixed, Mode::Projects, |_| None)
}

fn project_page(req: &Request, entries: &[(Readable, Uuid)], epoch: Uuid) -> Option<Value> {
    let limit = req
        .options
        .get("limit")
        .map_or(Some(20usize), |v| v[0].parse().ok())?;
    if !(1..=100).contains(&limit) {
        return None;
    }
    // Select a single display version per sync ID, breaking timestamp ties by snapshot.
    let mut rows = BTreeMap::new();
    for (group, _) in entries {
        for (_, snapshot) in &group.versions {
            let row = rows.entry(&snapshot.sync_id).or_insert(snapshot);
            if (snapshot.created_at_ms, &snapshot.snapshot) > (row.created_at_ms, &row.snapshot) {
                *row = snapshot;
            }
        }
    }
    let ids: Vec<_> = rows.values().map(|s| (&s.sync_id, &s.snapshot)).collect();
    let cursor = |offset: usize| -> Option<String> {
        let key = serde_json::to_vec(&(
            epoch,
            &ids,
            limit,
            offset,
            req.options.get("snapshot"),
            req.options.get("source"),
        ))
        .ok()?;
        Some(format!("{offset}:{:x}", Sha256::digest(key)))
    };
    let start = match req.options.get("cursor") {
        None => 0,
        Some(v) => {
            let n = v[0].split_once(':')?.0.parse::<usize>().ok()?;
            if n == 0 || n >= rows.len() || !n.is_multiple_of(limit) || cursor(n)? != v[0] {
                return None;
            }
            n
        }
    };
    let items:Vec<_> = rows.values().skip(start).take(limit).map(|s|json!({
        "id":s.sync_id,"name":s.project.name,"roots":s.project.roots,"archived":s.project.archived,
        "threadCount":s.members().len()
    })).collect();
    let next = if start + items.len() < rows.len() {
        Some(cursor(start + limit)?)
    } else {
        None
    };
    Some(
        json!({"schemaVersion":1,"success":true,"data":{"items":items,"total":rows.len(),"nextCursor":next}}),
    )
}

fn selected(
    platform: Platform,
    dir: &Path,
    issued: Option<&BTreeMap<String, Binding>>,
    req: &Request,
    fixed: Option<&str>,
    mode: Mode,
    render: impl FnOnce(&[SearchSnapshot]) -> Option<Value>,
) -> Option<Value> {
    let verify = matches!(mode, Mode::Verify);
    let rpc = issued.map(|set| set.keys().map(String::as_str).collect::<Vec<_>>());
    let rpc = rpc.as_deref();
    let projects = req.options.get("project");
    let permitted = |g: &State, sync: &str| {
        g.granted
            && projects.is_none_or(|ids| ids.contains(&sync))
            && rpc.is_none_or(|ids| g.rpc && ids.contains(&sync))
    };
    // One checked environment per phase. Rebuild it before releasing the response.
    let access = || {
        let scopes = checked_scopes(platform, dir)?;
        let scope = |id: &str| scopes.get(id);
        let state = State::load_with(platform, dir, None, scope)?;
        let policy = sources::Policy::load_checked(platform, dir, scope(directory::DEFAULT)?)?;
        if let Some(set) = issued {
            for (id, b) in set {
                if scope(id)? != b.0 {
                    return None;
                }
            }
        }
        for g in &state.others {
            let id = g.sync()?;
            if permitted(g, id) && scope(id)? != g.scope {
                return None;
            }
        }
        Some((state, policy))
    };
    let initial = access()?;
    let (state, policy) = &initial;
    let own = policy.device();
    let setup = &state.scope["setup"];
    let store = platform.repository(Path::new(setup["target"].as_str()?), dir)?;
    let from = req
        .options
        .get("from")
        .map(|ids| {
            ids.iter()
                .map(|s| Uuid::parse_str(s).ok())
                .collect::<Option<BTreeSet<Uuid>>>()
        })
        .unwrap_or_else(|| Some(BTreeSet::new()))?;
    let mut grants = BTreeMap::new();
    for grant in std::iter::once(state).chain(&state.others) {
        let sync = grant.sync()?;
        if !permitted(grant, sync) {
            continue;
        }
        let peers = if rpc.is_some() {
            &grant.rpc_peers
        } else {
            &grant.peers
        };
        for id in peers
            .iter()
            .filter_map(|(&id, &epoch)| {
                (policy.access().peer_grant(id) == Some(epoch)).then_some(id)
            })
            .chain([own])
        {
            if !from.is_empty() && !from.contains(&id) {
                continue;
            }
            grants.insert((id, sync), grant);
        }
    }
    if grants.is_empty()
        || projects.is_some_and(|ids| ids.iter().any(|p| !grants.keys().any(|(_, s)| s == p)))
        || from.iter().any(|id| !grants.keys().any(|(d, _)| id == d))
    {
        return None;
    }
    let wanted = match (
        fixed,
        req.options
            .get("cursor")
            .filter(|_| !matches!(mode, Mode::Projects)),
    ) {
        (None, Some(values)) => Some(
            values
                .first()?
                .split_once(':')?
                .1
                .split(',')
                .collect::<BTreeSet<_>>(),
        ),
        _ => None,
    };
    let authorized = || access().as_ref() == Some(&initial);
    let mut unpublished = None;
    let mut heads = BTreeMap::new();
    let mut entries = vec![];
    let mut found = BTreeSet::new();
    let dataset = policy.dataset();
    let scope_key = grants.iter().map(|(k, v)| (k, v.epoch)).collect::<Vec<_>>();
    let key = serde_json::to_vec(&(&scope_key, policy.reading_sources().1, &from, rpc)).ok()?;
    let query_epoch = Uuid::from_bytes(Sha256::digest(key)[..16].try_into().ok()?);
    for device in grants.keys().map(|k| k.0).collect::<BTreeSet<Uuid>>() {
        let (name, head, catalogs) = if verify {
            let name = crate::repository::reference(dataset, device);
            let Ok(head) = store.read_ref(&name) else {
                continue;
            };
            let catalogs =
                directory::verification_project(&store, dataset, device, &head, fixed?).ok()?;
            (name, head, catalogs)
        } else {
            match branch(&store, dataset, device) {
            Ok(value) => value,
            // A reader may have joined without ever publishing a local branch.
            Err(Storage::Missing) if matches!(mode, Mode::Projects) && device == own => {
                unpublished = Some(crate::repository::reference(dataset, device));
                continue;
            }
            Err(_) if fixed.is_some() && !matches!(mode,Mode::Projects) => continue,
            Err(_) => return authorized().then(|| json!({"success":false,"error":"无法核实所选来源的发布记录，检索范围不完整。请指定可用来源。"})),
        }
        };
        let start = entries.len();
        for (catalog, tip) in catalogs {
            let Some(grant) = grants.get(&(device, catalog.sync_id.as_str())) else {
                continue;
            };
            if device == own && grant.scope["project"]["nativeProject"] != catalog.native_project {
                return None;
            }
            let grant_epoch = grant.epoch;
            let group = Readable::open(&store, dataset, device, (catalog, tip), |id| {
                fixed.is_none_or(|s| {
                    s == id
                        || req
                            .options
                            .get("compare")
                            .is_some_and(|ids| ids.contains(&id))
                }) && wanted.as_ref().is_none_or(|w| w.contains(id))
            })?;
            for (version, _) in &group.versions {
                if !found.insert(version.snapshot.clone()) {
                    return None;
                }
            }
            if !group.versions.is_empty() {
                let epoch = if fixed.is_some() && device == own {
                    grant_epoch
                } else {
                    query_epoch
                };
                entries.push((group, epoch));
            }
        }
        if fixed.is_none() || start != entries.len() {
            heads.insert(device, (name, head));
        }
    }
    let checks = head_checks(&heads, |name| store.read_ref(name).ok());
    if matches!(mode, Mode::Projects) {
        if fixed.is_some_and(|id| !found.contains(id)) {
            return None;
        }
        let result = project_page(req, &entries, query_epoch)?;
        if unpublished.is_some_and(|name| !matches!(store.read_ref(&name), Err(Storage::Missing))) {
            return None;
        }
        return (checks.values().all(|check| check()) && authorized()).then_some(result);
    }
    let threads: Vec<_> = entries.iter().map(|(g, _)| g.threads()).collect();
    let mut views = Vec::new();
    for ((g, epoch), ids) in entries.iter().zip(&threads) {
        // A fixed comparison stays inside one authorized device and project.
        // fixed() rejects multiple groups, open() rejects missing members.
        if let Some(id) = fixed.filter(|_| req.options.contains_key("compare")) {
            views.push((
                g.view(&store, dataset, ids, checks.get(&g.device)?)
                    .with_origins(platform, dir),
                id,
                *epoch,
            ));
            continue;
        }
        for pair @ (v, s) in &g.versions {
            if verify || !s.members().is_empty() || s.skipped != 0 {
                let view = g
                    .view(&store, dataset, ids, checks.get(&g.device)?)
                    .with_origins(platform, dir)
                    .restricted(std::slice::from_ref(pair));
                views.push((view, v.snapshot.as_str(), *epoch));
            }
        }
    }
    let mut pins: Vec<_> = views
        .iter()
        .map(|(view, snapshot, epoch)| SearchSnapshot {
            view,
            snapshot,
            epoch: *epoch,
        })
        .collect();
    pins.sort_by_key(|p| p.snapshot);
    let result = render(&pins)?;
    (checks.values().all(|check| check()) && authorized()).then_some(result)
}

pub fn search(
    platform: Platform,
    dir: &Path,
    issued: Option<&BTreeMap<String, Binding>>,
    req: &Request,
) -> Option<Value> {
    selected(platform, dir, issued, req, None, Mode::History, |pins| {
        let mut options = req.options.clone();
        options.retain(|k, _| matches!(*k, "project" | "since" | "until" | "cursor" | "limit"));
        history::search_snapshots(
            &Request {
                options: &options,
                ..*req
            },
            pins,
        )
    })
}

impl published::Published<'_> {
    /// Do not expose the less restrictive directory view to query callbacks.
    pub fn verify_fixed(platform: Platform, dir: &Path, req: &Request) -> Option<Value> {
        let id = req.options.get("snapshot")?[0];
        selected(platform, dir, None, req, Some(id), Mode::Verify, |pins| {
            let [pin] = pins else { return None };
            pin.view.verify(
                id,
                req.options.get("project").map(|v| v[0]),
                req.options.get("thread").map(|v| v[0]),
            )
        })
    }
}

pub fn fixed(
    platform: Platform,
    dir: &Path,
    req: &Request,
    render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
) -> Option<Value> {
    fixed_for(platform, dir, None, req, render)
}
pub fn fixed_for(
    platform: Platform,
    dir: &Path,
    issued: Option<&BTreeMap<String, Binding>>,
    req: &Request,
    render: impl FnOnce(&published::Published, &Value, Uuid, Uuid) -> Option<Value>,
) -> Option<Value> {
    selected(
        platform,
        dir,
        issued,
        req,
        Some(req.options.get("snapshot")?[0]),
        Mode::History,
        |pins| {
            let [pin] = pins else { return None };
            let (dataset, sync, device) = pin.view.search_source();
            let setup = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
            render(
                pin.view,
                &json!({"dataset":dataset,"syncId":sync,"target":format!("{}:{}",setup["target"],pin.epoch)}),
                device,
                pin.epoch,
            )
        },
    )
}

#[test]
fn member_checks_are_local_but_delivery_checks_every_source() {
    use std::cell::Cell;
    let head = Reference {
        version: 1,
        object: crate::objects::ObjectRef::seal(b"sample").key(),
    };
    for count in [2, 8] {
        let heads = (1..=count)
            .map(|i| (Uuid::from_u128(i), (i.to_string(), head.clone())))
            .collect();
        let reads = Cell::new(0);
        let changed = Cell::new(false);
        let checks = head_checks(&heads, |name| {
            reads.set(reads.get() + 1);
            let mut current = head.clone();
            if changed.get() && name == "1" {
                current.version += 1;
            }
            Some(current)
        });
        for device in heads.keys() {
            assert!(checks[device]());
        }
        assert!(checks.values().all(|check| check()));
        assert_eq!(reads.get(), 2 * count);
        changed.set(true);
        assert!(checks[&Uuid::from_u128(2)]());
        assert!(!checks.values().all(|check| check()));
    }
}
