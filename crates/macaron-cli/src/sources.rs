use crate::Request;
use serde_json::Value;
pub fn run(req: Request) -> Result<u8, &'static str> {
    macaron_app_server::in_process::sources::run(&req, |result| render(&req, result))
}
pub(crate) fn summary_warning(report: &Value) {
    if let Some(warning) = report["summaryWarning"].as_str() {
        eprintln!("{warning}");
    }
}
pub(crate) fn primary(q: &Value) -> bool {
    if q["subject"] != "primary" && q["subject"] != "relationship" {
        return false;
    }
    eprintln!("{}", q["question"]);
    for option in q["options"].as_array().into_iter().flatten() {
        eprintln!(
            "{} 追加 --confirm {}={}",
            option["label"],
            q["id"].as_str().unwrap_or_default(),
            option["value"].as_str().unwrap_or_default()
        );
    }
    true
}
// A scheduled sync cannot consume the answers. Keep independently verified rows
// intact and direct the host to a fresh manual inspection of the same scope.
fn defer_questions(report: &mut Value) {
    use serde_json::json;
    let data = &report["data"];
    let mut pending = Vec::new();
    if data["code"] == "INIT_REQUIRED" {
        pending.push(json!({"decision":"deferred","next":"init","project":data["project"]}));
    }
    for q in report["confirmations"].as_array().into_iter().flatten() {
        let mut item = json!({"decision":"deferred","next":"sync","subject":q["subject"]});
        let thread = q
            .get("threadId")
            .or_else(|| (data["reason"] == "archiveConfirmation").then(|| &q["subject"]))
            .or_else(|| data.get("recoverThreadId"))
            .or_else(|| match report["results"].as_array()?.as_slice() {
                [row]
                    if q["subject"] == "restore"
                        && row["from"].is_string()
                        && row["to"].is_string() =>
                {
                    row.get("threadId")
                }
                _ => None,
            })
            .or_else(|| {
                (q["subject"] == "primary").then(|| &data["projects"][0]["threads"][0]["threadId"])
            });
        if let Some(id) = thread.filter(|id| id.is_string()) {
            item["threadId"] = id.clone();
        }
        pending.push(item);
    }
    if !pending.is_empty() {
        report["success"] = json!(false);
        report["data"]["pending"] = Value::Array(pending);
        report.as_object_mut().unwrap().remove("confirmations");
        report["error"] = json!("待确认项已暂缓，请按原范围手动重新核对当前候选。");
    }
}

fn render(req: &Request, mut result: Value) -> u8 {
    if req.command == "sync"
        && req.options.contains_key("non-interactive")
        && !req.options.contains_key("dry-run")
    {
        defer_questions(&mut result);
    }
    let json = req.options.contains_key("json");
    if req.command == "init" || req.command == "sync" && !req.options.contains_key("dry-run") {
        if !json {
            summary_warning(&result);
            if result["data"]["restrictionAlert"] == true {
                eprintln!("遮盖副本仅供查询，不能用于恢复或删除。");
            }
        }
        let r = result;
        if json {
            println!("{r}");
        } else {
            println!(
                "{} {}",
                r["error"].as_str().unwrap_or(match req.command {
                    "init" if req.options.contains_key("dry-run") => "初始化预演",
                    "init" => "初始化完成",
                    _ if r["data"]["maskedPublication"] == true => "遮盖副本已核实，仅供查询",
                    _ => "同步完成",
                }),
                r["data"]
            );
            for row in r["results"].as_array().into_iter().flatten() {
                println!("{}", crate::history::safe(&row.to_string()));
            }
            for q in r["confirmations"].as_array().into_iter().flatten() {
                if primary(q) {
                    continue;
                }
                if r["data"]["recoverThreadId"].is_string() {
                    println!("稍后处理用 =defer。可另用 --recover-thread <paused 中的会话ID> 重新预览指定缺项。");
                }
                println!(
                    "{} 原命令追加 --confirm {}={} 或 =cancel。",
                    q["question"],
                    q["id"].as_str().unwrap_or_default(),
                    q["options"][0]["value"].as_str().unwrap_or_default()
                );
            }
        }
        return u8::from(r["success"] != true);
    }

    let status = u8::from(result["success"] != true);
    if json {
        println!("{result}");
    } else {
        let data = &result["data"];
        if req.command == "diff" {
            println!("只读差异，未核实缺失不表示删除。{data}");
        } else if req.command == "restore" {
            println!(
                "只读恢复候选，完整性 {}，未选择或写入。项目 {}，跳过 {}",
                data["complete"], data["projects"], data["skipped"]
            );
        } else if req.command == "sync" {
            if data["code"] == "INIT_STATE_INVALID" {
                eprintln!("初始化记录损坏或不可读，请核实本机状态。");
            }
            if data["code"] == "INIT_REQUIRED" {
                println!(
                    "需要先手动执行 macaron init。项目初始化状态 {}",
                    data["initialization"]
                );
            }
            if data["actions"][0]["reason"] == "sourceMismatch" {
                println!("同步预演暂停，当前采集来源与已有批次不一致。请核对 CODEX_HOME。");
                for failure in data["actions"].as_array().into_iter().flatten().skip(1) {
                    println!(
                        "暂停，无法读取来源 {}，不能按空分支处理。",
                        failure["device"]
                    );
                }
                return status;
            }
            if data["sourceReason"] == "discoveryIncomplete" {
                println!("设备发现不完整，待授权列表不可用。已按本次选择核对来源。");
            }
            println!("只读同步预演，本机 {}，参与来源 {}，排除 {}，待授权 {}，来源说明 {}。正式执行前须重新核对。",data["device"],data["sourceDeviceIds"],data["excluded"],data["pendingAuthorization"],data["sourceReason"]);
            println!("项目 {}", data["projects"]);
            for action in data["actions"].as_array().into_iter().flatten() {
                let label = match action["action"].as_str() {
                    Some("publish") => "拟发布",
                    Some("restore") => "拟引入",
                    Some("unchanged") => "无变化",
                    Some("none") => "无操作",
                    _ => "暂停",
                };
                let why = match action["reason"].as_str() {
                    Some("projectMetadataChanged") => "项目资料变化",
                    Some("ownershipUnknown") => "无法核对原项目归属",
                    Some("moveNeedsBoth") => "跨项目移动需同时选择原项目和目标项目",
                    Some("moveReview") => "跨项目移动需整体复核",
                    Some("dependencyReview") => "需复核关联来源，不自动扩大范围",
                    Some("mappingRequired") => "需先确认项目映射",
                    Some("noCommonVersion") => "缺少共同版本",
                    Some("sourceUnavailable") => "无法读取来源，不能按空分支处理",
                    Some("observationFailed") => "无法核实项目或快照",
                    Some("incompleteOrArchived") => "采集不完整、项目已归档或移动待核对",
                    Some("queryOnly") => "仅限查阅",
                    Some("mediaReview") => "附件需复核",
                    Some("localMissingWithoutBaseline") => "本机缺失，须裁决，不能推断删除",
                    Some("divergentSources") => "多个来源内容分歧",
                    Some("remoteOnly") => "仅来源有记录",
                    Some("localOnly") => "仅本机有记录",
                    Some("localChanged") => "本机内容变化",
                    Some("sameObservedHistory") => "已观察历史一致",
                    Some("empty") => "未发现会话",
                    _ => "请核对操作原因",
                };
                println!("{label}，{why}。{action}");
            }
        } else {
            if data.get("includePins").is_some() {
                println!("本机组织偏好 {data}");
            } else {
                println!("来源设备 {data}");
            }
            if let Some(q) = result["confirmations"].get(0) {
                println!(
                    "{} 原命令追加 --confirm {}=save 或 =cancel。",
                    q["question"].as_str().unwrap_or_default(),
                    q["id"].as_str().unwrap_or_default()
                );
            }
        }
    }
    status
}

#[test]
fn unattended_decisions() {
    use serde_json::json;
    let mut init = json!({"data":{"code":"INIT_REQUIRED","project":"p","review":[1]}});
    defer_questions(&mut init);
    assert_eq!(
        init["data"]["pending"],
        json!([{"decision":"deferred","next":"init","project":"p"}])
    );
    assert_eq!(init["data"]["review"], json!([1]));
    let mut report = json!({"success":true,"data":{},"confirmations":[{"id":"x","subject":"unknown","options":[{"value":"yes"}]}]});
    defer_questions(&mut report);
    assert_eq!(report["success"], false);
    assert_eq!(
        report["data"]["pending"],
        json!([{"decision":"deferred","next":"sync","subject":"unknown"}])
    );
    assert!(report.get("confirmations").is_none());
    let mut archive =
        json!({"data":{"reason":"archiveConfirmation"},"confirmations":[{"subject":"thread"}]});
    defer_questions(&mut archive);
    assert_eq!(archive["data"]["pending"][0]["threadId"], "thread");
    let mut complete = json!({"success":true,"data":{"published":true}});
    let original = complete.clone();
    defer_questions(&mut complete);
    assert_eq!(complete, original);
}
