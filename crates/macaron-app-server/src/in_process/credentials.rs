//! The browser handoff is provided by the local launcher. Only the service applies the result.
use macaron_runtime::credential::{Maintenance, Result, Target, BLOCKED};
pub fn manage(
    req: &crate::in_process::Request<'_>,
    exchange: impl FnOnce(&str, &str, bool) -> Result<Vec<u8>>,
) -> Result<bool> {
    let target = target(req)?;
    let endpoint = req
        .options
        .get("storage")
        .filter(|v| v == &&["git"])
        .and_then(|_| {
            macaron_runtime::git::Endpoint::new(
                req.options["repository"][0],
                req.options.get("branch").map_or("", |v| v[0]),
            )
            .ok()
        });
    let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
    let s3 = if get("storage") == "s3" {
        macaron_runtime::s3::Endpoint::new(
            get("bucket"),
            get("region"),
            get("endpoint"),
            get("prefix"),
        )
        .ok()
    } else {
        None
    };
    let check = |t: &Target, v: &[u8]| {
        crate::in_process::home_dir().is_some_and(|home| {
            s3.as_ref().is_some_and(|e| e.verify(&home, t, v))
                || endpoint.as_ref().is_some_and(|e| e.verify(&home, t, v))
        })
    };
    let task = Maintenance {
        target: &target,
        vault: req.vault.as_deref().ok_or(BLOCKED)?,
        verify: (endpoint.is_some() || s3.is_some())
            .then_some(&check as macaron_runtime::credential::Verify),
    };

    operate(task, exchange)
}
pub fn target(req: &crate::in_process::Request<'_>) -> Result<Target> {
    let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
    match get("storage") {
        "git" => Target::new("git", &[get("repository"), get("branch")]),
        "s3" => Target::new(
            "s3",
            &[get("bucket"), get("region"), get("endpoint"), get("prefix")],
        ),
        _ => Err("当前 Local 明文配置无凭证，请明确指定 Git 或 S3 目标。"),
    }
}

pub fn operate(
    task: Maintenance<'_>,
    exchange: impl FnOnce(&str, &str, bool) -> Result<Vec<u8>>,
) -> Result<bool> {
    let mode = if task.verify.is_some() {
        "manage"
    } else {
        "revoke"
    };
    let id = format!("{mode}-{}", task.target.id());

    let body = exchange(&id, &task.target.label, task.verify.is_none())?;
    task.apply(&body)
}
