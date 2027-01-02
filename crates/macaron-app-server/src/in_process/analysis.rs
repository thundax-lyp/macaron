//! Native CLI model handoff. The argument list only proposes a selection.
//! Confirmation comes from the terminal launcher. No target thread or send
//! channel can be supplied by argv or a history tool request.
use super::{Host, Request};
use crate::local::{
    model::{Coverage, Material, Purpose, Reading},
    Local,
};
use macaron_core::provider::{Access, Session};
use macaron_runtime::{restore::origin, sync::sources::Policy};
use serde::Deserialize;
use std::cell::RefCell;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    dataset: String,
    project: String,
    source: Uuid,
    thread: String,
    snapshot: String,
    page: usize,
}

pub fn run(
    req: &Request,
    host: Host,
    confirm: impl FnOnce(&str) -> bool,
) -> Option<Result<String, Vec<Coverage>>> {
    if req.command != "thread analyze" || req.options.contains_key("non-interactive") {
        return None;
    }
    let purpose = match req.positional.as_slice() {
        ["summarize"] => Purpose::Summarize,
        ["answer"] => Purpose::Answer,
        _ => return None,
    };
    let mut items = vec![];
    let mut pages = vec![];
    for raw in req.options.get("material")? {
        let Selection {
            dataset,
            project,
            source,
            thread,
            snapshot,
            page,
        } = serde_json::from_str(raw).ok()?;
        items.push(Material {
            dataset,
            project,
            source,
            thread,
            snapshot,
        });
        pages.push(page);
    }
    let destination = items.first()?.project.clone();
    let home = super::home_dir()?;
    let dir = home.join(".macaron");
    let source = super::codex_home(&home);
    let platform = host.platform;
    for path in [&home, &dir, &source] {
        (platform.files.private_path)(path, (platform.files.effective_uid)(), true)?;
    }
    let program = super::candidates(&std::env::var_os("PATH")?)
        .next()?
        .ok()?
        .canonicalize()
        .ok()?;
    let target = Policy::load(platform, &dir)?.root()?.to_owned();
    let local = Local {
        host,
        home,
        source,
        program,
        target,
    };
    let receiver = RefCell::new(None::<(Session, Uuid)>);
    let approve = |why: Purpose, list: &[Material]| {
        let task = why.task();
        let mut notice = format!(
            "一次模型分析（{task}），可能产生费用。将各页、标题、摘要及最近回答的遮盖文本发送到禁用工具的临时会话，回答仅在本次终端显示。\n请核对本机程序、配置目录与当前模型。\n{:?}\n{:?}",
            local.program, local.source
        );
        for (item, page) in list.iter().zip(&pages) {
            notice.push_str(&format!("\n{item:?} page={page}"));
        }
        notice.len() <= 4096 && confirm(&notice)
    };
    let answer = RefCell::new(None);
    let send = |bytes: &[u8]| {
        let mut session = receiver.borrow_mut();
        let Some((client, id)) = session.as_mut() else {
            return false;
        };
        let response = std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| client.isolated_answer(&id.to_string(), text))
            .filter(|v| !v.is_empty());
        let received = response.is_some();
        *answer.borrow_mut() = response
            .filter(|v| v.len() <= 65536)
            .and_then(|v| macaron_runtime::protection::redaction::model_text(&v))
            .filter(|v| {
                !v.chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
            });
        received
    };
    local.with_model(
        Reading::Terminal,
        purpose,
        items,
        approve,
        send,
        |tool, permit| {
            let task = req.begin_write().ok();
            let ready = task.as_ref().and_then(|_| {
                let mut client =
                    (local.host.connect)(&local.program, &local.source, Access::Restore).ok()??;
                let id = origin::analysis_thread(
                    platform,
                    &dir,
                    &local.source,
                    &destination,
                    &mut client,
                )?;
                receiver.replace(Some((client, id)));
                Some(())
            });
            let rows = tool.submit_selection(&permit, &pages, ready.is_some())?;
            Some(answer.borrow_mut().take().ok_or(rows))
        },
    )?
}
