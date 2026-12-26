mod credentials;
use macaron_cli::archive;
use macaron_core::setup::{self, Outcome};
use serde_json::json;
use std::{
    env,
    path::{Path, PathBuf},
};

pub fn run(req: macaron_cli::Request) -> Result<u8, &'static str> {
    if req.options.contains_key("credentials") {
        return credentials::run(req);
    }
    if req.options.contains_key("non-interactive")
        && req
            .options
            .get("storage")
            .is_some_and(|v| matches!(v[0], "git" | "s3"))
    {
        return Err(macaron_core::credential::MISSING);
    }
    let opts = req.options;
    let home = macaron_cli::home_dir().ok_or("请设置 HOME。")?;
    let source = env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".codex"));
    let output = opts.contains_key("json");
    let dry = opts.contains_key("dry-run");
    let target = if output
        && opts
            .keys()
            .all(|k| matches!(*k, "json" | "non-interactive"))
    {
        None
    } else {
        if !opts.get("storage").is_some_and(|v| v == &["local"])
            || !opts.get("encrypted").is_some_and(|v| v == &["false"])
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage"
                        | "path"
                        | "encrypted"
                        | "dry-run"
                        | "confirm"
                        | "json"
                        | "non-interactive"
                )
            })
            || opts.get("confirm").is_some_and(|v| v.len() != 1)
        {
            return Err("仅支持本机 Local 明文配置，不能降级。");
        }
        Some(Path::new(opts["path"][0]))
    };
    let answer = opts.get("confirm").map(|v| v[0]);
    let warning = "推荐加密。明文存储即使默认遮盖，也可能暴露敏感内容。";
    let mut preview = setup::Preview::default();
    let outcome = match target {
        Some(path) => {
            setup::configure_local(&home, &source, path, answer, archive::key, &mut preview)?
        }
        None => setup::configure(&home, &source, None, None, archive::key)?,
    };
    let action = preview.existing.map_or_else(
        || "初始化空目录".to_owned(),
        |id| format!("加入已有数据集 {id}，不继承来源身份或授权"),
    );
    let switch = preview
        .previous
        .map_or(String::new(), |id| format!("，从 {id} 切换默认配置"));
    let (data, message) = match outcome {
        Outcome::Empty => (
            json!({"configured":false,"storage":null,"repository":null,"encrypted":null,"device":null}),
            "未配置".into(),
        ),
        Outcome::Legacy => (
            archive::legacy_summary(&home, &source).ok_or("请检查旧版预置状态。")?,
            "旧版预置配置".into(),
        ),
        Outcome::Saved(data) => (
            data,
            format!("已配置 Local 明文仓库。使用 setup --json 查看绑定。{warning}"),
        ),
        Outcome::Candidate(id) if !dry => {
            let question = format!("{warning} 确认{action}{switch}并保存本机配置？");
            if output {
                println!(
                    "{}",
                    json!({"schemaVersion":1,"success":false,"error":"需要确认。","confirmations":[{"id":id,"subject":"Local","question":question,"options":[{"value":"save","label":"保存"},{"value":"cancel","label":"取消"}]}]})
                )
            } else {
                println!("{question} 五分钟内追加 --confirm {id}=save 保存，放弃则不操作。")
            }
            return Ok(1);
        }
        Outcome::Candidate(_) => (
            json!({"configured":false,"storage":"local","repository":preview.existing.map_or_else(||"empty".to_owned(),|id|id.to_string()),"previous":preview.previous,"encrypted":false,"device":null,"dryRun":true,"redaction":"mask","warnings":[warning]}),
            format!("Local 预览：{action}{switch}，尚未保存。{warning}"),
        ),
    };
    if output {
        println!("{}", json!({"schemaVersion":1,"success":true,"data":data}))
    } else {
        println!("{message}")
    }
    Ok(0)
}
