use crate::{history, Request};
use macaron_app_server::in_process::archive::{self as service, Decision, Notice};
use serde_json::{json, Value};
use std::io::{self, IsTerminal};
mod listing;
mod render;
use render::print_matches;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod preview;
fn decide(req: &Request, notice: &Notice) -> Decision {
    let risks = &notice.risks;
    eprintln!("默认等字节遮盖，长度可见，遮盖版仅供查询。风险类别及数量 {:?}，未检查 {:?}。未做图片 OCR 或语义识别，未命中不保证安全。",risks.counts,risks.unchecked);
    if !risks.counts.is_empty()
        && !req.options.contains_key("non-interactive")
        && !req.options.contains_key("json")
        && io::stdin().is_terminal()
    {
        eprintln!("按回车继续遮盖备份，输入其他内容取消。");
        let mut answer = String::new();
        if !matches!(io::stdin().read_line(&mut answer), Ok(n) if n>0 && answer.trim().is_empty()) {
            return Decision::Cancel;
        }
    }
    Decision::Confirm
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn next_read_step(project: &str, status: Option<&str>) -> String {
    let prefix = match status {
        Some("granted") => return "已授权，可用 snapshot list 选择快照。".into(),
        Some("failed") => "阅读授权失败，不能据此断源。请重新核对范围。",
        _ => "备份不代表已获阅读许可。若已有许可，可用 snapshot list 核对。",
    };
    format!("{prefix}需要许可时使用 backup --project {project} --offline-read grant 并确认。")
}

#[cfg(all(test, any(target_os = "macos", target_os = "linux", windows)))]
#[test]
fn reading_guidance_requires_positive_grant() {
    for state in [None, Some("unchanged"), Some("failed")] {
        let line = next_read_step("project", state);
        assert!(!line.contains("已授权"));
        assert!(line.contains("--project project --offline-read grant"));
        assert_eq!(line.contains("授权失败"), state == Some("failed"));
    }
    let line = next_read_step("project", Some("granted"));
    assert!(
        line.contains("已授权")
            && line.contains("snapshot list")
            && !line.contains("--offline-read")
    );
}

pub fn run(req: Request) -> Result<u8, &'static str> {
    if req.command == "backup" && !req.options.contains_key("offline-read") {
        eprintln!("{}", crate::projects::SCOPE_NOTICE);
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    if req.command == "backup"
        && req.options.contains_key("dry-run")
        && req
            .options
            .get("project")
            .is_some_and(|v| v.len() == 1 && v[0] != "default")
    {
        return preview::run(req);
    }
    if !handles(req.command) {
        return Err("不支持的归档请求");
    }

    service::run(
        &req,
        |notice| decide(&req, notice),
        |warning| eprintln!("{warning}"),
        |report| render_report(&req, report),
    )
}
fn render_report(req: &Request, mut report: Value) -> u8 {
    report["schemaVersion"] = json!(1);
    if !req.options.contains_key("json") {
        crate::sources::summary_warning(&report);
    }
    if !req.options.contains_key("json") {
        if let Some(missing) = report["data"]["missing"].as_u64().filter(|n| *n > 0) {
            eprintln!("来源缺图 {missing} 处，404 占位不计入原图。");
        }
        for slot in report["data"]["missingMedia"]
            .as_array()
            .into_iter()
            .flatten()
        {
            eprintln!("缺图位置 {}", history::safe(&slot.to_string()));
        }
        for issue in report["data"]["mediaIssues"]
            .as_array()
            .into_iter()
            .flatten()
        {
            eprintln!("附件受阻 {}", history::safe(&issue.to_string()));
        }
        if let Some(status) = report["data"]["offlineRead"].as_str() {
            eprintln!(
                "本机离线阅读 {}，发布 {}",
                match status {
                    "granted" => "已授权，可用 snapshot list",
                    "revoked" => "已撤销",
                    "unchanged" => "许可未改变",
                    _ => "操作失败，请核对许可",
                },
                report["data"]["published"]
            );
        }
        if let Some(q) = report["confirmations"]
            .as_array()
            .and_then(|qs| qs.iter().find(|q| q["subject"] == "offlineRead"))
        {
            eprintln!(
                "{} 追加 --confirm {}={}。",
                history::safe(q["question"].as_str().unwrap()),
                q["id"].as_str().unwrap(),
                q["options"][2]["value"].as_str().unwrap()
            );
        }
    }
    if let Some(c) = report["confirmations"]
        .get(0)
        .filter(|q| q["subject"] != "offlineRead")
    {
        let d = &report["data"];
        eprintln!(
            "{} 风险 {}，未检查 {}。候选 {}，跳过 {}，遮盖后仅供查询 {}。",
            d["warning"], d["risks"], d["unchecked"], d["selected"], d["skipped"], d["queryOnly"]
        );
        if !req.options.contains_key("json") {
            eprintln!(
                "{} 追加 --confirm {}={} 确认，或选择 cancel、defer。",
                c["question"],
                c["id"].as_str().unwrap(),
                c["options"][0]["value"].as_str().unwrap()
            );
        }
    }
    if req.options.contains_key("json") {
        println!("{}", history::safe(&report.to_string()))
    } else if report["data"]["scope"].is_string() {
        println!("{}", history::safe(&report["data"].to_string()));
    } else if matches!(req.command, "thread search" | "thread occurrences") {
        if report["data"].get("coverage").is_some() {
            print_matches(req, &report["data"]);
        }
        if let Some(error) = report["error"].as_str() {
            eprintln!("{error}");
        }
    } else if req.command.ends_with(" list") {
        listing::print(&report);
    } else if req.command == "thread read" {
        let data = &report["data"];
        if let Some(dataset) = data.get("datasetId") {
            println!(
                "{}",
                history::safe(&format!("数据集 {} 项目 {}", dataset, data["projectId"]))
            );
        }
        if let Some(common) = data.get("commonHistory") {
            if let Some(positions) = common["positions"].as_array() {
                println!(
                    "共同前缀 {} 条（记录下标从 0 开始，右端不含）",
                    common["count"]
                );
                for p in positions {
                    println!(
                        "{}",
                        history::safe(&format!(
                            "快照 {}  记录 [0, {})",
                            p["snapshotId"], p["endRecordIndexExclusive"]
                        ))
                    );
                }
            } else {
                println!("共同历史未知，原文依据不足");
            }
        }
        for version in data["versions"].as_array().unwrap() {
            println!(
                "会话 {}  快照 {}  保存设备 {} {}",
                history::safe(&data["threadId"].to_string()),
                version["snapshotId"],
                history::safe(&version["sources"].to_string()),
                history::origin(version)
            );
            println!(
                "{}",
                history::navigation(&data["threadId"], &version["snapshotId"])
            );
            println!(
                "标题 {}",
                history::safe(&version.get("title").unwrap_or(&data["title"]).to_string())
            );
            for field in ["turns", "tools"] {
                if let Some(entries) = version[field].as_array() {
                    let label = if field == "turns" {
                        "轮次"
                    } else {
                        "工具配对"
                    };
                    for entry in entries {
                        println!("{label} {}", history::safe(&entry.to_string()));
                    }
                }
            }
            let degraded = &version["degradedMessageIndexParts"];
            if degraded != &json!([]) {
                println!("消息索引降级，已读取校验通过的历史。受影响分段 {degraded}")
            }
            if version["queryOnly"] == true {
                println!("已遮盖，仅供查询")
            } else {
                println!("未遮盖，恢复资格待核验")
            }
            for (index, record) in version["records"].as_array().unwrap().iter().enumerate() {
                println!(
                    "记录 {index}\n{}",
                    history::safe(&record["event"].to_string())
                );
                for asset in record["assets"].as_array().unwrap() {
                    println!("附件引用 {}", history::safe(&asset.to_string()))
                }
            }
        }
    } else if req.command != "backup" {
        println!("{}", history::terminal(&report["data"]));
    } else if report["data"]["published"] == false && report.get("results").is_none() {
        if report["confirmations"].is_array() {
            eprintln!("待确认，未发布。核对后在原命令追加答复。");
            if report["confirmations"][1]["subject"] == "offlineRead" {
                eprintln!(
                    "仅备份只答 {}，同时授权再答 grant，两项同次提交。",
                    req.options.get("redaction").map_or("mask", |v| v[0])
                );
            }
        }
        if let Some(error) = report["error"].as_str() {
            eprintln!("{error}");
        }
    } else {
        let d = &report["data"];
        if let Some(snapshot) = d["snapshotId"].as_str() {
            if d["changed"] == false {
                println!("沿用已有快照，本次未重复发布。");
            } else if d["changed"] == true {
                println!("已发布新快照。");
            }
            if report["success"] == false {
                println!("部分完成，请核对跳过项和阅读许可。");
            }
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            if let Some(project) = d["projectId"].as_str().filter(|_| d["storage"].is_null()) {
                println!("{}", next_read_step(project, d["offlineRead"].as_str()));
            }
            println!(
                "{}备份  快照 {snapshot}  变更 {}  跳过 {}",
                if d["storage"] == "git" {
                    "Git "
                } else if d["storage"] == "s3" {
                    "S3 "
                } else {
                    "本地"
                },
                d["changed"],
                d["skipped"]
            );
        } else if d["skipped"]
            .as_u64()
            .is_some_and(|n| n > 0 && d["threads"] == n)
        {
            println!("所有会话均已跳过，未发布快照。跳过 {}", d["skipped"]);
        }
        if let Some(error) = report["error"].as_str() {
            println!("{}", history::safe(error));
        }
        if let Some(results) = report["results"].as_array() {
            for r in results {
                if r["success"] == false {
                    println!(
                        "{} {}",
                        history::safe(&r["threadId"].to_string()),
                        r["error"]
                    )
                } else if r["queryOnly"] == true {
                    println!("{} 遮盖 {} 处，仅供查询", r["threadId"], r["maskedCount"])
                } else {
                    println!("{} 未遮盖，恢复资格待核验", r["threadId"])
                }
            }
        } else if let (Some(restricted), Some(pending)) =
            (d["queryOnly"].as_u64(), d["restorePending"].as_u64())
        {
            println!("{restricted} 个遮盖会话仅供查询，不可恢复，{pending} 个会话恢复资格待核验。");
        }
    }
    u8::from(report["success"] != true)
}

pub fn restore(req: Request) -> Result<u8, &'static str> {
    if req.options.contains_key("candidates") {
        return crate::sources::run(req);
    }

    let mut report = service::restore(&req)?;
    report["schemaVersion"] = json!(1);
    if !req.options.contains_key("json") {
        crate::sources::summary_warning(&report);
    }
    if req.options.contains_key("json") {
        println!("{}", history::safe(&report.to_string()));
    } else {
        if let Some(device) = report["data"]["savedBy"].as_str() {
            println!(
                "保存设备 {} {}",
                history::safe(device),
                history::origin(&report["data"])
            );
        }
        println!("{}", history::safe(&report["data"].to_string()));
        if let Some(rows) = report["results"].as_array() {
            for row in rows {
                println!("{}", history::safe(&row.to_string()));
            }
        }
        if let Some(qs) = report["confirmations"].as_array() {
            for q in qs {
                if crate::sources::primary(q) {
                    continue;
                }
                eprintln!(
                    "{} 追加 --confirm {}={}",
                    q["question"],
                    q["id"].as_str().unwrap(),
                    q["options"][0]["value"].as_str().unwrap()
                );
            }
        }
        if let Some(err) = report["error"].as_str() {
            eprintln!("{err}")
        }
    }
    Ok(restore_status(&report))
}

/// A partial project report must survive rendering and exit nonzero.
pub fn restore_status(report: &Value) -> u8 {
    u8::from(report["success"] != true)
}

mod commands;
pub use commands::handles;
