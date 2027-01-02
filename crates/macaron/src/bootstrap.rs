use std::time::Duration;
pub(crate) fn credentials(req: &macaron_cli::Request<'_>) -> Result<bool, &'static str> {
    macaron_app_server::in_process::credentials::manage(req, |id, label, restricted| {
        macaron_web_server::handoff::exchange(
            id,
            label,
            restricted,
            Duration::from_secs(900),
            desktop,
        )
    })
}
pub(crate) fn desktop(url: &str, grant: &str, target: &str) -> bool {
    let message = format!("核对目标和地址。仅在本机页面输入一次性授权，操作后关闭此提示。若未自动打开，请手动访问。\n{target}\n{url}\n{grant}");
    show_prompt(url, &message)
}
#[cfg(target_os = "macos")]
fn show_prompt(url: &str, message: &str) -> bool {
    use core_foundation::{base::TCFType, string::CFString};
    use core_foundation_sys::user_notification::CFUserNotificationDisplayAlert;
    use std::ptr::null;
    if !url.is_empty() {
        let _ = std::process::Command::new("/usr/bin/open")
            .arg(url)
            .output();
    }
    let title = CFString::new("Macaron · 本机授权");
    let text = CFString::new(message);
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
fn show_prompt(_url: &str, message: &str) -> bool {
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
fn show_prompt(_url: &str, message: &str) -> bool {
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

pub(crate) fn host() -> macaron_app_server::in_process::Host {
    use macaron_adapters::provider::{connect, diagnose};
    macaron_app_server::in_process::Host {
        platform: macaron_adapters::PLATFORM,
        log: macaron_app_server::in_process::Journal(&macaron_adapters::journal::Disk),
        connection: Some(macaron_app_server::in_process::Connection {
            factory: &macaron_adapters::storage::remote::Backends,
            vault: Some(std::sync::Arc::new(macaron_adapters::credential::System)),
        }),
        connect,
        diagnose,
    }
}

pub(crate) fn personal_read(command: &str) -> bool {
    use std::io::{self, BufRead, IsTerminal, Read};
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() || !io::stderr().is_terminal() {
        return false;
    }
    confirm_read(command, |message| {
        eprintln!("请核对本机授权窗口，输入确认码或按回车取消。");
        if !show_prompt("", message) {
            return None;
        }
        let mut line = String::new();
        io::stdin().lock().take(32).read_line(&mut line).ok()?;
        Some(line)
    })
}

pub(crate) fn confirm_read(command: &str, interact: impl FnOnce(&str) -> Option<String>) -> bool {
    let code = macaron_app_server::in_process::reading_challenge();
    let started = std::time::Instant::now();
    let message = format!("仅在本人发起以下操作时确认。\n{command}\n若非本人操作或由自动化工具发起，请勿输入。关闭窗口后在原终端输入一次性确认码 {code}，两分钟内有效。");
    interact(&message).is_some_and(|line| line.ends_with('\n') && line.trim() == code)
        && started.elapsed() < Duration::from_secs(120)
}
