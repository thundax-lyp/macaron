//! One explicit publication, never a catalog walk to collect dependencies.
//! The envelope checks integrity; the recipient still confirms source trust.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_core::storage::local::Platform;
use std::collections::BTreeMap;

mod import;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    format: String,
    proof: Completion,
    project: ProjectInfo,
    member: Member,
    publication: Publication,
    objects: BTreeMap<String, String>,
}
fn hash(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

pub(super) fn closure(
    store: &dyn ObjectStore,
    project: &ProjectInfo,
    m: &Member,
    opened: &crate::redaction::Opened,
) -> Option<BTreeMap<String, String>> {
    let mut objects = BTreeMap::new();
    let mut add = |r: &ObjectRef| {
        let raw = store.get(&r.key()).ok()?;
        (ObjectRef::seal(&raw) == *r).then_some(())?;
        objects.insert(hash(&raw), STANDARD.encode(&raw));
        Some(raw)
    };
    let receipt: Value = decode(&add(&m.receipt)?).ok()?;
    let root: ObjectRef = serde_json::from_value(receipt["index"].clone()).ok()?;
    let index: segments::Index = decode(&add(&root)?).ok()?;
    let mut content = Vec::new();
    for part in index.parts {
        content.extend(add(&part.segment)?);
        add(&serde_json::from_value(part.messages["object"].clone()).ok()?)?;
    }
    content.extend(encode(&(project.business(), &m.info)).ok()?);
    if ObjectRef::seal(&content) != m.content {
        return None;
    }
    for record in opened.query() {
        for a in &record.assets {
            add(&a.blob)?;
        }
    }
    Some(objects)
}

pub struct Export<'a> {
    pub home: &'a Path,
    pub snapshot: &'a str,
    pub thread: &'a str,
    pub output: &'a Path,
    pub representation: &'a str,
}
pub const PACKAGE_LIMIT: u64 = 4 * 1024 * 1024;
pub fn oversized(size: usize) -> Option<Value> {
    (size as u64 > PACKAGE_LIMIT).then(|| json!({"success":false,"error":format!("独立包 --output 超过单文件上限 {PACKAGE_LIMIT} 字节，请缩小范围后重试。")}))
}
impl Export<'_> {
    pub fn review(
        &self,
        platform: Platform,
        key: impl Fn(&Path, u32, bool, &Value) -> Option<[u8; 32]>,
        answer: Option<(&str, &str)>,
        dry: bool,
    ) -> Option<(Value, Option<Vec<u8>>)> {
        let Self {
            home,
            snapshot,
            thread,
            output,
            representation,
        } = *self;
        let dir = home.join(".macaron");
        let _guard = (platform.files.lock)(&dir).ok()?;
        let root = configured_root(platform, home)?;
        if (platform.files.overlap)(&root, output) || (platform.files.overlap)(&dir, output) {
            return None;
        }
        let r = Replica {
            connection: None,
            root: &root,
            snapshot,
            thread,
        };
        let v = r.verify(platform, &dir, Purpose::Read)?;
        let c = offline::scope(platform, &dir, &v.proof.sync)?;
        let version = &v.proof.version;
        if c["setup"]["device"] != version.device
            || c["setup"]["dataset"] != version.dataset
            || c["project"]["nativeProject"] != v.proof.native
        {
            return None;
        }
        let (store, git) = r.open(platform, &dir)?;
        if git.is_some() {
            return None;
        }
        let scope = Scope {
            dataset: &version.dataset,
            device: Uuid::parse_str(&version.device).ok()?,
            sync_id: &v.proof.sync,
            native_project: &v.proof.native,
            threads: &[thread],
        };
        let publication = load(&store, &scope, version).ok()?.publication?;
        let objects = closure(&store, &v.project, &v.member, &v.data)?;
        let mut member = v.member;
        if publication == Publication::Mask {
            member.original = None;
        }
        let package = Package {
            format: "macaron.single.1".into(),
            proof: v.proof,
            project: v.project,
            member,
            publication,
            objects,
        };
        let bytes = package.encode()?;
        let choice = if publication == Publication::Original {
            "original"
        } else {
            "mask"
        };
        if choice != representation {
            return None;
        }
        if let Some(error) = oversized(bytes.len()) {
            return Some((error, None));
        }
        let mut data = inspect(platform, &bytes)?.report;
        let parent = output.parent()?;
        let identity = (platform.files.fingerprint)(parent).ok()?;
        let secret = key(
            &dir,
            c["uid"].as_u64()?.try_into().ok()?,
            false,
            &c["setup"],
        )?;
        let binding = tag(
            &secret,
            &encode(&(
                "single-export-v2",
                &c,
                output,
                &identity,
                &data,
                false,
                choice,
            ))
            .ok()?,
        );
        let token = |time| digest(json!([binding, time]));
        if publication == Publication::Mask {
            data["warning"] = json!("遮盖不可逆，遮盖包仅供查询。");
        }
        let success = |data: Value| json!({"success":true,"data":data,"dryRun":dry});
        if dry {
            return Some((success(data), None));
        }
        let stamp = chrono::Utc::now().timestamp();
        let Some((id, action)) = answer else {
            let question =
                "接收者可直接读取明文包内的会话及附件。请自行保护副本。确认导出所选版本及图片？";
            return Some((
                json!({"success":false,"data":data,"confirmations":[{"id":token(stamp),"choice":choice,"question":question}]}),
                None,
            ));
        };
        if action != choice || !(0..300).any(|i| token(stamp - i) == id) {
            return None;
        }
        if (platform.files.fingerprint)(parent).ok()? != identity
            || offline::scope(platform, &dir, &package.proof.sync)? != c
            || r.verify(platform, &dir, Purpose::Read)?.selection != v.selection
        {
            return None;
        }
        Some((success(data), Some(bytes)))
    }
}
impl Package {
    fn encode(&self) -> Option<Vec<u8>> {
        encode(&(hash(&encode(self).ok()?), self)).ok()
    }
}
pub struct Checked {
    objects: BTreeMap<String, String>,
    v: Verified,
    items: Value,
    report: Value,
    media: Value,
}
pub fn inspect(platform: Platform, raw: &[u8]) -> Option<Checked> {
    let (_, p): (String, Package) = decode(raw).ok()?;
    if p.format != "macaron.single.1"
        || p.encode()? != raw
        || p.project.archived == Some(true)
        || p.member.info.archived == Some(true)
        || p.proof.generation == 0
    {
        return None;
    }
    let version = &p.proof.version;
    for id in [
        &version.dataset,
        &version.device,
        &version.snapshot,
        &p.member.thread,
    ] {
        let parsed = Uuid::parse_str(id).ok()?;
        if parsed.is_nil() || parsed.to_string() != *id {
            return None;
        }
    }
    if p.proof.sync.len() != 64 || !p.proof.sync.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut store = Memory::default();
    for value in p.objects.values() {
        put(&mut store, &STANDARD.decode(value).ok()?).ok()?;
    }
    let data = crate::redaction::reopen(
        &store,
        &p.member.receipt,
        &source(&p.member.thread, &version.snapshot),
    )
    .ok()?;
    if data.query().is_empty()
        || !data.degraded().is_empty()
        || closure(&store, &p.project, &p.member, &data)? != p.objects
    {
        return None;
    }
    let mut projected = vec![];
    for r in data.query() {
        let mut row = decode(&encode(r).ok()?).ok()?;
        history::project_record(&p.member.thread, &mut row)?;
        projected.push(row);
    }
    let original = p.publication == Publication::Original;
    let v = Verified {
        proof: p.proof,
        project: p.project,
        member: p.member,
        data,
        head: ObjectRef::seal(raw),
        selection: Value::Null,
    };
    let (media, unindexed) = if original {
        if v.member.masked != 0 {
            return None;
        }
        resources(platform, &v, &store)?
    } else {
        if v.member.original.is_some() || v.data.query().iter().any(|r| !r.assets.is_empty()) {
            return None;
        }
        (json!([]), false)
    };
    if unindexed || media.as_array()?.iter().any(|r| r["missing"] != false) {
        return None;
    }
    let items = if original {
        messages(&v, &media, false)?
    } else {
        json!([])
    };
    let text = encode(&(
        &projected,
        &v.member.info,
        &v.project,
        v.member.original.as_ref().map(|o| &o.cwd),
    ))
    .ok()?;
    let risks = risk::scan(&[risk::Input::Authorized {
        display: false,
        source: risk::Source::Text(&ObjectRef::seal(&text), &text),
    }]);
    let report = json!({"format":"macaron.single.1","sha256":hash(raw),"threadId":v.member.thread,
        "snapshotId":v.proof.version.snapshot,"projectId":v.proof.sync,"sourceDevice":v.proof.version.device,"dataset":v.proof.version.dataset,
        "coverage":[v.member.thread],"records":projected.len(),"resources":media.as_array()?.len(),"original":original,
        "queryOnly":!original,"maskedCount":v.data.masked_count(),"publication":p.publication,"nativeHistory":false,"plaintext":true,"remoteChecked":false,
        "risks":format!("{:?}",risks.counts),
        "riskCount":risks.counts.values().sum::<usize>(),"unchecked":risks.unchecked.values().sum::<usize>()});
    Some(Checked {
        objects: p.objects,
        v,
        items,
        report,
        media,
    })
}
impl Checked {
    pub fn report(&self) -> &Value {
        &self.report
    }
    pub fn query(&self, thread: &str) -> Option<Value> {
        if thread != self.v.member.thread {
            return None;
        }
        let mut records: Vec<crate::objects::Record> =
            decode(&encode(&self.v.data.query()).ok()?).ok()?;
        for row in &mut records {
            history::project_record(thread, row)?;
        }
        Some(
            json!({"threadId":thread,"records":records,"resources":self.media,"info":self.v.member.info,"queryOnly":self.report["queryOnly"]}),
        )
    }
}

// Missing files cannot overrule a surviving single-package association.
pub(super) fn unclaimed<T: Native>(client: &T, key: &str) -> Option<bool> {
    let owners = client
        .restore_rpc(
            "thread/attachmentOwner/list",
            json!({"attachmentType":recovery::KIND,"identityKey":key,"limit":1}),
        )
        .ok()?;
    Some(owners["data"] == json!([]) && owners.get("nextCursor") == Some(&Value::Null))
}

pub(super) fn reuse<T: Native>(
    client: &T,
    peer: &Value,
    project: &str,
    cwd: &Path,
    mut data: Value,
) -> Option<Value> {
    let id = NativeThreadId(peer[0].as_str()?.into());
    let link = recovery::Link {
        id: &id,
        key: peer[1].as_str()?,
        payload: peer[2].as_str()?.into(),
    };
    let t = client.read(&id).ok()?;
    if !recovery::unchanged(&t["thread"], &id, project, cwd, false) || !link.inspect(client).ok()? {
        return None;
    }
    data["listed"] = json!(recovery::listed(client, &id)?);
    data["association"] = json!("verified");
    data["targetThreadId"] = json!(id.0);
    data["prepared"] = json!(true);
    data["reused"] = json!(true);
    data["discovery"] = json!("readById");
    Some(json!({"success":true,"data":data}))
}

#[cfg(test)]
#[path = "single_tests.rs"]
mod tests;
