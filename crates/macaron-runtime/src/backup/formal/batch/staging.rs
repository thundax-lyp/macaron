use super::*;
impl<T: Native> Context<'_, T> {
    pub(super) fn stage_change(
        &self,
        store: &mut Local,
        change: Change,
        generation: Option<u64>,
        owner: &BTreeMap<String, String>,
        results: &mut Vec<Value>,
    ) -> Option<(Catalog, VersionRef)> {
        let device = self.device.source().id();
        let dataset = self.dataset;
        let c = change.prepared.catalog.clone();
        let scope = Scope::project(&c, dataset, device);
        let req = self.request(scope, change.snapshot, generation)?;
        let carry = change
            .carry
            .into_iter()
            .map(|m| reindex(store, m, change.snapshot))
            .collect::<Option<Vec<_>>>()?;
        if !change.prepared.sides.is_empty() {
            (self.valid)()?;
            restore::dependencies::stage_sides(
                self.platform,
                self.dir,
                store,
                &change.prepared.sides,
            )?;
        }
        let (_, v, c, root) = stage_project(store, &req, change.prepared, false, carry).ok()?;
        publication::stage_marker(store, &c, &v, root).ok()?;
        let scope = Scope::project(&c, dataset, device);
        let written = load(store, &scope, &v).ok()?;
        crate::repository::verification::verify_sides(store, &written.sides)?;
        verify_members(store, &v, written.members(), |m, masked| {
            results.push(json!({"threadId":m.thread,"publication":written.publication,"maskedCount":masked,"queryOnly":m.original.is_none(),"originalVerified":m.original.is_some(),"projectId":c.sync_id,"snapshotId":v.snapshot,"success":true,"carried":!owner.contains_key(&m.thread)}));
        })?;
        Some((c, v))
    }
}
