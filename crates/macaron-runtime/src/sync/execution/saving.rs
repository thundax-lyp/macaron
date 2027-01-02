use super::*;

// A saved boundary is evidence about this source only if both the ordered
// turn identities and their records still match the independently opened copy.
pub(super) fn cutoffs(
    source: &Project,
    store: &Local,
    policy: &Policy,
    catalog: Option<&Catalog>,
    paused: &[String],
) -> Option<Value> {
    let prior = match catalog {
        Some(c) => Some(archived(store, policy, policy.device(), c)?),
        None => None,
    };
    let mut rows = Vec::new();
    for h in &source.threads {
        let id = h.metadata["id"].as_str().filter(|id| clean(id))?;
        let info = thread_info(h).ok()?;
        let turns = info.turns.as_deref()?;
        let boundary =
            |n: usize| json!({"turnCount":n,"turnId":n.checked_sub(1).map(|i|&turns[i].id)});
        let mut saved = Value::Null;
        let mut matched = false;
        if let Some((v, m)) = prior.as_ref().and_then(|(v, s)| Some((v, s.member(id)?))) {
            if let Some(prefix) = m.info.turns.as_deref().filter(|t| turns.starts_with(t)) {
                if let Some((copy, _)) = verification::original(store, &v.snapshot, m) {
                    if copy.query().iter().map(|r| &r.event).eq(h
                        .entries
                        .get(..prefix.len())?
                        .iter()
                        .flatten())
                    {
                        saved = boundary(prefix.len());
                        saved["snapshotId"] = json!(v.snapshot);
                        matched = prefix.len() == turns.len();
                    }
                }
            }
        }
        let candidate = (!matched && !turns.is_empty()).then(|| boundary(turns.len()));
        rows.push(json!({
            "threadId":id,"saved":saved,"candidate":candidate,
            "unstableTail":paused.iter().any(|k|k==id)
        }));
    }
    Some(Value::Array(rows))
}
