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
    let pending = review_a::review(plan()).map_err(|_| Error::Invalid)?;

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
            same_business: s.same_business,
        })
        .collect())
}

pub(super) struct Reuse {
    pub(super) version: VersionRef,
    pub(super) query_only: HashSet<String>,
}

// Only the adjacent complementary publication is eligible. The keyed business
// digest covers the native input including unmasked records and membership.
// A partial capture or intervening change ends the pair.
pub(super) fn companion(
    store: &dyn ObjectStore,
    scope: &Scope,
    c: &Catalog,
    tip: &Snapshot,
    want: Publication,
) -> Result<Option<Snapshot>> {
    if tip.publication.is_none()
        || tip.publication == Some(want)
        || tip.skipped != 0
        || c.versions.len() < 2
    {
        return Ok(None);
    }
    let other = load(store, scope, &c.versions[c.versions.len() - 2])?;
    Ok(pair_matches(tip, &other, want).then_some(other))
}
pub(super) fn pair_matches(tip: &Snapshot, other: &Snapshot, want: Publication) -> bool {
    tip.skipped == 0
        && other.publication == Some(want)
        && other.skipped == 0
        && other.project.archived == tip.project.archived
        && other.project.roots == tip.project.roots
        && other.members.len() == tip.members.len()
        && other
            .members
            .iter()
            .zip(&tip.members)
            .all(|(a, b)| a.thread == b.thread && a.business == b.business)
}

impl Prepared {
    // Roots affect the receipt, but do not create a new business version.
    pub(super) fn reuse(&self, store: &dyn ObjectStore, scope: &Scope) -> Result<Option<Reuse>> {
        let (Some(last), Some(previous)) = (self.catalog.versions.last(), &self.previous) else {
            return Ok(None);
        };
        let paired = if self.local_pair && self.selected.iter().all(|s| s.same_business) {
            companion(store, scope, &self.catalog, previous, self.publication)?
        } else {
            None
        };
        let (last, previous) = match paired.as_ref() {
            Some(s) => (&self.catalog.versions[self.catalog.versions.len() - 2], s),
            None => (last, previous),
        };
        if previous.publication != Some(self.publication)
            || !self.selected.iter().all(|s| s.same_business)
            || previous.project.business() != self.info.business()
            || previous.skipped != self.outcome.skipped.len()
            || previous.members.len() != self.selected.len()
        {
            return Ok(None);
        }
        let mut members: Vec<_> = self.selected.iter().map(|s| &s.member).collect();
        members.sort_by(|a, b| a.thread.cmp(&b.thread));
        if !previous.members.iter().zip(members).all(|(a, b)| {
            a.thread == b.thread
                && a.business == b.business
                && a.original == b.original
                && a.info == b.info
                && a.content == b.content
                && a.masked == b.masked
        }) {
            return Ok(None);
        }
        let mut query_only = HashSet::new();
        for member in &previous.members {
            let src = source(&member.thread, &last.snapshot);
            let opened = crate::redaction::reopen(store, &member.receipt, &src)
                .map_err(|_| Error::Invalid)?;
            if opened.masked_count() > 0 {
                query_only.insert(member.thread.clone());
            }
        }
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
