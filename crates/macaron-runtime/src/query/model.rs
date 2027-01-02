//! Text-only projection. No raw record, identifier, argument or asset travels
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

fn project(title: &str, records: &[Record], page: usize) -> Option<Value> {
    let title = model_text(title)?;
    let mut rows = Vec::new();
    for record in records {
        let item = &record.event["item"];
        let (kind, raw) = match item["type"].as_str()? {
            "userMessage" => ("user", parts(&item["content"])?),
            "agentMessage" => ("assistant", item["text"].as_str()?.to_owned()),
            "commandExecution" => ("tool", item["aggregatedOutput"].as_str()?.to_owned()),
            "dynamicToolCall" => ("tool", parts(&item["contentItems"])?),
            "mcpToolCall" => ("tool", parts(&item["result"]["content"])?),
            "imageGeneration" | "plan" | "reasoning" => continue,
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

pub fn page(view: &Published, thread: &str, snapshot: &str, page: usize) -> Option<Value> {
    let history = open(view, thread, snapshot)?;
    let title = history
        .info
        .title
        .as_deref()
        .or(history.info.name.as_deref())
        .unwrap_or_default();
    project(title, &history.reading.records, page)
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
