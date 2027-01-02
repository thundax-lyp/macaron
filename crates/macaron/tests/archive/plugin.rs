use super::*;

const SKILL: &str =
    include_str!("../../../../plugins/macaron-session-sync/skills/session-sync/SKILL.md");

#[test]
fn installed_cli_is_entry_local() {
    let h = Home::new();
    h.host("clean", &["a"]);
    let saved = h.run(BACKUP, 0);
    remove_host(&h.0);
    let read = format!(
        "thread read a --snapshot {}",
        saved["data"]["snapshotId"].as_str().unwrap()
    );
    let original = h.run(&read, 0);
    let good = h.0.join("安装 目录");
    let bad = h.0.join("other");
    for dir in [&good, &bad] {
        fs::create_dir(dir).unwrap();
    }
    symlink(env!("CARGO_BIN_EXE_macaron"), good.join("macaron")).unwrap();
    let wrong = bad.join("macaron");
    let script = SKILL
        .split_once("```sh\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let invoke = |first: &Path, selected: &str| {
        Command::new("/bin/sh")
            .env_clear()
            .env("HOME", &h.0)
            .env("CODEX_HOME", h.0.join("source"))
            .env(
                "PATH",
                format!("{}:{}:/usr/bin:/bin", first.display(), good.display()),
            )
            .current_dir(&h.0)
            .args(["-c", script, "skill", selected, "doctor"])
            .output()
            .unwrap()
    };
    for response in [
        r#"{"schemaVersion":2,"success":true,"data":{"version":"1.0.0"}}"#,
        "invalid",
    ] {
        fs::write(
            &wrong,
            format!("#!/bin/sh\necho \"$*\" >> calls\necho '{response}'\n"),
        )
        .unwrap();
        mode(&wrong, 0o700);
        let out = invoke(&bad, "");
        assert_eq!(out.status.code(), Some(78));
        assert_eq!(
            fs::read_to_string(h.0.join("calls")).unwrap(),
            "--version --json\n"
        );
        fs::remove_file(h.0.join("calls")).unwrap();
        assert_eq!(h.run(&read, 0), original);
    }
    for selected in ["", good.join("macaron").to_str().unwrap()] {
        let out = invoke(if selected.is_empty() { &good } else { &bad }, selected);
        assert_eq!(out.status.code(), Some(1));
        let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(reply["success"], false);
        assert_eq!(reply["schemaVersion"], 1);
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .contains(env!("CARGO_PKG_VERSION")));
        assert!(!h.0.join("calls").exists());
    }

    // A successful probe switches either the selected symlink or its resolved file.
    for replaced in ["macaron", "target"] {
        fs::remove_file(&wrong).unwrap();
        let target = bad.join("target");
        fs::write(
            &target,
            format!(
                r#"#!/bin/sh
echo "$*" >> calls
/bin/mv -f other/new other/{replaced} || exit 1
echo '{{"schemaVersion":1,"success":true,"data":{{"version":"1.0.0"}}}}'
"#
            ),
        )
        .unwrap();
        mode(&target, 0o700);
        let new = bad.join("new");
        fs::write(&new, "#!/bin/sh\necho replacement \"$*\" >> calls\n").unwrap();
        mode(&new, 0o700);
        symlink(&target, &wrong).unwrap();
        let out = invoke(&bad, "");
        assert!(!new.exists());
        assert_eq!(
            fs::read_to_string(h.0.join("calls")).unwrap(),
            "--version --json\n"
        );
        assert_eq!(out.status.code(), Some(78));
        assert_eq!(h.run(&read, 0), original);
        fs::remove_file(h.0.join("calls")).unwrap();
    }
}
