use super::*;
use crate::session::origin::{content, path, Receipt};

/// New, empty, read-only destination. Never resume a caller-specified thread.
pub fn analysis_thread(
    platform: Platform,
    dir: &Path,
    host: &Path,
    sync: &str,
    client: &mut impl Native,
) -> Option<Uuid> {
    let (thread, _) = start(platform, dir, host, sync, client, true)?;
    thread.0.parse().ok()
}

fn start(
    platform: Platform,
    dir: &Path,
    host: &Path,
    sync: &str,
    client: &mut impl Native,
    isolated: bool,
) -> Option<(NativeThreadId, Value)> {
    let binding = offline::scope(platform, dir, sync)?;
    let setup = &binding["setup"];
    if setup.get("git").is_some() || setup.get("s3").is_some() || sync == directory::DEFAULT {
        return None;
    }
    let project = binding["project"]["nativeProject"].as_str()?;
    let roots = &binding["project"]["roots"];
    project_matches(project, roots, |cursor| {
        client.projects(host.to_str()?, 100, cursor).ok()
    })?;
    let cwd = Path::new(roots[0].as_str()?);
    if isolated {
        let id = client.isolated_start(cwd)?;
        return (offline::scope(platform, dir, sync)? == binding).then_some((id, binding));
    }
    let (id, policy) = client.start_checked(cwd, Some(project), roots, None).ok()?;
    if policy["approvalPolicy"] != "never"
        || policy["sandbox"] != "readOnly"
        || offline::scope(platform, dir, sync)? != binding
    {
        return None;
    }
    Some((id, binding))
}

/// Only the explicitly confirmed CLI calls this path. Never retry a send.
pub fn create(
    platform: Platform,
    dir: &Path,
    host: &Path,
    sync: &str,
    client: &mut impl Native,
    text: &str,
    timeout: std::time::Duration,
) -> Option<Value> {
    if text.is_empty() || text.chars().any(char::is_control) || text.len() > 4096 {
        return None;
    }
    let risks = risk::scan(&[risk::Input::Authorized {
        display: false,
        source: risk::Source::Text(&ObjectRef::seal(text.as_bytes()), text.as_bytes()),
    }]);
    if !risks.counts.is_empty() || !risks.unchecked.is_empty() {
        return None;
    }
    let (id, binding) = start(platform, dir, host, sync, client, false)?;
    let setup = &binding["setup"];
    let project = binding["project"]["nativeProject"].as_str()?;
    let turn = client.first_turn(&id.0, text, timeout)?;
    let rows = client
        .pages(
            "thread/list",
            json!({"includedThreadIds":[id.0],"archived":false,"limit":100}),
        )
        .ok()?;
    let [row] = rows.as_slice() else { return None };
    if row["id"] != id.0 || row["projectId"] != project {
        return None;
    }
    let h = client
        .history(project, &id.0, false, Some((false, row)), None)
        .ok()?;
    let turns = crate::session::thread_info(&h).ok()?.turns?;
    let [t] = turns.as_slice() else { return None };
    if t.id != turn
        || t.inherited.is_some()
        || !h.metadata["forkedFromId"].is_null()
        || h.entries.first()?.first()?["item"]["type"] != "userMessage"
        || h.entries.first()?.first()?["item"]["content"][0]["text"] != text
        || offline::scope(platform, dir, sync)? != binding
    {
        return None;
    }
    let receipt = json!(Receipt {
        dataset: setup["dataset"].as_str()?.parse().ok()?,
        device: setup["device"].as_str()?.parse().ok()?,
        thread: id.0.parse().ok()?,
        turn: turn.parse().ok()?,
        content: content(t.clone(), &id.0, h.entries.into_iter().flatten())?
    });
    Some(json!({"receipt":receipt,"sha256":digest(receipt.clone())}))
}

pub fn trust(platform: Platform, dir: &Path, expected: &str, input: &str) -> Option<Value> {
    let r: Receipt = serde_json::from_str(input).ok()?;
    let value = json!(r);
    if digest(value.clone()) != expected
        || r.content.len() != 64
        || !r.content.bytes().all(|b| b.is_ascii_hexdigit())
        || [r.thread, r.turn, r.device, r.dataset]
            .iter()
            .any(Uuid::is_nil)
    {
        return None;
    }
    offline::checked_scopes(platform, dir)?;
    let key = path(dir, r.thread, r.turn);
    let value = json!({"receipt":value,"sha256":expected});
    if (platform.files.absent)(&key).ok()? {
        persist(platform, &key, &value)?;
    } else if (platform.files.read_setup)(&key).ok()? != value {
        persist(platform, &key.with_extension("conflict"), &json!(true))?;
        return None;
    }
    (platform.files.absent)(&key.with_extension("conflict"))
        .ok()?
        .then_some(json!({"trusted":expected}))
}
