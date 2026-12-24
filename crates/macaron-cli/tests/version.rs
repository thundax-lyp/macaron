use std::process::Command;

#[test]
fn version_output_survives_rejected_command() {
    let run = |arg| {
        Command::new(env!("CARGO_BIN_EXE_macaron"))
            .arg(arg)
            .output()
            .unwrap()
    };
    for flag in ["-V", "--version"] {
        let rejected = run("--invalid");
        assert_eq!(rejected.status.code(), Some(2));
        assert!(rejected.stdout.is_empty());
        let output = run(flag);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(
            output.stdout,
            concat!("macaron ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
        );
    }
}
