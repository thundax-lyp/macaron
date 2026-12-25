use macaron_core::setup;
use serde_json::json;
use std::{
    env,
    path::{Path, PathBuf},
};

pub fn run(req: macaron_cli::Request) -> Result<(), &'static str> {
    let opts = req.options;
    let home = PathBuf::from(env::var_os("HOME").ok_or("请设置 HOME。")?);
    let mut data =
        json!({"configured":false,"storage":null,"repository":null,"encrypted":null,"device":null});
    let message = if opts.contains_key("json")
        && opts
            .keys()
            .all(|k| matches!(*k, "json" | "non-interactive"))
    {
        setup::unconfigured(&home)?;
        "未配置"
    } else {
        if !opts.contains_key("dry-run")
            || !opts.get("storage").is_some_and(|v| v == &["local"])
            || !opts.get("encrypted").is_some_and(|v| v == &["false"])
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage" | "path" | "encrypted" | "dry-run" | "json" | "non-interactive"
                )
            })
        {
            return Err("当前仅支持 setup --json 和首次 Local 明文预览。");
        }
        let source = env::var_os("CODEX_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".codex"));
        setup::preview(&home, &source, Path::new(opts["path"][0]))?;
        let warning = "推荐加密。明文存储即使默认遮盖，也可能暴露敏感内容。";
        data = json!({"configured":false,"storage":"local","repository":"empty","encrypted":false,"device":null,"dryRun":true,"redaction":"mask","warnings":[warning]});
        "Local 空目录可作为候选，尚未保存。推荐加密。明文存储即使默认遮盖，也可能暴露敏感内容。"
    };
    if opts.contains_key("json") {
        println!("{}", json!({"schemaVersion":1,"success":true,"data":data}));
    } else {
        println!("{message}")
    }
    Ok(())
}
