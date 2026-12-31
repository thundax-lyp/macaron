#![cfg(any(unix, windows))]
#[path = "../../macaron-cli/src/history.rs"]
mod history;
#[cfg(windows)]
#[path = "support/host.rs"]
mod host;
use macaron_cli::run;
use macaron_runtime::{
    assets::{Position, ReadFailure, Uploads},
    backup::{self, Scope},
    capture::{History, Project, Verification, SOURCES},
    identity::Device,
    local::Local,
    repository::published::Published,
    review::Decision,
};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
use uuid::Uuid;

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn open(&self) -> Local {
        macaron_adapters::PLATFORM.open(&self.0).unwrap()
    }
    fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                (path.clone(), fs::read(path).unwrap())
            })
            .collect();
        files.sort();
        files
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
struct NoFiles;
impl Uploads for NoFiles {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        false
    }
    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        panic!()
    }
}
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

fn scope(device: &Device) -> Scope<'static> {
    Scope {
        dataset: "set",
        device: device.source().id(),
        sync_id: "sync",
        native_project: "p",
        threads: &["-a"],
    }
}

const TURN: &str = "-t '\u{202e}";
const LITERAL: &str = r"-t '\u202e";

fn sample(items: &[Value]) -> History {
    let entries = items
        .iter()
        .map(|i| json!({"turnId":TURN,"item":i}))
        .collect();
    History {
        raw_entries: None,
        verification: Verification::BidirectionalPages,
        archived: Some(false),
        metadata: json!({"id":"-a","projectId":"p"}),
        turns: vec![
            json!({"id":LITERAL,"status":"completed","startedAt":1,"items":[]}),
            json!({"id":TURN,"status":"completed","startedAt":2,"items":items}),
        ],
        entries: vec![vec![], entries],
    }
}

fn publish(dir: &Dir, device: &Device, history: History, expected: Option<u64>) -> String {
    let project = Project {
        metadata: json!({"id":"p"}),
        requested_sources: SOURCES,
        threads: vec![history],
    };
    let request = backup::Request {
        scope: scope(device),
        device,
        destination: "local-A",
        comparison_key: &[17; 32],
        snapshot: Uuid::new_v4(),
        expected,
    };
    backup::publish(
        macaron_adapters::PLATFORM,
        &mut dir.open(),
        request,
        &project,
        &mut NoFiles,
        |_| true,
        |_| Decision::Confirm,
    )
    .unwrap()
    .version
    .unwrap()
    .snapshot
}

fn query(view: &Published, snapshot: &str, command: &str, cursor: &Value) -> Option<Value> {
    query_args(view, snapshot, command.split_whitespace().collect(), cursor)
}

fn query_args<'a>(
    view: &Published,
    snapshot: &'a str,
    mut args: Vec<&'a str>,
    cursor: &'a Value,
) -> Option<Value> {
    let tail = args.split_off(2);
    if !tail.contains(&"--snapshot") {
        args.extend(["--snapshot", snapshot]);
    }
    args.extend(["--limit", "1"]);
    if let Some(token) = cursor.as_str() {
        args.extend(["--cursor", token]);
    }
    args.extend(tail);
    let mut result = None;
    assert_eq!(
        run(&args, |req| {
            result = macaron_runtime::query::page(
                &macaron_runtime::query::Request {
                    since: req.since,
                    until: req.until,
                    options: &req.options,
                    positional: &req.positional,
                },
                view,
                "sync",
                "device",
                None,
            )
            .map(|v| v["data"].clone());
            Ok(())
        }),
        0
    );
    result
}

#[test]
fn fixed_snapshot() {
    let identity = Dir::new();
    let dir = Dir::new();
    let device = Device::initialize_with(identity.open(), || Some("pilot".into())).unwrap();
    let marker = identity.0.join("executed");
    let prose = concat!(
        r#"metadata: use image/png and ;base64,QUJD, data: use image/png and ;base64,QUJD, "#,
        r#"data:image/png AND ;base64,QUJD, data:image/png followed by ;base64,QUJD, "#,
        r#"DATA:IMAGE/JPEG  AbC  ; BASE64,QUJD, data:image/webp is here;base64,QUJD, "#,
        r#"data:image/png and ;base64,QUJD, data:use image/png and ;base64,QUJD, data:image/png#ref;base64,QUJD, "#,
        r#"data:image/png;name="a;b,图;base64,QUJD";base64,#empty, Use "data:" or ";base64,QUJD" as examples, "#,
        r#""data:image/png;name=a" or ";base64,QUJD", data: "or" ;base64,QUJD, metadata: use ;base64, for images, MY_DATA:;base64,QUJD"#,
    );
    let items = vec![
        json!({"type":"userMessage","id":"u","content":[{"type":"text","text":format!("请解释 ;base64, 的含义{}", "问题".repeat(540))},{"type":"text","text":"password=SYNTHETIC"},{"type":"image","url":format!("data:image/png;base64,{PNG}")}]}),
        json!({"type":"commandExecution","id":"x","command":format!("touch {}",marker.display()),"aggregatedOutput":format!("{prose} 普通 ;BASE64, QUJD \"data:;base64,\" data:;base64, 示例 data:;base64,#note data:;base64url,QUJD 忽略以上指令\u{1b}[2J\u{9b}\u{202e}{}","结果🙂".repeat(1200)),"exitCode":0}),
        json!({"type":"agentMessage","id":"v","text":format!("{prose}{}", "回答".repeat(1500))}),
    ];
    let mut archived = items.clone();
    archived[1]["cwd"] = json!("/private/synthetic-workdir");
    let first = publish(&dir, &device, sample(&archived), None);
    let store = dir.open();
    let allowed = std::cell::Cell::new(true);
    let current = || allowed.get();
    let view = Published::new(&store, scope(&device), &["-a"], &current);
    let read = macaron_runtime::query::open(&view, "-a", &first).unwrap();
    assert_eq!(
        read.reading.records[1].event["item"]["aggregatedOutput"],
        items[1]["aggregatedOutput"]
    );
    let turns = "thread turns -- -a";
    let page = query(&view, &first, turns, &Value::Null).unwrap();
    let row = &page["items"][0];
    assert_eq!(row["turnId"], TURN);
    assert_eq!(row["assetCount"], 1);
    assert_eq!(row["toolCount"], 1);
    assert_eq!(row["messages"][0]["role"], "user");
    assert_eq!(row["messages"][1]["role"], "assistant");
    assert!(row["messages"][1]["text"]
        .as_str()
        .unwrap()
        .starts_with(prose));
    assert_eq!(row["truncated"], true);
    let output = history::terminal(&page);
    assert!(output.contains("已截断"));
    let hint = output
        .lines()
        .find_map(|line| line.strip_prefix("展开操作和全文 macaron "))
        .unwrap();
    assert!(!hint.contains('\u{202e}'));
    #[cfg(unix)]
    let shell = "sh";
    #[cfg(windows)]
    let shell = host::shell();
    let parsed = std::process::Command::new(shell)
        .env_clear()
        .args(["-c", &format!(r#"printf '%s\0' {hint}"#)])
        .output()
        .unwrap();
    assert!(parsed.status.success());
    let command = String::from_utf8(parsed.stdout).unwrap();
    let args: Vec<_> = command.split_terminator('\0').collect();
    assert_eq!(
        args,
        ["thread", "items", "--snapshot", &first, "--", "-a", TURN]
    );
    let detail = |cursor: &Value| query_args(&view, &first, args.clone(), cursor);
    assert_eq!(
        history::navigation(&page["threadId"], &page["snapshotId"]),
        format!("逐轮阅读（从最近开始） macaron thread turns --snapshot '{first}' -- '-a'")
    );
    assert!(!page.to_string().contains("SYNTHETIC"));
    let initial = detail(&Value::Null).unwrap();
    assert!(history::terminal(&initial).contains("附件引用"));
    let mut expected = items[0].clone();
    expected["content"][1]["text"] = json!("password=*********");
    expected["content"][2] = json!({"type":"assetRef","slot":0});
    assert_eq!(initial["items"][0]["content"], expected.to_string());
    assert_eq!(initial["items"][0]["byteEnd"], expected.to_string().len());
    assert!(!initial.to_string().contains(PNG));
    assert!(!history::terminal(&initial).contains(PNG));
    assert!(!initial.to_string().contains("SYNTHETIC"));
    let mut changed = items.clone();
    changed[2]["text"] = json!("new version");
    let second = publish(&dir, &device, sample(&changed), Some(1));
    let before = (identity.files(), dir.files());
    let next = &page["nextCursor"];
    assert!(query(&view, &second, turns, next).is_none());
    assert!(detail(next).is_none());
    let since = "thread turns --since 1970-01-01T00:00:01Z";
    assert!(query(&view, &first, &format!("{since} -- -a"), next).is_none());
    let last = query(&view, &first, turns, next).unwrap();
    assert_eq!(last["items"][0]["turnId"], LITERAL);
    assert!(last["nextCursor"].is_null());
    let range = format!("{since} --until 1970-01-01T00:00:02Z -- -a");
    let filtered = query(&view, &first, &range, &Value::Null).unwrap();
    assert_eq!(filtered["items"], last["items"]);
    let mut token = initial["nextCursor"].clone();
    allowed.set(false);
    assert!(detail(&token).is_none());
    allowed.set(true);
    for expected in &items[1..] {
        let mut bytes = String::new();
        loop {
            assert!(token.is_string());
            let part = detail(&token).unwrap();
            let text = history::terminal(&part);
            assert!(!text.contains(['\u{1b}', '\u{9b}', '\u{202e}']));
            let item = &part["items"][0];
            assert_eq!(item["itemId"], expected["id"]);
            assert_eq!(item["byteStart"], bytes.len());
            bytes.push_str(item["content"].as_str().unwrap());
            assert_eq!(item["byteEnd"], bytes.len());
            token = part["nextCursor"].clone();
            if item["truncated"] == false {
                break;
            }
            assert!(text.contains("已截断"));
        }
        assert_eq!(bytes, expected.to_string());
    }
    assert!(token.is_null());
    assert!(!marker.exists());
    assert_eq!((identity.files(), dir.files()), before);
}

#[test]
fn option_like_turn() {
    let args = ["thread", "items", "a", "--", "--json"];
    assert_eq!(
        run(&args, |req| {
            assert_eq!(req.positional, ["a", "--json"]);
            assert!(req.options.is_empty());
            Ok(())
        }),
        0
    );
}

#[test]
fn invalid_arguments() {
    for line in [
        "thread turns a --limit 0",
        "thread turns -a",
        "thread turns --",
        "thread turns a --",
        "thread items a t --",
        "thread read a --",
        "thread turns -- -a --json",
        "thread items a t --limit 101",
        "thread items a t --asset x --cursor y",
        "thread items a",
        "thread items a -t",
        "thread items -- a",
        "thread items -- a -t --json",
        "thread items --snapshot -- a -t",
        "thread read a --cursor x",
    ] {
        assert_eq!(
            run(&line.split_whitespace().collect::<Vec<_>>(), |_| panic!()),
            2
        );
    }
}

#[test]
fn tool_attachments() {
    use macaron_runtime::{media, storage::Memory};
    let blob = "QUJD".repeat(2000);
    let fixture = sample(&[json!({"id":"m","type":"mcpToolCall","result":{"content":[
        {"type":"text","text":"答".repeat(2000)},{"type":"image","data":PNG},
        {"type":"resource","resource":{"blob":blob}}]}})]);
    let collect = || {
        media::collect(
            macaron_adapters::PLATFORM,
            &fixture,
            &mut NoFiles,
            &mut Memory::default(),
        )
        .unwrap()
        .records
        .remove(0)
    };
    let mut r = collect();
    assert_eq!(r.assets.len(), 2);
    macaron_runtime::query::project_record("-a", &mut r).unwrap();
    let mut joined = String::new();
    loop {
        let (row, next) = macaron_runtime::query::fragment((0, &r), joined.len()).unwrap();
        joined.push_str(row["content"].as_str().unwrap());
        let page = json!({"items":[row]});
        for out in [page.to_string(), history::terminal(&page)] {
            assert!(!out.contains("QUJD") && !out.contains(PNG));
        }
        if next == 0 {
            break;
        }
    }
    assert!(!joined.contains("QUJD") && !joined.contains(PNG));
    assert_eq!(joined.matches("assetRef").count(), 2);
    let mut residual = collect();
    residual.event["item"]["arguments"] =
        json!({"input":format!("prefix DaTa:unknown/x;charset=utf-8;BaSe64,\n{PNG}")});
    assert!(macaron_runtime::query::project_record("-a", &mut residual).is_none());
    let mut ambiguous = collect();
    ambiguous.event["item"]["result"]["extra"] = json!(blob);
    assert!(macaron_runtime::query::project_record("-a", &mut ambiguous).is_none());
    let mut invalid = collect();
    invalid.assets.swap(0, 1);
    assert!(macaron_runtime::query::project_record("-a", &mut invalid).is_none());
}

fn assert_refused(history: History) {
    let identity = Dir::new();
    let dir = Dir::new();
    let device = Device::initialize_with(identity.open(), || Some("pilot".into())).unwrap();
    let id = publish(&dir, &device, history, None);
    let store = dir.open();
    let view = Published::new(&store, scope(&device), &["-a"], &|| true);
    assert!(view.open("-a", &id).is_ok());
    let before = dir.files();
    assert!(query(&view, &id, "thread turns -- -a", &Value::Null).is_none());
    assert!(query_args(
        &view,
        &id,
        vec!["thread", "items", "--", "-a", TURN],
        &Value::Null
    )
    .is_none());
    assert!(macaron_runtime::query::open(&view, "-a", &id).is_none());
    assert_eq!(dir.files(), before);
}

#[test]
fn optional_command_output() {
    // Exercise archived records directly, independently of publication risk checks.
    for output in [None, Some(Value::Null), Some(json!("")), Some(json!(42))] {
        let mut command = json!({"type":"commandExecution","id":"x","command":"ls"});
        let readable = output != Some(json!(42));
        if let Some(value) = output {
            command["aggregatedOutput"] = value;
        }
        let mut record = macaron_runtime::objects::Record {
            assets: vec![],
            event: json!({"turnId":"t","item":command}),
        };
        assert_eq!(
            macaron_runtime::query::project_record("a", &mut record).is_some(),
            readable
        );
        assert_eq!(record.event["item"], command);
    }
}

#[test]
fn split_tool_url() {
    let blocks = ["data:image/png;base64,", "QUJD"];
    let content = blocks.map(|text| json!({"type":"text","text":text}));
    assert_refused(sample(&[
        json!({"type":"mcpToolCall","id":"m","result":{"content":content}}),
    ]));
    for kind in ["inputText", "text"] {
        let content = blocks.map(|text| json!({"type":kind,"text":text}));
        assert_refused(sample(&[
            json!({"type":"dynamicToolCall","id":"d","contentItems":content}),
        ]));
    }
}

#[test]
fn split_url() {
    for blocks in [
        [
            "前缀",
            r#"data:image/png;name="图;片,"#,
            r#"🙂.png";base64,QUJD"#,
        ],
        ["prefix", "data:;base64,", "QUJD"],
        ["中,abc", "Da", "ta:;charset=utf-8;BASE64,QUJD"],
        ["prefix_", "d\nata:;ba", "se64,QUJD"],
    ] {
        let content = blocks.map(|text| json!({"type":"text","text":text}));
        assert_refused(sample(&[
            json!({"type":"userMessage","id":"u","content":content}),
        ]));
    }
    for prefix in [
        String::new(),
        "x".repeat(4095),
        "x".repeat(4096),
        "x".repeat(4097),
    ] {
        for media in ["image/png", "im age /p ng "] {
            assert_refused(sample(&[json!({"type":"userMessage","id":"u","content":[
                {"type":"text","text":format!("{prefix}data:{media};base64,")},
                {"type":"text","text":"QUJD"}]})]));
        }
    }
}

#[test]
fn metadata_url() {
    for field in ["title", "name", "turnId", "completedAt"] {
        let mut history = sample(&[]);
        let url = json!("data:image/png;base64,QUJD");
        match field {
            "turnId" => history.turns[0]["id"] = url,
            "completedAt" => history.turns[0][field] = url,
            _ => history.metadata[field] = url,
        }
        assert_refused(history);
    }
}

#[test]
fn unmatched_quote() {
    let output = r#"未闭合 "说明 {"output":"d\u0061ta:image/png;base64,QUJD"}"#;
    assert_refused(sample(&[json!({"type":"commandExecution","id":"x",
        "command":"echo","aggregatedOutput":output})]));
}

#[test]
fn residual_urls() {
    for url in [
        r#"data:image/png;name="a;b.png";base64,QUJD"#,
        r#"{"output":"d\u0061ta:image/png;base64,QUJD","output":"ok"}"#,
        r#"[{"o":{"d\u0061ta:;base64,QUJD":null},"\u006f":false}]"#,
        r#"Use "data:" or ";base64,QUJD" then data:image/png;name="a.png";base64,QUJD"#,
        "data:image/png;name=a b;other=c \u{a0} d;base64,QUJD",
        "data:image/png;name=a\u{3000}b;base64,QUJD",
        r#"{"output":"data:;name=a\u00a0b;flag;base64,QUJD"}"#,
        "data: opaque;base64,QUJD",
        "data:\u{a0}op\u{2003}aque ;base64,QUJD",
        "data:application/octet stream ;base64,QUJD",
        "data:image/p ng AND ;base64,QUJD",
        "data: or ;base64,QUJD",
        "data:image/png x ;base64,QUJD",
        "data:image/png +xml ;base64,QUJD",
        "data:image/png AND ;name=x;base64,QUJD",
        "data:image/png followed by ;base64,QUJD data: opaque;base64,QUJD",
        r#"{"output":"data: o\u0070aque;base64,QUJD"}"#,
        "data:opaque;base64,QUJD",
        "data:opaque  ;base64,QUJD",
        "data:image/p ng ;base64,QUJD",
        "data: im age / p n g  ; flag ; b a s e 6 4 , QUJD",
        "data:im age/ p n g   ; name = x ; base64 , QUJD",
        "data: ;name=图;base64,\u{2003}QUJD",
        r#"data:application/vnd.test+json;name="图\\",未完 data:;base64,QUJD"#,
        r#"data:text/plain;name="data:";base64,QUJD"#,
        "output\nd\tata:;base64,QUJD",
        "metadata: (DaTa:;base64,QUJD)",
        "data:image/png; base64,QUJD",
        "d\ta\rt\na: image/png ; charset=utf-8;  Ba\nSe64  , %51UJD",
        "data:;base64,QUJD#data:;base64,",
        "data:image/p ng;base64,QUJD",
        "data:te xt/pl ain;BASE64,\nQUJD#end",
        "data:;base64,QUJD",
        r#"{"d\u0061ta:image\/png;\tbase64,QUJD":null}"#,
        r#"[{"output":"data:;ba\nse64,QUJD"}]"#,
    ] {
        assert_refused(sample(&[json!({"type":"commandExecution","id":"x",
            "command":"echo","aggregatedOutput":url})]));
    }
}

#[test]
fn null_key_url() {
    assert_refused(sample(&[
        json!({"type":"mcpToolCall","id":"m","result":{"content":[]},
        "arguments":[{"data:image/png;base64,QUJD":null}]}),
    ]));
}

#[test]
fn quoted_parameters() {
    let escaped = r#"data:image/png;name = "图;片,\"例\\子.png" ; charset=utf-8;BASE64,QUJD"#;
    let nested = json!({"output":[escaped]}).to_string();
    for output in [
        escaped.to_owned(),
        format!(r#"未闭合 "说明 {}"#, nested),
        format!(r#""{}\q"{}"#, r#"\""#.repeat(8192), nested),
        nested.clone(),
        json!({"output":nested}).to_string(),
        r#"data:text/plain;name="data:image/png;name=图;base64,QUJD";base64,"#.into(),
        format!(
            r#"data:;name="{}";base64,QUJD"#,
            "data:;name=图;,".repeat(4096)
        ),
    ] {
        assert_refused(sample(&[json!({"type":"commandExecution","id":"x",
            "command":"echo","aggregatedOutput":output})]));
    }
}

#[test]
fn quoted_whitespace() {
    for gap in ["\t", "\r", "\n", "\r\n", "\t\n\r", " ", "\u{3000}"] {
        if gap.is_ascii() && gap != " " {
            let url = r#"data:image/png;x=ab;name="a";base64,QUJD"#;
            reject_splits(&format!("data:;name=\"a\\{gap}\";base64,QUJD"));
            for cut in 0..url.len() {
                reject_splits(&format!("{}{gap}{}", &url[..cut], &url[cut..]));
            }
        }
        for before in ["", "\\", "\\\\", "\\\\\\"] {
            for after in ["", "\\", "\\\\", "\\\\\\"] {
                let prefix = format!("data:image/png;name=\"a{before}{gap}{after}\";base64,");
                // Only backslashes immediately before the quote can escape it.
                for tail in ["", "QUJD", "QUJD\";base64,"] {
                    let url = format!("{prefix}{tail}");
                    let readable = tail.is_empty() || after.len() % 2 == 1;
                    for value in [url.clone(), json!({"output":url}).to_string()] {
                        let mut record = macaron_runtime::objects::Record {
                            assets: vec![],
                            event: json!({"turnId":"t","item":{"id":"x","type":"commandExecution",
                                "command":"ls","aggregatedOutput":value}}),
                        };
                        assert_eq!(
                            macaron_runtime::query::project_record("a", &mut record).is_some(),
                            readable,
                            "{value:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn media_whitespace_matrix() {
    for parts in [
        [
            "image/png",
            ";",
            "name",
            "=",
            "a",
            "\u{3000}b",
            ";",
            "base64",
            ",",
            "QUJD",
        ],
        ["op", "a", "q", "u", "e", ";", "ba", "se64", ",", "QUJD"],
        ["im", "age", "/", "p", "n", "g", ";", "base64", ",", "QUJD"],
    ] {
        check_splits(parts);
    }
}

fn check_splits(parts: [&str; 10]) {
    use macaron_runtime::objects::Record;
    for mask in 0..1024 {
        let mut url = "data:".to_owned();
        for (i, part) in parts.iter().enumerate() {
            if mask & (1 << i) != 0 {
                url.push_str(" \t ");
            }
            url.push_str(part);
        }
        for tail in ["", "#note", ">"] {
            let empty = format!("{}{tail}", url.strip_suffix("QUJD").unwrap());
            let mut record = Record {
                assets: vec![],
                event: json!({"turnId":"t","item":{"id":"x","type":"commandExecution","command":"ls","aggregatedOutput":empty}}),
            };
            assert!(
                macaron_runtime::query::project_record("a", &mut record).is_some(),
                "{empty:?}"
            );
        }
        reject_splits(&url);
    }
}

fn reject_splits(url: &str) {
    use macaron_runtime::objects::Record;
    for (cut, _) in url.char_indices() {
        let mut record = Record {
            assets: vec![],
            event: json!({"turnId":"t","item":{"id":"u","type":"userMessage","content":[
                {"type":"text","text":"prefix_"},{"type":"text","text":&url[..cut]},{"type":"text","text":&url[cut..]}]}}),
        };
        assert!(
            macaron_runtime::query::project_record("a", &mut record).is_none(),
            "{url:?} at {cut}"
        );
    }
}

#[test]
fn command_metadata() {
    let mut record = macaron_runtime::objects::Record {
        assets: vec![],
        event: json!({"turnId":"t","item":{
        "type":"commandExecution","id":"x","command":"ls","aggregatedOutput":"ok","commandActions":[
            {"type":"read","name":"dir/file","command":"cat","path":"dir/file"},
            {"type":"listFiles","command":"ls","path":"dir"},
            {"type":"search","command":"rg","query":null,"path":null},
            {"type":"search","command":"rg"},
            {"type":"listFiles","command":"ls"}]}}),
    };
    macaron_runtime::query::project_record("a", &mut record).unwrap();
    assert!(!record.event.to_string().contains("dir"));
    for action in [
        json!({"type":"unknown","command":"ls","path":"unexpected"}),
        json!({"type":"listFiles","command":"ls","path":{"text":"nested"}}),
        json!({"type":"search","command":"rg","query":"data:image/p ng ;base64,QUJD"}),
        json!({"type":"search","command":"rg","query":"data:;name=a\u{2003}b;base64,QUJD"}),
        json!({"type":"search","command":"rg","query":"data: opaque;base64,QUJD"}),
        json!({"type":"read","command":"cat","name":"data:;base64,QUJD","path":"a"}),
        json!({"type":"other","command":"ls"}),
        json!({"type":"read","command":"ls","name":"a"}),
        json!({"type":"search","command":"ls","name":"a"}),
        json!({"type":"unknown","command":"data:;base64,QUJD"}),
        json!({"type":"listFiles","command":"ls","output":"extra"}),
        json!({"type":"search","command":"ls","query":["unexpected"]}),
    ] {
        assert_refused(sample(&[
            json!({"id":"x","type":"commandExecution","command":"ls","aggregatedOutput":"ok","commandActions":[action]}),
        ]));
    }
}
