pub fn run() -> String {
    format!("{:?}", option_env!("RUSTC_ICE"))
}
