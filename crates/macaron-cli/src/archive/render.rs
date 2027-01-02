use super::*;
pub(super) fn print_matches(req: &Request, data: &Value) {
    use history::argument as quote;
    let mut range = String::new();
    for key in ["since", "until"] {
        if let Some(values) = req.options.get(key) {
            range.push_str(&format!(" --{key} {}", values[0]));
        }
    }
    let coverage = &data["coverage"];
    let snapshot = quote(&coverage["snapshotId"]);
    let emit = |line: String| println!("{}", history::safe(&line));
    if coverage.is_array() {
        emit(format!("已授权范围 {coverage}"))
    } else {
        emit(format!(
            "项目 {}  快照 {}  保存设备 {} {}（仅已授权的归档）",
            coverage["projectId"],
            snapshot,
            coverage["sources"],
            if coverage.get("originalSource").is_some() {
                history::origin(coverage)
            } else {
                String::new()
            }
        ));
    }
    if data["messageIndexDegraded"] == true {
        println!("消息索引降级，已回查归档正文。");
    }
    if data["gaps"]
        .as_array()
        .is_some_and(|gaps| gaps.iter().any(|gap| gap["reason"] == "incompleteCapture"))
    {
        println!("部分对象尚未采集。请补采后查询新快照。");
        if data["items"] == json!([]) && data["gaps"].as_array().is_some_and(|g| g.len() == 1) {
            println!("本次可查范围内无匹配。");
        }
    } else if data["items"] == json!([]) && data["gaps"] == json!([]) {
        println!("本次查询范围内无匹配。");
    }
    for hit in data["items"].as_array().into_iter().flatten() {
        if let Some(cursor) = hit["turnCursor"].as_str() {
            emit(format!(
                "轮次 {} 条目 {} 时间 {} 字节位置 {}  {}",
                hit["turnId"], hit["itemId"], hit["timestamp"], hit["byteStart"], hit["snippet"]
            ));
            emit(format!(
                "展开轮次 macaron thread turns --snapshot {snapshot} --cursor {cursor} -- {}",
                quote(&coverage["threadId"])
            ));
        } else {
            emit(format!(
                "会话 {} {}  {}",
                hit["threadId"], hit["title"], hit["snippet"]
            ));
            if hit["titleTruncated"] == true {
                println!("标题已截断，完整标题请用 thread read 查阅。");
            }
            for version in hit["versions"].as_array().into_iter().flatten() {
                let snapshot = quote(&version["snapshotId"]);
                if coverage.is_array() {
                    emit(format!(
                        "版本 {} 保存设备 {} {}  {} {}",
                        version["snapshotId"],
                        version["locations"],
                        history::origin(version),
                        version["snippet"],
                        if version["equivalence"] == "unknown" {
                            "同版关系未知"
                        } else {
                            ""
                        }
                    ));
                }
                if !coverage.is_array() {
                    emit(history::origin(version));
                }
                let command = format!(
                    "macaron thread occurrences --snapshot {snapshot}{range} -- {}",
                    quote(&hit["threadId"])
                );
                emit(format!(
                    "逐次定位 {}",
                    with_term(&command, req.positional[0])
                ));
            }
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        emit(format!("保留原查询条件，续页使用 --cursor {next}"));
    }
}

// Command substitution strips final LFs. Protect them with a sentinel
// removed inside a subshell, without mutating the caller's parameters.
pub(super) fn with_term(command: &str, term: &str) -> String {
    if term.ends_with('\n') {
        let protected = history::argument(&json!(format!("{term}x")));
        format!(r#"( set -- {protected} && {command} "${{1%x}}" )"#)
    } else {
        format!("{command} {}", history::argument(&json!(term)))
    }
}
