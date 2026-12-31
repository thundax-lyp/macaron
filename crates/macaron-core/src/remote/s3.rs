use super::Result;
use crate::credential::Target;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use url::Url;
const BAD: &str = "无法确认 S3 专用桶、前缀或数据集，请核对目标。";
pub const RESIDUAL: &str = "S3 探测对象状态不明，可能残留，请核对专用前缀，已停止写入。";
pub const IO: &str = "S3 响应未确认，请重新读取。";
pub const ROOT: &str = ".macaron-s3-v1";
pub fn hash(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data))
}
#[derive(Clone, Serialize)]
pub struct Endpoint {
    bucket: String,
    region: String,
    endpoint: String,
    prefix: String,
}
impl Endpoint {
    pub fn bucket(&self) -> &str {
        &self.bucket
    }
    pub fn region(&self) -> &str {
        &self.region
    }
    pub fn new(bucket: &str, region: &str, endpoint: &str, prefix: &str) -> Result<Self> {
        let e = Self {
            bucket: bucket.into(),
            region: region.into(),
            endpoint: endpoint.into(),
            prefix: prefix.into(),
        };
        e.target()?;
        let label = |s: &str| {
            !s.is_empty()
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if !(3..=63).contains(&bucket.len())
            || !bucket.split('.').all(label)
            || !label(region)
            || !prefix.is_empty()
                && prefix
                    .split('/')
                    .any(|p| matches!(p, "" | "." | ".." | ROOT) || p.contains(':'))
        {
            return Err(BAD);
        }
        let origin = e.origin();
        let url = Url::parse(&origin).map_err(|_| BAD)?;
        if url.origin().ascii_serialization() != origin
            || !(url.scheme() == "https"
                || url.scheme() == "http" && url.host_str() == Some("127.0.0.1"))
        {
            return Err(BAD);
        }
        Ok(e)
    }
    pub fn parse(v: &Value) -> Result<Self> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            bucket: String,
            region: String,
            endpoint: String,
            prefix: String,
        }
        let e: Fields = serde_json::from_value(v.clone()).map_err(|_| BAD)?;
        Self::new(&e.bucket, &e.region, &e.endpoint, &e.prefix)
    }
    pub fn origin(&self) -> String {
        if self.endpoint.is_empty() {
            format!("https://s3.{}.amazonaws.com", self.region)
        } else {
            self.endpoint.clone()
        }
    }
    pub fn namespace(&self) -> String {
        if self.prefix.is_empty() {
            String::new()
        } else {
            format!("{}/", self.prefix)
        }
    }
    pub fn target(&self) -> Result<Target> {
        Target::new(
            "s3",
            &[&self.bucket, &self.region, &self.endpoint, &self.prefix],
        )
    }
    pub fn anchor(&self, home: &Path) -> PathBuf {
        home.join(format!(".macaron-s3-{}", hash(json!(self).to_string())))
    }
}
