//! Encrypted Local v1. Algorithm suite and cost are fixed by version.
//! Credentials live only for the synchronous command or in the OS vault.
use crate::{
    credential::{Result, System, Target, Vault},
    local::{checks::*, Local},
    storage::{Error, Key, ObjectStore},
};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305,
};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, path::Path, rc::Rc};
use uuid::Uuid;
use zeroize::Zeroizing;

pub const LOCKED: &str = "加密仓库未解锁或校验失败，请核对凭证和仓库。";
type Secret = Zeroizing<[u8; 32]>;
type Tag = Hmac<Sha256>;
fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| LOCKED)?;
    Ok(bytes)
}
fn mac(key: &Secret, domain: &str, data: &[u8]) -> Tag {
    let mut m = <Tag as Mac>::new_from_slice(&key[..]).expect("HMAC accepts 32 bytes");
    m.update(domain.as_bytes());
    m.update(data);
    m
}
fn derive(password: &str, salt: &[u8; 16]) -> Result<Secret> {
    let params = Params::new(65536, 3, 4, Some(32)).map_err(|_| LOCKED)?;
    let mut key = Secret::default();
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key[..])
        .map_err(|_| LOCKED)?;
    Ok(key)
}
fn seal(key: &Secret, label: &str, msg: &[u8]) -> Result<Vec<u8>> {
    let nonce = random::<24>()?;
    let cipher = XChaCha20Poly1305::new((&**key).into());
    let bytes = cipher
        .encrypt(
            (&nonce).into(),
            Payload {
                msg,
                aad: label.as_bytes(),
            },
        )
        .map_err(|_| LOCKED)?;
    Ok([nonce.as_slice(), &bytes].concat())
}
fn open(key: &Secret, label: &str, data: &[u8]) -> Result<Vec<u8>> {
    let (nonce, msg) = data.split_at_checked(24).ok_or(LOCKED)?;
    XChaCha20Poly1305::new((&**key).into())
        .decrypt(
            nonce.into(),
            Payload {
                msg,
                aad: label.as_bytes(),
            },
        )
        .map_err(|_| LOCKED)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Header {
    version: u8,
    encrypted: bool,
    dataset: Uuid,
    salt: [u8; 16],
    password: Vec<u8>,
    recovery: Vec<u8>,
    tag: [u8; 32],
}
fn recovery(text: &str) -> Result<Secret> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut key = Secret::default();
    if STANDARD
        .decode_slice(text, &mut key[..])
        .map_err(|_| LOCKED)?
        != 32
    {
        return Err(LOCKED);
    }
    Ok(key)
}
impl Header {
    pub(crate) fn read(local: &Local, id: Uuid) -> Result<Self> {
        let data = local.get(&Key::Named(id.to_string())).map_err(|_| LOCKED)?;
        let h: Self = serde_json::from_slice(&data).map_err(|_| LOCKED)?;
        if h.dataset != id
            || h.version != 1
            || !h.encrypted
            || h.password.len() != 72
            || h.recovery.len() != 72
            || h.bytes()? != data
        {
            return Err(LOCKED);
        }
        Ok(h)
    }
    fn bytes(&self) -> Result<Vec<u8>> {
        serde_json::to_vec(self).map_err(|_| LOCKED)
    }
    fn auth(&self, key: &Secret) -> Tag {
        let mut m = mac(key, "header-v1", self.dataset.as_bytes());
        m.update(&self.salt);
        m.update(&self.password);
        m.update(&self.recovery);
        m
    }
    fn change(&mut self, key: &Secret, new: &str) -> Result<()> {
        if new.trim().chars().count() < 12 {
            return Err("新密码至少 12 个字符。");
        }
        self.salt = random()?;
        self.password = seal(
            &derive(new, &self.salt)?,
            &format!("password-v1:{}", self.dataset),
            &key[..],
        )?;
        self.tag = self.auth(key).finalize().into_bytes().into();
        Ok(())
    }
    fn unlock(&self, input: &Input) -> Result<Secret> {
        let (k, label, wrapped) = if input.kind == "recovery" {
            (recovery(&input.secret)?, "recovery", &self.recovery)
        } else if input.kind == "password" {
            (
                derive(&input.secret, &self.salt)?,
                "password",
                &self.password,
            )
        } else {
            return Err(LOCKED);
        };
        let raw = Zeroizing::new(open(&k, &format!("{label}-v1:{}", self.dataset), wrapped)?);
        self.verify(&raw)
    }
    fn verify(&self, bytes: &[u8]) -> Result<Secret> {
        let key = Secret::new(bytes.try_into().map_err(|_| LOCKED)?);
        self.auth(&key)
            .verify_slice(&self.tag)
            .map_err(|_| LOCKED)?;
        Ok(key)
    }
}

pub(crate) struct Codec {
    names: Secret,
    content: Secret,
    pub(crate) id: Uuid,
}
impl Codec {
    fn new(id: Uuid, key: &Secret) -> Self {
        let sub = |domain| {
            Secret::new(
                mac(key, domain, id.as_bytes())
                    .finalize()
                    .into_bytes()
                    .into(),
            )
        };
        Self {
            names: sub("address-v1"),
            content: sub("content-v1"),
            id,
        }
    }
    pub(crate) fn address(&self, name: &str) -> String {
        format!(
            "{}-{:x}",
            &name[..3],
            mac(&self.names, "file-v1", name.as_bytes())
                .finalize()
                .into_bytes()
        )
    }
    pub(crate) fn encode(&self, name: &str, data: &[u8]) -> std::result::Result<Vec<u8>, Error> {
        let bytes = seal(&self.content, name, data).map_err(|_| Error::Denied)?;
        Ok([&Sha256::digest(&bytes)[..], &bytes].concat())
    }
    pub(crate) fn decode(&self, name: &str, data: &[u8]) -> std::result::Result<Vec<u8>, Error> {
        let (hash, bytes) = data.split_at_checked(32).ok_or(Error::Denied)?;
        if Sha256::digest(bytes)[..] != *hash {
            return Err(Error::Denied);
        }
        open(&self.content, name, bytes).map_err(|_| Error::Denied)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    kind: String,
    secret: String,
    #[serde(default)]
    new: String,
    #[serde(default)]
    saved: bool,
}
impl Drop for Input {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.secret.zeroize();
        self.new.zeroize();
    }
}
impl Input {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).map_err(|_| LOCKED)
    }
    pub(crate) fn enroll(&self, id: Uuid) -> Result<Vec<u8>> {
        if self.kind != "create" || !self.saved {
            return Err("请先另存恢复密钥并确认。");
        }
        self.enroll_with(id, &Secret::new(random()?))
    }
    fn enroll_with(&self, id: Uuid, master: &Secret) -> Result<Vec<u8>> {
        if self.kind != "create" || !self.saved {
            return Err(LOCKED);
        }
        let mut h = Header {
            version: 1,
            encrypted: true,
            dataset: id,
            salt: [0; 16],
            password: vec![],
            recovery: seal(
                &recovery(&self.new)?,
                &format!("recovery-v1:{id}"),
                &master[..],
            )?,
            tag: [0; 32],
        };
        h.change(master, &self.secret)?;
        h.bytes()
    }
    pub(crate) fn check(&self, local: &Local, id: Uuid) -> Result<()> {
        let key = Header::read(local, id)?.unlock(self)?;
        local.audit(&Codec::new(id, &key))
    }
}

thread_local! {
    static STORE:RefCell<Rc<dyn Vault>>=RefCell::new(Rc::new(System));
    static SESSION:RefCell<Option<(String,Secret)>>=const{RefCell::new(None)};
}
struct Reset<T: 'static>(&'static std::thread::LocalKey<RefCell<T>>, Option<T>);
impl<T> Drop for Reset<T> {
    fn drop(&mut self) {
        self.0.replace(self.1.take().unwrap());
    }
}
/// Inject a credential adapter for a synchronous host, including isolated tests.
pub fn with_store<T>(store: Rc<dyn Vault>, run: impl FnOnce() -> T) -> T {
    let _guard = Reset(&STORE, Some(STORE.replace(store)));
    run()
}
fn target(dir: &Path, c: &serde_json::Value) -> Result<Target> {
    let scope = serde_json::json!([
        "local-v1",
        dir,
        c["target"],
        c["directory"],
        c["dataset"],
        c["device"]
    ]);
    Target::new(
        "local",
        &[&format!("{:x}", Sha256::digest(scope.to_string()))],
    )
}
impl Local {
    pub(crate) fn attach(&mut self, dir: &Path, c: &serde_json::Value) -> Result<()> {
        if c["encrypted"] == false {
            return SESSION.with_borrow(|s| if s.is_some() { Err(LOCKED) } else { Ok(()) });
        }
        let id = Uuid::parse_str(c["dataset"].as_str().ok_or(LOCKED)?).map_err(|_| LOCKED)?;
        let h = Header::read(self, id)?;
        let t = target(dir, c)?;
        let key = SESSION.with_borrow(|s| match s {
            Some((scope, key)) if scope == t.id() => h.verify(&key[..]),
            Some(_) => Err(LOCKED),
            None => STORE.with_borrow(|store| {
                let raw = Zeroizing::new(store.read(&t)?.ok_or(LOCKED)?);
                h.verify(&raw)
            }),
        })?;
        let codec = Codec::new(id, &key);
        self.audit(&codec)?;
        self.codec = Some(codec);
        Ok(())
    }
    pub(crate) fn repository(root: &Path, dir: &Path) -> Option<Self> {
        let mut store = Local::open(root).ok()?;
        let c = read_setup(&dir.join("setup.json")).ok()?;
        if c["target"].as_str().map(Path::new) == Some(root) {
            store.attach(dir, &c).ok()?;
        }
        Some(store)
    }
}

/// Revalidate the selected directory and header under the setup locks.
/// No credential action is a publication or a grant to read a thread.
pub fn manage<T>(
    home: &Path,
    source: &Path,
    root: &Path,
    action: &str,
    prompt: impl FnOnce() -> Result<Option<Input>>,
    run: impl FnOnce() -> T,
) -> Result<T> {
    let dir = home.join(".macaron");
    private(home)?;
    private(&dir)?;
    let selected = read_setup(&dir.join("setup.json"))?;
    if selected["encrypted"] != true || selected["target"].as_str() != root.to_str() {
        return Err(LOCKED);
    }
    // Pin the remote generation before the user supplies credentials.
    let remote = if action == "forget" {
        None
    } else {
        crate::remote::Store::configured(&selected)?
    };
    let input = prompt()?;
    let home_lock = lock(home)?;
    let config_lock = lock(&dir)?;
    let c = read_setup(&dir.join("setup.json"))?;
    if c != selected {
        return Err(LOCKED);
    }
    let id = Uuid::parse_str(c["dataset"].as_str().ok_or(LOCKED)?).map_err(|_| LOCKED)?;
    let device =
        crate::identity::Device::open(Local::open(dir.join("identity")).map_err(|_| LOCKED)?)
            .map_err(|_| LOCKED)?;
    let recorded = serde_json::from_value(c["directory"].clone()).map_err(|_| LOCKED)?;
    if crate::setup::expected(&c, root, recorded, id, device.source().id()).as_ref() != Some(&c) {
        return Err(LOCKED);
    }
    let t = target(&dir, &c)?;
    let mut session = None;
    if action == "forget" {
        STORE.with_borrow(|store| {
            store.remove(&t)?;
            if store.read(&t)?.is_some() {
                return Err(LOCKED);
            }
            Ok(())
        })?;
    } else {
        let (mut local, guard) = checked_target(home, source, root)?;
        if handle_id(&guard)? != recorded {
            return Err(LOCKED);
        }
        ensure_files(root)?;
        let r = local.read_ref("repository").map_err(|_| LOCKED)?;
        if r.version != 1 || r.object != Key::Named(id.to_string()) {
            return Err(LOCKED);
        }
        let cached = Header::read(&local, id)?;
        let mut h = match &remote {
            Some(g) => Header::read(&Local::open(g.view()).map_err(|_| LOCKED)?, id)?,
            None => Header::read(&local, id)?,
        };
        let input = input.ok_or(LOCKED)?;
        let key = h.unlock(&input)?;
        cached.verify(&key[..])?;
        local.audit(&Codec::new(id, &key))?;
        if let Some(g) = &remote {
            if !g.still_current() {
                return Err("远端版本已变化或不可访问，请重新核对。");
            }
            if action != "change" && cached.bytes()? != h.bytes()? {
                local.replace_header(&guard, &r.object, &h.bytes()?)?;
            }
        }
        match action {
            "remember" => STORE.with_borrow(|store| {
                store.write(&t, &key[..])?;
                let confirmed = store
                    .read(&t)
                    .ok()
                    .flatten()
                    .is_some_and(|saved| h.verify(&Zeroizing::new(saved)).is_ok());
                if !confirmed {
                    return Err("本机自动解锁保存结果未知，请执行 forget 核对撤销。");
                }
                Ok(())
            })?,
            "change" => {
                h.change(&key, &input.new)?;
                if let Some(g) = remote {
                    let mut staged = Local::open(g.view()).map_err(|_| LOCKED)?;
                    staged.replace_header(&lock(g.view())?, &r.object, &h.bytes()?)?;
                    let unknown = "远端改密结果未确认，请重新连接并核实最新密码。";
                    let outcome = g.publish_with("repository", || Ok(()));
                    if matches!(
                        outcome,
                        Err(crate::contracts::Failure::Rejected(_)
                            | crate::contracts::Failure::Failed(_))
                    ) {
                        return Err("远端拒绝改密，请核对权限和最新版本。");
                    }
                    let observed = crate::remote::Store::configured(&c)
                        .map_err(|_| unknown)?
                        .ok_or(unknown)?;
                    let fresh = Local::open(observed.view()).map_err(|_| unknown)?;
                    if !crate::remote::identical(&staged, &fresh) || !observed.still_current() {
                        return Err(unknown);
                    }
                }
                local.replace_header(&guard, &r.object, &h.bytes()?)?;
                Header::read(&local, id)?.verify(&key[..])?;
            }
            "once" => session = Some((t.id().to_owned(), key)),
            _ => return Err(LOCKED),
        }
    }
    drop((config_lock, home_lock));
    let _guard = Reset(&SESSION, Some(SESSION.replace(session)));
    Ok(run())
}

#[cfg(test)]
#[path = "vault_tests.rs"]
mod tests;

pub(crate) fn credential(t: &Target) -> Result<Vec<u8>> {
    STORE.with_borrow(|store| store.read(t)?.ok_or(crate::credential::MISSING))
}

// The package has no repository address, credential store or session lookup.
const PACKAGE: &[u8] = b"macaron.sealed.1\n";
pub(crate) fn wrap_package(input: &Input, raw: &[u8]) -> Option<Vec<u8>> {
    let id = Uuid::new_v4();
    let master = Secret::new(random().ok()?);
    let header = input.enroll_with(id, &master).ok()?;
    let body = Codec::new(id, &master)
        .encode("single-package-v1", raw)
        .ok()?;
    Some([PACKAGE, &header, b"\n", &body].concat())
}
pub(crate) fn unwrap_package(input: &Input, raw: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let fields = raw.strip_prefix(PACKAGE)?;
    let n = fields.iter().take(2048).position(|b| *b == b'\n')?;
    let h: Header = serde_json::from_slice(&fields[..n]).ok()?;
    if h.version != 1
        || !h.encrypted
        || h.password.len() != 72
        || h.recovery.len() != 72
        || h.bytes().ok()? != fields[..n]
    {
        return None;
    }
    let key = h.unlock(input).ok()?;
    Some(Zeroizing::new(
        Codec::new(h.dataset, &key)
            .decode("single-package-v1", &fields[n + 1..])
            .ok()?,
    ))
}
