use super::*;
pub(super) use macaron_core::backup::history::{updated, utc};
pub(super) fn page(req: &Request, view: &Published, config: &Value, device: Uuid) -> Option<Value> {
    backup::history::list(&history::query(req), view, config, device)
}
pub(super) fn print(report: &Value) {
    let data = &report["data"];
    let time = |v: &Value| v.as_str().unwrap_or("时间未知").to_owned();
    if data["items"] == json!([]) && report["success"] == true {
        println!("无命中");
    }
    for item in data["items"].as_array().unwrap() {
        if let Some(id) = item["id"].as_str() {
            println!(
                "{}  项目 {}  授权内会话 {}  设备 {}  {}  {}  thread list --snapshot {id}",
                time(&item["createdAt"]),
                item["coverage"]["projectId"],
                item["threadCount"],
                item["device"].as_str().unwrap(),
                if item["redacted"] == true {
                    "已遮盖"
                } else {
                    "未遮盖"
                },
                match item["complete"].as_bool() {
                    Some(true) => "完整",
                    Some(false) => "不完整",
                    None => "完整性未知",
                }
            );
        } else {
            let v = &item["versions"][0];
            let id = item["threadId"].as_str().unwrap();
            let snapshot = v["snapshotId"].as_str().unwrap();
            let revision = v["versionId"].as_str().unwrap();
            let options = format!("--snapshot {snapshot} --revision {revision}");
            let args = if id.starts_with('-') {
                format!("{options} -- {id}")
            } else {
                format!("{id} {options}")
            };
            println!(
                "{}  标题 {}  thread read {args}",
                time(&item["updatedAt"]),
                item["title"]
            );
        }
    }
    if let Some(error) = report["error"].as_str() {
        if data["gaps"] == json!([]) {
            eprintln!("{error} 时间缺口见后续页。");
        } else {
            eprintln!("{error} {}", data["gaps"]);
        }
    }
    if let Some(next) = data["nextCursor"].as_str() {
        println!("下一页保留原条件并加 --cursor {next}");
    }
}
