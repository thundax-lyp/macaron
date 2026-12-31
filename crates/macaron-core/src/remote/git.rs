use super::Result;
use crate::credential::Target;
use crate::credential::MISSING;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
const BAD: &str = "无法确认 Git 专用仓库、权限或分支版本。请核对目标并重新预览。";
#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    url: String,
    branch: String,
}
impl Endpoint {
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn new(url: &str, branch: &str) -> Result<Self> {
        let e = Self {
            url: url.into(),
            branch: branch.into(),
        };

        if branch.starts_with('-')
            || branch.ends_with('.')
            || branch.contains("..")
            || branch.contains("@{")
            || branch
                .bytes()
                .any(|c| c <= 32 || c == 127 || b"~^:?*[\\".contains(&c))
            || (!branch.is_empty()
                && branch
                    .split('/')
                    .any(|p| p.is_empty() || p.starts_with('.') || p.ends_with(".lock")))
        {
            return Err(BAD);
        }
        if let Some(p) = e.path() {
            if !url.starts_with("file:///")
                || url.starts_with("file:////")
                || url.contains(['@', '?', '#', '%', '\\'])
                || url.contains(char::is_control)
                || !p.is_absolute()
                || !p.to_string_lossy().ends_with(".git")
            {
                return Err(BAD);
            }
        } else {
            e.account()?;
            let rest = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://127.0.0.1:"))
                .ok_or(MISSING)?;
            let (host, path) = rest.split_once('/').ok_or(BAD)?;
            if host.is_empty()
                || path.split('/').any(|p| matches!(p, "" | "." | ".."))
                || url.starts_with("http:") && host.parse::<u16>().is_err()
            {
                return Err(BAD);
            }
        }
        Ok(e)
    }
    pub fn path(&self) -> Option<&Path> {
        let p = self.url.strip_prefix("file://")?;
        #[cfg(windows)]
        let p = p.strip_prefix('/').unwrap_or(p);
        Some(Path::new(p))
    }
    pub fn reference(&self) -> String {
        format!(
            "refs/heads/{}",
            if self.branch.is_empty() {
                "main"
            } else {
                &self.branch
            }
        )
    }
    pub fn account(&self) -> Result<Target> {
        Target::new("git", &[&self.url, &self.branch])
    }
    pub fn anchor(&self, home: &Path) -> PathBuf {
        home.join(format!(
            ".macaron-git-{:x}",
            Sha256::digest(json!(self).to_string())
        ))
    }
    pub fn parse(v: &Value) -> Result<Self> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            url: String,
            branch: String,
        }
        let e: Fields = serde_json::from_value(v.clone()).map_err(|_| BAD)?;
        Self::new(&e.url, &e.branch)
    }
}
