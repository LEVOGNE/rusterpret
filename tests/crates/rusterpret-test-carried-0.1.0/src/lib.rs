pub fn carried() -> &'static str {
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/carried.txt"))
}
