//! Private receiving archive. Reuse immutable segments and media without importing the source head, configuration or reading grants.
use super::*;
use macaron_core::storage::local::Platform;
pub(in crate::restore) fn receive(
    platform: Platform,
    dir: &Path,
    v: &Verified,
    objects: &std::collections::BTreeMap<String, String>,
) -> Option<Vec<u8>> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut archive = archive(platform, dir, true)?;
    for (digest, encoded) in objects {
        let raw = STANDARD.decode(encoded).ok()?;
        if &format!("{:x}", Sha256::digest(&raw)) != digest {
            return None;
        }
        put(&mut archive, &raw).ok()?;
    }
    let reopened = crate::redaction::reopen(
        &archive,
        &v.member.receipt,
        &source(&v.member.thread, &v.proof.version.snapshot),
    )
    .ok()?;
    if !reopened.degraded().is_empty()
        || single::closure(&archive, &v.project, &v.member, &reopened)? != *objects
    {
        return None;
    }
    encode(&(&v.proof, &v.project, &v.member)).ok()
}
pub(in crate::restore) fn archive(platform: Platform, dir: &Path, create: bool) -> Option<Local> {
    let config = (platform.files.read_setup)(&dir.join("setup.json")).ok()?;
    let root = crate::setup::state_path(dir, &config, "received")?;
    if create && (platform.files.absent)(&root).ok()? {
        (platform.files.create_dir)(&root).ok()?;
    }
    (platform.files.private)(&root).ok()?;
    let archive = platform.open(&root).ok()?;

    Some(archive)
}
// Positive evidence only. Other versions in the series do not imply a handoff.
pub(in crate::restore) fn received_version(
    platform: Platform,
    dir: &Path,
    proof: &Completion,
    thread: &str,
) -> bool {
    let Some(store) = archive(platform, dir, false) else {
        return false;
    };
    let base = series(&proof.version.dataset, thread);
    // Count verified registrations, never a slot number supplied by a record.
    let prefix = format!("confirmation-series-{base}-");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let count = entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|n| n.strip_prefix(&prefix)) else {
                return false;
            };
            id.len() == 64
                && id
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                && (platform.files.read_setup)(&entry.path()).is_ok_and(|v| v == id)
        })
        .count();
    for slot in 0..count {
        let Ok(raw) = store.get(&received_key(&base, slot)) else {
            continue;
        };
        if decode::<(Completion, ProjectInfo, Member)>(&raw)
            .is_ok_and(|(saved, _, member)| member.thread == thread && json!(saved) == json!(proof))
        {
            return true;
        }
    }
    false
}
pub(in crate::restore) fn received_header(
    store: &Local,
    key: &Key,
    a: &Value,
) -> Option<(Completion, ProjectInfo, Member, ObjectRef)> {
    let proof: Completion = serde_json::from_value(a[0].clone()).ok()?;
    let thread = a[4].as_str()?;
    let raw = store.get(key).ok()?;
    let (saved, project, member): (Completion, ProjectInfo, Member) = decode(&raw).ok()?;
    if json!(saved) != a[0] || member.thread != thread {
        return None;
    }
    Some((proof, project, member, ObjectRef::seal(&raw)))
}
pub(super) fn verify_received(
    store: &Local,
    key: &Key,
    a: &Value,
    hashes: &Value,
) -> Option<Verified> {
    let (proof, project, member, head) = received_header(store, key, a)?;
    let thread = a[4].as_str()?;
    let data = crate::redaction::reopen(
        store,
        &member.receipt,
        &source(thread, &proof.version.snapshot),
    )
    .ok()?;
    if !data.degraded().is_empty() {
        return None;
    }
    single::closure(store, &project, &member, &data)?;
    let v = Verified {
        proof,
        project,
        member,
        data,
        head,
        selection: Value::Null,
    };
    (history(&v)? == *hashes).then_some(v)
}
