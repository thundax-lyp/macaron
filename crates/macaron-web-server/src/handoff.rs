use crate::credential::{CredentialPage, Outcome};
use std::{net::Ipv4Addr, time::Duration};
const BLOCKED: &str = "无法安全交接一次性授权，请在本机桌面重试。";

pub fn exchange(
    id: &str,
    label: &str,
    restricted: bool,
    ttl: Duration,
    show: impl FnOnce(&str, &str, &str) -> bool,
) -> Result<Vec<u8>, &'static str> {
    let mut grant = String::new();
    let (tx, rx) = std::sync::mpsc::channel();

    let page = CredentialPage::start(
        true,
        Ipv4Addr::LOCALHOST.into(),
        id,
        ttl,
        |key| {
            grant.push_str(key);
            true
        },
        move |_, body| (!restricted || body == b"revoke") && tx.send(body.to_vec()).is_ok(),
    )
    .map_err(|_| BLOCKED)?;
    if !show(&page.url(), &grant, &format!("{}\n{id}", label)) {
        page.cancel();
        return Err(BLOCKED);
    }
    match page.wait() {
        Outcome::Cancelled => Err("已取消，未修改授权。"),
        Outcome::Expired => Err("授权已过期，未修改授权。"),
        Outcome::Failed => Err("未能提交凭证操作。"),
        Outcome::CredentialsReady => rx.try_recv().map_err(|_| BLOCKED),
    }
}
