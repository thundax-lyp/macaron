use super::*;
// Resolve representation safety before asking the user. This step alone
// grants no permission to publish, even for a fully verified copy.
pub(super) fn select(
    staged: Vec<Staged>,
    destination: &str,
    outcome: &mut Outcome,
    preserve: bool,
    protection: Protection,
) -> Result<Vec<Selected>> {
    if staged.is_empty() {
        return Ok(vec![]);
    }
    let items: Vec<_> = staged
        .iter()
        .map(|s| Item {
            identity: &s.member.thread,
            content: Content::Text(&s.original),
            display: false,
            representation: if preserve {
                Representation::Original
            } else {
                Representation::VerifiedMask(&s.text)
            },
            requires: &[],
        })
        .collect();
    let plan = || Plan {
        destination,
        protection,
        mode: Mode::Interactive,
        items: &items,
    };
    let pending = review::review(plan()).map_err(|_| Error::Invalid)?;

    let approved = pending
        .decide(Decision::Confirm, plan())
        .map_err(|_| Error::Invalid)?;
    for &(i, reason) in approved.skipped() {
        outcome
            .skipped
            .push((staged[i].member.thread.clone(), Skip::Review(reason)));
    }
    let mut keep = vec![false; staged.len()];
    for &(i, _) in approved.writes() {
        keep[i] = true;
    }
    Ok(staged
        .into_iter()
        .zip(keep)
        .filter(|(_, ok)| *ok)
        .map(|(s, _)| Selected {
            member: s.member,
            copy: s.copy,
        })
        .collect())
}

pub(super) struct Reuse {
    pub(super) version: VersionRef,
    pub(super) query_only: HashSet<String>,
}

impl Prepared {
    // Roots affect the receipt, but do not create a new business version.
    pub(super) fn reuse(&self, store: &dyn ObjectStore, scope: &Scope) -> Result<Option<Reuse>> {
        let (Some((last, history)), Some(previous)) =
            (self.catalog.versions.split_last(), &self.matching_tip)
        else {
            return Ok(None);
        };
        let paired = match history.last() {
            Some(v) if self.local_pair => previous
                .companion(self.publication, || load(store, scope, v))?
                .map(|s| (v, s)),
            _ => None,
        };
        let (last, previous) = match &paired {
            Some((v, s)) => (*v, s),
            None => (last, previous),
        };
        if (!self.sides.is_empty() && previous.sides != self.sides)
            || previous.publication != Some(self.publication)
            || previous.project.business() != self.info.business()
            || previous.skipped != self.outcome.skipped.len()
            || previous.members().len() != self.selected.len()
        {
            return Ok(None);
        }
        // Preparation consumes each authorized ID once. Selection only removes entries.
        for item in &self.selected {
            let m = &item.member;
            if !previous
                .member(&m.thread)
                .is_some_and(|old| old.reusable_as(m))
            {
                return Ok(None);
            }
        }
        let mut query_only = HashSet::new();
        crate::repository::verification::verify_members(
            store,
            last,
            previous.members(),
            |m, masked| {
                if masked > 0 {
                    query_only.insert(m.thread.clone());
                }
            },
        )
        .ok_or(Error::Invalid)?;
        let current = if self.local_pair && scope.threads.is_empty() {
            catalog_at(store, scope, &store.read_ref(&scope.project_name()?)?)?.versions
        } else {
            versions(store, scope)?
        };
        if current != self.catalog.versions {
            return Err(Storage::Conflict.into());
        }
        Ok(Some(Reuse {
            version: last.clone(),
            query_only,
        }))
    }
}
