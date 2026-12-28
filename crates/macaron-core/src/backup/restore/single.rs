//! One explicit publication, never a catalog walk to collect dependencies.
//! The envelope checks integrity; the recipient still confirms source trust.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::BTreeMap;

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
    pub encrypted: bool,
    pub representation: &'a str,
}
impl Export<'_> {
    pub fn review(
        &self,
        key: impl Fn(&Path, u32, bool, &Value) -> Option<[u8; 32]>,
        answer: Option<(&str, &str)>,
        dry: bool,
        prompt: impl FnOnce() -> Option<crate::vault::Input>,
    ) -> Option<(Value, Option<Vec<u8>>)> {
        let Self {
            home,
            snapshot,
            thread,
            output,
            encrypted,
            representation,
        } = *self;
        let dir = home.join(".macaron");
        let _guard = lock(&dir).ok()?;
        let root = configured_root(home)?;
        if overlap(&root, output) || overlap(&dir, output) {
            return None;
        }
        let r = Replica {
            root: &root,
            snapshot,
            thread,
        };
        let v = r.verify(&dir, Purpose::Read)?;
        let c = offline::scope(&dir, &v.proof.sync)?;
        let version = &v.proof.version;
        if c["setup"]["device"] != version.device
            || c["setup"]["dataset"] != version.dataset
            || c["project"]["nativeProject"] != v.proof.native
            || (c["setup"]["encrypted"].as_bool()? && !encrypted)
        {
            return None;
        }
        let (store, git) = r.open(&dir)?;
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
        let mut data = inspect(&bytes)?.report;
        let choice = if publication == Publication::Original {
            "original"
        } else {
            "mask"
        };
        if choice != representation || bytes.len() > 4 * 1024 * 1024 {
            return None;
        }
        let parent = output.parent()?;
        let identity = fingerprint(parent).ok()?;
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
                encrypted,
                choice,
            ))
            .ok()?,
        );
        let token = |time| digest(json!([binding, time]));
        if encrypted {
            data["encrypted"] = json!(true);
            data["plaintext"] = json!(false);
            data["format"] = json!("macaron.sealed.1");
            data.as_object_mut()?.remove("sha256");
        }
        if publication == Publication::Mask {
            data["warning"] = json!("遮盖不可逆，遮盖包仅供查询。");
        }
        let success = |data: Value| json!({"success":true,"data":data,"dryRun":dry});
        if dry {
            return Some((success(data), None));
        }
        let stamp = chrono::Utc::now().timestamp();
        let Some((id, action)) = answer else {
            let question = if encrypted {
                "确认导出所选版本及引用图片到独立加密包？"
            } else {
                "确认导出所选版本及引用图片到明文包？"
            };
            return Some((
                json!({"success":false,"data":data,"confirmations":[{"id":token(stamp),"choice":choice,"question":question}]}),
                None,
            ));
        };
        if action != choice || !(0..300).any(|i| token(stamp - i) == id) {
            return None;
        }
        let result = if encrypted {
            let sealed = crate::vault::wrap_package(&prompt()?, &bytes)?;
            data["sha256"] = json!(hash(&sealed));
            sealed
        } else {
            bytes
        };
        if fingerprint(parent).ok()? != identity
            || offline::scope(&dir, &package.proof.sync)? != c
            || r.verify(&dir, Purpose::Read)?.selection != v.selection
        {
            return None;
        }
        Some((success(data), Some(result)))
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
pub fn unlock_package(input: &crate::vault::Input, raw: &[u8]) -> Option<Checked> {
    let bytes = crate::vault::unwrap_package(input, raw)?;
    let mut pack = inspect(&bytes)?;
    pack.v.head = ObjectRef::seal(raw);
    pack.report["sha256"] = json!(hash(raw));
    pack.report["plaintext"] = json!(false);
    pack.report["encrypted"] = json!(true);
    pack.report["format"] = json!("macaron.sealed.1");
    Some(pack)
}
pub fn inspect(raw: &[u8]) -> Option<Checked> {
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
        resources(&v, &store)?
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
        "queryOnly":!original,"maskedCount":v.data.masked_count(),"publication":p.publication,"nativeHistory":false,"plaintext":true,"encrypted":false,"remoteChecked":false,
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

impl Restore<'_> {
    pub fn import<T: Transport>(
        &self,
        pack: &Checked,
        answer: Option<(&str, &str)>,
        dry: bool,
        mut connect: impl FnMut() -> Option<Client<T>>,
    ) -> Option<Value> {
        let v = &pack.v;
        let mut report = pack.report.clone();
        let pause = |reason: &str| Some(json!({"success":false,"error":reason,"data":pack.report}));
        if report["queryOnly"] == true {
            return pause("遮盖副本仅供查询，不建立关联。");
        }
        let dir = self.home.join(".macaron");
        let _home = lock(self.home).ok()?;
        let _config = lock(&dir).ok()?;
        let _host = lock(self.host).ok()?;
        let config = read_setup(&dir.join("setup.json")).ok()?;
        let source = self.replica.root;
        let origin = &v.proof.version;
        if [self.host, &dir, Path::new(config["target"].as_str()?)]
            .iter()
            .any(|p| overlap(p, source))
            || overlap(self.host, &dir)
            || overlap(self.host, Path::new(config["target"].as_str()?))
            || config["device"] == origin.device
            || self.replica.thread != v.member.thread
            || self.replica.snapshot != origin.snapshot
        {
            return None;
        }
        let target = || self.target(&dir, &read_setup(&dir.join("setup.json")).ok()?, v);
        let selected = target()?;
        let (cwd, project, binding, host, mapping) = &selected;
        let _cwd = lock(cwd).ok()?;
        let identity = json!([
            origin.device,
            v.proof.sync,
            v.proof.native,
            binding,
            host,
            fingerprint(cwd).ok()?
        ]);

        let association = json!([v.proof, binding, host, identity[5], v.member.thread]);
        let cross = digest(json!([association, pack.items]));
        let hashes = succession::history(v)?;
        let lookup = || self.route(&dir, &association, &hashes, &cross, true);
        let Some(route) = lookup() else {
            return pause("先前写入未决或无法证明追加，保留原线程。");
        };
        let peer = &route.peer;
        let key = &route.key;
        let path = dir.join(format!("single-{key}"));
        let ready = path.with_extension("ready");
        let receipt = path.with_extension(&origin.snapshot);
        let fresh = absent(&path).ok()?;
        let history = v
            .data
            .query()
            .iter()
            .map(|r| encode(r).ok().map(|b| hash(&b)))
            .collect::<Option<Vec<_>>>()?;
        let receive = pack.report["plaintext"] == true || config["encrypted"] == true;
        if !receive && fresh && peer.is_null() && !route.prior.is_empty() {
            return pause("加密包不能降级存入明文接收归档。");
        }
        let intent = if fresh {
            if !absent(&path.with_extension("created")).ok()?
                || !absent(&ready).ok()?
                || !absent(&receipt).ok()?
            {
                return None;
            }
            json!({"registered":true,"received":receive,"turnHashes":hashes,"association":association,"cross":cross,"identity":identity,"history":history,"version":origin.snapshot,"sha256":report["sha256"]})
        } else {
            let old = read_setup(&path).ok()?;
            if old["identity"] != identity || absent(&ready).ok()? {
                return pause("来源或目标变化，或先前写入未决，暂停恢复。");
            }
            let records = serde_json::from_value::<Vec<String>>(old["history"].clone()).ok()?;
            if !records.starts_with(&history) {
                return pause("已有目标，无法安全追加新轮次或合并分叉，保留原线程。");
            }
            if old["version"] == origin.snapshot && old["sha256"] != report["sha256"] {
                return None;
            }
            old
        };
        let previous = if fresh {
            Value::Null
        } else {
            read_setup(&ready).ok()?
        };
        let stamp = chrono::Utc::now().timestamp();
        let token = |time| {
            digest(json!([
                time,
                self.map,
                "single-restore",
                route,
                source,
                pack.report,
                (cwd, project, binding, host),
                mapping.previous,
                mapping.pairs,
                intent,
                previous
            ]))
        };
        report["cwd"] = json!(cwd);
        report["runtimeWorkspaceRoots"] = binding["project"]["roots"].clone();
        report["mappings"] = json!(mapping.pairs);
        report["previousMappings"] = mapping.previous["pairs"].clone();
        report["targetProject"] = json!(project);
        report["newThread"] = json!(fresh && peer.is_null());
        if dry {
            return Some(json!({"success":true,"data":report,"dryRun":true}));
        }
        if answer.is_none() {
            let question = if !fresh || !peer.is_null() {
                "确认核验已有目标与关联？"
            } else if !receive {
                "确认加密包来源、摘要和目标？未核对远端后续变化。"
            } else {
                "确认来源、摘要、目标并将包内容存入本机接收归档？较新版将独占核验旧目标并另建线程。未核对远端后续变化。"
            };
            return Some(
                json!({"success":false,"data":report,"confirmations":[{"id":token(stamp),"choice":"restore","question":question}]}),
            );
        }
        if !(0..300).any(|i| answer == Some((token(stamp - i).as_str(), "restore"))) {
            return None;
        }
        if report["riskCount"] != 0 || report["unchecked"] != 0 {
            return pause("原文有风险或未检查，不向模型提供。");
        }
        let Some(guard) = route.hold(
            fresh,
            &mut connect,
            project,
            cwd,
            &binding["project"]["roots"],
        ) else {
            return pause("无法独占或核实旧目标，保留归档待应用。");
        };
        let current = |cli: &Client<T>| {
            route.check(&guard, project, cwd)?;
            if guard.is_some() && lookup()?.prior != route.prior {
                return None;
            }
            ensure_file(source).ok()?;
            if (absent(&path).ok()? && lookup()? != route)
                || target()? != selected
                || ObjectRef::seal(&std::fs::read(source).ok()?) != v.head
                || fingerprint(cwd).ok()? != identity[5]
            {
                return None;
            }
            project_matches(project, &binding["project"]["roots"], |cursor| {
                cli.projects(self.host.to_str()?, 100, cursor).ok()
            })
        };
        let mut client = connect()?;
        if fresh && peer.is_null() && !route.available(&client) {
            return pause("目标已有原生关联或归属不明，请核对回执。");
        }
        current(&client)?;
        if !peer.is_null() {
            let result = reuse(&client, peer, project, cwd, report);
            current(&client)?;
            if route.reverse
                && result.is_some()
                && route.base_owned
                && peer[1] == digest(json!(["single-v1", origin.dataset, v.member.thread]))
            {
                let p = dir
                    .join(format!("single-{}", peer[1].as_str()?))
                    .with_extension(&origin.snapshot);
                let row = json!([{"target":peer[0],"payload":peer[2]},pack.report["sha256"]]);
                if absent(&p).ok()? {
                    persist(&p, &row)?;
                }
                if read_setup(&p).ok()? != row {
                    return None;
                }
            }
            return result.or_else(|| pause("正式恢复的目标或关联无法核实，暂停导入。"));
        }
        let check = |cli: &Client<T>, id: &NativeThreadId, owned| {
            current(cli)?;
            let t = cli.read(id).ok()?;
            (read_setup(&path).ok()? == intent
                && read_setup(&path.with_extension("created")).ok()? == id.0
                && recovery::unchanged(&t["thread"], id, project, cwd, owned))
            .then_some(())
        };
        let id = if fresh {
            let manifest = if receive {
                let bytes = succession::receive(&dir, v, &pack.objects)?;
                current(&client)?;
                Some(bytes)
            } else {
                None
            };
            persist(
                &path.with_extension("scope"),
                &json!([origin, v.member.thread]),
            )?;
            route.reserve(&path, &intent, manifest)?;
            let id = client
                .start_in_project(cwd, Some(project), &binding["project"]["roots"])
                .ok()?;
            Uuid::parse_str(&id.0).ok()?;
            if id.0 == v.member.thread || route.prior.iter().any(|l| l[0] == id.0) {
                return None;
            }
            persist(&path.with_extension("created"), &json!(id.0))?;
            current(&client)?;
            if read_setup(&path).ok()? != intent || !absent(&ready).ok()? {
                return None;
            }
            if client
                .restore_rpc(
                    "thread/inject_items",
                    json!({"threadId":id.0,"items":pack.items}),
                )
                .ok()?
                != json!({})
            {
                return None;
            }
            id
        } else {
            NativeThreadId(previous["target"].as_str()?.into())
        };
        let link = recovery::Link {
            id: &id,
            key,
            payload: digest(json!([intent, id.0])),
        };
        let success = json!({"target":id.0,"payload":link.payload});
        if fresh {
            check(&client, &id, true)?;
            if link.inspect(&client).ok()? {
                return None;
            }
            link.add(&client)?;
            if !link.inspect(&client).ok()? {
                return None;
            }
            client.close();
            client = connect()?;
        }
        if check(&client, &id, false).is_none() {
            return pause("目标已有新增、身份无法核实或原回执变化，暂停恢复。");
        }
        if !link.inspect(&client).ok()? {
            return None;
        }
        report["listed"] = json!(recovery::listed(&client, &id)?);
        if fresh {
            persist(&ready, &success)?;
        }
        if read_setup(&ready).ok()? != success {
            return None;
        }
        let result = json!([success, report["sha256"]]);
        if absent(&receipt).ok()? {
            persist(&receipt, &result)?;
        }
        if read_setup(&receipt).ok()? != result {
            return None;
        }
        if !self.map.is_empty() {
            current(&client)?;
            mapping.save(&dir)?;
        }
        report["targetThreadId"] = json!(id.0);
        report["reused"] = json!(!fresh);
        report["association"] = json!("verified");
        report["prepared"] = json!(true);
        Some(json!({"success":true,"data":report}))
    }
}

// Missing files cannot overrule a surviving single-package association.
pub(super) fn unclaimed<T: Transport>(client: &Client<T>, key: &str) -> Option<bool> {
    let owners = client
        .restore_rpc(
            "thread/attachmentOwner/list",
            json!({"attachmentType":"macaron.restore.v2","identityKey":key,"limit":1}),
        )
        .ok()?;
    Some(owners["data"] == json!([]) && owners.get("nextCursor") == Some(&Value::Null))
}

pub(super) fn reuse<T: Transport>(
    client: &Client<T>,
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
