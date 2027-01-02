use super::*;

pub(super) fn archive_prefix(h: &crate::capture::History, n: usize) -> Option<[u8; 32]> {
    let mut info = thread_info(h).ok()?;
    info.turns.as_mut()?.truncate(n);
    info.archived.take()?;
    signature(&info, h.entries.get(..n)?.iter().flatten().collect())
}
pub(super) fn archive_only(
    before: &Project,
    after: &Project,
    id: &str,
    value: bool,
) -> Option<bool> {
    let mut project = before.metadata.clone();
    project["recencyAt"] = after.metadata["recencyAt"].clone();
    let mut prior = index_threads(before, Some)?;
    let mut current = index_threads(after, Some)?;
    let old = prior.remove(id)?;
    let new = current.remove(id)?;
    Some(
        project == after.metadata
            && prior == current
            && new.archived == Some(value)
            && old.metadata["cwd"] == new.metadata["cwd"]
            && archive_prefix(old, old.turns.len())? == archive_prefix(new, new.turns.len())?,
    )
}

impl Check<'_> {
    fn intervening_archive(
        &self,
        platform: Platform,
        dir: &Path,
        id: &str,
        sent: bool,
        prior: &VersionRef,
    ) -> Option<bool> {
        let (version, peer) = self.peer.as_ref()?;
        if prior == version {
            return Some(false);
        }
        let device = version.device.parse().ok()?;
        let store = platform.repository(self.policy.root()?, dir)?;
        let d = branch(&store, &self.policy, device)?;
        let catalog = d.project(&peer.sync_id)?;
        let [_, range @ .., _] = prior.span(version, &catalog.versions)? else {
            return None;
        };
        let scope = Scope::project(catalog, self.policy.dataset(), device);
        // The verified tip may itself acknowledge the value we published,
        // even if the native user has already switched it back.
        let member = peer.member(id)?;
        let mut adopted = member.info.archived? == sent;
        let last = std::cell::LazyCell::new(|| {
            verified_history(platform, &store, peer, member, None).map(|(proof, _)| proof)
        });
        for v in range {
            let s = scope.syncable(&store, v)?;
            let entry = s.member(id)?;
            if entry.original.is_some() && entry.info.archived == Some(sent) {
                let (middle, _) = verified_history(platform, &store, &s, entry, None)?;
                if !middle.same(last.as_ref()?) {
                    return None;
                }
                adopted = true;
            }
        }
        Some(adopted)
    }
    pub(super) fn archive_fields(
        &self,
        platform: Platform,
        dir: &Path,
        sync: &str,
        data: &Project,
        links: &BTreeMap<String, String>,
        published: Option<&(VersionRef, Snapshot)>,
    ) -> Option<BTreeMap<String, Field>> {
        let mut fields = BTreeMap::new();
        let Some((version, peer)) = &self.peer else {
            return Some(fields);
        };
        let identity = platform.open(dir.join("identity")).ok()?;
        for m in peer.members() {
            let id = &m.thread;
            // Pending imports have no common field. Their independent consent
            // is requested only after resolving existing archive changes.
            let direct = self.returned.contains_key(id)
                || self
                    .batch
                    .increments()
                    .get(id)
                    .is_some_and(Increment::direct);
            let target = links.get(id).map(String::as_str);
            if target.is_none() && !direct {
                continue;
            }
            let remote = m.info.archived?;
            let local = data.thread(id)?.archived?;
            let dataset = self.policy.dataset();
            let name = baseline(platform, dir, dataset, sync, id)?;
            let (_, prior) = identity.baseline(&name, (dataset, sync, id)).ok()?.unzip();
            if let Some(row) = prior.as_ref().filter(|_| local != remote) {
                let (v, s) = published?;
                let member = s.member(id)?;
                if row.needs_history(v, member)? {
                    let store = platform.repository(self.policy.root()?, dir)?;
                    let d = own(platform, &store, &self.policy, dir, self.source)??;
                    let c = d.project(sync)?;
                    verify_span(platform, &store, c, row, (v, s, member))?;
                }
            }
            if let Some(field) = Field::plan(
                prior,
                version,
                (local, remote),
                (target, direct, self.advancing(id)),
                |sent, pending| self.intervening_archive(platform, dir, id, sent, pending),
            )? {
                fields.insert(id.clone(), field);
            }
        }
        Some(fields)
    }
}

#[test]
fn archive_readback_requires_exactly_one_target_and_unchanged_siblings() {
    use crate::capture::{History, Verification};
    let project = |ids: &[&str], archived| Project {
        metadata: json!({"recencyAt": 1}),
        requested_sources: &[],
        threads: ids
            .iter()
            .map(|&id| History {
                verification: Verification::LegacyFullRead,
                archived: Some(id == "t" && archived),
                metadata: json!({"id":id,"cwd":"/test","title":null,"name":null}),
                turns: vec![],
                entries: vec![],
                raw_entries: None,
            })
            .collect(),
    };
    let before = project(&["t", "s"], false);
    let mut after = project(&["s", "t"], true);
    after.metadata["recencyAt"] = json!(2);
    let verified = |p: &Project| archive_only(&before, p, "t", true) == Some(true);
    assert!(verified(&after));
    after.threads[0].metadata["name"] = json!("changed");
    assert!(!verified(&after));
    assert!(!verified(&project(&["t", "t"], true)));
    assert!(!verified(&before));
    assert_ne!(archive_only(&before, &before, "missing", true), Some(true));
}
