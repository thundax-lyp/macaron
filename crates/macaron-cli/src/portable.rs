use crate::Request;
use macaron_app_server::in_process::portable::execute;
use serde_json::json;
pub fn run(req: Request) -> Result<u8, &'static str> {
    let machine = req.options.contains_key("json");
    let preview = req.options.contains_key("dry-run");
    let (mut result, status) = execute(req).ok_or(
        "独立包不可用，请检查范围、权限、完整性、目标绑定和未决写入。Portable context unavailable. Check private paths, completed text turns and prior import reservations.",
    )?;
    if machine {
        result["schemaVersion"] = json!(1);
        result["success"] = json!(status == 0);
        println!("{result}");
    } else if result.get("success").is_some() {
        println!("{}", crate::history::safe(&result.to_string()));
        if let Some(item) = result["confirmations"].get(0) {
            println!(
                "核对可信来源、摘要和路径后追加 --confirm {}={}",
                item["id"].as_str().unwrap(),
                item["choice"].as_str().unwrap()
            );
        }
    } else {
        let data = &result["data"];
        println!(
            "明文上下文包 · {} 条消息 · 风险命中 {} · 未检查 {}",
            data["messages"], data["riskCount"], data["unchecked"]
        );
        println!("SHA-256 {}", data["sha256"].as_str().unwrap());
        if let Some(item) = result["confirmations"].get(0) {
            println!(
                "核对来源和摘要后追加 --confirm {}={}",
                item["id"].as_str().unwrap(),
                item["choice"].as_str().unwrap()
            );
        } else if preview {
            println!("仅预览，未写入。");
        } else if let Some(id) = data["threadId"].as_str() {
            println!("续聊线程 {id} 已准备，未重建原生历史。");
        } else {
            println!("明文包已导出，请仅传输至可信目标。");
        }
    }
    Ok(status)
}
