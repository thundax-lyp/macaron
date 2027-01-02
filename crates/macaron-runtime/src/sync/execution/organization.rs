//! Independent, version-bound field publications in the locked Local repository.
use super::*;
use macaron_core::{
    storage::local::RecordError,
    sync::preferences::{OrganizationField as FieldRow, Preferences},
};

const PIN: &str = "01984de2-8f74-7c91-a3b2-5c5e937cf318";

fn safe(name: &str) -> Option<()> {
    let mut sensitive = false;
    macaron_core::risk::locate("name", name, |_, _| sensitive = true);
    (!sensitive
        && !name.trim().is_empty()
        && name.len() <= 1024
        && !name.chars().any(char::is_control))
    .then_some(())
}

#[derive(Default, PartialEq, Eq, Clone)]
struct Section {
    pin: bool,
    group: Option<String>,
}
fn read(client: &impl Native, target: &str, native: &str) -> Option<Section> {
    let reply = client
        .inspect("thread/read", json!({"threadId":target}))
        .ok()?;
    let t = &reply["thread"];
    if t["id"] != target
        || !(t["projectId"] == native
            || native == crate::capture::UNASSIGNED && t.get("projectId")?.is_null())
    {
        return None;
    }
    let section = t.get("section")?;
    if section.is_null() {
        return Some(Section::default());
    }
    let pin = section["id"].as_str()? == PIN;
    Some(Section {
        pin,
        group: if pin {
            None
        } else {
            Some(section["name"].as_str()?.to_owned())
        },
    })
}

fn destination(client: &impl Native, section: &Section) -> Option<Value> {
    if !section.pin && section.group.is_none() {
        return Some(Value::Null);
    }
    let rows = client.pages("threadSection/list", json!({})).ok()?;
    rows.iter().find(|r| r["id"] == PIN)?;
    if section.pin {
        return Some(json!(PIN));
    }
    let name = section.group.as_ref()?;
    let mut matches = rows.iter().filter(|r| r["name"] == *name);
    let id = if let Some(row) = matches.next() {
        if matches.next().is_some() {
            return None;
        }
        row["id"].as_str()?.to_owned()
    } else {
        let result = client
            .restore_rpc("threadSection/create", json!({"name":name}))
            .ok()?;
        let row = &result["section"];
        if row["name"] != *name {
            return None;
        }
        row["id"].as_str()?.to_owned()
    };
    (id != PIN && !id.is_empty()).then(|| json!(id))
}

fn key(v: &VersionRef, project: &str, id: &str, pin: bool) -> Option<String> {
    Some(format!(
        "organization:{}",
        relationship::digest(&(&v.dataset, &v.device, project, id, pin))?
    ))
}
fn load(store: &Local, key: &str, pin: bool) -> Option<Option<(u64, FieldRow)>> {
    let (head, raw) = match store.read_record(key) {
        Ok(pair) => pair,
        Err(RecordError::Storage(Storage::Missing)) => return Some(None),
        Err(_) => return None,
    };
    let row: FieldRow = crate::objects::decode(&raw).ok()?;
    if row.scope != key || row.revision.is_nil() || bytes(&row).ok()? != raw {
        return None;
    }
    if let Some(v) = &row.value {
        if pin {
            (v == "pin").then_some(())?;
        } else {
            safe(v)?;
        }
    }
    Some(Some((head.version, row)))
}

pub(super) struct Organization<'a> {
    pub platform: Platform,
    pub dir: &'a Path,
    pub check: &'a Check<'a>,
    pub lock: &'a std::fs::File,
    pub version: &'a VersionRef,
    pub links: &'a BTreeMap<String, String>,
}
impl Organization<'_> {
    pub fn apply<T: Native>(
        &self,
        store: &mut Local,
        rows: &[Value],
        client: &T,
        mut connect: impl FnMut(bool) -> Option<T>,
        items: &mut Vec<Value>,
    ) -> Option<std::result::Result<Value, &'static str>> {
        let Self {
            platform,
            dir,
            check,
            lock,
            version,
            links,
        } = *self;
        let b = &check.binding["project"];
        let sync = b["syncId"].as_str()?;
        let native = b["nativeProject"].as_str()?;
        let settings = || {
            crate::binding::Settings::open(
                platform,
                &dir.join("identity"),
                check.policy.dataset(),
                &[],
            )
            .ok()?
            .preferences(sync)
            .ok()
        };
        let flags = settings()?;
        if flags == Preferences::default() {
            return Some(Ok(Value::Null));
        }
        for row in rows {
            let mut item =
                json!({"threadId":row["threadId"],"targetThreadId":row["targetThreadId"]});
            if flags.pins {
                item["pins"] = json!("notApplied");
            }
            if flags.groups {
                item["groups"] = json!("notApplied");
            }
            items.push(item);
        }
        let dataset = check.policy.dataset().parse().ok()?;
        let (object, raw) = crate::local::checks::metadata(dataset);
        store
            .configured(lock.try_clone().ok()?, &object, &raw)
            .ok()?;
        store.set_limits(dir, dataset, crate::local::Notice::default())?;
        let current = || {
            check.current(platform, dir)?;
            (settings()? == flags).then_some(())
        };
        current()?;
        let mut fields = vec![];
        let mut moves = vec![];
        for (index, row) in rows.iter().enumerate() {
            let id = row["threadId"].as_str()?;
            let target = links.get(id).map_or(id, String::as_str);
            let local = read(client, target, native)?;
            let mut next = local.clone();
            for pin in [true, false] {
                if !(if pin { flags.pins } else { flags.groups }) {
                    continue;
                }
                let value = if pin {
                    local.pin.then(|| "pin".to_owned())
                } else {
                    local.group.clone()
                };
                if let Some(name) = &value {
                    safe(name)?;
                }
                let scope = key(version, sync, id, pin)?;
                let (prior, old) = load(store, &scope, pin)?.unzip();
                let mut peer = None;
                if let Some((v, s)) = &check.peer {
                    if s.member(id).is_some() && check.moved_from.is_none() {
                        let remote = key(v, &s.sync_id, id, pin)?;
                        peer = load(store, &remote, pin)?
                            .map(|(_, r)| r)
                            .filter(|r| r.snapshot == v.snapshot);
                    }
                }
                let Some(field) = FieldRow::merge(
                    scope,
                    version.snapshot.clone(),
                    value,
                    old.as_ref(),
                    peer.as_ref(),
                    Uuid::new_v4,
                ) else {
                    return Some(Err("organizationConflict"));
                };
                if pin {
                    next.pin = field.value.is_some();
                } else {
                    next.group = field.value.clone();
                }
                if Some(&field) != old.as_ref() {
                    fields.push((prior, field));
                }
            }
            if next.pin && next.group.is_some() {
                return Some(Err("organizationConflict"));
            }
            if flags.pins && next.pin == local.pin {
                items[index]["pins"] = json!("unchanged");
            }
            if flags.groups && next.group == local.group {
                items[index]["groups"] = json!("unchanged");
            }
            if next != local {
                moves.push((index, target, local, next));
            }
        }
        for (index, target, old, next) in &moves {
            let mut writer = connect(true)?;
            let mut project = live(platform, &writer, dir, check.source, &check.policy, b)?;
            if check.project(platform, dir, &writer, &mut project)? != *links
                || read(&writer, target, native)? != *old
            {
                return None;
            }
            current()?;
            let dest = destination(&writer, next)?;
            current()?;
            if read(&writer, target, native)? != *old {
                return None;
            }
            let receipt = writer.restore_rpc(
                "thread/section/move",
                json!({"threadId":target,"sectionId":dest}),
            );
            writer.close();
            let observed = connect(false).and_then(|reader| read(&reader, target, native));
            let status = if observed.as_ref() == Some(next) {
                "verified"
            } else if observed.as_ref() == Some(old) {
                "notApplied"
            } else {
                "unknown"
            };
            if old.pin != next.pin {
                items[*index]["pins"] = json!(status);
            }
            if old.group != next.group {
                items[*index]["groups"] = json!(status);
            }
            if status != "verified" || receipt.ok() != Some(json!({})) {
                return None;
            }
        }
        current()?;
        for (prior, field) in &fields {
            store
                .commit_record(&field.scope, *prior, &bytes(field).ok()?)
                .ok()?;
        }
        Some(Ok(
            json!({"includePins":flags.pins,"includeGroups":flags.groups,"updated":moves.len(),"fieldWrites":fields.len()}),
        ))
    }
}
