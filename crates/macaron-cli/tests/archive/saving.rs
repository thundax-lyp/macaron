use super::*;

#[test]
fn clean_backup() {
    let h = Home::new();
    h.host("clean", &["a"]);
    let v = h.run("backup --project sync --non-interactive", 0);
    assert_eq!(v["data"]["redacted"], false);
    assert_eq!(v["data"]["maskedCount"], 0);
    assert!(human(&h, "snapshot list").contains("未遮盖"));
    assert_eq!(v["results"][0]["queryOnly"], false);
    h.host("meta", &["a"]);
    let masked = h.run("backup --project sync --non-interactive", 0);
    assert_eq!(masked["data"]["maskedCount"], 2);
    assert_eq!(masked["results"][0]["queryOnly"], true);
    h.mark("cli");
    let text = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(["backup", "--project", "sync", "--non-interactive"])
        .output()
        .unwrap();
    assert!(text.status.success());
    assert!(String::from_utf8(text.stdout)
        .unwrap()
        .contains("遮盖 2 处，仅供查询"));
}

#[test]
fn denied_only_keeps_previous_snapshot() {
    let h = Home::new();
    h.host("first", &["a"]);
    let saved = h.run(BACKUP, 0);
    let config = h.0.join(".macaron/local.json");
    let mut c: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    c["inlineImages"] = json!([]);
    fs::write(&config, c.to_string()).unwrap();
    let before = files(&h.0.join("local"));
    let v = h.run(BACKUP, 1);
    assert_eq!(v["data"]["published"], false);
    assert_eq!(v["data"]["skipped"], 1);
    assert!(v["data"].get("snapshotId").is_none());
    assert_eq!(v["results"][0]["success"], false);
    h.mark("cli");
    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .args(BACKUP.split_whitespace())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("未发布快照") && text.contains("Denied"));
    assert!(!text.contains("null") && !text.contains("SYNTHETIC"));
    assert_eq!(files(&h.0.join("local")), before);
    h.configure(&["a"], &["a"]);
    let id = saved["data"]["snapshotId"].as_str().unwrap();
    h.run(&format!("thread read a --snapshot {id}"), 0);
}

#[test]
fn protection() {
    let h = Home::new();
    h.host("first", &["a", "b"]);
    let pristine = files(&h.0);
    for cmd in [
        "backup --project other",
        "backup --project sync --redaction original",
        BACKUP,
    ] {
        h.run(cmd, 1);
    }
    assert_eq!(files(&h.0), pristine);
    h.configure(&["a", "b"], &["a"]);
    let v = h.run(BACKUP, 1);
    assert_eq!(v["results"][0]["threadId"], "b");
    assert!(v["results"][0]["error"]
        .as_str()
        .unwrap()
        .contains("Denied"));
    assert_eq!(v["data"]["skipped"], 1);
    let id = v["data"]["snapshotId"].as_str().unwrap();
    let read = format!("thread read a --snapshot {id}");
    h.run(&read, 0);
    for term in ["first", "absent"] {
        let partial = h.run(&format!("thread search {term} --snapshot {id}"), 1);
        assert_eq!(
            partial["data"]["gaps"],
            json!([{"reason":"unreadableHistory"}])
        );
        assert_eq!(
            partial["data"]["items"].as_array().unwrap().len(),
            usize::from(term == "first")
        );
    }
    h.run(&format!("thread occurrences a first --snapshot {id}"), 0);
    let key = h.0.join(".macaron/comparison");
    let original = fs::read(&key).unwrap();
    let mut bad = original.clone();
    bad[0] ^= 1;
    fs::write(&key, bad).unwrap();
    let before = files(&h.0);
    h.run(BACKUP, 1);
    assert_eq!(files(&h.0), before);
    fs::remove_file(&key).unwrap();
    h.run(BACKUP, 1);
    assert!(!key.exists());
    symlink(h.0.join(".macaron/local.json"), &key).unwrap();
    h.run(BACKUP, 1);
    fs::rename(h.0.join("source"), h.0.join("gone")).unwrap();
    remove_host(&h.0);
    h.run(&read, 0);
    let denied = h.run("thread read a --snapshot unknown", 1);
    let config = h.0.join(".macaron/local.json");
    let raw = fs::read(&config).unwrap();
    for (field, value) in [
        ("nativeProject", json!("other")),
        ("syncId", json!("other")),
        ("device", json!("forged")),
        ("target", json!(h.0.join(".macaron"))),
        ("inlineImages", json!([])),
        ("confirmMasked", json!(false)),
    ] {
        let mut c: Value = serde_json::from_slice(&raw).unwrap();
        c[field] = value;
        fs::write(&config, c.to_string()).unwrap();
        let before = files(&h.0);
        assert_eq!(h.run(&read, 1), denied);
        assert_eq!(files(&h.0), before);
    }
    fs::write(&config, raw).unwrap();
    mode(&config, 0o644);
    h.run(&read, 1);
    mode(&config, 0o600);
    for (p, bytes) in files(&h.0.join("local")) {
        assert!(!bytes.windows(32).any(|b| b == &original[..32]));
        assert!(!String::from_utf8_lossy(&bytes).contains("SYNTHETIC"));
        fs::write(p, "corrupt").unwrap()
    }
    let before = files(&h.0);
    h.run(&read, 1);
    assert_eq!(files(&h.0), before);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn cancel() {
    use std::{io::Write, process::Stdio};
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    h.host("second", &["a"]);
    let before = files(&h.0);
    let mut script = Command::new("/usr/bin/script");
    let line = r#""$BIN" backup --project sync; echo status=$?"#;
    #[cfg(target_os = "macos")]
    script.args(["-q", "/dev/null", "/bin/sh", "-c", line]);
    #[cfg(target_os = "linux")]
    script.args(["-qc", line, "/dev/null"]);
    h.mark("cli");
    let mut child = script
        .env_clear()
        .env("BIN", env!("CARGO_BIN_EXE_macaron"))
        .env("SHELL", "/bin/sh")
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"n\n").unwrap();
    let body = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(
        body.contains("已取消备份，未发布快照")
            && body.contains("status=1")
            && !body.contains("结果不明"),
        "{body}"
    );
    assert_eq!(files(&h.0), before);
}

#[test]
fn source_time_alone_does_not_publish() {
    let h = Home::new();
    h.host("first", &["a"]);
    let id = h.run(BACKUP, 0)["data"]["snapshotId"].clone();
    let host = h.0.join("archive.rpc");
    let script = fs::read_to_string(&host)
        .unwrap()
        .replace(r#""updatedAt":7"#, r#""updatedAt":8"#);
    assert!(script.contains(r#""updatedAt":8"#));
    fs::write(host, script).unwrap();
    let before = files(&h.0);
    assert_eq!(h.run(BACKUP, 0)["data"]["snapshotId"], id);
    assert_eq!(before, files(&h.0));
}

#[cfg(windows)]
#[test]
fn cancel() {
    use std::os::windows::{io::AsRawHandle, process::CommandExt};
    use windows_sys::Win32::System::{Console::*, Threading::CREATE_NO_WINDOW};
    // Allocate a private console in a disposable child, never write to the
    // invoking terminal or the developer's input queue.
    if std::env::var_os("MACARON_CANCEL_CONSOLE").is_none() {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "saving::cancel", "--nocapture"])
            .creation_flags(CREATE_NO_WINDOW)
            .env("MACARON_CANCEL_CONSOLE", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("cancel-verified"),
            "{out:?}"
        );
        return;
    }
    let h = Home::new();
    h.host("first", &["a"]);
    h.run(BACKUP, 0);
    h.host("second", &["a"]);
    let before = files(&h.0);
    // SAFETY: only a detached test process allocates this console.
    unsafe {
        FreeConsole();
    }
    assert_ne!(unsafe { AllocConsole() }, 0);
    let input = fs::File::options()
        .read(true)
        .write(true)
        .open("CONIN$")
        .unwrap();
    let events = (*b"n\r").map(|ch| INPUT_RECORD {
        EventType: KEY_EVENT as u16,
        Event: INPUT_RECORD_0 {
            KeyEvent: KEY_EVENT_RECORD {
                bKeyDown: 1,
                wRepeatCount: 1,
                wVirtualKeyCode: ch.to_ascii_uppercase().into(),
                uChar: KEY_EVENT_RECORD_0 {
                    UnicodeChar: ch.into(),
                },
                ..Default::default()
            },
        },
    });
    let mut count = 0;
    // SAFETY: valid console handle, live events array and count pointer.
    assert_ne!(
        unsafe { WriteConsoleInputW(input.as_raw_handle(), events.as_ptr(), 2, &mut count) },
        0
    );
    assert_eq!(count, 2);
    h.mark("cli");
    let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
        .env_clear()
        .env("HOME", &h.0)
        .env("PATH", &h.0)
        .env("CODEX_HOME", h.0.join("source"))
        .stdin(input)
        .args(BACKUP.split_whitespace())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let body = String::from_utf8(out.stderr).unwrap();
    assert!(
        body.contains("已取消备份，未发布快照") && !body.contains("结果不明"),
        "{body}"
    );
    assert_eq!(files(&h.0), before);
    println!("cancel-verified");
}
