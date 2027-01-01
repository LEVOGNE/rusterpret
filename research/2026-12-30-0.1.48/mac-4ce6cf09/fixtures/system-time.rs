pub fn run(x: i32) -> String {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .is_ok_and(|since_epoch| since_epoch.as_secs().abs_diff(x as u64) <= 10)
        .to_string()
}
