use macaron_app_server::in_process::{
    setup::{configure, Outcome},
    BUSY, LOCK_UNAVAILABLE,
};
use serde_json::json;
pub fn run(
    req: crate::Request,
    credentials: impl FnOnce(&crate::Request) -> Result<bool, &'static str>,
) -> Result<u8, &'static str> {
    if req.options.contains_key("credentials") {
        let ready = credentials(&req)?;
        if req.options.contains_key("json") {
            println!(
                "{}",
                serde_json::json!({"schemaVersion":1,"success":true,"data":{"credentialsReady":ready}})
            )
        } else if ready {
            println!("凭证已验证。")
        } else {
            println!("本机授权已撤销。")
        }
        return Ok(0);
    }
    let output = req.options.contains_key("json");
    let dry = req.options.contains_key("dry-run");
    let preview = match configure(req) {
        Err(e) if output && matches!(e, BUSY | LOCK_UNAVAILABLE) => {
            println!("{}", macaron_app_server::in_process::writer_error(e));
            return Ok(1);
        }
        result => result?,
    };
    let backend = preview.backend;
    let warning = preview.warning;
    let s3 = backend == "S3";
    let git = backend == "Git";
    let action = preview.existing.map_or_else(
        || {
            if s3 {
                "初始化空 S3 专用桶或前缀".to_owned()
            } else if git {
                "初始化空 Git 专用仓库".to_owned()
            } else {
                "初始化空目录".to_owned()
            }
        },
        |id| format!("加入已有数据集 {id}，不继承来源身份或授权"),
    );
    let switch = preview
        .previous
        .map_or(String::new(), |id| format!("，从 {id} 切换默认配置"));
    let (data, message) = match preview.outcome {
        Outcome::Empty => (
            json!({"configured":false,"storage":null,"repository":null,"device":null}),
            "未配置".into(),
        ),
        Outcome::Legacy => (
            preview.legacy.ok_or("请检查旧版预置状态。")?,
            "旧版预置配置".into(),
        ),
        Outcome::Saved(data) => (
            data,
            format!("已配置 {backend} 明文仓库。使用 setup --json 查看绑定。{warning}"),
        ),
        Outcome::Candidate(id) if !dry => {
            let question = format!("{warning} 确认{action}{switch}并保存本机配置？");
            if output {
                println!(
                    "{}",
                    json!({"schemaVersion":1,"success":false,"error":"需要确认。","confirmations":[{"id":id,"subject":backend,"question":question,"options":[{"value":"save","label":"保存"},{"value":"cancel","label":"取消"}]}]})
                )
            } else {
                println!("{question} 五分钟内追加 --confirm {id}=save 保存，放弃则不操作。")
            }
            return Ok(1);
        }
        Outcome::Candidate(_) => (
            json!({"configured":false,"storage":backend.to_ascii_lowercase(),"repository":preview.existing.map_or_else(||"empty".to_owned(),|id|id.to_string()),"previous":preview.previous,"device":null,"dryRun":true,"redaction":"mask","warnings":[warning]}),
            format!("{backend} 预览：{action}{switch}，尚未保存。{warning}"),
        ),
    };
    if output {
        println!("{}", json!({"schemaVersion":1,"success":true,"data":data}))
    } else {
        println!("{message}")
    }
    Ok(0)
}
