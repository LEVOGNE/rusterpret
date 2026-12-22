pub fn value() -> &'static str {
    let async = env!("CARGO_PKG_VERSION");
    async
}
