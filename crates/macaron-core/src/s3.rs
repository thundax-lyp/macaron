//! Path-style S3, one atomic index per dedicated bucket/prefix. Only the
//! conditional HEAD is mutable. A LIST never confers publication authority.
use crate::{
    contracts::Failure,
    credential::Target,
    local::{checks::*, Local},
};
use hmac::{Hmac, Mac};
use reqwest::{
    blocking::{Client, Response},
    Method, Url,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;
use zeroize::Zeroizing;

const BAD: &str = "无法确认 S3 专用桶、前缀或数据集，请核对目标。";
const DENIED: &str = "S3 拒绝访问，请检查授权和桶权限。";
const ABSENT: &str = "S3 桶或已引用对象不存在。";
pub(crate) const UNSUPPORTED: &str = "S3 条件写未通过或版本冲突，未降级覆盖。";
pub(crate) const RESIDUAL: &str = "S3 探测对象状态不明，可能残留，请核对专用前缀，已停止写入。";
pub(crate) const IO: &str = "S3 响应未确认，请重新读取。";
const ROOT: &str = ".macaron-s3-v1";
const LIMIT: u64 = 128 * 1024 * 1024;
fn hash(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
fn mac(key: &[u8], msg: &str) -> Vec<u8> {
    let mut h = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    h.update(msg.as_bytes());
    h.finalize().into_bytes().to_vec()
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    bucket: String,
    region: String,
    endpoint: String,
    prefix: String,
}
impl Endpoint {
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
    pub(crate) fn parse(v: &Value) -> Result<Self> {
        let e: Self = serde_json::from_value(v.clone()).map_err(|_| BAD)?;
        Self::new(&e.bucket, &e.region, &e.endpoint, &e.prefix)
    }
    fn origin(&self) -> String {
        if self.endpoint.is_empty() {
            format!("https://s3.{}.amazonaws.com", self.region)
        } else {
            self.endpoint.clone()
        }
    }
    fn namespace(&self) -> String {
        if self.prefix.is_empty() {
            String::new()
        } else {
            format!("{}/", self.prefix)
        }
    }
    fn target(&self) -> Result<Target> {
        Target::new(
            "s3",
            &[&self.bucket, &self.region, &self.endpoint, &self.prefix],
        )
    }
    pub fn anchor(&self, home: &Path) -> PathBuf {
        home.join(format!(".macaron-s3-{}", hash(json!(self).to_string())))
    }
    pub fn verify(&self, home: &Path, t: &Target, value: &[u8]) -> bool {
        let check = || -> Result<bool> {
            if self.target()?.id() != t.id() {
                return Err(BAD);
            }
            private(home)?;
            let dir = home.join(".macaron");
            let mut expected = None;
            if !absent(&dir)? {
                private(&dir)?;
                let path = dir.join("setup.json");
                if !absent(&path)? {
                    let c = read_setup(&path)?;
                    if c["s3"] == json!(self) {
                        expected = Some(
                            c["dataset"]
                                .as_str()
                                .ok_or(BAD)?
                                .parse::<Uuid>()
                                .map_err(|_| BAD)?,
                        );
                    }
                }
            }

            let anchor = self.anchor(home);
            if !absent(&anchor)? {
                private(&anchor)?;
                let local = Local::open(&anchor).map_err(|_| BAD)?;
                let id = crate::remote::dataset(&local).ok_or(BAD)?;
                if expected.is_some_and(|old| old != id) {
                    return Err(BAD);
                }
                expected = Some(id);
            }
            let s = Store::open(self, value)?;
            let public = s
                .api
                .client
                .get(format!(
                    "{}/{}/{}{ROOT}/HEAD",
                    self.origin(),
                    self.bucket,
                    self.namespace()
                ))
                .send()
                .map_err(|_| IO)?;
            if !matches!(public.status().as_u16(), 401 | 403) {
                return Err(DENIED);
            }

            Ok(expected.is_none() || expected == s.dataset)
        };
        check().unwrap_or(false)
    }
}

struct Api {
    e: Endpoint,
    auth: Zeroizing<Vec<u8>>,
    client: Client,
}
impl Api {
    fn new(e: &Endpoint, value: &[u8]) -> Result<Self> {
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| IO)?;
        Ok(Self {
            e: e.clone(),
            auth: Zeroizing::new(value.to_vec()),
            client,
        })
    }
    // The restricted alphabet is already URI-safe. Only ListObjectsV2 has a query.
    fn send(
        &self,
        method: Method,
        key: &str,
        data: &[u8],
        condition: Option<&str>,
    ) -> Result<Response> {
        let e = &self.e;
        let origin = e.origin();
        let host = origin.split_once("://").ok_or(BAD)?.1;
        let (path, query) = if key.is_empty() {
            (
                format!("/{}", e.bucket),
                format!(
                    "list-type=2&max-keys=1&prefix={}",
                    e.namespace().replace('/', "%2F")
                ),
            )
        } else {
            (
                format!("/{}/{}{ROOT}/{key}", e.bucket, e.namespace()),
                String::new(),
            )
        };
        let url = if query.is_empty() {
            format!("{origin}{path}")
        } else {
            format!("{origin}{path}?{query}")
        };
        let (access, secret) = std::str::from_utf8(&self.auth)
            .map_err(|_| DENIED)?
            .split_once(':')
            .ok_or(DENIED)?;
        if access.is_empty()
            || !access
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            || secret.is_empty()
            || !secret.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(DENIED);
        }
        let now = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
        let date = &now[..8];
        let payload = hash(data);
        let mut headers = BTreeMap::from([
            ("host", host),
            ("x-amz-content-sha256", &payload),
            ("x-amz-date", &now),
        ]);
        if let Some(tag) = condition {
            headers.insert(
                if tag == "*" {
                    "if-none-match"
                } else {
                    "if-match"
                },
                tag,
            );
        }
        let names = headers.keys().copied().collect::<Vec<_>>().join(";");
        let fields = headers
            .iter()
            .map(|(k, v)| format!("{k}:{v}\n"))
            .collect::<String>();
        let canonical = format!("{method}\n{path}\n{query}\n{fields}\n{names}\n{payload}");
        let scope = format!("{date}/{}/s3/aws4_request", e.region);
        let sign = format!("AWS4-HMAC-SHA256\n{now}\n{scope}\n{}", hash(canonical));
        let key = mac(format!("AWS4{secret}").as_bytes(), date);
        let key = mac(&mac(&mac(&key, &e.region), "s3"), "aws4_request");
        let signature = mac(&key, &sign)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders={names}, Signature={signature}"
        );
        let mut req = self
            .client
            .request(method, &url)
            .header("authorization", authorization);
        for (k, v) in headers {
            req = req.header(k, v)
        }
        let res = req.body(data.to_vec()).send().map_err(|_| IO)?;
        match res.status().as_u16() {
            401 | 403 => Err(DENIED),
            200 | 204 | 404 | 412 => Ok(res),
            405 | 501 => Err(UNSUPPORTED),
            _ => Err(IO),
        }
    }
    fn get(&self, key: &str) -> Result<Option<(String, Vec<u8>)>> {
        let res = self.send(Method::GET, key, &[], None)?;
        if res.status() == 404 {
            return Ok(None);
        }
        if res.status() != 200 {
            return Err(IO);
        }
        let tag = res
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .ok_or(BAD)?
            .to_string();
        if tag.len() < 3
            || !tag.starts_with('"')
            || !tag.ends_with('"')
            || !tag[1..tag.len() - 1]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err(BAD);
        }
        let mut data = Vec::new();
        res.take(LIMIT + 1).read_to_end(&mut data).map_err(|_| IO)?;
        if data.len() as u64 > LIMIT {
            return Err(BAD);
        }
        Ok(Some((tag, data)))
    }
    fn empty(&self) -> Result<bool> {
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct List {
            key_count: u64,
            is_truncated: bool,
            name: String,
            prefix: String,
            contents: Option<serde::de::IgnoredAny>,
        }
        let r = self.send(Method::GET, "", &[], None)?;
        if r.status() == 404 {
            return Err(ABSENT);
        }
        if r.status() != 200 {
            return Err(IO);
        }
        let list: List =
            quick_xml::de::from_reader(std::io::BufReader::new(r.take(65536))).map_err(|_| BAD)?;
        Ok(list.key_count == 0
            && !list.is_truncated
            && list.contents.is_none()
            && list.name == self.e.bucket
            && list.prefix == self.e.namespace())
    }
    fn read(&self, id: &str) -> Result<Vec<u8>> {
        if !digest(id) {
            return Err(BAD);
        }
        let (_, bytes) = self.get(&format!("objects/{id}"))?.ok_or(ABSENT)?;
        if hash(&bytes) != id {
            return Err(BAD);
        }
        Ok(bytes)
    }
    fn put(&self, data: &[u8]) -> Result<String> {
        if data.len() as u64 > LIMIT {
            return Err(BAD);
        }
        let id = hash(data);
        let r = self.send(Method::PUT, &format!("objects/{id}"), data, Some("*"))?;
        if !matches!(r.status().as_u16(), 200 | 412) || self.read(&id)? != data {
            return Err(BAD);
        }
        Ok(id)
    }
    fn probe(&self) -> Result<()> {
        let key = format!("probe/{}", Uuid::new_v4());
        let put = |tag: &str, body: &[u8]| {
            self.send(Method::PUT, &key, body, Some(tag))
                .map(|r| r.status().as_u16())
        };

        // A dropped first reply can still leave an object. The random body is
        // independent of the key, so a matching name alone never permits cleanup.
        let nonce = Uuid::new_v4();
        let bodies =
            ["first", "duplicate", "changed", "stale"].map(|phase| format!("{nonce}-{phase}"));
        let check = || -> Result<()> {
            if put("*", bodies[0].as_bytes())? != 200 {
                return Err(UNSUPPORTED);
            }
            let (tag, data) = self.get(&key)?.ok_or(IO)?;
            if data != bodies[0].as_bytes()
                || put("*", bodies[1].as_bytes())? != 412
                || put(&tag, bodies[2].as_bytes())? != 200
            {
                return Err(UNSUPPORTED);
            }
            let (updated, data) = self.get(&key)?.ok_or(IO)?;
            if updated == tag
                || data != bodies[2].as_bytes()
                || put(&tag, bodies[3].as_bytes())? != 412
                || self.get(&key)?.ok_or(IO)? != (updated, data)
            {
                return Err(UNSUPPORTED);
            }
            Ok(())
        };
        let result = check();
        let Some((tag, data)) = self.get(&key).map_err(|_| RESIDUAL)? else {
            return match result {
                Err(UNSUPPORTED) => Err(UNSUPPORTED),
                _ => Err(RESIDUAL),
            };
        };
        if !bodies.iter().any(|b| b.as_bytes() == data) {
            return Err(RESIDUAL);
        }
        let deleted = self.send(Method::DELETE, &key, &[], Some(&tag));
        if !matches!(self.get(&key), Ok(None)) {
            return Err(RESIDUAL);
        }
        if !matches!(deleted,Ok(r) if r.status()==204) {
            return Err(IO);
        }
        result
    }
}

type Files = BTreeMap<String, String>;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    generation: Uuid,
    files: Files,
}
pub(crate) struct Store {
    api: Api,
    pub base: String,
    pub view: PathBuf,
    pub dataset: Option<Uuid>,
    files: Files,
}
impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.view);
    }
}
impl Store {
    pub fn configured(c: &Value) -> Result<Self> {
        let e = Endpoint::parse(&c["s3"])?;
        let root = Path::new(c["target"].as_str().ok_or(BAD)?);
        if c.get("git").is_some() || e.anchor(root.parent().ok_or(BAD)?) != root {
            return Err(BAD);
        }
        let s = Self::connect(&e)?;
        if c["dataset"] != json!(s.dataset.ok_or(ABSENT)?) {
            return Err(BAD);
        }
        Ok(s)
    }
    pub fn connect(e: &Endpoint) -> Result<Self> {
        let auth = Zeroizing::new(crate::vault::credential(&e.target()?)?);
        Self::open(e, &auth)
    }
    fn open(e: &Endpoint, value: &[u8]) -> Result<Self> {
        let api = Api::new(e, value)?;
        let (base, files) = if let Some((tag, body)) = api.get("HEAD")? {
            let id = std::str::from_utf8(&body).map_err(|_| BAD)?;
            let bytes = api.read(id)?;
            let index: Index = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
            if serde_json::to_vec(&index).map_err(|_| BAD)? != bytes {
                return Err(BAD);
            }
            for (path, id) in &index.files {
                let (scope, name) = path.split_once('/').ok_or(BAD)?;
                let suffix = name
                    .strip_prefix("obj-")
                    .or_else(|| name.strip_prefix("ref-"))
                    .ok_or(BAD)?;
                if !digest(id)
                    || !digest(suffix)
                    || scope != "repository"
                        && Uuid::parse_str(scope).map_err(|_| BAD)?.to_string() != scope
                {
                    return Err(BAD);
                }
            }
            if index
                .files
                .keys()
                .filter(|p| p.starts_with("repository/"))
                .count()
                != 2
            {
                return Err(BAD);
            }
            (tag, index.files)
        } else {
            if !api.empty()? {
                return Err(BAD);
            }
            ("*".into(), Files::new())
        };
        let view = std::env::temp_dir()
            .canonicalize()
            .map_err(|_| BAD)?
            .join(Uuid::new_v4().to_string());
        let mut b = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
        b.create(&view).map_err(|_| BAD)?;
        let mut s = Self {
            api,
            view,
            files,
            base,
            dataset: None,
        };
        private(&s.view)?;
        if !s.files.is_empty() {
            let local = s.extract("repository")?;
            let id = crate::remote::dataset(&local).ok_or(BAD)?;
            s.dataset = Some(id);
        }
        Ok(s)
    }
    fn extract(&self, scope: &str) -> Result<Local> {
        for (path, id) in &self.files {
            let Some(name) = path.strip_prefix(&format!("{scope}/")) else {
                continue;
            };
            let bytes = self.api.read(id)?;
            let mut opts = fs::OpenOptions::new();
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
            opts.create_new(true)
                .write(true)
                .open(self.view.join(name))
                .and_then(|mut f| f.write_all(&bytes))
                .map_err(|_| BAD)?;
        }
        Local::open(&self.view).map_err(|_| BAD)
    }
    pub fn device(&self, id: Uuid) -> Result<(Local, fs::File)> {
        Ok((self.extract(&id.to_string())?, lock(&self.view)?))
    }
    pub fn snapshot(&self, id: &str, codec: Option<&crate::vault::Codec>) -> Option<Local> {
        let key = format!(
            "obj-{}",
            hash(json!({"Named":format!("published-v1:{id}")}).to_string())
        );
        let key = codec.map_or_else(|| key.clone(), |c| c.address(&key));
        let mut found = self
            .files
            .keys()
            .filter_map(|p| p.strip_suffix(&format!("/{key}")));
        let scope = found.next()?;
        Uuid::parse_str(scope).ok()?;
        if found.next().is_some() {
            return None;
        }
        let local = self.extract(scope).ok()?;
        let raw = fs::read(self.view.join(&key)).ok()?;
        let bytes = match codec {
            Some(c) => c.decode(&key, &raw).ok()?,
            None => raw,
        };
        let proof: Value = serde_json::from_slice(&bytes).ok()?;
        (proof["version"]["device"] == scope).then_some(local)
    }
    pub fn still_current(&self) -> bool {
        match self.api.get("HEAD") {
            Ok(Some((tag, _))) => tag == self.base,
            Ok(None) => self.base == "*" && self.api.empty() == Ok(true),
            Err(_) => false,
        }
    }
    fn authorized(&self) -> Result<bool> {
        let value = Zeroizing::new(crate::vault::credential(&self.api.e.target()?)?);
        Ok(value == self.api.auth)
    }
    fn stage(&self, scope: &str) -> Result<String> {
        ensure_files(&self.view)?;
        let mut files = self.files.clone();
        for entry in fs::read_dir(&self.view).map_err(|_| BAD)? {
            let name = entry
                .map_err(|_| BAD)?
                .file_name()
                .into_string()
                .map_err(|_| BAD)?;
            if name == ".macaron.lock" {
                continue;
            }
            if !name
                .strip_prefix("obj-")
                .or_else(|| name.strip_prefix("ref-"))
                .is_some_and(digest)
            {
                return Err(BAD);
            }
            let data = fs::read(self.view.join(&name)).map_err(|_| BAD)?;
            let id = hash(&data);
            let path = format!("{scope}/{name}");
            if let Some(old) = files.get(&format!("repository/{name}")) {
                if old == &id {
                    continue;
                }
                // Only a header rotation may replace the repository envelope.
                if scope != "repository" || !name.starts_with("obj-") {
                    return Err(BAD);
                }
            }
            if let Some(old) = files.get(&path) {
                if old == &id {
                    continue;
                }
                if scope != "repository" && !name.starts_with("ref-") {
                    return Err(BAD);
                }
            }
            files.insert(path, self.api.put(&data)?);
        }
        let index = Index {
            generation: Uuid::new_v4(),
            files,
        };
        self.api.put(&serde_json::to_vec(&index).map_err(|_| BAD)?)
    }
    pub fn publish_with(
        &self,
        scope: &str,
        before: impl FnOnce() -> std::result::Result<(), Failure>,
    ) -> std::result::Result<(), Failure> {
        let reject = |reason: &str| Failure::Rejected(reason.into());
        let unknown = || Failure::Unknown(IO.into());
        if self.authorized() != Ok(true) || !self.still_current() {
            return Err(reject(BAD));
        }
        self.api.probe().map_err(reject)?;
        if self.base == "*" && !self.still_current() {
            return Err(reject(BAD));
        }
        let id = self.stage(scope).map_err(|v| Failure::Failed(v.into()))?;
        if self.authorized() != Ok(true) {
            return Err(reject(DENIED));
        }
        before()?;
        let result = self
            .api
            .send(Method::PUT, "HEAD", id.as_bytes(), Some(&self.base));
        if matches!(&result,Ok(r) if r.status()==412) {
            return Err(reject(UNSUPPORTED));
        }
        // Even a transport error may follow a successful CAS. Never replay it.
        match self.api.get("HEAD") {
            Ok(Some((_, body))) if body == id.as_bytes() && self.api.read(&id).is_ok() => Ok(()),
            _ => Err(unknown()),
        }
    }
}
#[cfg(test)]
#[path = "s3_tests.rs"]
mod tests;
