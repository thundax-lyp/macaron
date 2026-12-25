use crate::Request;
use macaron_core::{capture::Gap, setup};
use serde_json::{json, Value};
use std::{env, path::PathBuf};
pub(super) fn run(req: Request) -> Result<u8, &'static str> {
    const INVALID: &str = "请指定一个已绑定的 --project <sync-id>，仅支持本机默认遮盖预览。";
    for (name, values) in &req.options {
        match *name {
            "json" | "non-interactive" | "dry-run" => (),
            "project" if values.len() == 1 => (),
            "redaction" if values == &["mask"] => (),
            _ => return Err(INVALID),
        }
    }
    let sync = req.options.get("project").ok_or(INVALID)?[0];
    let home = PathBuf::from(env::var_os("HOME").ok_or(INVALID)?);
    let (source, client) =
        crate::projects::connect().ok_or("无法连接本机 Codex，请检查来源和实验接口。")?;
    let (observed, gap) = match setup::preview(&home, &source, super::key, sync, &client) {
        Ok(data) => (
            data,
            "仅核对本机项目已发现的历史，覆盖未知，零命中不能证明项目为空。",
        ),
        Err(e) => (
            Value::Null,
            match e {
                Gap::Attached => "附属持久线程不支持，已暂停该项目。",
                Gap::InvalidScope | Gap::MissingProject => "项目授权无法确认，请重新检查绑定。",
                Gap::Changed | Gap::WrongIdentity => "归属或历史变化，已停止读取，请重新核对项目。",
                Gap::Cursor(_) | Gap::Duplicate(_) => "分页异常，无法核实覆盖范围。",
                _ => "历史不完整或接口受限，请检查来源后重试。",
            },
        ),
    };
    let ok = !observed.is_null();
    if req.options.contains_key("json") {
        let mut report = json!({"schemaVersion":1,"success":ok,"data":{"dryRun":true,"published":false,"complete":false,"enumeration":"unknown","observed":observed,"gap":gap}});
        if !ok {
            report["error"] = json!(gap)
        }
        println!("{report}")
    } else {
        if ok {
            println!(
                "活动 {}，归档 {}，轮次 {}，用户消息 {}，回答 {}，工具 {}，其他条目 {}",
                observed["active"],
                observed["archived"],
                observed["turns"],
                observed["users"],
                observed["answers"],
                observed["tools"],
                observed["other"]
            );
        }
        println!("预览未发布。{gap}");
    }
    Ok(u8::from(!ok))
}
