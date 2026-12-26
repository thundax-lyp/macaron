//! Published single-thread packages and legacy text-only contexts.
use crate::{archive::private, projects, Request};
use macaron_core::{
    contracts::{NativeThreadId, Provider},
    objects::ObjectRef,
    portable::Context,
    provider::Client,
    risk,
};
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
const LIMIT: u64 = 4 * 1024 * 1024;
fn digest(bytes: &[u8]) -> String {
    ObjectRef::seal(bytes)
        .sha256
        .map(|b| format!("{b:02x}"))
        .concat()
}
fn create(path: &Path, uid: u32) -> Option<File> {
    let mut opts = File::options();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let f = opts.open(path).ok()?;
    private(path, uid, false)?;
    Some(f)
}
fn save(mut f: File, bytes: &[u8]) -> Option<()> {
    f.write_all(bytes).ok()?;
    f.sync_all().ok()
}
fn read(path: &Path, uid: u32) -> Option<Vec<u8>> {
    private(path, uid, false)?;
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

fn restore(ctx: &Context, home: &Path, key: &str, uid: u32) -> Option<String> {
    let dir = crate::home_dir()?.join(".macaron-imports");
    if crate::args::external_source(dir.join(key).to_str()?) != Some(true) {
        return None;
    }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    #[cfg(windows)]
    let _ = &mut builder;
    if !dir.try_exists().ok()? {
        builder.create(&dir).ok()?;
    }
    private(&dir, uid, true)?;
    let receipt = dir.join(key);
    let (id, pending) = if receipt.try_exists().ok()? {
        (
            NativeThreadId(String::from_utf8(read(&receipt, uid)?).ok()?),
            None,
        )
    } else {
        let (path, server) = projects::host()?;
        if path.canonicalize().ok()? != home {
            return None;
        }
        let mut client = Client::connect_restore(server).ok()?;
        // An empty reservation after an ambiguous write blocks automatic replay.
        let f = create(&receipt, uid)?;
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
    let (_, fresh) = projects::connect()?;
    fresh.read(&id).ok()?;
    if let Some(f) = pending {
        save(f, id.0.as_bytes())?;
    }
    Some(id.0)
}
fn single(req: &Request, path: &Path, uid: u32, raw: Option<Vec<u8>>) -> Option<(Value, u8)> {
    use macaron_core::backup::restore::{single, Replica, Restore};
    let opts = &req.options;
    let get = |k: &str| opts.get(k)?.first().copied();
    let export = req.command == "backup";
    let allowed = match req.command {
        "backup" => "thread snapshot output redaction dry-run confirm",
        "restore" => "source dry-run confirm",
        "verify" | "thread read" => "source",
        _ => return None,
    };
    if req.mappings.len() > usize::from(req.command == "restore")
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
    let bytes = if export {
        if path.try_exists().ok()? {
            return None;
        }
        single::export(&crate::home_dir()?, get("snapshot")?, get("thread")?, path)?
    } else {
        raw?
    };
    if bytes.len() > LIMIT as usize {
        return None;
    }
    if req.command == "verify" {
        if let Some(ctx) = Context::decode(&bytes) {
            uuid::Uuid::parse_str(&ctx.thread).ok()?;
            return Some((
                json!({"success":true,"data":{"format":"context.1","coverage":[ctx.thread],"nativeHistory":false,"sha256":digest(&bytes),"messages":ctx.messages().as_array()?.len(),"plaintext":true}}),
                0,
            ));
        }
    }
    let pack = single::inspect(&bytes)?;
    let data = pack.report();
    let result = match req.command {
        "verify" => json!({"success":true,"data":data}),
        "thread read" => json!({"success":true,"data":pack.query(req.positional.first()?)?}),
        "backup" => {
            let choice = if data["original"] == true {
                "original"
            } else {
                "mask"
            };
            if get("redaction").unwrap_or("mask") != choice {
                return None;
            }
            let stamp = chrono::Utc::now().timestamp();
            let token = |t| {
                digest(
                    json!(["single-export", path, data, t])
                        .to_string()
                        .as_bytes(),
                )
            };
            if !dry {
                let Some((id, action)) = answer else {
                    return Some((
                        json!({"success":false,"data":data,"confirmations":[{"id":token(stamp),"choice":choice,"question":"确认导出所选版本及引用图片到明文包？"}]}),
                        1,
                    ));
                };
                if action != choice || !(0..300).any(|i| token(stamp - i) == id) {
                    return None;
                }
                save(create(path, uid)?, &bytes)?;
                if read(path, uid)? != bytes {
                    return None;
                }
            }
            json!({"success":true,"data":data,"dryRun":dry})
        }
        _ => {
            let home = crate::home_dir()?;
            let host = std::env::var_os("CODEX_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".codex"));
            Restore {
                from_default: false,
                home: &home,
                host: &host,
                replica: Replica {
                    root: path,
                    snapshot: data["snapshotId"].as_str()?,
                    thread: data["threadId"].as_str()?,
                },
                map: req.mappings.iter().next().map(|(&(s, f), &t)| (s, f, t)),
            }
            .import(&pack, answer, dry, || {
                let (p, server) = projects::host()?;
                if p != host {
                    return None;
                }
                Client::connect_restore(server).ok()
            })?
        }
    };
    let code = u8::from(result["success"] != true);
    Some((result, code))
}
fn execute(req: Request) -> Option<(Value, u8)> {
    let opts = &req.options;
    let export = req.command == "backup";
    let get = |k: &str| opts.get(k)?.first().copied();
    let name = get(if export { "output" } else { "source" })?;
    if crate::args::external_source(name) != Some(true) {
        return None;
    }
    let path = Path::new(name);
    if !path.is_absolute() {
        return None;
    }
    #[cfg(unix)]
    let uid = String::from_utf8(
        std::process::Command::new("/usr/bin/id")
            .arg("-u")
            .output()
            .ok()?
            .stdout,
    )
    .ok()?
    .trim()
    .parse()
    .ok()?;
    #[cfg(windows)]
    let uid = 0;
    private(path.parent()?, uid, true)?;
    let raw = if export { None } else { Some(read(path, uid)?) };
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
        let (home, client) = projects::connect()?;
        (Context::capture(&client.read(&id).ok()?["thread"])?, home)
    } else {
        (
            Context::decode(&raw?)?,
            PathBuf::from(std::env::var_os("CODEX_HOME")?),
        )
    };
    uuid::Uuid::parse_str(&ctx.thread).ok()?;
    let home = home.canonicalize().ok()?;
    private(&home, uid, true)?;
    let bytes = ctx.encode();
    if bytes.len() > LIMIT as usize {
        return None;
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
        save(create(path, uid)?, &bytes)?;
    } else {
        data["threadId"] = json!(restore(&ctx, &home, &key, uid)?);
        data["state"] = json!("contextPrepared");
    }
    Some((json!({"data":data}), 0))
}
pub fn run(req: Request) -> Result<u8, &'static str> {
    let machine = req.options.contains_key("json");
    let preview = req.options.contains_key("dry-run");
    let (mut result, status) = execute(req).ok_or(
        "独立包不可用，请检查范围、权限、完整性、目标绑定和未决写入。Portable context unavailable. Check private paths, completed text turns and prior import reservations.",
    )?;
    if machine {
        result["schemaVersion"] = json!(1);
        result["success"] = json!(status == 0);
        println!("{result}");
    } else if result.get("success").is_some() {
        println!("{}", crate::history::safe(&result.to_string()));
        if let Some(item) = result["confirmations"].get(0) {
            println!(
                "核对可信来源、摘要和路径后追加 --confirm {}={}",
                item["id"].as_str().unwrap(),
                item["choice"].as_str().unwrap()
            );
        }
    } else {
        let data = &result["data"];
        println!(
            "明文上下文包 · {} 条消息 · 风险命中 {} · 未检查 {}",
            data["messages"], data["riskCount"], data["unchecked"]
        );
        println!("SHA-256 {}", data["sha256"].as_str().unwrap());
        if let Some(item) = result["confirmations"].get(0) {
            println!(
                "核对来源和摘要后追加 --confirm {}={}",
                item["id"].as_str().unwrap(),
                item["choice"].as_str().unwrap()
            );
        } else if preview {
            println!("仅预览，未写入。");
        } else if let Some(id) = data["threadId"].as_str() {
            println!("续聊线程 {id} 已准备，未重建原生历史。");
        } else {
            println!("明文包已导出，请仅传输至可信目标。");
        }
    }
    Ok(status)
}
