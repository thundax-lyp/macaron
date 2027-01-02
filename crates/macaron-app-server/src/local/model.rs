//! Trusted native host only. One invocation owns the user interaction and
//! synchronous model sink. Neither is selected by a tool request.
use super::*;
use macaron_runtime::objects::ObjectRef;
use macaron_runtime::query::{self, offline::Binding};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    pub dataset: String,
    pub project: String,
    pub source: Uuid,
    pub thread: String,
    /// Local full versions have versionId == snapshotId.
    pub snapshot: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Purpose {
    Summarize,
    Answer,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    purpose: Purpose,
    material: usize,
    page: usize,
}

/// Kept by the native caller, never serialized into the model context.
pub struct Permit(Uuid);

struct Pinned {
    item: Material,
    binding: Binding,
    identity: (Uuid, ObjectRef),
}

pub struct Tool<'a> {
    local: &'a Local,
    parent: Parent,
    session: Uuid,
    purpose: Purpose,
    published: Vec<Pinned>,
    expires: Instant,
    send: &'a mut dyn FnMut(&[u8]) -> bool,
}

fn read(
    local: &Local,
    binding: &Binding,
    item: &Material,
    page: usize,
    expected: Option<&(Uuid, ObjectRef)>,
) -> Option<((Uuid, ObjectRef), Value)> {
    let source = item.source.to_string();
    let options = BTreeMap::from([
        ("snapshot", vec![item.snapshot.as_str()]),
        ("project", vec![item.project.as_str()]),
        ("from", vec![source.as_str()]),
    ]);
    let req = query::Request {
        positional: &[&item.thread],
        options: &options,
        since: None,
        until: None,
    };
    let mut version = None;
    let value = binding.read_page(
        local.host.platform,
        &local.home.join(".macaron"),
        &item.project,
        &req,
        |view, c, device, epoch| {
            if c["dataset"] != item.dataset || c["syncId"] != item.project || device != item.source
            {
                return None;
            }
            let manifest = view.member_manifest(&item.thread, &item.snapshot)?;
            let identity = (epoch, manifest);
            if expected.is_some_and(|pin| pin != &identity) {
                return None;
            }
            version = Some(identity);
            if expected.is_none() {
                // Pin the grant epoch and manifest before consent without reading message bodies.
                return Some(Value::Null);
            }
            query::model::page(view, &item.thread, &item.snapshot, page)
        },
    )?;
    Some((version?, value))
}

impl Local {
    /// Approval covers only masked text for the named versions. Scope both
    /// the permit and the sink to this call, including early return/unwind.
    pub fn with_model<T>(
        &self,
        parent: Parent,
        purpose: Purpose,
        items: Vec<Material>,
        confirm: impl FnOnce(Purpose, &[Material]) -> bool,
        mut send: impl FnMut(&[u8]) -> bool,
        run: impl FnOnce(&mut Tool<'_>, Permit) -> T,
    ) -> Option<T> {
        if items.is_empty() || items.len() > 100 {
            return None;
        }
        let expires = Instant::now() + Duration::from_secs(300);
        let dir = self.home.join(".macaron");
        let platform = self.host.platform;
        let mut published = Vec::new();
        {
            let _active = parent.admit()?;
            let _guard = (platform.files.try_directory_lock)(&dir, LockMode::Shared)?;
            for item in &items {
                let binding = Binding::pin(platform, &dir, &item.project, &self.target)?;
                let (identity, _) = read(self, &binding, item, 0, None)?;
                published.push(Pinned {
                    item: item.clone(),
                    binding,
                    identity,
                });
            }
        }
        if !confirm(purpose, &items) || Instant::now() >= expires {
            return None;
        }
        let session = Uuid::new_v4();
        let mut tool = Tool {
            local: self,
            parent,
            session,
            purpose,
            published,
            expires,
            send: &mut send,
        };
        Some(run(&mut tool, Permit(session)))
    }
}

impl Tool<'_> {
    /// An untrusted tool call can only select an approved index and page.
    /// No error payload, count or cursor crosses the sink on failure.
    pub fn submit(&mut self, permit: &Permit, input: &[u8]) -> Option<()> {
        if self.session != permit.0 || Instant::now() >= self.expires || input.len() > 4096 {
            return None;
        }
        let request: Read = serde_json::from_slice(input).ok()?;
        if request.purpose != self.purpose {
            return None;
        }
        let pin = self.published.get(request.material)?;
        let _active = self.parent.admit()?;
        let dir = self.local.home.join(".macaron");
        let _guard = (self.local.host.platform.files.try_directory_lock)(&dir, LockMode::Shared)?;
        let (_, data) = read(
            self.local,
            &pin.binding,
            &pin.item,
            request.page,
            Some(&pin.identity),
        )?;
        if Instant::now() >= self.expires {
            return None;
        }
        let bytes = serde_json::to_vec(&data).ok()?;
        (bytes.len() <= 65536 && Instant::now() < self.expires && (self.send)(&bytes)).then_some(())
    }
    pub fn revoke(&mut self) {
        self.expires = Instant::now();
    }
}
