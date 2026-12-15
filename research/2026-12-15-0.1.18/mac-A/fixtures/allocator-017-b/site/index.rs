pub fn run() -> String {
    let big = vec![0u8; 12345];
    format!("{} {}", big.len(), probe_alloc::seen())
}
