use super::*;

// A saved boundary is evidence about this source only if both the ordered
// turn identities and their records still match the independently opened copy.
pub(super) fn cutoffs(
    source: &Project,
    locked: &Locked,
    dir: &Path,
    catalog: Option<&Catalog>,
    paused: &[String],
) -> Option<Value> {
    let (store, policy) = (&locked.store, &locked.policy);
    let prior = match catalog {
        Some(c) => Some(archived(store, policy, policy.device(), c)?),
        None => None,
    };
    // The archived logical member includes inherited turns. Its handoff
    // target exposes only the native suffix, under a different identity.
    let mut targets = BTreeMap::new();
    if let Some((v, s)) = &prior {
        for m in s.members() {
            let Some(row) = increment::read_row(
                locked.platform,
                dir,
                policy.dataset(),
                &s.sync_id,
                &m.thread,
            )?
            else {
                continue;
            };
            if let Some(target) = row.target() {
                if row.valid()
                    && !row.needs_history(v, m)?
                    && s.member(target).is_none()
                    && source.thread(target).is_some()
                {
                    targets
                        .insert(target.to_owned(), (m, row.offset()))
                        .is_none()
                        .then_some(())?;
                }
            }
        }
    }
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
        if let (Some((v, s)), Some(&(member, offset))) = (&prior, targets.get(id)) {
            let archived = member.info.turns.as_deref()?;
            let count = archived.len().checked_sub(offset)?;
            let verify = || {
                Increment::check_target(h, &member.original.as_ref()?.cwd)?;
                crate::lineage::verify_local_extension(
                    archived,
                    &increment::original(store, s, member)?,
                    turns,
                    &increment::canonical_events(h, id, &member.thread)?,
                    offset,
                    false,
                )
            };
            if count > 0 && verify().is_some() {
                saved = boundary(count);
                saved["snapshotId"] = json!(v.snapshot);
                matched = count == turns.len();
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
