use super::*;

pub(crate) const KIND: &str = "macaron.restore.v2";

pub(super) struct Link<'a> {
    pub id: &'a NativeThreadId,
    pub key: &'a str,
    pub payload: String,
}

pub(super) fn pages(mut fetch: impl FnMut(Option<&str>) -> Option<Value>) -> Option<Vec<Value>> {
    let mut all = Vec::new();
    let mut cursor = None::<String>;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..256 {
        let page = fetch(cursor.as_deref())?;
        all.extend_from_slice(page["data"].as_array()?);
        match page.get("nextCursor")? {
            Value::Null => return Some(all),
            Value::String(next) if !next.is_empty() && seen.insert(next.clone()) => {
                cursor = Some(next.clone())
            }
            _ => return None,
        }
    }
    None
}

#[derive(Debug, PartialEq)]
pub(super) enum LinkError {
    MultipleTargets,
    Unknown,
}

impl Link<'_> {
    fn multiple_targets(owners: &[Value]) -> bool {
        let mut first = None;
        let mut distinct = false;
        for owner in owners {
            let Some(id) = owner["threadId"].as_str() else {
                return false;
            };
            if id.is_empty() || id.trim() != id || !owner["archived"].is_boolean() {
                return false;
            }
            distinct |= *first.get_or_insert(id) != id;
        }
        distinct
    }

    fn matches(&self, a: &Value) -> bool {
        a["attachmentType"] == KIND && a["identityKey"] == self.key && a["payload"] == self.payload
    }
    fn evidence(&self, owners: &[Value], attachments: &[Value]) -> Option<bool> {
        let mut found = false;
        for a in attachments {
            if a["attachmentType"].as_str()? == KIND {
                if found || !self.matches(a) {
                    return None;
                }
                found = true;
            }
        }
        match owners {
            [] if !found => Some(false),
            [one] if found && one["threadId"] == self.id.0 && one["archived"] == false => {
                Some(true)
            }
            _ => None,
        }
    }
    pub(super) fn sync_archive<T: Transport>(&self, c: &Client<T>) -> Option<bool> {
        let owners = self.owners(c)?;
        let [one] = owners.as_slice() else {
            return None;
        };
        let local = attachments(c, &self.id.0)?;
        let mut links = local.iter().filter(|a| a["attachmentType"] == KIND);
        if one["threadId"] != self.id.0
            || local.iter().any(|a| !a["attachmentType"].is_string())
            || !self.matches(links.next()?)
            || links.next().is_some()
        {
            return None;
        }
        one["archived"].as_bool()
    }
    pub fn inspect<T: Transport>(&self, c: &Client<T>) -> std::result::Result<bool, LinkError> {
        let owners = self.owners(c).ok_or(LinkError::Unknown)?;

        let local = attachments(c, &self.id.0).ok_or(LinkError::Unknown)?;
        if Self::multiple_targets(&owners) {
            return Err(LinkError::MultipleTargets);
        }
        self.evidence(&owners, &local).ok_or(LinkError::Unknown)
    }
    fn owners<T: Transport>(&self, c: &Client<T>) -> Option<Vec<Value>> {
        pages(|cursor| {
            c.inspect(
                "thread/attachmentOwner/list",
                json!({"attachmentType":KIND,"identityKey":self.key,"cursor":cursor,"limit":100}),
            )
            .ok()
        })
    }
    pub fn add<T: Transport>(&self, c: &Client<T>) -> Option<()> {
        let r=c.restore_rpc("thread/attachment/add",json!({"threadId":self.id.0,"attachmentType":KIND,"identityKey":self.key,"payload":self.payload})).ok()?;
        (matches!(r["outcome"].as_str(), Some("created" | "existing"))
            && self.matches(&r["attachment"]))
        .then_some(())
    }
}

pub(super) fn unchanged(
    t: &Value,
    id: &NativeThreadId,
    project: &str,
    cwd: &Path,
    owned: bool,
) -> bool {
    t["turns"] == json!([]) && same_target(t, id, project, cwd, owned)
}
pub(super) fn same_target(
    t: &Value,
    id: &NativeThreadId,
    project: &str,
    cwd: &Path,
    owned: bool,
) -> bool {
    t["id"] == id.0
        && t["projectId"] == project
        && t["cwd"] == json!(cwd)
        && t.get("attachedToThreadId") == Some(&Value::Null)
        && t.get("forkedFromId") == Some(&Value::Null)
        && t["ephemeral"] == false
        && (t["status"]["type"] == "idle" || (!owned && t["status"]["type"] == "notLoaded"))
}

pub(super) fn listed<T: Transport>(client: &Client<T>, id: &NativeThreadId) -> Option<bool> {
    listed_if(client, id, |_| true)
}

pub(super) fn listed_if<T: Transport>(
    client: &Client<T>,
    id: &NativeThreadId,
    accept: impl Fn(&Value) -> bool,
) -> Option<bool> {
    let rows = |archived: bool| {
        pages(|cursor| {
            client.inspect("thread/list",json!({"includedThreadIds":[id.0],"archived":archived,"cursor":cursor,"limit":100})).ok()
        })
    };
    if !rows(true)?.is_empty() {
        return None;
    }
    match rows(false)?.as_slice() {
        [] => Some(false),
        [one] if one["id"] == id.0 && accept(one) => Some(true),
        _ => None,
    }
}

pub(super) fn check_new_target(
    id: &NativeThreadId,
    source: &str,
    route: &succession::Route,
) -> Option<()> {
    Uuid::parse_str(&id.0).ok()?;
    (id.0 != source && !route.prior.iter().any(|l| l[0] == id.0)).then_some(())
}
pub(super) fn inject<T: Transport>(
    client: &Client<T>,
    id: &NativeThreadId,
    items: &Value,
) -> Option<()> {
    let response = client
        .restore_rpc(
            "thread/inject_items",
            json!({"threadId":id.0,"items":items}),
        )
        .ok()?;
    (response == json!({})).then_some(())
}
impl<'a> Link<'a> {
    pub(super) fn for_intent(id: &'a NativeThreadId, key: &'a str, intent: &Value) -> Self {
        Self {
            id,
            key,
            payload: digest(json!([intent, id.0])),
        }
    }
}

pub(super) fn attachments<T: Transport>(client: &Client<T>, id: &str) -> Option<Vec<Value>> {
    pages(|cursor| {
        client
            .inspect(
                "thread/attachment/list",
                json!({"threadId":id,"cursor":cursor,"limit":100}),
            )
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn owner_and_payload_must_be_unique_across_pages() {
        let id = NativeThreadId("target".into());
        let link = Link {
            id: &id,
            key: "key",
            payload: "pin".into(),
        };
        let a = json!({"attachmentType":KIND,"identityKey":"key","payload":"pin"});
        let owner = json!({"threadId":"target","archived":false});
        let extra = pages(|cursor| {
            Some(if cursor.is_none() {
                json!({"data":[owner],"nextCursor":"more"})
            } else {
                json!({"data":[{"threadId":"other","archived":true}],"nextCursor":null})
            })
        })
        .unwrap();
        let single = std::slice::from_ref(&a);
        assert!(Link::multiple_targets(&extra));
        assert!(!Link::multiple_targets(&[owner.clone(), owner.clone()]));
        assert!(!Link::multiple_targets(&[
            owner.clone(),
            json!({"threadId":"other"})
        ]));
        assert_eq!(link.evidence(&extra, single), None);
        assert_eq!(link.evidence(&extra[..1], single), Some(true));
        assert_eq!(link.evidence(&[], single), None);
        assert_eq!(link.evidence(&extra[..1], &[]), None);
        assert_eq!(link.evidence(&extra[..1], &[a.clone(), a.clone()]), None);
        let mut changed = a;
        changed["payload"] = json!("different");
        assert_eq!(link.evidence(&[owner], &[changed]), None);
        assert!(pages(|_| Some(json!({"data":[],"nextCursor":"loop"}))).is_none());
    }
    #[test]
    fn not_loaded_is_never_a_writer_lease() {
        let id = NativeThreadId("target".into());
        let mut t = json!({"id":"target","projectId":"p","cwd":"dir","ephemeral":false,"attachedToThreadId":null,"forkedFromId":null,"turns":[],"status":{"type":"notLoaded"}});
        let check = |t: &Value, owned| unchanged(t, &id, "p", Path::new("dir"), owned);
        assert!(check(&t, false));
        assert!(!check(&t, true));
        for state in ["active", "systemError", "interrupted"] {
            t["status"]["type"] = json!(state);
            assert!(!check(&t, false));
        }
        t["status"]["type"] = json!("idle");
        assert!(check(&t, true));
        t["turns"] = json!([{"status":"interrupted"}]);
        assert!(!check(&t, true));
    }
}
