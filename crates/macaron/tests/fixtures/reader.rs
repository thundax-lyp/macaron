pub fn reader() -> &'static str {
    static BIN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BIN.get_or_init(|| {
        std::path::Path::new(env!("CARGO_BIN_EXE_macaron"))
            .parent()
            .unwrap()
            .join("examples")
            .join(format!("macaron{}", std::env::consts::EXE_SUFFIX))
            .to_str()
            .unwrap()
            .into()
    })
}
