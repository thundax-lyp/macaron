use super::*;
// Leave room for the JSON-RPC envelope, the longest u64 id and LF.
pub(super) fn preview_page(
    mut report: Value,
    query: Value,
    limit: u8,
    cursor: Option<&str>,
) -> Option<Value> {
    const MAX_RESULT: usize = 65536 - 80;
    if !(1..=100).contains(&limit) {
        return None;
    }
    let pin = digest(json!([query, limit, report]));
    let encode = |offset: usize| format!("{offset}.{}", digest(json!([pin, offset])));
    let start = match cursor {
        None => 0,
        Some(token) => {
            let offset: usize = token.split_once('.')?.0.parse().ok()?;
            if offset == 0 || token != encode(offset) {
                return None;
            }
            offset
        }
    };
    let rows = report.as_object_mut()?.remove("results");
    let items = match &rows {
        Some(v) => v.as_array()?.as_slice(),
        None => &[],
    };
    if start != 0 && start >= items.len() {
        return None;
    }
    let mut end = items.len().min(start.checked_add(limit.into())?);
    loop {
        if rows.is_some() {
            report["results"] = json!(&items[start..end]);
        }
        report["data"]["nextCursor"] = json!((end < items.len()).then(|| encode(end)));
        if serde_json::to_vec(&report).ok()?.len() <= MAX_RESULT {
            return Some(report);
        }
        if end <= start + 1 {
            return None;
        }
        end = start + (end - start) / 2;
    }
}
