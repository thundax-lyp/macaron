use super::*;
use macaron_core::storage::local::Platform;
pub(super) fn resources(
    platform: Platform,
    v: &Verified,
    store: &dyn ObjectStore,
) -> Option<(Value, bool)> {
    use crate::assets::Kind;
    use base64::{engine::general_purpose::STANDARD, Engine};
    let original = v.member.original.as_ref()?;
    let records = v.data.native_candidate().ok()?;
    let super::MediaIndex::V1(index) = original.verified_media(records)? else {
        return Some((json!([]), records.iter().any(|r| !r.assets.is_empty())));
    };
    let mut grants = index.iter();
    let mut out = vec![];
    for (ordinal, r) in records.iter().enumerate() {
        for slot in 0..r.assets.len() {
            let g = &grants.next()?.0;
            let e = g.expected();
            if e.position.thread != v.member.thread {
                return None;
            }
            let bytes = media::read(platform, store, r, slot, g).ok()?;
            let url = if e.position.kind == Kind::ToolBlob {
                format!(
                    "data:application/octet-stream;base64,{}",
                    STANDARD.encode(bytes)
                )
            } else {
                crate::media_restore::convert(platform, &bytes, e.missing).ok()?
            };
            out.push(json!({"record":ordinal,"slot":slot,"kind":e.position.kind,"missing":e.missing,"blob":e.blob,"url":url}));
        }
    }
    grants
        .next()
        .is_none()
        .then_some((Value::Array(out), false))
}

pub(super) fn messages(v: &Verified, media: &Value, allow_commands: bool) -> Option<Value> {
    let records = v.data.native_candidate().ok()?;
    let turns = v.member.info.turns.as_ref()?;
    if !v.data.degraded().is_empty() || turns.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    let mut ids = HashSet::new();
    let mut resources = media.as_array()?.iter();
    let mut offset = 0;
    let mut calls = HashSet::new();
    for turn in turns {
        let n = offset;
        while offset < records.len() && records[offset].event["turnId"] == turn.id {
            offset += 1;
        }
        let pair = &records[n..offset];
        if pair.len() < 2 || (!allow_commands && pair.len() != 2) {
            return None;
        }
        if turn.status != "completed"
            || !ids.insert(&turn.id)
            || pair.iter().any(|r| r.event["turnId"] != turn.id)
        {
            return None;
        }
        let user = &pair[0].event["item"];
        let assistant = &pair.last()?.event["item"];
        if user["type"] != "userMessage"
            || assistant["type"] != "agentMessage"
            || pair[1..].iter().any(|r| !r.assets.is_empty())
        {
            return None;
        }
        let mut content = vec![];
        for part in user["content"].as_array()? {
            match part["type"].as_str()? {
                "text" => content.push(json!({"type":"input_text","text":part["text"].as_str()?})),
                "image" | "localImage" => {
                    let resource = resources.next()?;
                    if resource["record"] != n {
                        return None;
                    }
                    content.push(json!({"type":"input_image","image_url":resource["url"]}))
                }
                _ => return None,
            }
        }
        let text = assistant["text"].as_str()?;
        if text.trim().is_empty()
            || content
                .iter()
                .all(|p| p["text"].as_str().is_some_and(|t| t.trim().is_empty()))
        {
            return None;
        }
        items.push(json!({"type":"message","role":"user","content":content}));
        for r in &pair[1..pair.len() - 1] {
            let tool = &r.event["item"];
            let id = tool["id"].as_str()?;
            let command = tool["command"].as_str()?;
            let output = tool["aggregatedOutput"].as_str()?;
            let exit = tool["exitCode"].as_i64()?;
            if tool["type"] != "commandExecution"
                || tool["status"] != "completed"
                || id.trim().is_empty()
                || command.trim().is_empty()
                || !calls.insert(id)
            {
                return None;
            }
            items.push(json!({"type":"function_call","call_id":id,"name":"exec_command","arguments":json!({"cmd":command}).to_string()}));
            items.push(json!({"type":"function_call_output","call_id":id,"output":json!({"exitCode":exit,"output":output}).to_string()}));
        }
        items.push(json!({"type":"message","role":"assistant","content":[{"type":"output_text","text":text}]}));
    }
    (offset == records.len() && resources.next().is_none()).then_some(())?;
    Some(Value::Array(items))
}
