pub fn run() -> i32 {
    match strsim::hamming("café", "Kanu") {
        Ok(distance) => distance as i32,
        Err(_) => -1,
    }
}
