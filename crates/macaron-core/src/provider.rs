/// Verified host support intersected with caller permissions. The official
/// initialize result reports a version, not a method inventory.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Capabilities {
    pub read: bool,
    pub inject: bool,
}
#[derive(Clone, Copy, Default)]
pub enum Availability {
    Available,
    Missing,
    #[default]
    Unknown,
}
pub const DIAGNOSTIC_METHODS: [&str; 3] =
    ["thread/list", "project/list", "experimentalFeature/list"];
pub struct Diagnosis {
    pub version: Option<String>,
    pub connected: bool,
    pub methods: [Availability; 3],
}

use crate::{
    capture::*,
    contracts::{Failure, NativeThreadId, Provider},
};
use serde_json::Value;
use std::path::Path;
pub type Reply = Result<Value, Failure>;
pub trait Native: Provider<Content = Value> {
    fn isolated_start(&mut self, _cwd: &Path) -> Option<NativeThreadId> {
        None
    }
    fn isolated_answer(&mut self, _thread: &str, _text: &str) -> Option<String> {
        None
    }
    fn first_turn(
        &mut self,
        _thread: &str,
        _text: &str,
        _timeout: std::time::Duration,
    ) -> Option<String> {
        None
    }
    fn close(&mut self);
    fn start_restore(&mut self, cwd: &Path) -> Result<NativeThreadId, Failure>;
    fn start_in_project(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
    ) -> Result<NativeThreadId, Failure>;
    fn restore_trust_safe(&self, cwd: &Path) -> bool;
    fn start_checked(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
        model: Option<(&str, &str)>,
    ) -> Result<(NativeThreadId, Value), Failure>;
    fn set_name(&self, id: &str, name: &str) -> Option<()>;
    fn set_archived(&self, id: &str, archive: bool) -> Option<()>;
    fn restore_rpc(&self, method: &str, params: Value) -> Reply;
    fn upload(&self, path: &str, limit: usize) -> Result<Vec<u8>, crate::assets::ReadFailure>;
    fn inspect(&self, method: &str, params: Value) -> Reply;
    fn read_many(&self, ids: &[NativeThreadId]) -> Vec<Reply>;
    fn pages(&self, method: &'static str, args: Value) -> Checked<Vec<Value>>;
    fn capture(&self, scopes: &[Scope<'_>]) -> Checked<Vec<Project>>;
    fn history(
        &self,
        project: &str,
        key: &str,
        reverse: bool,
        listed: Option<(bool, &Value)>,
        authorize: Option<&dyn Fn() -> Checked<()>>,
    ) -> Checked<History>;
    fn projects(&self, source: &str, limit: usize, cursor: Option<&str>) -> Checked<Candidates>;
    fn preview_project(
        &self,
        project: &str,
        authorize: &dyn Fn(&Value) -> Checked<()>,
    ) -> Checked<Project>;
    /// Only for unattended source inspection. A nonempty list of truncated
    /// threads forbids using the returned project for coordination or writes.
    fn saving_project(
        &self,
        project: Option<&str>,
        authorize: &dyn Fn(&Value) -> Checked<()>,
    ) -> Checked<(Project, Vec<String>)>;
    fn moved_from(&self, thread: &str, prior: &str) -> Checked<Option<bool>>;
    fn verify_unassigned(&self, thread: &str) -> Checked<()>;
    fn unassigned(&self, authorize: &dyn Fn(&Value) -> Checked<()>) -> Checked<Project>;
}
pub type Session = Box<dyn Native>;
#[derive(Clone, Copy)]
pub enum Access<'a> {
    Capture,
    Restore,
    Restricted(&'a [&'a str]),
}
pub type Connect = fn(&Path, &Path, Access<'_>) -> Result<Option<Session>, Failure>;
pub type Diagnose = fn(&Path, &Path) -> Result<Diagnosis, Failure>;

impl Provider for Session {
    type Content = Value;
    fn read(&self, target: &NativeThreadId) -> Reply {
        (**self).read(target)
    }
    fn inject(&mut self, target: &NativeThreadId, items: &Value) -> Result<(), Failure> {
        (**self).inject(target, items)
    }
}
impl Native for Session {
    fn isolated_start(&mut self, cwd: &Path) -> Option<NativeThreadId> {
        (**self).isolated_start(cwd)
    }
    fn isolated_answer(&mut self, thread: &str, text: &str) -> Option<String> {
        (**self).isolated_answer(thread, text)
    }
    fn first_turn(
        &mut self,
        thread: &str,
        text: &str,
        timeout: std::time::Duration,
    ) -> Option<String> {
        (**self).first_turn(thread, text, timeout)
    }
    fn close(&mut self) {
        (**self).close()
    }

    fn start_restore(&mut self, cwd: &Path) -> Result<NativeThreadId, Failure> {
        (**self).start_restore(cwd)
    }

    fn start_in_project(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
    ) -> Result<NativeThreadId, Failure> {
        (**self).start_in_project(cwd, project, roots)
    }

    fn restore_trust_safe(&self, cwd: &Path) -> bool {
        (**self).restore_trust_safe(cwd)
    }

    fn start_checked(
        &mut self,
        cwd: &Path,
        project: Option<&str>,
        roots: &Value,
        model: Option<(&str, &str)>,
    ) -> Result<(NativeThreadId, Value), Failure> {
        (**self).start_checked(cwd, project, roots, model)
    }

    fn set_name(&self, id: &str, name: &str) -> Option<()> {
        (**self).set_name(id, name)
    }

    fn set_archived(&self, id: &str, archive: bool) -> Option<()> {
        (**self).set_archived(id, archive)
    }

    fn restore_rpc(&self, method: &str, params: Value) -> Reply {
        (**self).restore_rpc(method, params)
    }

    fn upload(&self, path: &str, limit: usize) -> Result<Vec<u8>, crate::assets::ReadFailure> {
        (**self).upload(path, limit)
    }

    fn inspect(&self, method: &str, params: Value) -> Reply {
        (**self).inspect(method, params)
    }

    fn read_many(&self, ids: &[NativeThreadId]) -> Vec<Reply> {
        (**self).read_many(ids)
    }

    fn pages(&self, method: &'static str, args: Value) -> Checked<Vec<Value>> {
        (**self).pages(method, args)
    }

    fn capture(&self, scopes: &[Scope<'_>]) -> Checked<Vec<Project>> {
        (**self).capture(scopes)
    }

    fn history(
        &self,
        project: &str,
        key: &str,
        reverse: bool,
        listed: Option<(bool, &Value)>,
        authorize: Option<&dyn Fn() -> Checked<()>>,
    ) -> Checked<History> {
        (**self).history(project, key, reverse, listed, authorize)
    }

    fn projects(&self, source: &str, limit: usize, cursor: Option<&str>) -> Checked<Candidates> {
        (**self).projects(source, limit, cursor)
    }

    fn preview_project(
        &self,
        project: &str,
        authorize: &dyn Fn(&Value) -> Checked<()>,
    ) -> Checked<Project> {
        (**self).preview_project(project, authorize)
    }

    fn saving_project(
        &self,
        project: Option<&str>,
        authorize: &dyn Fn(&Value) -> Checked<()>,
    ) -> Checked<(Project, Vec<String>)> {
        (**self).saving_project(project, authorize)
    }
    fn moved_from(&self, thread: &str, prior: &str) -> Checked<Option<bool>> {
        (**self).moved_from(thread, prior)
    }

    fn verify_unassigned(&self, thread: &str) -> Checked<()> {
        (**self).verify_unassigned(thread)
    }

    fn unassigned(&self, authorize: &dyn Fn(&Value) -> Checked<()>) -> Checked<Project> {
        (**self).unassigned(authorize)
    }
}
