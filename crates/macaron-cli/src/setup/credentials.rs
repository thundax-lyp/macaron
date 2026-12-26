use macaron_app_server::credential::{CredentialPage, Outcome};
use macaron_core::credential::{Maintenance, Result, System, Target};
use std::{net::Ipv4Addr, time::Duration};

pub fn run(req: macaron_cli::Request<'_>) -> Result<u8> {
    let target = target(&req)?;
    let endpoint = req
        .options
        .get("storage")
        .filter(|v| v == &&["git"])
        .and_then(|_| {
            macaron_core::git::Endpoint::new(
                req.options["repository"][0],
                req.options.get("branch").map_or("", |v| v[0]),
            )
            .ok()
        });
    let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
    let s3 = if get("storage") == "s3" {
        macaron_core::s3::Endpoint::new(
            get("bucket"),
            get("region"),
            get("endpoint"),
            get("prefix"),
        )
        .ok()
    } else {
        None
    };
    let check = |t: &Target, v: &[u8]| {
        macaron_cli::home_dir().is_some_and(|home| {
            s3.as_ref().is_some_and(|e| e.verify(&home, t, v))
                || endpoint.as_ref().is_some_and(|e| e.verify(&home, t, v))
        })
    };
    let task = Maintenance {
        target: &target,
        vault: &System,
        verify: (endpoint.is_some() || s3.is_some())
            .then_some(&check as macaron_core::credential::Verify),
    };
    let ready = operate(task, Duration::from_secs(900), desktop)?;
    if req.options.contains_key("json") {
        println!(
            "{}",
            serde_json::json!({"schemaVersion":1,"success":true,"data":{"credentialsReady":ready}})
        )
    } else if ready {
        println!("凭证已验证。")
    } else {
        println!("本机授权已撤销。")
    }
    Ok(0)
}

pub fn target(req: &macaron_cli::Request<'_>) -> Result<Target> {
    let get = |k: &str| req.options.get(k).map_or("", |v| v[0]);
    match get("storage") {
        "git" => Target::new("git", &[get("repository"), get("branch")]),
        "s3" => Target::new(
            "s3",
            &[get("bucket"), get("region"), get("endpoint"), get("prefix")],
        ),
        _ => Err("当前 Local 明文配置无凭证，请明确指定 Git 或 S3 目标。"),
    }
}

const BLOCKED: &str = "无法安全交接一次性授权，请在本机桌面重试。";

pub fn operate(
    task: Maintenance<'_>,
    ttl: Duration,
    show: impl FnOnce(&str, &str, &str) -> bool,
) -> Result<bool> {
    let mode = if task.verify.is_some() {
        "manage"
    } else {
        "revoke"
    };
    let id = format!("{mode}-{}", task.target.id());
    let mut grant = String::new();
    let (tx, rx) = std::sync::mpsc::channel();
    let restricted = task.verify.is_none();
    let page = CredentialPage::start(
        true,
        Ipv4Addr::LOCALHOST.into(),
        &id,
        ttl,
        |key| {
            grant.push_str(key);
            true
        },
        move |_, body| (!restricted || body == b"revoke") && tx.send(body.to_vec()).is_ok(),
    )
    .map_err(|_| BLOCKED)?;
    if !show(&page.url(), &grant, &format!("{}\n{id}", task.target.label)) {
        page.cancel();
        return Err(BLOCKED);
    }
    match page.wait() {
        Outcome::Cancelled => Err("已取消，未修改授权。"),
        Outcome::Expired => Err("授权已过期，未修改授权。"),
        Outcome::Failed => Err("未能提交凭证操作。"),
        Outcome::CredentialsReady => task.apply(&rx.try_recv().map_err(|_| BLOCKED)?),
    }
}

pub(crate) fn desktop(url: &str, grant: &str, target: &str) -> bool {
    let message = format!("核对目标和地址。仅在本机页面输入一次性授权，操作后关闭此提示。若未自动打开，请手动访问。\n{target}\n{url}\n{grant}");
    #[cfg(target_os = "macos")]
    {
        use core_foundation::{base::TCFType, string::CFString};
        use core_foundation_sys::user_notification::CFUserNotificationDisplayAlert;
        use std::ptr::null;
        let _ = std::process::Command::new("/usr/bin/open")
            .arg(url)
            .output();
        let title = CFString::new("Macaron · 本机授权");
        let text = CFString::new(&message);
        let mut response = 0;
        // SAFETY: both strings live through the synchronous call, optional fields are null.
        unsafe {
            CFUserNotificationDisplayAlert(
                900.,
                0,
                null(),
                null(),
                null(),
                title.as_concrete_TypeRef(),
                text.as_concrete_TypeRef(),
                null(),
                null(),
                null(),
                &mut response,
            ) == 0
                && response == 0
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDOK, MB_OKCANCEL};
        let text: Vec<_> = message.encode_utf16().chain([0]).collect();
        let title: Vec<_> = "Macaron".encode_utf16().chain([0]).collect();
        // The CLI exits after expiry even when the native dialog is unattended.
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // SAFETY: zero-terminated buffers stay alive until the modal call returns.
            let approved = unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    title.as_ptr(),
                    MB_OKCANCEL,
                ) == IDOK
            };
            let _ = sender.send(approved);
        });
        receiver
            .recv_timeout(Duration::from_secs(900))
            .unwrap_or(false)
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        let mut command = Command::new("/usr/bin/zenity");
        let parent = std::process::id();
        // SAFETY: only direct Linux syscalls and a constant error in the forked child.
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0
                    || libc::getppid() as u32 != parent
                {
                    return Err(std::io::Error::from_raw_os_error(libc::EINTR));
                }
                Ok(())
            });
        }
        let Ok(mut child) = command
            .args(["--text-info", "--title=Macaron", "--timeout=900"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        let sent = child
            .stdin
            .take()
            .is_some_and(|mut input| input.write_all(message.as_bytes()).is_ok());
        child.wait().is_ok_and(|status| status.success()) && sent
    }
}
