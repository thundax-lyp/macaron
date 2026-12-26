//! Portable conversational context. No host paths, tools or executable items.
use crate::objects::ObjectRef;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    version: u8,
    pub thread: String,
    turns: Vec<[String; 2]>,
}
impl Context {
    pub fn capture(thread: &Value) -> Option<Self> {
        let mut turns = Vec::new();
        for turn in thread["turns"].as_array()? {
            if turn["status"] != "completed" {
                return None;
            }
            let [user, assistant] = turn["items"].as_array()?.as_slice() else {
                return None;
            };
            let [text] = user["content"].as_array()?.as_slice() else {
                return None;
            };
            if user["type"] != "userMessage"
                || text["type"] != "text"
                || assistant["type"] != "agentMessage"
            {
                return None;
            }
            turns.push([
                text["text"].as_str()?.to_owned(),
                assistant["text"].as_str()?.to_owned(),
            ]);
        }
        let ctx = Self {
            version: 1,
            thread: thread["id"].as_str()?.into(),
            turns,
        };
        ctx.valid().then_some(ctx)
    }
    fn valid(&self) -> bool {
        self.version == 1
            && !self.thread.is_empty()
            && !self.turns.is_empty()
            && self.turns.iter().flatten().all(|s| !s.trim().is_empty())
    }
    pub fn encode(&self) -> Vec<u8> {
        let payload = serde_json::to_vec(self).unwrap();
        serde_json::to_vec(&(ObjectRef::seal(&payload), self)).unwrap()
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let (_, ctx): (ObjectRef, Self) = serde_json::from_slice(bytes).ok()?;
        (ctx.valid() && ctx.encode() == bytes).then_some(ctx)
    }
    pub fn messages(&self) -> Value {
        Value::Array(self.turns.iter().flat_map(|[q,a]|[
 json!({"type":"message","role":"user","content":[{"type":"input_text","text":q}]}),
 json!({"type":"message","role":"assistant","content":[{"type":"output_text","text":a}]})
 ]).collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_preserves_order_and_rejects_damage() {
        let ctx = Context {
            version: 1,
            thread: "source".into(),
            turns: vec![["甲".into(), "乙".into()], ["丙".into(), "丁".into()]],
        };
        let mut bytes = ctx.encode();
        let messages = Context::decode(&bytes).unwrap().messages();
        assert_eq!(messages[2]["content"][0]["text"], "丙");
        assert_eq!(messages[3]["role"], "assistant");
        let i = bytes.iter().position(|b| *b == b's').unwrap();
        bytes[i] = b'x';
        assert!(Context::decode(&bytes).is_none());
    }
    #[test]
    fn rejects_partial_or_tool_history() {
        let mut t = json!({"id":"s","turns":[{"status":"completed","items":[{"type":"userMessage","content":[{"type":"text","text":"hello"}]},{"type":"agentMessage","text":"world"}]}]});
        assert!(Context::capture(&t).is_some());
        t["turns"][0]["status"] = json!("failed");
        assert!(Context::capture(&t).is_none());
        t["turns"][0]["status"] = json!("completed");
        t["turns"][0]["items"][1]["type"] = json!("commandExecution");
        assert!(Context::capture(&t).is_none());
    }
}
