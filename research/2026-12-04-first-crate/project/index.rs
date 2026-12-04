pub fn run() -> i32 {
    match strsim::hamming("café", "cafe") {
        Ok(distance) => distance as i32,
        Err(_) => -1,
    }
}
