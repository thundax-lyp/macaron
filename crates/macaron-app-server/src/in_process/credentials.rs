//! The browser handoff is provided by the local launcher. Only the service applies the result.
use macaron_runtime::credential::{Maintenance, Result, Target, BLOCKED};
pub fn manage(
    req: &crate::in_process::Request<'_>,
    exchange: impl FnOnce(&str, &str, bool) -> Result<Vec<u8>>,
) -> Result<bool> {
    let target = target(req)?;
    let endpoint = endpoint(req).ok();
    let conn = req.connection.as_ref().ok_or(BLOCKED)?;
    let check = |t: &Target, v: &[u8]| {
        crate::in_process::home_dir().is_some_and(|home| {
            endpoint
                .as_ref()
                .is_some_and(|e| conn.factory.verify(e, &home, t, v))
        })
    };
    let task = Maintenance {
        target: &target,
        vault: conn.vault.as_deref().ok_or(BLOCKED)?,
        verify: endpoint
            .is_some()
            .then_some(&check as macaron_runtime::credential::Verify),
    };

    operate(task, exchange)
}
pub(super) fn endpoint(
    req: &crate::in_process::Request<'_>,
) -> Result<macaron_runtime::remote::Endpoint> {
    use macaron_runtime::{git, remote::Endpoint, s3};
    let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
    match get("storage") {
        "git" => git::Endpoint::new(get("repository"), get("branch")).map(Endpoint::Git),
        "s3" => s3::Endpoint::new(get("bucket"), get("region"), get("endpoint"), get("prefix"))
            .map(Endpoint::S3),
        _ => Err(BLOCKED),
    }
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
