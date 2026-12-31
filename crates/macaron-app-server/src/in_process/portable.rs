//! Published single-thread packages and legacy text-only contexts.
use crate::in_process::{projects, Request};
use macaron_core::storage::local::Platform;
use macaron_runtime::restore::single::{oversized, PACKAGE_LIMIT as LIMIT};
use macaron_runtime::{contracts::NativeThreadId, objects::ObjectRef, portable::Context, risk};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};
fn digest(bytes: &[u8]) -> String {
    ObjectRef::seal(bytes)
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat()
}
fn create(platform: Platform, path: &Path, uid: u32) -> Option<File> {
    let f = (platform.files.create_file)(path).ok()?;
    (platform.files.private_path)(path, uid, false)?;
    Some(f)
}
fn save(mut f: File, bytes: &[u8]) -> Option<()> {
    f.write_all(bytes).ok()?;
    f.sync_all().ok()
}
fn publish(
    platform: Platform,
    path: &Path,
    uid: u32,
    bytes: &[u8],
    write: impl FnOnce(&mut File, &[u8]) -> std::io::Result<()>,
) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    let stage = path.with_file_name(format!(".macaron-{}", uuid::Uuid::new_v4()));
    let mut file = (platform.files.create_file)(&stage)?;
    let result = (|| {
        (platform.files.private_path)(&stage, uid, false).ok_or(ErrorKind::PermissionDenied)?;
        write(&mut file, bytes)?;
        file.sync_all()?;
        drop(file);
        if read(platform, &stage, uid).as_deref() != Some(bytes) {
            return Err(Error::from(ErrorKind::InvalidData));
        }
        (platform.files.rename_exclusive)(&stage, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(stage);
    }
    result
}
fn export_package(platform: Platform, path: &Path, uid: u32, bytes: &[u8]) -> Result<(), Value> {
    publish(platform, path, uid, bytes, |file, raw| file.write_all(raw))
        .map_err(|e| export_error(platform, e))
}
fn export_error(platform: Platform, e: std::io::Error) -> Value {
    let reason = if (platform.files.full)(&e) {
        "独立包 --output 目标卷空间不足或触及文件系统限制，可用额度未知，请释放空间或缩小范围后重试。"
    } else {
        "独立包不可用，请检查 --output 目录权限、文件完整性和同名文件。"
    };
    json!({"success":false,"error":reason})
}
fn read(platform: Platform, path: &Path, uid: u32) -> Option<Vec<u8>> {
    (platform.files.private_path)(path, uid, false)?;
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= LIMIT as usize).then_some(bytes)
}
#[cfg(unix)]
fn sync_reservation(dir: &Path, mut sync: impl FnMut(&Path) -> std::io::Result<()>) -> Option<()> {
    sync(dir).ok()?;
    // Another import may see a newly created directory before its creator syncs HOME.
    sync(dir.parent()?).ok()
}

#[cfg(all(test, unix))]
#[test]
fn reservation_requires_both_directory_syncs() {
    let home = Path::new("/synthetic");
    let dir = home.join(".macaron-imports");
    for fail_at in [1, 2, 3] {
        let mut calls = Vec::new();
        let result = sync_reservation(&dir, |path| {
            calls.push(path.to_owned());
            if calls.len() == fail_at {
                return Err(std::io::ErrorKind::Other.into());
            }
            Ok(())
        });
        assert_eq!(calls, [&dir, home][..fail_at.min(2)]);
        assert_eq!(result.is_some(), fail_at == 3);
    }
}

fn restore(req: &Request, ctx: &Context, home: &Path, key: &str, uid: u32) -> Option<String> {
    let platform = req.platform?;
    let dir = crate::in_process::home_dir()?.join(".macaron-imports");
    if crate::in_process::external_source(dir.join(key).to_str()?) != Some(true) {
        return None;
    }
    if !dir.try_exists().ok()? {
        (platform.files.create_dir)(&dir).ok()?;
    }
    (platform.files.private_path)(&dir, uid, true)?;
    let receipt = dir.join(key);
    let (id, pending) = if receipt.try_exists().ok()? {
        (
            NativeThreadId(String::from_utf8(read(platform, &receipt, uid)?).ok()?),
            None,
        )
    } else {
        let path = projects::host()?;
        if !(platform.files.same_root)(&path.canonicalize().ok()?, home) {
            return None;
        }
        let mut client = projects::launch(req, &path, macaron_core::provider::Access::Restore)?;
        // An empty reservation after an ambiguous write blocks automatic replay.
        let f = create(platform, &receipt, uid)?;
        f.sync_all().ok()?;
        #[cfg(unix)]
        sync_reservation(&dir, |path| File::open(path)?.sync_all())?;
        let id = client.start_restore(&std::env::current_dir().ok()?).ok()?;
        if id.0 == ctx.thread || uuid::Uuid::parse_str(&id.0).is_err() {
            return None;
        }
        client.inject(&id, &ctx.messages()).ok()?;
        client.read(&id).ok()?;
        (id, Some(f))
    };
    uuid::Uuid::parse_str(&id.0).ok()?;
    let (_, fresh) = projects::connect(req)?;
    fresh.read(&id).ok()?;
    if let Some(f) = pending {
        save(f, id.0.as_bytes())?;
    }
    Some(id.0)
}
fn single(req: &Request, path: &Path, uid: u32, raw: Option<Vec<u8>>) -> Option<(Value, u8)> {
    let platform = req.platform?;
    use macaron_runtime::restore::{single, Replica, Restore};
    let opts = &req.options;
    let get = |k: &str| opts.get(k)?.first().copied();
    let export = req.command == "backup";
    let allowed = match req.command {
        "backup" => "thread snapshot output redaction dry-run confirm",
        "restore" => "source dry-run confirm",
        "verify" | "thread read" => "source",
        _ => return None,
    };
    if (!req.mappings.is_empty() && req.command != "restore")
        || opts.keys().any(|k| {
            !matches!(*k, "json" | "non-interactive")
                && !allowed.split_whitespace().any(|a| a == *k)
        })
    {
        return None;
    }
    let answer = match opts.get("confirm").map(Vec::as_slice) {
        None => None,
        Some([a]) => Some(a.split_once('=')?),
        _ => return None,
    };
    let dry = opts.contains_key("dry-run");
    if export {
        if path.try_exists().ok()? {
            return None;
        }
        let (report, bytes) = single::Export {
            home: &crate::in_process::home_dir()?,
            snapshot: get("snapshot")?,
            thread: get("thread")?,
            output: path,
            representation: get("redaction").unwrap_or("mask"),
        }
        .review(
            platform,
            |p, u, n, v| crate::in_process::archive::key(platform, p, u, n, v),
            answer,
            dry,
        )?;
        if let Some(bytes) = bytes {
            (platform.files.private_path)(path.parent()?, uid, true)?;
            if let Err(error) = export_package(platform, path, uid, &bytes) {
                return Some((error, 1));
            }
        }
        let code = u8::from(report["success"] != true);
        return Some((report, code));
    }
    let bytes = raw?;
    if req.command == "verify" {
        if let Some(ctx) = Context::decode(&bytes) {
            uuid::Uuid::parse_str(&ctx.thread).ok()?;
            return Some((
                json!({"success":true,"data":{"format":"context.1","coverage":[ctx.thread],"nativeHistory":false,"sha256":digest(&bytes),"messages":ctx.messages().as_array()?.len(),"plaintext":true}}),
                0,
            ));
        }
    }
    let pack = single::inspect(platform, &bytes)?;
    let data = pack.report();
    let result = match req.command {
        "verify" => json!({"success":true,"data":data}),
        "thread read" => json!({"success":true,"data":pack.query(req.positional.first()?)?}),
        _ => {
            let home = crate::in_process::home_dir()?;
            let host = crate::in_process::codex_home(&home);
            Restore {
                from_default: false,
                home: &home,
                host: &host,
                replica: Replica {
                    connection: req.connection.clone(),
                    root: path,
                    snapshot: data["snapshotId"].as_str()?,
                    thread: data["threadId"].as_str()?,
                },
                map: &req
                    .mappings
                    .iter()
                    .map(|(&(s, f), &t)| (s, f, t))
                    .collect::<Vec<_>>(),
            }
            .import(platform, &pack, answer, dry, || {
                let p = projects::host()?;
                if p != host {
                    return None;
                }
                projects::launch(req, &p, macaron_core::provider::Access::Restore)
            })?
        }
    };
    let code = u8::from(result["success"] != true);
    Some((result, code))
}
pub fn execute(req: Request) -> Option<(Value, u8)> {
    let platform = req.platform?;
    let opts = &req.options;
    let export = req.command == "backup";
    let get = |k: &str| opts.get(k)?.first().copied();
    let name = get(if export { "output" } else { "source" })?;
    if crate::in_process::external_source(name) != Some(true) {
        return None;
    }
    let path = Path::new(name);
    if !path.is_absolute() {
        return None;
    }
    let uid = (platform.files.effective_uid)();
    (platform.files.private_path)(path.parent()?, uid, true)?;
    let raw = if export {
        None
    } else {
        Some(read(platform, path, uid)?)
    };
    if export && opts.contains_key("snapshot")
        || !export && (req.command != "restore" || Context::decode(raw.as_deref()?).is_none())
    {
        return single(&req, path, uid, raw);
    }
    let allowed = if export {
        ["thread", "redaction", "output"]
    } else {
        ["source"; 3]
    };
    if opts.keys().any(|k| {
        !allowed.contains(k) && !matches!(*k, "json" | "dry-run" | "confirm" | "non-interactive")
    }) || !req.mappings.is_empty()
    {
        return None;
    }
    let (ctx, home) = if export {
        if get("redaction")? != "original" || path.try_exists().ok()? {
            return None;
        }
        let id = NativeThreadId(get("thread")?.into());
        uuid::Uuid::parse_str(&id.0).ok()?;
        let (home, client) = projects::connect(&req)?;
        (Context::capture(&client.read(&id).ok()?["thread"])?, home)
    } else {
        (
            Context::decode(&raw?)?,
            PathBuf::from(std::env::var_os("CODEX_HOME")?),
        )
    };
    uuid::Uuid::parse_str(&ctx.thread).ok()?;
    let home = home.canonicalize().ok()?;
    (platform.files.private_path)(&home, uid, true)?;
    let bytes = ctx.encode();
    if let Some(error) = oversized(bytes.len()) {
        return Some((error, 1));
    }
    let hash = digest(&bytes);
    let key = digest(json!([home, hash]).to_string().as_bytes());
    let action = if export { "original" } else { "restore" };
    let cwd = std::env::current_dir().ok()?;
    let stamp = chrono::Utc::now().timestamp();
    let token = |t| digest(json!([key, path, cwd, action, t]).to_string().as_bytes());
    let mut data = json!({"sha256":hash,"messages":ctx.messages().as_array()?.len(),"plaintext":true,"nativeHistory":false});
    let summary = risk::scan(&[risk::Input::Authorized {
        display: false,
        source: risk::Source::Text(&ObjectRef::seal(&bytes), &bytes),
    }]);
    data["riskCount"] = json!(summary.counts.values().sum::<usize>());
    data["unchecked"] = json!(summary.unchecked.values().sum::<usize>());
    if opts.contains_key("dry-run") {
        return Some((json!({"data":data}), 0));
    }
    if !opts.contains_key("confirm") {
        return Some((
            json!({"data":data,"confirmations":[{"id":token(stamp),"choice":action}]}),
            1,
        ));
    }
    let [answer] = opts.get("confirm")?.as_slice() else {
        return None;
    };
    let (id, choice) = answer.split_once('=')?;
    if choice != action || !(0..300).any(|i| token(stamp - i) == id) {
        return None;
    }
    if export {
        if let Err(error) = export_package(platform, path, uid, &bytes) {
            return Some((error, 1));
        }
    } else {
        data["threadId"] = json!(restore(&req, &ctx, &home, &key, uid)?);
        data["state"] = json!("contextPrepared");
    }
    Some((json!({"data":data}), 0))
}

#[test]
#[cfg(unix)]
fn quota_package() {
    let platform = macaron_adapters::PLATFORM;

    use std::{fs, io::ErrorKind};
    let dir = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(uuid::Uuid::new_v4().to_string());
    (platform.files.create_dir)(&dir).unwrap();
    let uid = (platform.files.effective_uid)();
    let old = dir.join("old");
    let new = dir.join("new");
    let package = |id| {
        Context::capture(&json!({"id":id,"turns":[{"status":"completed","items":[{"type":"userMessage","content":[{"type":"text","text":"test"}]},{"type":"agentMessage","text":"reply"}]}]})).unwrap().encode()
    };
    assert!(oversized(LIMIT as usize - 1).is_none());
    assert!(oversized(LIMIT as usize).is_none());
    assert_eq!(oversized(LIMIT as usize + 1).unwrap()["success"], false);
    let first = package("first");
    let second = package("second");
    export_package(platform, &old, uid, &first).unwrap();
    for kind in [
        ErrorKind::StorageFull,
        ErrorKind::QuotaExceeded,
        ErrorKind::FileTooLarge,
    ] {
        let error = publish(platform, &new, uid, &second, |file, data| {
            file.write_all(&data[..data.len() / 2])?;
            assert!(!new.exists());
            Err(kind.into())
        })
        .unwrap_err();
        let report = export_error(platform, error);
        let message = report["error"].as_str().unwrap();
        assert!(
            message.contains("--output") && message.contains("未知") && message.contains("重试")
        );
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        let saved = read(platform, &old, uid).unwrap();
        assert_eq!(digest(&saved), digest(&first));
        assert_eq!(Context::decode(&saved).unwrap().thread, "first");
    }
    assert!(publish(platform, &new, uid, &second, |file, _| file
        .write_all(b"short"))
    .is_err());
    assert!(!new.exists());
    assert!(publish(platform, &new, uid, &second, |file, data| {
        file.write_all(data)?;
        (platform.files.create_file)(&new)?.write_all(&first)
    })
    .is_err());
    assert_eq!(read(platform, &new, uid).unwrap(), first);
    fs::remove_file(&new).unwrap();
    export_package(platform, &new, uid, &second).unwrap();
    let saved = read(platform, &new, uid).unwrap();
    assert_eq!(digest(&saved), digest(&second));
    assert_eq!(Context::decode(&saved).unwrap().thread, "second");
    assert_eq!(read(platform, &old, uid).unwrap(), first);
    fs::remove_dir_all(dir).unwrap();
}
