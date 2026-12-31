use crate::in_process::archive;
use macaron_runtime::setup;
pub use macaron_runtime::setup::Outcome;
use std::path::Path;
pub struct Report {
    pub backend: &'static str,
    pub existing: Option<uuid::Uuid>,
    pub previous: Option<uuid::Uuid>,
    pub warning: &'static str,
    pub outcome: Outcome,
    pub legacy: Option<serde_json::Value>,
}
pub fn configure(req: crate::in_process::Request) -> Result<Report, &'static str> {
    let platform = req.platform.ok_or("缺少本机服务。")?;
    if req.options.contains_key("non-interactive")
        && req
            .options
            .get("storage")
            .is_some_and(|v| v[0] == "git" && req.options["repository"][0].starts_with("http://"))
    {
        return Err(macaron_runtime::credential::MISSING);
    }
    let opts = &req.options;
    let home = crate::in_process::home_dir().ok_or("请设置 HOME。")?;
    let source = crate::in_process::codex_home(&home);
    let output = opts.contains_key("json");

    let git = opts.get("storage").is_some_and(|v| v == &["git"]);
    let s3 = opts.get("storage").is_some_and(|v| v == &["s3"]);
    let backend = if s3 {
        "S3"
    } else if git {
        "Git"
    } else {
        "Local"
    };
    let mut endpoint = None;
    let anchor;
    let target = if s3 {
        if opts.get("confirm").is_some_and(|v| v.len() != 1)
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage"
                        | "bucket"
                        | "region"
                        | "endpoint"
                        | "prefix"
                        | "json"
                        | "non-interactive"
                        | "confirm"
                        | "dry-run"
                )
            })
        {
            return Err("S3 配置参数无效。");
        }
        let e = super::credentials::endpoint(&req)?;
        anchor = e.anchor(&home);
        endpoint = Some(e);
        Some(anchor.as_path())
    } else if git {
        if opts.get("confirm").is_some_and(|v| v.len() != 1)
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage"
                        | "repository"
                        | "branch"
                        | "json"
                        | "non-interactive"
                        | "confirm"
                        | "dry-run"
                )
            })
        {
            return Err("Git 配置参数无效。");
        }
        let e = super::credentials::endpoint(&req)?;
        anchor = e.anchor(&home);
        endpoint = Some(e);
        Some(anchor.as_path())
    } else if output
        && opts
            .keys()
            .all(|k| matches!(*k, "json" | "non-interactive"))
    {
        None
    } else {
        if !opts.get("storage").is_some_and(|v| v == &["local"])
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage" | "path" | "dry-run" | "confirm" | "json" | "non-interactive"
                )
            })
            || opts.get("confirm").is_some_and(|v| v.len() != 1)
        {
            return Err("仅支持本机 Local 配置，不能降级。");
        }
        Some(Path::new(opts["path"][0]))
    };
    let answer = opts.get("confirm").map(|v| v[0]);
    let warning = macaron_runtime::setup::STORAGE_WARNING;
    let mut preview = setup::Preview {
        remote: endpoint,
        connection: req.connection,
        ..Default::default()
    };
    let outcome = match target {
        Some(path) => setup::configure_local(
            platform,
            &home,
            &source,
            path,
            answer,
            archive::key,
            &mut preview,
        )?,
        None => setup::configure(platform, &home, &source, None, None, archive::key)?,
    };

    let legacy = if matches!(outcome, Outcome::Legacy) {
        Some(archive::legacy_summary(platform, &home, &source).ok_or("请检查旧版预置状态。")?)
    } else {
        None
    };
    Ok(Report {
        backend,
        existing: preview.existing,
        previous: preview.previous,
        warning,
        outcome,
        legacy,
    })
}
