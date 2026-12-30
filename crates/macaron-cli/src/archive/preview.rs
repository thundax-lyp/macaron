use crate::Request;
use serde_json::json;
pub(super) fn run(req: Request) -> Result<u8, &'static str> {
    let (observed, gap) = super::service::preview(&req)?;
    let ok = !observed.is_null();
    if req.options.contains_key("json") {
        let mut report = json!({"schemaVersion":1,"success":ok,"data":{"dryRun":true,"published":false,"complete":false,"enumeration":"unknown","observed":observed,"gap":gap}});
        if !ok {
            report["error"] = json!(gap)
        }
        println!("{report}")
    } else {
        if ok {
            println!(
                "活动 {}，归档 {}，轮次 {}，用户消息 {}，回答 {}，工具 {}，其他条目 {}",
                observed["active"],
                observed["archived"],
                observed["turns"],
                observed["users"],
                observed["answers"],
                observed["tools"],
                observed["other"]
            );
        }
        println!("预览未发布。{gap}");
    }
    Ok(u8::from(!ok))
}
