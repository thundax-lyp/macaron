//! Text projection and separately authorized images. No raw record or argument travels
//! to the consumer. Validate all fields before deriving excerpts or paging.
use super::*;
use crate::redaction::model_text;

fn parts(values: &Value) -> Option<String> {
    let mut text = String::new();
    for part in values.as_array()? {
        if part["type"] != "assetRef" {
            text.push_str(part["text"].as_str()?);
        }
    }
    Some(text)
}

#[cfg(test)]
fn project(title: &str, records: &[Record], page: usize) -> Option<Value> {
    projection(title, records, Some(page))
}

fn projection(title: &str, records: &[Record], page: Option<usize>) -> Option<Value> {
    let title = model_text(title)?;
    let mut rows = Vec::new();
    for record in records {
        let item = &record.event["item"];
        let (kind, raw) = match item["type"].as_str()? {
            "userMessage" => ("user", parts(&item["content"])?),
            "agentMessage" => ("assistant", item["text"].as_str()?.to_owned()),
            "commandExecution" if item["aggregatedOutput"].is_null() => continue,
            "commandExecution" => ("tool", item["aggregatedOutput"].as_str()?.to_owned()),
            "dynamicToolCall" => ("tool", parts(&item["contentItems"])?),
            "mcpToolCall" => ("tool", parts(&item["result"]["content"])?),
            "imageGeneration" | "plan" | "reasoning" => continue,
            "contextCompaction" if crate::capture::plain_history(item) => continue,
            "functionCallOutput" if crate::capture::plain_history(item) => {
                let output = &item["output"];
                (
                    "tool",
                    match output.as_str() {
                        Some(text) => text.to_owned(),
                        None => parts(output)?,
                    },
                )
            }
            _ => return None,
        };
        if !raw.is_empty() {
            rows.push((kind, model_text(&raw)?));
        }
    }
    // Reject detectable secrets split across message boundaries.
    let joined = rows.iter().map(|(_, v)| v.as_str()).collect::<String>();
    if model_text(&joined)? != joined {
        return None;
    }
    let Some(page) = page else {
        return Some(json!(rows.len()));
    };
    let excerpt = |text: &str| text[..text.floor_char_boundary(256)].to_owned();
    let summary = rows
        .iter()
        .find(|(k, _)| *k == "user")
        .map(|(_, v)| excerpt(v));
    let recent = rows
        .iter()
        .rev()
        .find(|(k, _)| *k == "assistant")
        .map(|(_, v)| excerpt(v));
    let (role, text) = rows.get(page)?;
    Some(
        json!({"title":title,"summary":summary,"recent":recent,"role":role,"text":text,
        "next":(page+1 < rows.len()).then_some(page+1)}),
    )
}

/// None requests only the validated extent for the trusted host.
pub fn page(view: &Published, thread: &str, snapshot: &str, page: Option<usize>) -> Option<Value> {
    let (info, mut records) = view.model_records(thread, snapshot)?;
    display_records(info, &mut records, thread)?;
    let title = info
        .title
        .as_deref()
        .or(info.name.as_deref())
        .unwrap_or_default();
    projection(title, &records, page)
}

/// Position within one immutable manifest. Never resolve a path or URL.
#[derive(PartialEq, Eq)]
pub struct Image {
    manifest: ObjectRef,
    pub record: usize,
    pub slot: usize,
    pub asset: crate::objects::AssetRef,
}

pub fn image(
    view: &Published,
    thread: &str,
    snapshot: &str,
    record: usize,
    slot: usize,
) -> Option<Image> {
    let (info, mut records) = view.model_records(thread, snapshot)?;
    display_records(info, &mut records, thread)?;
    let asset = records
        .into_iter()
        .nth(record)?
        .assets
        .into_iter()
        .nth(slot)?;
    // Leave space for the JSON envelope after base64 expansion.
    (1..=49000).contains(&asset.blob.length).then_some(())?;
    Some(Image {
        manifest: view.member_manifest(thread, snapshot)?,
        record,
        slot,
        asset,
    })
}

pub fn deliver_image(
    view: &Published,
    thread: &str,
    snapshot: &str,
    expected: &Image,
    decoder: crate::assets::Decoder,
    valid: impl FnOnce() -> bool,
) -> Option<Value> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let actual = image(view, thread, snapshot, expected.record, expected.slot)?;
    if &actual != expected || !valid() {
        return None;
    }
    let bytes = view.model_bytes(thread, &actual.asset)?;
    if bytes == decoder.marker().ok()? {
        return None;
    }
    let mime = decoder.check(&bytes, None).ok()?;
    Some(json!({"mediaType":mime,"size":bytes.len(),"base64":STANDARD.encode(bytes)}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record(item: Value) -> Record {
        Record {
            event: json!({"item":item}),
            assets: vec![],
        }
    }
    #[test]
    fn optional_command_output_does_not_shift_pages() {
        for output in [
            None,
            Some(Value::Null),
            Some(json!("")),
            Some(json!(42)),
            Some(json!([])),
        ] {
            let mut item = json!({"type":"commandExecution","id":"cmd","command":"never deliver"});
            if let Some(value) = output {
                item["aggregatedOutput"] = value;
            }
            let readable =
                item["aggregatedOutput"].is_null() || item["aggregatedOutput"].is_string();
            let mut cmd = record(item);
            cmd.event["turnId"] = json!("turn");
            assert_eq!(
                super::super::project_record("thread", &mut cmd).is_some(),
                readable
            );
            let rows = [
                record(json!({"type":"userMessage","content":[{"type":"text","text":"question"}]})),
                cmd,
                record(json!({"type":"agentMessage","text":"answer"})),
            ];
            if !readable {
                assert!(project("", &rows, 0).is_none());
                continue;
            }
            for (i, text) in ["question", "answer"].iter().enumerate() {
                let page = project("", &rows, i).unwrap();
                assert_eq!(page["text"], *text);
                assert!(!page.to_string().contains("never deliver"));
            }
            assert!(project("", &rows, 2).is_none());
        }
    }
    #[test]
    fn plain_tool_outputs_are_filtered_before_paging() {
        let mut rows = vec![
            record(json!({"type":"userMessage","content":[{"type":"text","text":"question"}]})),
            record(json!({"id":"m","type":"contextCompaction"})),
            record(
                json!({"id":"f","type":"functionCallOutput","name":"hidden","output":"password=FIRST"}),
            ),
            record(
                json!({"id":"g","type":"functionCallOutput","name":"hidden","output":[{"type":"input_text","text":"pass"},{"type":"input_text","text":"word=SECOND"}]}),
            ),
        ];
        assert_eq!(project("", &rows, 0).unwrap()["text"], "question");
        for page in [1, 2] {
            let value = project("", &rows, page).unwrap();
            assert_eq!(value["role"], "tool");
            assert_eq!(value["text"], "password=[masked]");
            assert!(!value.to_string().contains("hidden"));
        }
        assert!(project("", &rows, 3).is_none());
        for malformed in [
            json!({"type":"unknown"}),
            json!({"id":"m","type":"contextCompaction","text":"hidden"}),
            json!({"id":"f","type":"functionCallOutput","name":"hidden","output":[{"type":"image","text":"hidden"}]}),
            json!({"id":"g","type":"functionCallOutput","name":"hidden","output":"-----BEGIN PRIVATE KEY-----"}),
        ] {
            rows.push(record(malformed));
            assert!(project("", &rows, 0).is_none());
            rows.pop();
        }
    }
    #[test]
    fn filter_before_excerpt_and_page() {
        let secret = "password=SYNTHETIC_MARKER";
        let mut records = vec![
            record(
                json!({"type":"userMessage","content":[{"type":"text","text":"pass"},{"type":"text","text":"word=SYNTHETIC_MARKER"},{"type":"assetRef","slot":1}]}),
            ),
            record(
                json!({"type":"commandExecution","aggregatedOutput":secret,"command":"never deliver"}),
            ),
            record(json!({"type":"agentMessage","text":secret})),
        ];
        for n in 0..3 {
            let out = project(secret, &records, n).unwrap();
            for k in ["title", "summary", "recent", "text"] {
                assert_eq!(out[k], "password=[masked]");
            }
            assert!(!out.to_string().contains("assetRef"));
            assert!(!out.to_string().contains("never deliver"));
        }
        records.push(record(
            json!({"type":"agentMessage","text":"-----BEGIN PRIVATE KEY-----"}),
        ));
        assert!(project(secret, &records, 0).is_none());
    }
}
