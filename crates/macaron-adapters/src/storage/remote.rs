use super::{git, s3};
use macaron_core::storage::local::Local as HandleLocal;
use macaron_core::{
    contracts::Failure,
    remote::{Endpoint, Factory, Publication, Result, Store as Handle},
    storage,
};
use serde_json::Value;
use std::{fs::File, path::Path};
use uuid::Uuid;
pub(super) fn view_entries(
    view: &Path,
    bad: &'static str,
) -> Result<impl Iterator<Item = Result<String>>> {
    let entries = std::fs::read_dir(view).map_err(|_| bad)?;
    Ok(entries
        .map(move |entry| {
            entry
                .map_err(|_| bad)?
                .file_name()
                .into_string()
                .map_err(|_| bad)
        })
        .filter(|name| !matches!(name, Ok(n) if n == ".macaron.lock")))
}

pub struct Backends;
impl Factory for Backends {
    fn configured(&self, c: &Value, vault: crate::credential::Access) -> Result<Handle> {
        let store = if c.get("s3").is_some() {
            Store::S3(Box::new(s3::Store::configured(c, vault)?))
        } else {
            Store::Git(Box::new(
                git::GitStore::configured(c, vault)?.ok_or("Git 配置无效。")?,
            ))
        };
        Ok(Box::new(store))
    }
    fn connect(&self, e: &Endpoint, vault: crate::credential::Access) -> Result<Handle> {
        Ok(Box::new(match e {
            Endpoint::Git(e) => Store::Git(Box::new(git::GitStore::connect(e, vault)?)),
            Endpoint::S3(e) => Store::S3(Box::new(s3::Store::connect(e, vault)?)),
        }))
    }
    fn verify(
        &self,
        e: &Endpoint,
        home: &Path,
        t: &crate::credential::Target,
        value: &[u8],
    ) -> bool {
        match e {
            Endpoint::Git(e) => git::verify(e, home, t, value),
            Endpoint::S3(e) => s3::verify(e, home, t, value),
        }
    }
}
pub(crate) enum Store {
    Git(Box<git::GitStore>),
    S3(Box<s3::Store>),
}
macro_rules! delegate {
    ($this:expr,$s:ident,$body:expr) => {
        match $this {
            Self::Git($s) => $body,
            Self::S3($s) => $body,
        }
    };
}
impl Publication for Store {
    fn base(&self) -> &str {
        delegate!(self, s, &s.base)
    }
    fn view(&self) -> &Path {
        delegate!(self, s, &s.view)
    }
    fn separate(&self, p: &Path) -> bool {
        match self {
            Self::Git(g) => g.separate(p),
            Self::S3(_) => true,
        }
    }
    fn device(&self, id: Uuid) -> Result<(HandleLocal, File)> {
        let (v, f) = delegate!(self, s, s.device(id))?;
        Ok((Box::new(v), f))
    }
    fn snapshot(&self, id: &str) -> Option<HandleLocal> {
        Some(Box::new(delegate!(self, s, s.snapshot(id))?))
    }
    fn still_current(&self) -> bool {
        delegate!(self, s, s.still_current())
    }
    fn publish_with(
        &self,
        scope: &str,
        before: &mut dyn FnMut() -> std::result::Result<(), Failure>,
    ) -> std::result::Result<(), Failure> {
        delegate!(self, s, s.publish_with(scope, before))
    }
    fn initialize(&self) -> Result<()> {
        match self {
            Self::Git(g) => g
                .publish("repository")
                .map_err(|_| "Git 初始化未确认，请重读目标，禁止盲目重发。"),
            Self::S3(s) => s
                .publish_with("repository", || Ok(()))
                .map_err(|err| match err {
                    Failure::Rejected(msg) if msg == macaron_core::remote::s3::RESIDUAL => {
                        macaron_core::remote::s3::RESIDUAL
                    }
                    Failure::Rejected(msg) if msg == macaron_core::remote::s3::IO => {
                        macaron_core::remote::s3::IO
                    }
                    Failure::Rejected(_) => s3::UNSUPPORTED,
                    _ => "S3 初始化未确认，请重读目标，禁止盲目重发。",
                }),
        }
    }
}

pub(crate) use macaron_core::storage::dataset;
// Equal bytes require no write. A changed device object must be a reference.
pub(crate) fn needs_update(
    scope: &str,
    name: &str,
    id: &str,
    header: Option<&String>,
    previous: Option<&String>,
) -> Option<bool> {
    if let Some(old) = header {
        if old == id {
            return Some(false);
        }
        if scope != "repository" || !name.starts_with("obj-") {
            return None;
        }
    }
    if let Some(old) = previous {
        if old == id {
            return Some(false);
        }
        if scope != "repository" && !name.starts_with("ref-") {
            return None;
        }
    }
    Some(true)
}
#[test]
fn immutable_objects_and_mutable_references() {
    let id = Uuid::new_v4().to_string();
    let old = "old".to_owned();
    assert_eq!(needs_update(&id, "obj-x", "new", None, None), Some(true));
    assert_eq!(
        needs_update("repository", "obj-x", "old", Some(&old), None),
        Some(false)
    );
    assert_eq!(
        needs_update("repository", "ref-x", "new", Some(&old), None),
        None
    );
    assert_eq!(
        needs_update(&id, "obj-x", "old", None, Some(&old)),
        Some(false)
    );
    assert_eq!(needs_update(&id, "obj-x", "new", None, Some(&old)), None);
    assert_eq!(
        needs_update(&id, "ref-x", "new", None, Some(&old)),
        Some(true)
    );
    assert_eq!(
        needs_update("repository", "obj-x", "new", Some(&old), None),
        Some(true)
    );
    assert_eq!(needs_update(&id, "obj-x", "new", Some(&old), None), None);
}

pub(crate) fn snapshot_location<'a>(
    keys: impl Iterator<Item = &'a String>,
    id: &str,
) -> Option<(&'a str, String)> {
    let key = crate::local::object_name(&storage::marker(id)).ok()?;
    let suffix = format!("/{key}");
    let mut matches = keys.filter_map(|k| k.strip_suffix(&suffix));
    let scope = matches.next()?;
    Uuid::parse_str(scope).ok()?;
    matches.next().is_none().then_some((scope, key))
}
pub(crate) fn verify_device(path: &Path, scope: &str) -> Option<()> {
    verify_proof(&std::fs::read(path).ok()?, scope)
}
fn verify_proof(raw: &[u8], scope: &str) -> Option<()> {
    let proof: Value = serde_json::from_slice(raw).ok()?;
    (proof["version"]["device"] == scope).then_some(())
}
#[test]
fn unique_publication_and_device_identity() {
    let id = Uuid::new_v4().to_string();
    let key = crate::local::object_name(&storage::marker("snap")).unwrap();
    let keys = [format!("{id}/{key}"), format!("{}/{key}", Uuid::new_v4())];
    assert!(snapshot_location(keys.iter(), "other").is_none());
    assert!(snapshot_location(keys.iter(), "snap").is_none());
    assert_eq!(snapshot_location(keys[..1].iter(), "snap").unwrap().0, id);
    let raw = serde_json::to_vec(&serde_json::json!({"version":{"device":id}})).unwrap();
    assert_eq!(verify_proof(&raw, &id), Some(()));
    assert!(verify_proof(&raw, &Uuid::new_v4().to_string()).is_none());
    assert!(verify_proof(b"{}", &id).is_none());
}
