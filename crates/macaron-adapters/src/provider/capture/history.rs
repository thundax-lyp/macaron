use super::*;

#[derive(serde::Deserialize)]
struct Frame {
    result: Page,
}
#[derive(serde::Deserialize)]
struct Page {
    data: Vec<Box<serde_json::value::RawValue>>,
}

fn verify_wire_page(
    frame: Option<&str>,
    data: &[Value],
    wire: &mut Option<bool>,
    raw: &mut Vec<String>,
) -> Checked<()> {
    if wire
        .replace(frame.is_some())
        .is_some_and(|prev| prev != frame.is_some())
    {
        return Err(Gap::PartialView);
    }
    if let Some(frame) = frame {
        let page: Frame = serde_json::from_str(frame).map_err(|_| Gap::PartialView)?;
        if page.result.data.len() != data.len() {
            return Err(Gap::PartialView);
        }
        for (fragment, entry) in page.result.data.into_iter().zip(data) {
            if !crate::segments::matches_entry(fragment.get(), entry) {
                return Err(Gap::PartialView);
            }
            raw.push(fragment.get().to_owned());
        }
    }
    Ok(())
}

fn verify_turn_slice(
    tid: &str,
    expected: &[Value],
    offset: usize,
    data: &[Value],
    more: bool,
) -> Checked<()> {
    let end = offset + data.len();
    if end > expected.len() || more != (end < expected.len()) {
        return Err(Gap::MissingHistory);
    }
    for (entry, item) in data.iter().zip(&expected[offset..end]) {
        if entry["turnId"] != tid || &entry["item"] != item || !item["type"].is_string() {
            return Err(Gap::MissingHistory);
        }
        if entry.get("outputDeferred").is_some_and(|v| v != false) {
            return Err(Gap::PartialView);
        }
    }
    Ok(())
}

fn items(row: &Value) -> Checked<&Vec<Value>> {
    row["items"].as_array().ok_or(Gap::MissingHistory)
}

impl<T: Transport> Client<T> {
    pub(super) fn read_history(
        &self,
        project: &str,
        key: &str,
        reverse: bool,
        listed: Option<(bool, &Value)>,
        authorize: Option<&dyn Fn() -> Checked<()>>,
        saving: bool,
    ) -> Checked<(History, Option<(String, String)>)> {
        let read = |full| self.read_member(project, key, full);
        let metadata = read(false)?;
        let active = metadata["status"]["type"] == "active";
        if !(saving && active)
            && !matches!(
                metadata["status"]["type"].as_str(),
                Some("idle" | "notLoaded")
            )
        {
            return Err(Gap::PartialView);
        }
        let source = &metadata["source"];
        if !source.as_str().is_some_and(|s| SOURCES.contains(&s))
            && !matches!(&source["subAgent"], Value::String(_) | Value::Object(_))
        {
            return Err(Gap::UnsupportedSource);
        }
        let stable = |other: &Value| {
            [
                "updatedAt",
                "source",
                "historyMode",
                "forkedFromId",
                "sessionId",
            ]
            .iter()
            .all(|field| {
                other[*field] == metadata[*field] ||
                // 0.180.0 lists a paginated fork with null lineage. Its read
                // must still agree across both scans. Never fetch a parent.
                (*field=="forkedFromId" && metadata["historyMode"]=="paginated"
                 && other.get(*field)==Some(&Value::Null)
                 && metadata[*field].as_str().is_some_and(|v|!v.trim().is_empty() && v!=key))
            })
        };
        if listed.is_some_and(|(_, row)| !stable(row)) {
            return Err(Gap::Changed);
        }
        // Cross-check the opposite pagination boundary on the second scan.
        let reverse = reverse && metadata["historyMode"] == "paginated";
        let check = || {
            if let Some(authorize) = authorize {
                authorize()?;
                if read(false)? != metadata {
                    return Err(Gap::Changed);
                }
            }
            Ok(())
        };
        let mut turns = self.guarded_pages(
            "thread/turns/list",
            json!({
                "threadId":key,"sortDirection":if reverse {"desc"}else{"asc"},"itemsView":"full","deferImages":false
            }),
            &check,
            |_, data, _, _| {
                for turn in data {
                    if turn.get("itemsView").is_some_and(|v| v != "full")
                        || !turn["metadata"]["nextCursor"].is_null()
                        || (terminal_status(turn).is_none() && !(saving && turn["status"]=="inProgress"))
                    {
                        return Err(Gap::PartialView);
                    }
                    items(turn)?;
                }
                Ok(())
            },
        )?;
        if reverse {
            turns.reverse()
        }
        // Another App Server can expose a live writer as notLoaded with
        // an interrupted tail without a completion time. Only a closed
        // interval from a non-active thread may enter full verification.
        // The opposite scan must agree on the timestamps and every item.
        let mut tail = None;
        if saving {
            if let Some(t) = turns.last().filter(|t| match t["status"].as_str() {
                Some("inProgress") => true,
                Some("interrupted") => {
                    active
                        || !matches!(
                            (t["startedAt"].as_i64(),t["completedAt"].as_i64()),
                            (Some(start),Some(end)) if start>0 && end>=start
                        )
                }
                _ => false,
            }) {
                tail = Some((id(t)?.to_owned(), t["status"].as_str().unwrap().to_owned()));
                turns.pop();
            } else if active {
                return Err(Gap::PartialView);
            }
            if turns.iter().any(|t| terminal_status(t).is_none()) {
                return Err(Gap::PartialView);
            }
        }
        if listed.is_none() && !turns.is_empty() {
            return Err(Gap::MissingHistory);
        }
        let mut entries = Vec::new();
        let mut raw = Vec::new();
        let mut wire = None;
        for turn in &turns {
            let tid = id(turn)?;
            let expected = items(turn)?;
            let page = self.guarded_pages(
                "thread/items/list",
                json!({
                    "threadId":key,"turnId":tid,"sortDirection":"asc","deferImages":false
                }),
                &check,
                |offset, data, more, frame| {
                    verify_wire_page(frame.as_deref(), data, &mut wire, &mut raw)?;
                    verify_turn_slice(tid, expected, offset, data, more)
                },
            )?;
            entries.push(page);
        }
        let legacy = match metadata.get("historyMode").map(Value::as_str) {
            None | Some(Some("legacy")) => true,
            Some(Some("paginated")) => false,
            _ => return Err(Gap::PartialView),
        };
        check()?;
        let mut end = read(legacy)?;
        let hydrated = std::mem::replace(&mut end["turns"], json!([]));
        if end != metadata {
            return Err(Gap::Changed);
        }
        if legacy {
            let reference = hydrated.as_array().ok_or(Gap::MissingHistory)?;
            if let Some((key, status)) = &tail {
                let last = reference.last().ok_or(Gap::MissingHistory)?;
                if id(last)? != key || last["status"] != *status {
                    return Err(Gap::Changed);
                }
            }
            if turns.len() + usize::from(tail.is_some()) != reference.len() {
                return Err(Gap::MissingHistory);
            }
            for (a, b) in turns.iter().zip(reference) {
                if id(a)? != id(b)?
                    || a["status"] != b["status"]
                    || b.get("itemsView").is_some_and(|v| v != "full")
                    || items(a)?.len() != items(b)?.len()
                    || items(a)?.iter().zip(items(b)?).any(|(x, y)| {
                        !y.as_object().is_some_and(|fields| {
                            fields.contains_key("id")
                                && fields.contains_key("type")
                                && fields.iter().all(|(k, v)| x.get(k) == Some(v))
                        })
                    })
                {
                    return Err(Gap::MissingHistory);
                }
            }
        }
        Ok((
            History {
                verification: if legacy {
                    Verification::LegacyFullRead
                } else {
                    Verification::BidirectionalPages
                },
                archived: listed.map(|p| p.0),
                metadata,
                turns,
                entries,
                raw_entries: wire.unwrap_or(false).then_some(Fragments::from_wire(raw)),
            },
            tail,
        ))
    }
}
