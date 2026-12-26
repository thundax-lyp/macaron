#[path = "setup/credentials.rs"]
pub(crate) mod credentials;
use macaron_cli::archive;
use macaron_core::setup::{self, Outcome};
use serde_json::json;
use std::{
    env,
    path::{Path, PathBuf},
};

use macaron_core::{
    credential::Result as VaultResult,
    vault::{self, Input},
};
pub(crate) type Prompt = fn(&str, &Path) -> VaultResult<Input>;
pub(crate) fn prompt(action: &str, path: &Path) -> VaultResult<Input> {
    prompt_with(action, path, credentials::desktop)
}
pub(crate) fn prompt_with(
    action: &str,
    path: &Path,
    show: impl FnOnce(&str, &str, &str) -> bool,
) -> VaultResult<Input> {
    use macaron_app_server::credential::{CredentialPage, Outcome as Page};
    let (tx, rx) = std::sync::mpsc::channel();
    let id = format!("vault-{action}-{}", uuid::Uuid::new_v4());
    let mut grant = String::new();
    let page = CredentialPage::start(
        true,
        std::net::Ipv4Addr::LOCALHOST.into(),
        &id,
        std::time::Duration::from_secs(900),
        |k| {
            grant.push_str(k);
            true
        },
        move |_, b| Input::parse(b).is_ok_and(|i| tx.send(i).is_ok()),
    )
    .map_err(|_| vault::LOCKED)?;
    let label = format!("{id}\n{:?}", path);
    if !show(&page.url(), &grant, &label) {
        page.cancel();
        return Err(vault::LOCKED);
    }
    if !matches!(page.wait(), Page::CredentialsReady) {
        return Err("未完成本机凭证确认。");
    }
    rx.try_recv().map_err(|_| vault::LOCKED)
}
fn paths() -> VaultResult<(PathBuf, PathBuf)> {
    let home = macaron_cli::home_dir().ok_or("请设置 HOME。")?;
    let source = env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".codex"));
    Ok((home, source))
}
pub(crate) fn once<T>(prompt: Prompt, run: impl FnOnce() -> T) -> VaultResult<T> {
    let (home, source) = paths()?;
    let root = macaron_core::backup::restore::configured_root(&home).ok_or(vault::LOCKED)?;
    vault::manage(
        &home,
        &source,
        &root,
        "once",
        || prompt("once", &root).map(Some),
        run,
    )
}
pub fn run(req: macaron_cli::Request, prompt: Prompt) -> Result<u8, &'static str> {
    if let Some(a) = req.options.get("vault-action") {
        let (home, source) = paths()?;
        let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
        let anchor;
        let root = match get("storage") {
            "git" => {
                anchor = macaron_core::git::Endpoint::new(get("repository"), get("branch"))?
                    .anchor(&home);
                anchor.as_path()
            }
            "s3" => {
                anchor = macaron_core::s3::Endpoint::new(
                    get("bucket"),
                    get("region"),
                    get("endpoint"),
                    get("prefix"),
                )?
                .anchor(&home);
                anchor.as_path()
            }
            _ => Path::new(req.options["path"][0]),
        };
        vault::manage(
            &home,
            &source,
            root,
            a[0],
            || prompt(a[0], root).map(Some),
            || (),
        )?;
        if req.options.contains_key("json") {
            println!(
                "{}",
                json!({"schemaVersion":1,"success":true,"data":{"action":a[0]}})
            )
        } else {
            println!("已完成凭证操作。改密不撤销恢复密钥、其他设备或旧副本。")
        }
        return Ok(0);
    }
    if req.options.contains_key("credentials") {
        return credentials::run(req);
    }
    if req.options.contains_key("non-interactive")
        && req
            .options
            .get("storage")
            .is_some_and(|v| v[0] == "git" && req.options["repository"][0].starts_with("http://"))
    {
        return Err(macaron_core::credential::MISSING);
    }
    let opts = req.options;
    let home = macaron_cli::home_dir().ok_or("请设置 HOME。")?;
    let source = env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".codex"));
    let encrypted = opts.get("encrypted").is_some_and(|v| v == &["true"]);
    let output = opts.contains_key("json");
    let dry = opts.contains_key("dry-run");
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
                        | "encrypted"
                        | "json"
                        | "non-interactive"
                        | "confirm"
                        | "dry-run"
                )
            })
        {
            return Err("S3 配置参数无效。");
        }
        let get = |k: &str| opts.get(k).map_or("", |v| v[0]);
        let e = macaron_core::s3::Endpoint::new(
            get("bucket"),
            get("region"),
            get("endpoint"),
            get("prefix"),
        )?;
        anchor = e.anchor(&home);
        endpoint = Some(macaron_core::remote::Endpoint::S3(e));
        Some(anchor.as_path())
    } else if git {
        if opts.get("confirm").is_some_and(|v| v.len() != 1)
            || !opts.keys().all(|k| {
                matches!(
                    *k,
                    "storage"
                        | "repository"
                        | "branch"
                        | "encrypted"
                        | "json"
                        | "non-interactive"
                        | "confirm"
                        | "dry-run"
                )
            })
        {
            return Err("Git 配置参数无效。");
        }
        let e = macaron_core::git::Endpoint::new(
            opts["repository"][0],
            opts.get("branch").map_or("", |v| v[0]),
        )?;
        anchor = e.anchor(&home);
        endpoint = Some(macaron_core::remote::Endpoint::Git(e));
        Some(anchor.as_path())
    } else if output
        && opts
            .keys()
            .all(|k| matches!(*k, "json" | "non-interactive"))
    {
        None
    } else {
        if !opts.get("storage").is_some_and(|v| v == &["local"])
            || !opts.contains_key("encrypted")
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
            return Err("仅支持本机 Local 配置，不能降级。");
        }
        Some(Path::new(opts["path"][0]))
    };
    let answer = opts.get("confirm").map(|v| v[0]);
    let warning = if encrypted {
        "加密仓库。密码与恢复密钥同时丢失将无法解锁。"
    } else {
        "推荐加密。明文存储即使默认遮盖，也可能暴露敏感内容。"
    };
    let mut preview = setup::Preview {
        remote: endpoint,
        encrypted,
        ..Default::default()
    };
    let outcome = match target {
        Some(path) => {
            match setup::configure_local(&home, &source, path, answer, archive::key, &mut preview) {
                Err(setup::INPUT_REQUIRED) if encrypted && answer.is_some() => {
                    preview.input = Some(prompt(
                        if preview.existing.is_some() {
                            "join"
                        } else {
                            "create"
                        },
                        path,
                    )?);
                    setup::configure_local(
                        &home,
                        &source,
                        path,
                        answer,
                        archive::key,
                        &mut preview,
                    )?
                }
                result => result?,
            }
        }
        None => setup::configure(&home, &source, None, None, archive::key)?,
    };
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
    let (data, message) = match outcome {
        Outcome::Empty => (
            json!({"configured":false,"storage":null,"repository":null,"encrypted":null,"device":null}),
            "未配置".into(),
        ),
        Outcome::Legacy => (
            archive::legacy_summary(&home, &source).ok_or("请检查旧版预置状态。")?,
            "旧版预置配置".into(),
        ),
        Outcome::Saved(data) if data["encrypted"] == true => (
            data,
            "已配置加密仓库。使用 --unlock 单次解锁或 remember 开启本机自动解锁。".into(),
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
            json!({"configured":false,"storage":backend.to_ascii_lowercase(),"repository":preview.existing.map_or_else(||"empty".to_owned(),|id|id.to_string()),"previous":preview.previous,"encrypted":encrypted,"device":null,"dryRun":true,"redaction":"mask","warnings":[warning]}),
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
