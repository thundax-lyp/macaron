use crate::entries::ENTRIES;
use serde_json::{json, Value};
#[test]
fn display_only_verified_items() {
    use macaron_runtime::query::{fragment, project_record};
    for (i, entry) in ENTRIES.iter().enumerate() {
        let mut record = macaron_runtime::objects::Record {
            event: serde_json::from_str(entry).unwrap(),
            assets: vec![],
        };
        let projection = project_record("a", &mut record);
        if i < 2 {
            // Unknown fields survive storage but cannot silently enter display.
            assert!(projection.is_none());
        } else {
            projection.unwrap();
            let (row, next) = fragment((i, &record), 0).unwrap();
            assert_eq!(next, 0);
            assert_eq!(
                serde_json::from_str::<Value>(row["content"].as_str().unwrap()).unwrap(),
                record.event["item"]
            );
        }
    }
}

fn readable(item: Value) -> bool {
    let mut record = macaron_runtime::objects::Record {
        assets: vec![],
        event: json!({"turnId":"t","item":item}),
    };
    macaron_runtime::query::project_record("a", &mut record).is_some()
}
fn readable_output(output: Value) -> bool {
    readable(json!({"type":"commandExecution","id":"x","command":"ls","aggregatedOutput":output}))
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
fn residual_urls() {
    for url in [
        r#"未闭合 "说明 {"output":"d\u0061ta:image/png;base64,QUJD"}"#,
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
        assert!(!readable_output(json!(url)), "{:?}", url);
    }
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
        assert!(!readable_output(json!(output)), "{:?}", output);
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
                        assert_eq!(readable_output(json!(value)), readable, "{value:?}");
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
            assert!(readable_output(json!(empty)), "{empty:?}");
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
        assert!(
            !readable(
                json!({"id":"x","type":"commandExecution","command":"ls","aggregatedOutput":"ok","commandActions":[action]})
            ),
            "{action:?}"
        );
    }
}
