use chrono::{DateTime, Utc};
use std::collections::BTreeMap;

// Leaf name, positional usage and allowed options. Shared by help and validation.
type Leaf = (&'static str, &'static str, &'static str);
#[rustfmt::skip]
const TREE: &[Leaf] = &[
    ("setup", "", "storage path repository branch bucket region endpoint prefix encrypted include-pins include-groups authorize-device revoke-device exclude-device include-device credentials vault-action dry-run confirm"),
    ("server", "", "port"),
    ("backup", "", "project thread snapshot output encrypted redaction dry-run confirm offline-read allow-image"),
    ("restore", "", "candidates project thread source snapshot replica from map include-archived dry-run confirm"),
    ("sync", "", "project from dry-run confirm unlock"),
    ("status", "", "offline"),
    ("diff", "", "project from limit cursor"),
    ("verify", "", "source snapshot project thread"),
    ("doctor", "", ""),
    ("inspect", "", "project limit cursor"),
    ("repair", "", "project dry-run confirm"),
    ("device list", "", "limit cursor"),
    ("project list", "", "source snapshot from limit cursor"),
    ("project bind", "<project> [<path>...]", "map confirm"),
    ("project archive", "<project>", "confirm allow-image"),
    ("project unarchive", "<project>", "confirm allow-image"),
    ("snapshot list", "", "from project since until limit cursor"),
    ("thread list", "", "source snapshot from project title since until limit cursor"),
    ("thread read", "<thread-id>", "source snapshot replica from revision"),
    ("thread search", "<text>", "source snapshot from project since until limit cursor"),
    ("thread occurrences", "<thread-id> <text>", "source snapshot from revision since until limit cursor"),
    ("thread turns", "<thread-id>", "source snapshot from revision since until limit cursor"),
    ("thread items", "<thread-id> <turn-id>", "source snapshot from revision asset limit cursor"),
];

#[derive(Default)]
pub struct Request<'a> {
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub command: &'static str,
    pub positional: Vec<&'a str>,
    pub options: BTreeMap<&'a str, Vec<&'a str>>,
    pub mappings: BTreeMap<(&'a str, Option<&'a str>), &'a str>,
}

fn valid(s: &str) -> bool {
    !s.trim().is_empty() && !s.starts_with('-')
}

fn pair(s: &str) -> Option<(&str, &str)> {
    s.split_once('=').filter(|(a, b)| valid(a) && valid(b))
}

fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

use macaron_core::backup::history::search_time as instant;

fn authority_ok(rest: &str) -> bool {
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.starts_with('[') {
        return authority.parse::<std::net::SocketAddrV6>().is_ok()
            || authority
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|s| s.parse::<std::net::Ipv6Addr>().is_ok());
    }
    let host = match authority.split_once(':') {
        Some((host, port)) if port.parse::<u16>().is_ok() => host,
        Some(_) => return false,
        None => authority,
    };
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))
}
// Resolve existing ancestors even when the requested archive does not exist.
// Inspect path metadata only. Core must recheck identity when opening the file.
fn resolved(path: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::path::Component;
    let mut result = std::path::PathBuf::new();
    for part in std::path::absolute(path).ok()?.components() {
        match part {
            Component::ParentDir => {
                result.pop();
            }
            Component::Normal(name) => {
                result.push(name);
                match result.symlink_metadata() {
                    Ok(_) => result = result.canonicalize().ok()?,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(_) => return None,
                }
            }
            _ => result.push(part),
        }
    }
    Some(result)
}

pub(crate) fn external_source(value: &str) -> Option<bool> {
    let path = std::path::Path::new(value);
    let internal = |p: &std::path::Path| p.components().any(|c| c.as_os_str() == ".codex");
    if internal(path) {
        return Some(false);
    }
    let source = resolved(path)?;
    if internal(&source) || source.is_dir() {
        return Some(false);
    }
    if let Some(home) = std::env::var_os("CODEX_HOME").filter(|h| !h.is_empty()) {
        if source.starts_with(resolved(std::path::Path::new(&home))?) {
            return Some(false);
        }
    }
    Some(true)
}

fn value_ok(key: &str, value: &str) -> bool {
    match key {
        "limit" => matches!(value.parse::<u8>(), Ok(1..=100)),
        "port" => matches!(value.parse::<u16>(), Ok(1..)),
        "encrypted" | "include-pins" | "include-groups" => matches!(value, "true" | "false"),
        "redaction" => matches!(value, "mask" | "original"),
        "repository" if value.starts_with("file:") => {
            value.strip_prefix("file:///").is_some_and(|p| {
                !p.starts_with('/')
                    && !p.contains(['@', '?', '#', '%', '\\'])
                    && !p.contains(char::is_control)
                    && p.ends_with(".git")
                    && p.split('/').all(|c| !matches!(c, "" | "." | ".."))
            })
        }
        "repository" | "endpoint" => {
            let Some((scheme, rest)) = value.split_once("://") else {
                return false;
            };
            (matches!(scheme, "https" | "http")
                || (key == "repository" && matches!(scheme, "ssh" | "git")))
                && authority_ok(rest)
                && !rest.contains(['@', '?', '#', '\\'])
                && !rest.contains(char::is_whitespace)
                && !rest.contains(char::is_control)
        }
        "allow-image" => {
            std::path::Path::new(value).is_absolute() && !value.contains(char::is_control)
        }
        "asset" => !value.contains(['/', '\\', ':']) && !matches!(value, "." | ".."),
        "source" => external_source(value) == Some(true),
        "replica" => {
            std::path::Path::new(value)
                .join("repository")
                .to_str()
                .and_then(external_source)
                == Some(true)
        }
        "vault-action" => matches!(value, "remember" | "change" | "forget"),
        "offline-read" => matches!(value, "grant" | "revoke"),
        "confirm" => pair(value).is_some(),
        k if k.ends_with("-device") => uuid(value),
        _ => true,
    }
}

impl Request<'_> {
    fn consistent(&self) -> bool {
        let opts = &self.options;
        let has = |k: &str| opts.contains_key(k);
        let exclusive = |keys: &str| keys.split_whitespace().filter(|k| has(k)).count() <= 1;
        if self.command == "backup" && has("snapshot") && (!has("output") || !has("thread")) {
            return false;
        }
        if self.command == "backup"
            && has("encrypted")
            && (!has("snapshot") || has("non-interactive"))
        {
            return false;
        }
        if has("unlock")
            && (has("non-interactive")
                || has("output") && !has("snapshot")
                || self.command == "verify" && !has("source"))
        {
            return false;
        }
        if has("candidates")
            && (!has("dry-run")
                || !self.mappings.is_empty()
                || self.options.keys().any(|k| {
                    !matches!(
                        *k,
                        "candidates"
                            | "dry-run"
                            | "json"
                            | "project"
                            | "from"
                            | "snapshot"
                            | "non-interactive"
                    )
                }))
        {
            return false;
        }
        if !exclusive("project thread")
            || has("replica")
                && !has("snapshot")
                && (self.command != "restore" || has("thread") || has("source"))
            || !exclusive("source snapshot from")
            || (has("confirm") && (has("dry-run") || has("non-interactive")))
            || (has("asset") && (has("cursor") || has("limit")))
        {
            return false;
        }
        if has("allow-image")
            && !matches!(self.command, "project archive" | "project unarchive")
            && (opts.get("project").is_none_or(|v| v.len() != 1)
                || opts.get("redaction").is_none_or(|v| v != &["original"])
                || has("offline-read")
                || has("output")
                || has("dry-run"))
        {
            return false;
        }
        if has("offline-read") {
            return opts.get("project").is_some_and(|v| v.len() == 1)
                && !has("dry-run")
                && !has("redaction")
                && !has("output")
                && opts.get("confirm").is_none_or(|v| v.len() == 1);
        }
        if self.command != "setup" {
            return true;
        }
        let (required, allowed) = match opts.get("storage").map(|v| v[0]) {
            None => ("", ""),
            Some("local") => ("path", "path"),
            Some("git") => ("repository", "repository branch"),
            Some("s3") => ("bucket region", "bucket region endpoint prefix"),
            _ => return false,
        };
        let connection = |k: &str| k == "storage" || allowed.split_whitespace().any(|v| v == k);
        if !required.split_whitespace().all(has)
            || "path repository branch bucket region endpoint prefix"
                .split_whitespace()
                .any(|k| has(k) && !connection(k))
        {
            return false;
        }
        if has("vault-action") {
            return has("credentials")
                && has("storage")
                && opts.keys().all(|k| {
                    matches!(*k, "credentials" | "vault-action" | "json") || connection(k)
                });
        }
        if has("credentials") {
            return opts
                .keys()
                .all(|k| matches!(*k, "credentials" | "json") || connection(k));
        }
        if opts
            .keys()
            .all(|k| matches!(*k, "json" | "non-interactive" | "dry-run" | "confirm"))
        {
            return !has("dry-run") && !has("confirm") && (!has("non-interactive") || has("json"));
        }
        [
            ("authorize-device", "revoke-device"),
            ("exclude-device", "include-device"),
        ]
        .iter()
        .all(|(a, b)| {
            !opts.get(a).into_iter().flatten().any(|x| {
                opts.get(b)
                    .into_iter()
                    .flatten()
                    .any(|y| x.eq_ignore_ascii_case(y))
            })
        })
    }
}

fn parse<'a>((command, usage, allowed): Leaf, args: &[&'a str]) -> Option<Request<'a>> {
    let mut req = Request {
        command,
        ..Default::default()
    };
    let mut iter = args.iter().copied();
    let bind = command == "project bind";
    while let Some(arg) = iter.next() {
        if matches!(
            command,
            "thread read"
                | "thread turns"
                | "thread items"
                | "thread occurrences"
                | "thread search"
        ) && arg == "--"
        {
            (iter.len() > 0).then_some(())?;
            for value in iter {
                (!value.trim().is_empty()).then_some(())?;
                req.positional.push(value);
            }
            break;
        }
        let Some(key) = arg.strip_prefix("--") else {
            valid(arg).then_some(())?;
            req.positional.push(arg);
            continue;
        };
        if !(allowed.split_whitespace().any(|k| k == key)
            || key == "unlock"
                && matches!(
                    command,
                    "backup"
                        | "verify"
                        | "restore"
                        | "project bind"
                        | "project archive"
                        | "project unarchive"
                        | "snapshot list"
                        | "thread list"
                        | "thread search"
                        | "thread occurrences"
                        | "thread read"
                        | "thread turns"
                        | "thread items"
                )
            || key == "non-interactive"
            || (key == "json" && command != "server"))
        {
            return None;
        }
        let mut take = || iter.next().filter(|v| valid(v));
        if key == "map" {
            let first = take()?;
            let (project, source, target) = if bind {
                (*req.positional.first()?, Some(first), take()?)
            } else if first.contains('=') {
                let (p, t) = pair(first)?;
                (p, None, t)
            } else {
                (first, Some(take()?), take()?)
            };
            if req
                .mappings
                .insert((project, source), target)
                .is_some_and(|old| old != target)
            {
                return None;
            }
            continue;
        }
        let repeat = matches!(key, "project" | "from" | "confirm" | "allow-image")
            || key.ends_with("-device");
        if !repeat && req.options.contains_key(key) {
            return None;
        }
        let values = req.options.entry(key).or_default();
        if matches!(
            key,
            "candidates"
                | "unlock"
                | "dry-run"
                | "json"
                | "non-interactive"
                | "credentials"
                | "offline"
                | "include-archived"
        ) {
            continue;
        }
        let value = take()?;
        if !value_ok(key, value)
            || (key == "confirm"
                && values
                    .iter()
                    .any(|old| pair(old).unwrap().0 == pair(value).unwrap().0))
        {
            return None;
        }
        if !values.contains(&value) {
            values.push(value)
        }
    }
    if let Some(v) = req.options.get("since") {
        req.since = Some(instant(v[0])?)
    }
    if let Some(v) = req.options.get("until") {
        req.until = Some(instant(v[0])?)
    }
    if matches!((req.since,req.until),(Some(a),Some(b)) if a>=b) {
        return None;
    }
    let n = req.positional.len();
    let arity = if bind {
        if req.mappings.is_empty() {
            n >= 2
        } else {
            n == 1
        }
    } else {
        n == usage.split_whitespace().count()
    };
    (arity && req.consistent()).then_some(req)
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn guide(prefix: &str) {
    println!("下列命令以 ./macaron 为前缀。尖括号替换为实际值，路径含空格请加引号。参数表列出可解析选项，可用范围见说明。");
    if matches!(
        prefix,
        "" | "setup" | "project" | "project list" | "project bind"
    ) {
        let mkdir = if cfg!(windows) {
            "（本地 NTFS，当前用户独占并继承权限）"
        } else {
            "mkdir -m 700 <目录>"
        };
        println!("首次使用（同机单项目，需 PATH 中的 codex 支持实验接口，已有项目、唯一根目录和非空会话）
  1 Local 明文或加密二选一，遮盖仍可能遗漏敏感信息。另建私有空目录 {mkdir}
    setup --storage local --path <绝对路径> --encrypted false
    setup --storage local --path <绝对路径> --encrypted true
    核对后在原命令追加 --confirm <ID>=save。setup --json 查看状态。
    加密仓库可在绑定、备份、恢复或读取命令追加 --unlock，仅本次解锁。
    setup --storage local --path <绝对路径> --credentials --vault-action <remember|change|forget>
    Git 和 S3 改密时用下列同目标参数，将 --encrypted 及其值替换为 --credentials --vault-action change。
    或用专用 Git 仓库，HTTPS 先用同目标 --credentials 验证授权，禁止在 URL 中写凭证。
    setup --storage git --repository <https://地址或file:///私有目录.git> [--branch main] --encrypted true|false
    或用 S3 专用桶或前缀。先用 --credentials 在本机页面输入访问键 ID 和密钥（以冒号分隔），再用同一目标配置仓库。
    setup --storage s3 --bucket <桶> --region <区域> [--endpoint <地址>] [--prefix <专用前缀>] [--credentials | --encrypted true|false]
  2 project list 按根目录核对原生 ID，再执行 project bind <原生ID> <已有根目录>
    核对后追加 --confirm <ID>=bind，取输出的同步 ID 用于 backup --project <同步ID>。");
    }
    if matches!(prefix, "" | "backup") {
        println!(
            "备份与许可（backup --help）
  backup 省略 --project 动态选择本机已绑定项目和确证无归属的 default。重复 --project 固定选择多个项目。
  backup --project <同步ID> 默认遮盖，核对范围、风险和跳过项后重跑原命令
    仅备份追加 --confirm <发布ID>=mask，不改变已有阅读许可
    正式配置保留明文用 --redaction original，再追加 --confirm <发布ID>=original，注意泄露风险
    同时授权离线阅读再追加 --confirm <阅读ID>=grant。两项同次提交，阅读答复五分钟有效
    正式 Local 原文备份可重复 --allow-image <绝对路径>，仅授权本次匹配的用户图片，确认时重复提供。
    单独管理用 backup --project <同步ID> --offline-read grant 或 revoke，按提示确认，不发布
  仅采集获准的内嵌图片，可能漏采。部分成功请核对逐项结果，不能据此判断删除或保证可恢复。"
        );
    }
    if prefix.is_empty() || prefix.starts_with("snapshot") || prefix.starts_with("thread") {
        println!(
            "已授权后可断源重启（保留 HOME 与仓库）
  snapshot list 按时间选择所需快照，包括旧版。翻页保留条件追加 --cursor <游标>
  thread list --snapshot <快照ID>
  thread read <会话ID> --snapshot <同一快照ID>
  thread turns <会话ID> --snapshot <同一快照ID>
  thread items <会话ID> <轮次ID> --snapshot <同一快照ID>。附件仅展示引用，不执行历史操作。"
        );
    }
    println!("分层帮助用 <命令> --help。退出 0 成功，1 待确认、部分完成或失败，2 参数错误。--json 结果读 stdout，诊断见 stderr。--non-interactive 不代答。");
}

fn help(prefix: &str) {
    println!("Macaron Session Sync\nUsage: macaron {prefix} [options]\n-h --help   -V --version   --non-interactive");
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    guide(prefix);
    for &(cmd, usage, options) in TREE.iter().filter(|l| l.0.starts_with(prefix)) {
        print!("  {cmd} {usage}");
        for opt in options.split_whitespace() {
            print!(" --{opt}")
        }
        if cmd != "server" {
            print!(" --json")
        }
        println!();
        let capability = match cmd {
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "sync" => "sync --dry-run [--project <同步ID>] [--from <设备UUID>]，可重复指定。正式 sync --project <本机同步ID> 按提示分别确认接收及原文发布。",
            "device list" => "device list 查看 Local 来源 UUID、授权和排除状态。setup --authorize-device / --revoke-device / --exclude-device / --include-device 后接 UUID。",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "setup" => "未配置时可用 setup --json 或 setup --storage local --path <directory> --encrypted false --dry-run",
            "doctor" => "静态检查，未探测项报告未知",
            #[cfg(any(unix, windows))]
            "project list" => "仅本机候选项目，需实验接口 project/list，未接通其他来源",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "project archive" | "project unarchive" => "Local 项目需先完整备份，核实无变化后确认归档状态。原文中的本地图片须在预览和确认时逐一重传 --allow-image <绝对路径>。恢复时使用 --include-archived 显式纳入。",
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            "project bind" => "project bind <原生 ID> <已有根目录>... 或重复 --map <来源根> <目标根>，首次指定全部根，按提示确认，setup --json 查看绑定",
            #[cfg(any(unix, windows))]
            "backup" => "独立包 backup --thread <id> --snapshot <id> --output <绝对路径> --redaction original|mask [--encrypted true]，离线 verify --source <包>，加密包追加 --unlock。Local 动态全部，backup --project <sync-id> 可重复指定以固定范围，Default 使用 default。Git 和 S3 限单项目，仅 Local 可用 --offline-read grant|revoke，默认 mask，正式配置可选 --redaction original",
            #[cfg(any(unix,windows))]
            "verify" => "verify --source <绝对路径>，离线核对单会话包或旧纯文本包的格式、覆盖和 SHA-256。请用可信来源比对摘要。",
            #[cfg(any(unix, windows))]
            "restore" => "restore --candidates --dry-run [--project <同步ID>]... [--from <设备UUID>]... 只读汇总 Local 候选。restore --snapshot <id> --thread <id> [--replica <只读仓库目录>] [--map <同步ID> <来源根> <目标根>]... [--dry-run]。先预览，移除 --dry-run 后按提示分别确认恢复与阅读。正式快照新建前，按目标 cwd 的 config/read 核对 model、model_provider 和显式 model_context_window。在私有 ~/.macaron/context-budget.json 填写 model、provider、window，以及经核实的 token 上界 reserve、tokensPerByte、tokensPerImage（Unix 权限 0600）。按预留量、注入 JSON 字节和图片数计算，capacity.upperBound 不得超过 capacity.limit。无可靠预算时保留归档并暂停创建，复核已有回执无需预算。项目使用 restore [--project <同步ID>]... [--include-archived] [--from <设备ID>] [--replica <目录>] [--snapshot <版本>]，默认最新，部分跳过退出 1。独立包使用 restore --source <文件>，已发布单会话包可加 --map <同步ID> <来源根> <目标根>。",
            #[cfg(any(unix, windows))]
            "snapshot list" => "已授权单项目 Local：按创建时间列出可读快照，仅本机，项目用 sync-id",
            #[cfg(any(unix, windows))]
            "thread search" | "thread occurrences" => "Local search 默认查已授权项目，可重复 --project 和 --from 设备UUID，或用 --snapshot 固定快照。occurrences 要求 --snapshot。忽略大小写搜索问答，连字符开头的关键词放在所有选项后，用 -- 分隔，--since 含起点，--until 不含终点。用 occurrences 的 turnCursor 另查 turns，不带时间条件",
            #[cfg(any(unix, windows))]
            "thread list" => "已授权单项目 Local：必须指定 --snapshot，按标题子串和更新时间筛选，项目用 sync-id",
            #[cfg(any(unix, windows))]
            "thread read" => "单会话明文包：thread read <thread-id> --source <文件>。已授权单项目 Local：thread read <thread-id> --snapshot <snapshot-id>，以 - 开头的会话 ID 放在所有选项之后，用 -- 分隔",
            #[cfg(any(unix, windows))]
            "thread turns" => "已授权单项目 Local：thread turns <thread-id> --snapshot <snapshot-id>，由近及远",
            #[cfg(any(unix, windows))]
            "thread items" => "已授权单项目 Local：thread items <thread-id> <turn-id> --snapshot <snapshot-id>，仅展示附件引用",
            _ => "仅支持参数解析，尚未接通业务处理",
        };
        println!("    {capability}");
    }
}

/// The handler receives only validated requests. Errors must be static, sanitized diagnostics.
pub fn run(args: &[&str], dispatch: impl FnOnce(Request<'_>) -> Result<(), &'static str>) -> u8 {
    let read = matches!(
        args,
        [
            "thread",
            "read" | "turns" | "items" | "occurrences" | "search",
            ..
        ]
    );
    let json = args
        .iter()
        .take_while(|a| !read || **a != "--")
        .any(|a| *a == "--json");
    let fail = |code, msg: &str| {
        if json {
            println!(
                "{}",
                serde_json::json!({"schemaVersion":1,"success":false,"error":msg})
            )
        } else {
            eprintln!("Macaron Session Sync: {msg}")
        }
        code
    };
    if matches!(
        args,
        ["--version" | "-V"] | ["--version" | "-V", "--json"] | ["--json", "--version" | "-V"]
    ) {
        if json {
            println!(
                r#"{{"schemaVersion":1,"success":true,"data":{{"version":"{}"}}}}"#,
                env!("CARGO_PKG_VERSION")
            )
        } else {
            println!("{}", macaron_core::version_line("macaron").unwrap())
        }
        return 0;
    }
    let usage = || fail(2, "Invalid command or arguments. See macaron --help.");
    if args.is_empty() || matches!(args, ["--help" | "-h"]) {
        help("");
        return 0;
    }
    let group = matches!(args[0], "device" | "project" | "thread" | "snapshot");
    if group && matches!(&args[1..], ["-h" | "--help"]) {
        help(args[0]);
        return 0;
    }
    let Some(words) = args.get(..if group { 2 } else { 1 }) else {
        return usage();
    };
    let name = words.join(" ");
    let Some(&leaf) = TREE
        .iter()
        .find(|l| l.0 == name && l.0.split_whitespace().eq(words.iter().copied()))
    else {
        return usage();
    };
    let rest = &args[words.len()..];
    if matches!(rest, ["-h" | "--help"]) {
        help(&name);
        return 0;
    }
    let Some(req) = parse(leaf, rest) else {
        return usage();
    };
    match dispatch(req) {
        Ok(()) => 0,
        Err(message) => fail(1, message),
    }
}
