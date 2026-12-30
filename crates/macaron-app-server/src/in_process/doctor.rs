//! Static by default. Only an explicit trusted program may be launched.
use macaron_core::provider::{Availability, Capabilities, Diagnosis, DIAGNOSTIC_METHODS};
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
    for candidate in crate::in_process::candidates(&path) {
        match candidate {
            #[cfg(unix)]
            Ok(_) => return State::Confirmed,
            #[cfg(windows)]
            Ok(_) => return State::Unknown,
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
            "可打开检查目录。",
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

fn native(checks: &mut Checks, service: Service, version: Option<&str>) {
    use State::*;
    let retry = "请在受信宿主中核对 App Server 和授权。";
    match service {
        Service::Unprobed => {
            checks.add("version", Unknown, "静态检查未取得服务版本。", retry);
            checks.add("handshake", Unknown, "未主动发起握手。", retry);
        }
        Service::Unavailable => {
            if let Some(v) = version {
                checks.add(
                    "version",
                    Confirmed,
                    &format!("服务报告版本 {v}，未完成握手，请核对最低要求 0.179.0。"),
                    retry,
                );
            } else {
                checks.add("version", Unknown, "无法确认服务版本。", retry);
            }
            checks.add("handshake", Failed, "服务握手失败。", retry);
        }
        Service::Connected(_) => {
            checks.add(
                "version",
                Confirmed,
                &version.map_or_else(
                    || "服务版本满足 Core 下限。".to_owned(),
                    |v| format!("服务版本 {v} 满足 Core 下限。"),
                ),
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
    for (name, allowed) in [
        (
            "thread/read",
            matches!(service, Service::Connected(c) if c.read),
        ),
        (
            "thread/inject_items",
            matches!(service, Service::Connected(c) if c.inject),
        ),
    ] {
        let finding = match service {
            Service::Connected(_) if allowed => "客户端允许调用，握手未确认宿主方法可用性。",
            Service::Connected(_) => "客户端未启用，握手未确认宿主方法可用性。",
            _ => "未确认方法能力。",
        };
        checks.add(name, Unknown, finding, retry);
    }
    checks.add(
        "experimentalApi",
        Unknown,
        if version.is_some() {
            "诊断连接未请求实验 API，无法据此判定宿主实验开关。"
        } else {
            "未核实宿主实验开关。"
        },
        retry,
    );
    checks.add(
        "host.permissions",
        Unknown,
        "未核实真实会话访问权限，隔离检查不读取会话内容。",
        retry,
    );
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
    render(path, service, source, None)
}

/// The trusted launcher supplies a fresh transport, never client capability claims.
pub fn probe(path: Option<&Path>, transport: impl macaron_core::provider::Transport) -> Value {
    use macaron_core::provider::Client;
    let diagnosis = Client::diagnose(transport);
    let service = if diagnosis.connected {
        Service::Connected(Capabilities::default())
    } else {
        Service::Unavailable
    };
    render(path, service, Storage::Unconfigured, Some(diagnosis))
}

pub fn trusted_report(path: Option<&Path>, program: &Path) -> Value {
    use macaron_core::provider::StdioServer;
    let failed = || report(path, Service::Unavailable, Storage::Unconfigured);
    let home = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let mut dir = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        dir.mode(0o700);
    }
    if !home.is_absolute() || dir.create(&home).is_err() {
        return failed();
    }
    let result = match StdioServer::diagnostic(program, &home) {
        Ok(server) => probe(path, server),
        Err(_) => failed(),
    };
    let _ = fs::remove_dir_all(home);
    result
}

fn render(
    path: Option<&Path>,
    service: Service,
    source: Storage,
    diagnosis: Option<Diagnosis>,
) -> Value {
    use State::*;
    let mut checks = Checks::default();
    checks.add(
        "host",
        Confirmed,
        &format!("Macaron {} {}", env::consts::OS, env::consts::ARCH),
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
    native(
        &mut checks,
        service,
        diagnosis.as_ref().and_then(|d| d.version.as_deref()),
    );
    let methods = diagnosis.map(|d| d.methods).unwrap_or_default();
    for (name, availability) in DIAGNOSTIC_METHODS.into_iter().zip(methods) {
        let (state, finding) = match availability {
            Availability::Available => (Confirmed, "隔离诊断连接已返回列表页。"),
            Availability::Missing => (Failed, "当前连接返回方法不存在（-32601）。"),
            Availability::Unknown => (Unknown, "未取得可核实的列表页，方法或授权未知。"),
        };
        checks.add(name, state, finding, "仅核对此连接，不推断真实项目权限。");
    }
    storage(&mut checks, source);
    checks.finish()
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
