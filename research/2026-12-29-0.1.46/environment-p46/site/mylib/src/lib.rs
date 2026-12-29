pub fn asked() -> String {
    format!("{:?}", option_env!("RUST_TARGET_PATH"))
}
