use macaron_cli::run;
use std::{fs, process::Command};

fn check(line: &str, ok: bool) {
    let mut calls = 0;
    let args: Vec<_> = line.split(' ').collect();
    let code = run(&args, |r| {
        calls += 1;
        assert!(line.starts_with(r.command));
        if r.command == "sync" {
            assert_eq!(r.options["project"], ["p", "q"]);
            assert_eq!(r.options["from"], ["d"]);
        }
        if r.command == "restore" {
            assert_eq!(r.mappings.len(), 2)
        }
        Ok(())
    });
    assert_eq!((code, calls), if ok { (0, 1) } else { (2, 0) }, "{line}");
}

#[test]
fn leaves() {
    let samples = "setup --storage local --path /a --dry-run
server --port 65535
backup --thread t --output out --redaction original --confirm a=b --confirm c=d
restore --project p --from d --map p a b --map p a b --map q=c --include-archived
init --project p --from d --confirm id=initialize
sync --project p --project q --project p --from d --from d --non-interactive
status --offline
diff --from d --project p --limit 1
verify --snapshot s --thread t
doctor
inspect --project p --cursor c
repair --project p --dry-run
device list --limit 100
project list --source archive
project bind p --map a b --map c d
project archive p
project unarchive p
snapshot list --since 2024-02-29 --until 2025-01-01 --from d --project p
thread analyze summarize --material {}
thread create sync --confirm model=send
thread trust-origin digest --confirm origin=trust
thread list --title x --project p --since 2024-01-01
thread read t --revision v --snapshot s
thread search x --until 2024-01-01 --project p
thread occurrences t x --revision v --from d --since 2024-01-01
thread turns t --cursor c --revision v --source archive
thread items t u --asset ref --revision v";
    assert_eq!(samples.lines().count(), 27);
    for line in samples.lines() {
        check(line, true);
        check(&format!("{line} --unknown"), false);
        if !line.starts_with("server") {
            check(&format!("{line} --json"), true)
        }
    }
    for line in "setup
setup --credentials
setup --storage git --repository https://example.org/r --branch main --credentials
setup --storage git --repository file:///private/test.git
setup --storage s3 --bucket b --region r --endpoint https://example.org --prefix p
setup --include-groups true --include-pins false --confirm a=b
setup --authorize-device 00000000-0000-4000-8000-000000000001 --exclude-device 00000000-0000-4000-8000-000000000001
project bind p a b".lines(){check(line,true)}
}

#[test]
fn rejected_before_dispatch() {
    for line in "unknown
project
backup --project
backup --project --json
backup --project  --json
backup --thread t --thread t
backup --thread t --project p
backup --redaction raw
restore --project p --thread t
restore --source a --snapshot s
restore --map p a
restore --map p a b --map p a c
restore --source .codex/sessions
init --project p --project q
init --dry-run --confirm id=initialize
init --recover-thread t
sync --thread t
sync --snapshot s
sync --source a
sync --confirm id
sync --confirm a=b --dry-run
sync --non-interactive --confirm a=b
status --confirm a=b
diff --limit 0
verify --project p --thread t
doctor --dry-run
inspect --limit 101
repair --from d
device list --limit 5 --limit 6
project list --source x --from d
project bind p
project bind p a --map b c
project bind p --map a b --map a c
project archive
project unarchive p q
snapshot list --since 2025-02-29
thread list --until 2024-1-1
thread list --since 2024-01-01T00:00:00
thread list --since 2024-01-01T00:00:00Z --until 2024-01-01T01:00:00+01:00
thread search  --json
thread occurrences t
thread turns t --snapshot s --from d
thread read t --cursor c
thread turns a --limit 0
thread turns -a
thread turns --
thread turns a --
thread items a t --
thread turns -- -a --json
thread items a t --limit 101
thread items a t --asset x --cursor y
thread items a
thread items a -t
thread items -- a
thread items -- a -t --json
thread items --snapshot -- a -t
thread items t u --asset ref --limit 1
thread items t u --asset ../file
thread items t u --since 2020-01-01
setup --storage git --repository https://host:bad/path
setup --storage git --repository file://server/test.git
setup --storage git --repository file:////host/test.git
setup --storage git --repository file:///tmp/../test.git
setup --storage git --repository file:///tmp/test.git?secret
setup --storage git --repository file:///tmp/a@b.git
setup --storage git --repository file:///tmp/test.git#fragment
server --port 0
server --port 65536
server --json
setup --storage git --repository https://user:secret@example.org
setup --storage local --path p --bucket b
setup --storage s3 --bucket b
setup --include-pins yes
setup --storage local --path /a --encrypted true --dry-run
snapshot list --unlock
setup --credentials --vault-action remember
setup --storage local --path /a --credentials --vault-action forget --non-interactive
setup --storage local --path /a --vault-action remember
setup --storage local --path /a --credentials --vault-action unknown
backup --project p --non-interactive --unlock
setup --credentials --dry-run
setup --credentials --confirm a=b
setup --credentials --non-interactive
setup --authorize-device x
setup --include-device 00000000-0000-4000-8000-000000000001 --exclude-device 00000000-0000-4000-8000-000000000001
--version --bad
--json --json".lines(){check(line,false)}
}

#[cfg(windows)]
#[path = "../../tests/windows_links.rs"]
mod windows_links;

#[test]
fn isolated_binary_preserves_vault_and_redacts_errors() {
    let home = std::env::temp_dir().join(format!("macaron-f06-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let vault = home.join("SECRET");
    fs::create_dir(&vault).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&vault, home.join("alias")).unwrap();
    #[cfg(windows)]
    windows_links::link_dir(&vault, home.join("alias")).unwrap();
    let protected = vault.join("protected");
    fs::write(&protected, "unchanged").unwrap();
    // Unix children use New York across the DST change. Windows uses the system zone
    // regardless of TZ, so compare each local midnight with its explicit UTC instant.
    #[cfg(not(windows))]
    let (start, end) = ("2024-03-10T05:00:00Z", "2024-03-11T04:00:00Z");
    #[cfg(windows)]
    let (start, end) = {
        use chrono::{Local, TimeZone};
        let midnight = |day| {
            Local
                .with_ymd_and_hms(2024, 3, day, 0, 0, 0)
                .single()
                .unwrap()
                .to_utc()
                .to_rfc3339()
        };
        (midnight(10), midnight(11))
    };
    let valid = format!("thread list --since 2024-03-10 --until {end} --json");
    let empty_end = format!("thread list --since 2024-03-11 --until {end} --json");
    let empty_start = format!("thread list --since 2024-03-10 --until {start} --json");
    for (line, code) in [
        ("--version --json", 0),
        (
            "setup --storage git --repository https://host/r?signature=SECRET --json",
            2,
        ),
        ("sync --source SECRET --json", 2),
        ("backup --output SECRET/protected --json", 1),
        ("restore --source SECRET/protected --json", 2),
        ("restore --source ./SECRET --json", 2),
        ("restore --source other/../SECRET/missing --json", 2),
        ("restore --source alias/protected --json", 2),
        ("restore --source SECRET-other --json", 1),
        (valid.as_str(), 1),
        (empty_end.as_str(), 2),
        (empty_start.as_str(), 2),
        ("thread --help", 0),
        ("thread items -h", 0),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_macaron"))
            .current_dir(&home)
            .env("CODEX_HOME", &vault)
            .env("TZ", "America/New_York")
            .args(line.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{line}");
        assert!(out.stderr.is_empty());
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains("SECRET"));
        if line.ends_with("--json") {
            let obj: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(obj["schemaVersion"], 1);
            assert_eq!(obj["success"], code == 0);
            if code == 0 {
                assert_eq!(obj["data"]["version"], env!("CARGO_PKG_VERSION"))
            } else {
                assert!(obj["error"].is_string())
            }
        } else {
            assert!(text.contains("thread items"))
        }
    }
    let count = 2; // The isolated home contains the vault and its alias on every OS.
    assert_eq!(fs::read_dir(&home).unwrap().count(), count);
    assert_eq!(fs::read_to_string(&protected).unwrap(), "unchanged");
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn thread_read_separator() {
    check("thread read --snapshot s -- -a", true);
    check("thread search -- -a", true);
    check("thread search -- --json", true);
    for line in [
        "thread read -a",
        "thread read --",
        "thread read a --",
        "thread read -- a --json",
        "thread read --snapshot -- -a",
        "thread search -- -a b",
    ] {
        check(line, false);
    }
}

// Identical policy on macOS, Linux and Windows, using native absolute paths.
#[test]
fn explicit_uploads() {
    let path = if cfg!(windows) {
        r"C:\fixture.png"
    } else {
        "/fixture.png"
    };
    let valid = format!("backup --project p --redaction original --allow-image {path}");
    check(&format!("{valid} --allow-image {path}.png"), true);
    for suffix in [
        "--offline-read grant",
        "--output x",
        "--dry-run",
        "--project q",
        "--allow-image relative.png",
    ] {
        check(&format!("{valid} {suffix}"), false)
    }
    for prefix in [
        "restore --thread t",
        "setup",
        "backup --project p",
        "backup --project p --redaction mask",
        "backup --thread t --redaction original",
    ] {
        check(&format!("{prefix} --allow-image {path}"), false)
    }
}

#[test]
fn fixed_read_constraints_are_single_use() {
    let device = "10000000-0000-4000-8000-000000000001";
    for cmd in ["thread read a", "thread turns a", "thread items a t"] {
        let line = format!("{cmd} --snapshot s --dataset=-set --project=-p --from {device}");
        check(&line, true);
        for duplicate in [
            "--dataset=-set",
            "--project=-p",
            &format!("--from {device}"),
        ] {
            check(&format!("{line} {duplicate}"), false);
        }
        check(
            &format!("{cmd} --snapshot s --project p --project p"),
            false,
        );
        check(&format!("{cmd} --snapshot s --dataset="), false);
    }
}

#[test]
fn sync_recovery_requires_one_project_before_dispatch() {
    let id = "00000000-0000-4000-8000-000000000001";
    for (args, expected) in [
        ("--project p --recover-thread", true),
        ("--project p --project p --recover-thread", true),
        ("--project p --project q --recover-thread", false),
        ("--project p --dry-run --recover-thread", false),
        ("--recover-thread", false),
    ] {
        let line = format!("sync {args} {id}");
        let mut calls = 0;
        let code = run(&line.split_whitespace().collect::<Vec<_>>(), |_| {
            calls += 1;
            Ok(())
        });
        assert_eq!(
            (code, calls),
            if expected { (0, 1) } else { (2, 0) },
            "{line}"
        );
    }
}
