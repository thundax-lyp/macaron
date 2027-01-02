use crate::Request;
use macaron_app_server::in_process::{external_source, search_time as instant};

mod help;

// Leaf name, positional usage and allowed options. Shared by help and validation.
type Leaf = (&'static str, &'static str, &'static str);
#[rustfmt::skip]
const TREE: &[Leaf] = &[
    ("setup", "", "storage path repository branch bucket region endpoint prefix project include-pins include-groups authorize-device revoke-device exclude-device include-device credentials dry-run confirm"),
    ("server", "", "port"),
    ("backup", "", "project thread snapshot output redaction dry-run confirm offline-read allow-image"),
    ("restore", "", "candidates continuation project thread source snapshot replica from map include-archived dry-run confirm"),
    ("init", "", "project from dry-run confirm"),
    ("sync", "", "project from dry-run confirm recover-thread run-id"),
    ("status", "", "offline limit cursor"),
    ("diff", "", "project from limit cursor"),
    ("verify", "", "source snapshot project thread"),
    ("doctor", "", "trusted-codex"),
    ("inspect", "", "project thread limit cursor"),
    ("repair", "", "project thread register dry-run confirm"),
    ("device list", "", "limit cursor"),
    ("project list", "", "source snapshot from limit cursor"),
    ("project bind", "<project> [<path>...]", "map confirm"),
    ("project archive", "<project>", "confirm allow-image"),
    ("project unarchive", "<project>", "confirm allow-image"),
    ("snapshot list", "", "from project since until limit cursor"),
    ("thread analyze", "<purpose>", "material"),
    ("thread create", "<sync-id>", "confirm model-timeout"),
    ("thread trust-origin", "<sha256>", "confirm"),
    ("thread list", "", "source snapshot from project title since until limit cursor"),
    ("thread read", "<thread-id>", "dataset project source snapshot replica from revision compare"),
    ("thread search", "<text>", "source snapshot from project since until limit cursor"),
    ("thread occurrences", "<thread-id> <text>", "source snapshot from revision since until limit cursor"),
    ("thread turns", "<thread-id>", "dataset project source snapshot from revision since until limit cursor"),
    ("thread items", "<thread-id> <turn-id>", "dataset project source snapshot from revision asset limit cursor"),
];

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
fn value_ok(command: &str, key: &str, value: &str) -> bool {
    match key {
        "limit" => matches!(value.parse::<u8>(), Ok(1..=100)),
        "model-timeout" => matches!(value.parse::<u64>(), Ok(1..=3600)),
        "port" => matches!(value.parse::<u16>(), Ok(1..)),
        "include-pins" | "include-groups" => matches!(value, "true" | "false"),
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
        "allow-image" | "trusted-codex" => {
            std::path::Path::new(value).is_absolute() && !value.contains(char::is_control)
        }
        "asset" => !value.contains(['/', '\\', ':']) && !matches!(value, "." | ".."),
        "source" if command == "project list" => value == "archive",
        "source" => external_source(value) == Some(true),
        "replica" => {
            std::path::Path::new(value)
                .join("repository")
                .to_str()
                .and_then(external_source)
                == Some(true)
        }
        "offline-read" => matches!(value, "grant" | "revoke"),
        "recover-thread" => uuid(value),
        "run-id" => {
            uuid(value)
                && value.as_bytes()[14] == b'4'
                && matches!(value.as_bytes()[19], b'8' | b'9' | b'a' | b'b')
                && value == value.to_ascii_lowercase()
        }
        "confirm" => pair(value).is_some(),
        k if k.ends_with("-device") => uuid(value),
        _ => true,
    }
}

fn fixed_read(command: &str) -> bool {
    matches!(command, "thread read" | "thread turns" | "thread items")
}

fn consistent(req: &Request<'_>) -> bool {
    let opts = &req.options;
    let has = |k: &str| opts.contains_key(k);
    if req.command == "thread analyze" {
        return has("material") && matches!(req.positional.as_slice(), ["summarize" | "answer"]);
    }
    if has("run-id")
        && (!has("non-interactive")
            || !has("json")
            || has("dry-run")
            || has("recover-thread")
            || opts.get("project").is_none_or(|p| {
                p.len() != 1 || p[0].len() != 64 || !p[0].bytes().all(|c| c.is_ascii_hexdigit())
            })
            || opts.get("from").is_none_or(|v| v.len() != 1 || !uuid(v[0])))
    {
        return false;
    }
    let exclusive = |keys: &str| keys.split_whitespace().filter(|k| has(k)).count() <= 1;
    if req.command == "backup" && has("snapshot") && (!has("output") || !has("thread")) {
        return false;
    }
    if has("continuation")
        && (!has("thread")
            || !has("snapshot")
            || [
                "confirm",
                "dry-run",
                "source",
                "project",
                "from",
                "candidates",
            ]
            .iter()
            .any(|k| has(k)))
    {
        return false;
    }
    if has("candidates")
        && (!has("dry-run")
            || !req.mappings.is_empty()
            || req.options.keys().any(|k| {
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
    let locate = fixed_read(req.command) && has("snapshot") && !has("replica");
    if req.command == "init"
        && (opts.get("project").is_some_and(|v| v.len() != 1)
            || opts.get("confirm").is_some_and(|v| v.len() != 1))
    {
        return false;
    }
    if has("recover-thread") && (has("dry-run") || opts.get("project").is_none_or(|p| p.len() != 1))
    {
        return false;
    }
    if has("compare") && !locate {
        return false;
    }
    if fixed_read(req.command)
        && (has("dataset") || has("project") || has("from"))
        && (!locate
            || opts
                .get("from")
                .is_some_and(|v| v.len() != 1 || !uuid(v[0])))
    {
        return false;
    }
    if (!matches!(req.command, "repair" | "inspect") && !exclusive("project thread"))
        || has("replica")
            && !has("snapshot")
            && (req.command != "restore" || has("thread") || has("source"))
        || !exclusive("source snapshot from") && !(locate && !has("source"))
        || (has("confirm") && (has("dry-run") || has("non-interactive")))
        || (has("asset") && (has("cursor") || has("limit")))
    {
        return false;
    }
    if has("allow-image")
        && !matches!(req.command, "project archive" | "project unarchive")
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
    req.command != "setup" || setup_options_ok(req)
}

fn setup_options_ok(req: &Request<'_>) -> bool {
    let opts = &req.options;
    let has = |k: &str| opts.contains_key(k);
    if has("project") && !has("include-pins") && !has("include-groups") {
        return false;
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
        let (key, inline) = match key.split_once('=') {
            Some((name @ ("dataset" | "project"), value))
                if fixed_read(command) && !value.trim().is_empty() =>
            {
                (name, Some(value))
            }
            _ => (key, None),
        };
        if !(allowed.split_whitespace().any(|k| k == key)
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
        let repeat = matches!(
            key,
            "project" | "from" | "confirm" | "allow-image" | "material"
        ) || key.ends_with("-device");
        if key != "compare" && (!repeat || fixed_read(command)) && req.options.contains_key(key) {
            return None;
        }
        let values = req.options.entry(key).or_default();
        if matches!(
            key,
            "candidates"
                | "register"
                | "dry-run"
                | "json"
                | "non-interactive"
                | "credentials"
                | "offline"
                | "include-archived"
        ) {
            continue;
        }
        let value = inline.or_else(take)?;
        if !value_ok(command, key, value)
            || (key == "confirm"
                && values
                    .iter()
                    .any(|old| pair(old).unwrap().0 == pair(value).unwrap().0))
        {
            return None;
        }
        if key == "material" && values.contains(&value) {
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
    (arity && consistent(&req)).then_some(req)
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
            println!("{}", concat!("macaron ", env!("CARGO_PKG_VERSION")))
        }
        return 0;
    }
    let usage = || fail(2, "Invalid command or arguments. See macaron --help.");
    if args.is_empty() || matches!(args, ["--help" | "-h"]) {
        help::show("");
        return 0;
    }
    let group = matches!(args[0], "device" | "project" | "thread" | "snapshot");
    if group && matches!(&args[1..], ["-h" | "--help"]) {
        help::show(args[0]);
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
        help::show(&name);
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
