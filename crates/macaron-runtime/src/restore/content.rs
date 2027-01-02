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
        return Some((json!([]), crate::objects::Record::has_assets(records)));
    };
    let mut out = vec![];
    for (ordinal, (r, group)) in crate::objects::Record::with_grants(records, index)?.enumerate() {
        for (slot, media::ArchivedGrant(g)) in group.iter().enumerate() {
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
    Some((Value::Array(out), false))
}

pub(super) fn messages(v: &Verified, media: &Value, allow_commands: bool) -> Option<Value> {
    let records = v.data.native_candidate().ok()?;
    if !v.data.degraded().is_empty() || records.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    let mut resources = media.as_array()?.iter();
    let mut calls = HashSet::new();
    v.member.info.groups(records, |turn, offset, pair| {
        let [first, tools @ .., last] = pair else {
            return None;
        };
        if (!allow_commands && !tools.is_empty())
            || !turn.complete(&first.event, &last.event)
            || crate::objects::Record::has_assets(&pair[1..])
        {
            return None;
        }
        let user = &first.event["item"];
        let assistant = &last.event["item"];
        let mut content = vec![];
        for part in user["content"].as_array()? {
            match part["type"].as_str()? {
                "text" => content.push(json!({"type":"input_text","text":part["text"].as_str()?})),
                "image" | "localImage" => {
                    let resource = resources.next()?;
                    if resource["record"] != offset {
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
        for r in tools {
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
        Some(())
    })?;
    resources.next().is_none().then_some(Value::Array(items))
}
