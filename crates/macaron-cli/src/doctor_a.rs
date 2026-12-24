//! Static CLI checks. Never launch a PATH candidate or open a Codex home.
use macaron_core::provider::Capabilities;
use serde_json::{json, Value};
use std::{env, fs, path::Path};

#[derive(Clone, Copy)]
pub enum Service {
    Unprobed,
    Unavailable,
    Connected(Capabilities),
}

/// Observations supplied by a trusted adapter. Read access alone says
/// nothing about write permissions or conditional publication.
#[derive(Clone, Copy)]
pub enum Storage {
    Unconfigured,
    Unavailable,
    Readable,
    ReadOnly,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Confirmed,
    Unknown,
    Failed,
}

#[derive(Default)]
struct Checks(Vec<Value>);

impl Checks {
    fn add(&mut self, subject: &str, state: State, finding: &str, advice: &str) {
        let status = match state {
            State::Confirmed => "confirmed",
            State::Unknown => "unknown",
            State::Failed => "failed",
        };
        let mut item = json!({
            "subject":subject, "status":status, "success":state == State::Confirmed,
            "finding":finding, "advice":advice
        });
        if state != State::Confirmed {
            item["error"] = json!(format!("{finding} {advice}"));
        }
        self.0.push(item);
    }

    fn finish(self) -> Value {
        let success = self.0.iter().all(|item| item["success"] == true);
        let mut result = json!({
            "schemaVersion":1, "success":success,
            "data":{"checks":self.0.len()}, "results":self.0
        });
        if !success {
            result["error"] = json!("部分环境检查失败或无法确认，请按逐项建议核实后再操作。");
        }
        result
    }
}

fn executable() -> State {
    let Some(path) = env::var_os("PATH") else {
        return State::Unknown;
    };
    let mut state = State::Failed;
    for dir in env::split_paths(&path) {
        let file = dir.join(if cfg!(windows) { "codex.exe" } else { "codex" });
        match fs::metadata(file) {
            Ok(meta) if meta.is_file() => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if meta.permissions().mode() & 0o111 != 0 {
                        return State::Confirmed;
                    }
                }
                #[cfg(not(unix))]
                return State::Unknown;
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => state = State::Unknown,
            _ => {}
        }
    }
    state
}

fn directory(checks: &mut Checks, path: Option<&Path>) {
    use State::*;
    match path.map(fs::read_dir) {
        Some(Ok(_)) => checks.add(
            "directory",
            Confirmed,
            "可打开本机目录。",
            "另行核实项目绑定权限。",
        ),
        Some(Err(_)) => checks.add(
            "directory",
            Failed,
            "无法打开本机目录。",
            "检查目录类型和访问权限。",
        ),
        None => checks.add(
            "directory",
            Unknown,
            "未取得本机目录。",
            "检查当前工作目录。",
        ),
    }
}

fn native(checks: &mut Checks, service: Service) {
    use State::*;
    let retry = "请在受信宿主中核对 App Server 和授权。";
    match service {
        Service::Unprobed => {
            checks.add("version", Unknown, "静态检查未取得服务版本。", retry);
            checks.add("handshake", Unknown, "未主动发起握手。", retry);
        }
        Service::Unavailable => {
            checks.add("version", Unknown, "无法确认服务版本。", retry);
            checks.add("handshake", Failed, "服务握手失败。", retry);
        }
        Service::Connected(_) => {
            checks.add(
                "version",
                Confirmed,
                "服务版本满足 Core 下限。",
                "升级后重新核验。",
            );
            checks.add(
                "handshake",
                Confirmed,
                "已完成握手。",
                "分别核实各方法权限。",
            );
        }
    }
    for (name, available) in [
        (
            "thread/read",
            matches!(service, Service::Connected(c) if c.read),
        ),
        (
            "thread/inject_items",
            matches!(service, Service::Connected(c) if c.inject),
        ),
    ] {
        if available {
            checks.add(
                name,
                Confirmed,
                "Core 已确认方法能力。",
                "操作前核对目标权限。",
            );
        } else if matches!(service, Service::Connected(_)) {
            checks.add(name, Failed, "当前连接未获此能力，无法调用。", retry);
        } else {
            checks.add(name, Unknown, "未确认方法能力。", retry);
        }
    }
    checks.add("experimentalApi", Unknown, "未核实宿主实验开关。", retry);
    checks.add(
        "binding",
        Unknown,
        "未核实项目绑定权限。",
        "检查绑定及授权范围。",
    );
}

fn storage(checks: &mut Checks, source: Storage) {
    use State::*;
    let setup = "请检查存储配置及读取权限。";
    match source {
        Storage::Unconfigured => checks.add("storage.read", Unknown, "当前未接入存储配置。", setup),
        Storage::Unavailable => checks.add("storage.read", Failed, "存储不可读。", setup),
        Storage::Readable | Storage::ReadOnly => checks.add(
            "storage.read",
            Confirmed,
            "已确认读取入口可用，未验证对象内容。",
            "单独核实写权限。",
        ),
    }
    if matches!(source, Storage::ReadOnly) {
        checks.add("storage.write", Failed, "存储只读。", "请检查写权限。");
    } else {
        checks.add(
            "storage.write",
            Unknown,
            "未确认写权限。",
            "请检查存储授权。",
        );
    }
    checks.add(
        "storage.conditional",
        Unknown,
        "无法凭读取确认条件发布，未试写。",
        "请核实后端条件更新支持及授权。",
    );
}

/// Render only allowlisted facts, never filesystem names or server replies.
pub fn report(path: Option<&Path>, service: Service, source: Storage) -> Value {
    use State::*;
    let mut checks = Checks::default();
    checks.add(
        "host",
        Confirmed,
        &format!("CLI {} {}", env::consts::OS, env::consts::ARCH),
        "请核对宿主兼容性。",
    );
    directory(&mut checks, path);
    match executable() {
        Confirmed => checks.add(
            "codex.mode",
            Confirmed,
            "PATH 中存在带执行位的 codex 文件。",
            "实际执行权限仍需核实。",
        ),
        Failed => checks.add(
            "codex.mode",
            Failed,
            "PATH 中未找到带执行权限的 codex。",
            "检查安装、PATH 和权限。",
        ),
        Unknown => checks.add(
            "codex.mode",
            Unknown,
            "无法核实 codex 执行权限。",
            "检查 PATH 和平台权限。",
        ),
    }
    native(&mut checks, service);
    storage(&mut checks, source);
    checks.finish()
}

pub fn print_report(json: bool) -> u8 {
    let result = report(
        env::current_dir().ok().as_deref(),
        Service::Unprobed,
        Storage::Unconfigured,
    );
    if json {
        println!("{result}");
    } else {
        println!("Session Sync · {} 项检查", result["data"]["checks"]);
        for item in result["results"].as_array().unwrap() {
            let field = |name: &str| item[name].as_str().unwrap();
            println!(
                "{} [{}] {} {}",
                field("subject"),
                field("status"),
                field("finding"),
                field("advice")
            );
        }
    }
    u8::from(result["success"] != true)
}

impl Storage {
    /// For a caller-supplied local storage root only. Opening the directory
    /// establishes listing access, not object integrity or publication rights.
    pub fn local(root: Option<&Path>) -> Self {
        match root {
            None => Self::Unconfigured,
            Some(path) => match fs::read_dir(path) {
                Ok(_) => Self::Readable,
                Err(_) => Self::Unavailable,
            },
        }
    }
}
