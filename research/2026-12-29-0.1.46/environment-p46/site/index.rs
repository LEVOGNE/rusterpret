pub fn run() -> String {
    format!("crate {} page {:?}", mylib::asked(), option_env!("RUST_TARGET_PATH"))
}
