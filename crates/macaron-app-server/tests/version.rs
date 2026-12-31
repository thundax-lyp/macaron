#[test]
fn server_uses_shared_version_format() {
    let expected = concat!("macaron-app-server ", env!("CARGO_PKG_VERSION"));
    for _ in 0..2 {
        assert_eq!(macaron_app_server::version_line(), expected);
    }
}

#[test]
fn invalid_names_do_not_affect_later_calls() {
    for invalid in ["", "two words", "server\n"] {
        assert_eq!(macaron_runtime::version_line(invalid), None);
    }
    assert_eq!(
        macaron_runtime::version_line("sample").unwrap(),
        concat!("sample ", env!("CARGO_PKG_VERSION"))
    );
}
