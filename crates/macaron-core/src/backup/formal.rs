//! Explicit one-project selection. Locks cover fresh capture, review and CAS.
//! A binding alone never starts collection or authorizes external file reads.
use super::*;
use crate::{
    binding::{Candidate, Choice, Policy, Root, Settings},
    capture::Gap as CaptureGap,
    contracts::{self, Failure, LogicalThreadId, Revision, Task},
    journal::{Intent, Journal},
    local::{checks::*, Local},
    media_preview::{self, EmbeddedOnly},
    provider::{Client, Transport},
};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
};

pub struct Selection<'a> {
    pub home: &'a Path,
    pub source: &'a Path,
    pub key: Comparison,
    pub sync: &'a str,
}

impl Selection<'_> {
    pub fn backup<T: Transport>(
        &self,
        client: &Client<T>,
        answer: &[(&str, &str)],
        redaction: Option<&str>,
    ) -> Option<Value> {
        let Self {
            home,
            source,
            key,
            sync,
        } = *self;
        let dir = home.join(".macaron");
        let identity = dir.join("identity");
        let _home = lock(home).ok()?;
        let guard = lock(&dir).ok()?;
        let _identity = lock(&identity).ok()?;
        let owner = guard.metadata().ok()?.uid();
        let config = dir.join("setup.json");
        let c = read_setup(&config).ok()?;
        let target = c["target"].as_str()?;
        let root = Path::new(target);
        let (mut store, writer) = checked_target(home, source, root).ok()?;
        let dataset = c["dataset"].as_str()?;
        let uuid = Uuid::parse_str(dataset).ok()?;
        let device = Device::open(Local::open(&identity).ok()?).ok()?;
        let id = device.source().id();
        let (object, data) = crate::local::checks::metadata(uuid);
        store.configured(writer, &object, &data).ok()?;
        let comparison = key(&dir, owner, false, &c)?;
        let settings = Settings::open(&identity, dataset, &[]).ok()?.bindings();
        let binding = settings.iter().find(|b| b["syncId"] == sync)?;
        let native = binding["nativeProject"].as_str()?;
        let path = binding["roots"][0].as_str()?;
        let project = Path::new(path);
        let current = || -> Option<()> {
            private(source).ok()?;
            ensure_files(&identity).ok()?;
            ensure_files(root).ok()?;
            ensure_file(&dir.join("comparison")).ok()?;
            let m = root.symlink_metadata().ok()?;
            let now = dir.symlink_metadata().ok()?;
            let old = guard.metadata().ok()?;
            if (now.dev(), now.ino()) != (old.dev(), old.ino())
                || !absent(&dir.join("local.json")).ok()?
                || read_setup(&config).ok()? != c
                || c != json!({"version":2,"target":target,"directory":[m.dev(),m.ino()],"dataset":uuid,"encrypted":false,"device":id,"bound":false,"redaction":"mask"})
                || key(&dir, owner, false, &c)? != comparison
                || Device::open(Local::open(&identity).ok()?).ok()?.source() != device.source()
                || binding["roots"] != json!([path])
                || [dir.as_path(), source, root]
                    .iter()
                    .any(|p| project.starts_with(p) || p.starts_with(project))
            {
                return None;
            }
            let scope = json!([
                "local-project-v1",
                dataset,
                id,
                native,
                fingerprint(source).ok()?,
                fingerprint(project).ok()?
            ]);
            if format!("{:x}", Sha256::digest(scope.to_string())) != sync {
                return None;
            }
            let grants = [Candidate {
                native_id: native.into(),
                name: String::new(),
                target: project.into(),
            }];
            let live = Settings::open(&identity, dataset, &grants).ok()?;
            let bound = live
                .resolve(
                    Root {
                        sync_id: sync,
                        source: id,
                        path,
                    },
                    "",
                    Policy::ExplicitOnly,
                )
                .ok()?;
            (matches!(bound, Choice::Bound(_)) && live.bindings().contains(binding)).then_some(())
        };
        current()?;
        let captured = client
            .preview_project(native, |row| {
                if row["roots"].as_array().map(Vec::len) != Some(1)
                    || row["roots"][0]["path"] != path
                {
                    return Err(CaptureGap::Changed);
                }
                current().ok_or(CaptureGap::InvalidScope)
            })
            .ok()?;
        let threads = captured
            .threads
            .iter()
            .map(|h| h.metadata["id"].as_str())
            .collect::<Option<Vec<_>>>()?;
        let scope = || Scope {
            dataset,
            device: id,
            sync_id: sync,
            native_project: native,
            threads: &threads,
        };
        let versions = match store.read_ref(&scope().name().ok()?) {
            Ok(head) => catalog_at(&store, &scope(), &head).ok()?.versions,
            Err(Storage::Missing) => vec![],
            _ => return None,
        };
        let journal = dir.join("publication.journal");
        let missing = absent(&journal).ok()?;
        if missing && !versions.is_empty() {
            return None;
        }
        for v in &versions {
            for member in load(&store, &scope(), v).ok()?.members {
                let grant = member_grant(v, member);
                let Pin::Receipt(pin) = grant.pin else {
                    return None;
                };
                crate::redaction::reopen(&store, &pin, &grant.source).ok()?;
            }
        }
        let (epoch, failed) = if missing {
            ([0; 32], false)
        } else {
            ensure_file(&journal).ok()?;
            Journal::reconcile(&journal, &versions).ok()?
        };
        if versions.is_empty() && !store.is_empty().ok()? {
            if !failed {
                return None;
            }
            // prepare and commit both recheck the keyed first intent and CLOSED.
            store.check_staging(&Key::Named(INTENT.into())).ok()?;
        }
        let media = media_preview::preview(&captured.threads).ok()?;
        let request = |snapshot| Request {
            scope: scope(),
            device: &device,
            destination: target,
            snapshot,
            comparison_key: &comparison,
            expected: (!versions.is_empty()).then_some(versions.len() as u64),
        };
        let allow =
            |e: &crate::media_restore::Expected| e.position.kind == crate::assets::Kind::Inline;
        let Review::Pending(p) = review_local(
            &mut store,
            request(Uuid::new_v4()),
            &captured,
            &mut EmbeddedOnly,
            allow,
            redaction,
            Action::Preview,
        )
        .ok()?
        else {
            return None;
        };
        current()?;
        // The keyed review ID already binds the catalog generation, target,
        // policy and captured content. Only the matching durable batch may
        // answer a replay of --confirm without authorizing another write.
        let batch = |token: &str| {
            let task = Task {
                action: contracts::Action::Backup,
                selected: p
                    .candidates
                    .iter()
                    .map(|&i| contracts::Item {
                        operation_id: sync.into(),
                        revision: Revision {
                            logical_thread_id: LogicalThreadId(threads[i].into()),
                            source_revision: token.into(),
                        },
                        target_thread_id: None,
                    })
                    .collect(),
            };

            Intent::new(token, target, token, &task).ok()
        };
        let mut version = p.reused.clone();
        let mut changed = false;
        if let Some(review_id) = p.id.as_deref() {
            // Failed or rejected attempts advance the journal even when CAS
            // generation stays fixed. Require a fresh confirmation in that case.
            let ticket = tag(
                &comparison,
                &bytes(&("local-confirm-v1", epoch, review_id)).ok()?,
            )
            .map(|b| format!("{b:02x}"))
            .concat();
            let token = ticket.as_str();
            if answer != [(token, "mask")] {
                if matches!(answer,[(given,"cancel"|"defer")] if *given==token) {
                    return Some(
                        json!({"success":false,"error":"已取消或暂缓，未发布。","data":{"published":false}}),
                    );
                }
                let options = p
                    .options
                    .iter()
                    .map(|(value, label)| json!({"value":value,"label":label}))
                    .collect::<Vec<_>>();
                return Some(
                    json!({"success":false,"error":"请核对当前范围和风险后确认。","confirmations":[{"id":token,"subject":sync,"question":p.question,"options":options}],
                    "data":{"published":false,"warning":p.warning,"risks":format!("{:?}",p.notice.risks.counts),"unchecked":format!("{:?}",p.notice.risks.unchecked),"resources":media.resources().len(),"gaps":media.gaps().len(),"selected":p.candidates.len(),"skipped":p.skipped.len(),"queryOnly":p.query_only.len()}}),
                );
            }
            let intent = batch(token)?;
            let Review::Ready(approved) = review_local(
                &mut store,
                request(intent.snapshot()),
                &captured,
                &mut EmbeddedOnly,
                allow,
                redaction,
                Action::Answer(&[(review_id, "mask")]),
            )
            .ok()?
            else {
                return None;
            };
            current()?;
            if missing {
                Journal::create(&journal).ok()?;
                fs::set_permissions(&journal, fs::Permissions::from_mode(0o600)).ok()?;
                File::open(&journal).ok()?.sync_all().ok()?;
            }
            ensure_file(&journal).ok()?;
            Journal::run(
                &journal,
                &intent,
                |_| None,
                |_| {
                    current().ok_or_else(|| Failure::Rejected(String::new()))?;
                    let result = approved.commit().map_err(|e| match e {
                        Error::Unknown(_) | Error::Storage(Storage::Unknown) => {
                            Failure::Unknown(String::new())
                        }
                        _ => Failure::Failed(String::new()),
                    })?;
                    version = result.version;
                    changed = result.changed;
                    Ok(version
                        .as_ref()
                        .ok_or_else(|| Failure::Unknown(String::new()))?
                        .manifest
                        .sha256)
                },
            )
            .ok()?;
        } else if !answer.is_empty() {
            let [(token, "mask")] = answer else {
                return None;
            };
            if version.as_ref()?.snapshot != batch(token)?.snapshot().to_string() {
                return None;
            }
        }
        let mut results = vec![];
        let mut total = 0usize;
        for (i, reason) in &p.skipped {
            results.push(json!({"threadId":threads[*i],"projectId":sync,"success":false,"error":format!("未备份：{reason:?}")}));
        }
        if let Some(v) = &version {
            let live = || current().is_some();
            let view = published::Published::new(&store, scope(), &threads, &live);
            for &i in &p.candidates {
                let thread = threads[i];
                let (_, history) = view.open(thread, &v.snapshot).ok()?;
                let grant = locate(&store, &scope(), v, thread).ok()?;
                let Pin::Receipt(pin) = grant.pin else {
                    return None;
                };
                let count = crate::redaction::reopen(&store, &pin, &grant.source)
                    .ok()?
                    .masked_count();
                total = total.checked_add(count)?;
                results.push(json!({"threadId":thread,"projectId":sync,"success":true,
                    "published":true,"direction":"publish","maskedCount":count,
                    "queryOnly":history.reading.masked,"snapshotId":v.snapshot,
                    "restorable":if history.reading.masked{Some(false)}else{None}}));
            }
        }
        current()?;
        let ok = version.is_some() && p.skipped.is_empty();
        let mut report = json!({"success":ok,"results":results,"data":{"projectId":sync,"projects":1,"threads":threads.len(),"maskedCount":total,"redacted":total>0,"published":changed,"changed":changed,"snapshotId":version.as_ref().map(|v|&v.snapshot),"manifest":version.as_ref().map(|v|&v.manifest),"skipped":p.skipped.len(),"complete":false,"enumeration":"unknown"}});
        if !ok {
            report["error"] = json!("部分或全部会话未备份，请检查历史与媒体。")
        }
        Some(report)
    }
}
