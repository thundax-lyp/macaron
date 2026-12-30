//! Local authorization only. A credential never grants upload permission.
use sha2::{Digest, Sha256};

pub type Result<T> = std::result::Result<T, &'static str>;
const BLOCKED: &str = "系统凭证库不可用，未使用明文回退。";
pub const MISSING: &str = "缺少已验证的授权，未上传。";
pub const UNAVAILABLE: &str = "后端验证不可用，不能保存或复用凭证。";

pub struct Target {
    pub label: String,
    account: String,
}

impl Target {
    /// Exact, ordered connection fields. Never fold case or share across branches.
    pub fn new(backend: &str, fields: &[&str]) -> Result<Self> {
        if !matches!(
            (backend, fields.len()),
            ("git", 2) | ("s3", 4) | ("local", 1)
        ) || fields[0].is_empty()
            || (backend == "s3" && fields[1].is_empty())
            || fields.iter().any(|v| {
                v.len() > 512
                    || !v
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b))
            })
        {
            return Err("请指定完整的非敏感 Git 或 S3 目标。");
        }
        let label = format!("{backend} [{}]", fields.join(" | "));
        let account = format!("{:x}", Sha256::digest(label.as_bytes()));
        Ok(Self { label, account })
    }

    pub fn id(&self) -> &str {
        &self.account
    }
}

pub trait Vault {
    fn read(&self, target: &Target) -> Result<Option<Vec<u8>>>;
    fn write(&self, target: &Target, value: &[u8]) -> Result<()>;
    fn remove(&self, target: &Target) -> Result<()>;
}

pub struct System;
fn entry(target: &Target) -> Result<keyring::Entry> {
    keyring::Entry::new("org.macaron.sync.credentials.v1", target.id()).map_err(|_| BLOCKED)
}
impl Vault for System {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        match entry(t)?.get_secret() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(BLOCKED),
        }
    }
    fn write(&self, t: &Target, v: &[u8]) -> Result<()> {
        entry(t)?.set_secret(v).map_err(|_| BLOCKED)
    }
    fn remove(&self, t: &Target) -> Result<()> {
        match entry(t)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(BLOCKED),
        }
    }
}

/// Adapters must check the exact endpoint and dataset without uploading.
pub type Verify<'a> = &'a dyn Fn(&Target, &[u8]) -> bool;

pub struct Maintenance<'a> {
    pub target: &'a Target,
    pub vault: &'a dyn Vault,
    pub verify: Option<Verify<'a>>,
}

impl Maintenance<'_> {
    pub fn apply(&self, body: &[u8]) -> Result<bool> {
        let t = self.target;
        if body == b"revoke" {
            self.vault.remove(t)?;
            return if self.vault.read(t)?.is_none() {
                Ok(false)
            } else {
                Err("未能确认撤销。")
            };
        }
        let verify = self.verify.ok_or(UNAVAILABLE)?;
        let existing;
        let value = if body == b"reuse" {
            existing = self.vault.read(t)?.ok_or(MISSING)?;
            existing.as_slice()
        } else {
            body.strip_prefix(b"update:").ok_or("未知凭证操作。")?
        };
        if value.is_empty() || !verify(t, value) {
            return Err("凭证验证失败，未保存。");
        }
        if body != b"reuse" {
            self.vault.write(t, value)?;
            if self.vault.read(t)?.as_deref() != Some(value) {
                return Err("无法确认系统凭证库写入结果。");
            }
        }
        Ok(true)
    }
}

pub mod vault;
