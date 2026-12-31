use crate::Request;
use macaron_app_server::in_process::{projects, setup::Outcome};
use serde_json::json;
pub(crate) const SCOPE_NOTICE:&str="执行宿主为本机，仅连接本机 Codex App Server。正式 Local 省略 --project 动态选择全部已绑定项目及确证无归属的 default，重复指定可固定范围。SSH 挂载和跨主机项目请在项目所在宿主备份。附属持久线程不支持，普通分叉独立核验，附件另核授权。过滤、失联或权限不足可能漏采，缺口数量未知，不能据此判断删除。";

pub fn run(req: Request) -> Result<(), &'static str> {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if ["source", "from", "snapshot"]
        .iter()
        .any(|k| req.options.contains_key(k))
    {
        let (_lock, report) =
            projects::historical(&req).ok_or("无法核实历史项目来源、阅读权限或分页游标。")?;
        if req.options.contains_key("json") {
            println!("{report}");
        } else {
            let data = &report["data"];
            println!("获准读取的历史项目（共 {} 项）", data["total"]);
            for item in data["items"].as_array().ok_or("项目列表受限。")? {
                println!("{}  ID {}  {}", item["name"], item["id"], item["roots"]);
            }
            if let Some(next) = data["nextCursor"].as_str() {
                println!("下一页请保留来源和页大小并加 --cursor {next}");
            }
        }
        return Ok(());
    }
    let page = projects::list_projects(&req)?;
    if req.options.contains_key("json") {
        let items: Vec<_> = page
            .items
            .into_iter()
            .map(|p| json!({"id":p.id,"name":p.name,"roots":p.roots,"threadCount":null}))
            .collect();
        println!(
            "{}",
            json!({"schemaVersion":1,"success":true,"data":{"items":items,"nextCursor":page.next,"scopeWarning":SCOPE_NOTICE}})
        );
    } else {
        println!("{SCOPE_NOTICE}\n本机可选项目（未更改选择）");
        for p in page.items {
            println!("{:?}  ID {:?}  {:?}", p.name, p.id, p.roots);
        }
        if let Some(next) = page.next {
            println!("下一页请保留原页大小并加 --cursor {next}");
        }
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn bind(req: Request) -> Result<u8, &'static str> {
    let (result, review) = projects::bind(&req)?;
    let id = req.positional[0];
    let json = req.options.contains_key("json");
    const INVALID: &str =
        "请用 project list 查看本机项目，指定一个原生 ID 和该项目全部现有根目录。";

    match result {
        Outcome::Candidate(token) => {
            let (action, label, question) = if let Some(path) = review.get("create") {
                let parent = review["parent"].as_str().ok_or(INVALID)?;
                let volume = review["volume"].as_u64().ok_or(INVALID)?;
                (
                    "create",
                    "创建",
                    format!("确认在原父目录 {parent:?} 所在卷（设备号 {volume}）上为项目 {id:?} 创建缺失目录 {path}？此操作不会恢复覆盖挂载。若要使用挂载卷，请暂缓并恢复挂载。绑定需要另行确认。"),
                )
            } else {
                ("bind","绑定",format!("确认绑定项目 {id:?} 的根目录 {}？原映射 {}，确认后映射 {}。仅设为默认遮盖备份范围，本次不授权采集。",review["roots"],review["previous"],review["mappings"]))
            };
            if json {
                println!(
                    "{}",
                    json!({"schemaVersion":1,"success":false,"error":"需要确认。","confirmations":[{"id":token,"subject":id,"question":question,"options":[{"value":action,"label":label},{"value":"cancel","label":"暂缓"}]}]})
                )
            } else {
                println!("{question} 五分钟内追加 --confirm {token}={action}，暂缓请追加 --confirm {token}=cancel。")
            }
            Ok(1)
        }
        Outcome::Saved(data) => {
            if json {
                println!("{}", json!({"schemaVersion":1,"success":true,"data":data}))
            } else {
                println!(
                    "已绑定，未授权采集。备份范围参数 --project {}",
                    data["syncId"].as_str().ok_or(INVALID)?
                )
            }
            Ok(0)
        }
        _ => Err("请先用 setup 初始化本机 Local 仓库。"),
    }
}
