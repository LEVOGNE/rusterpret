pub fn run(x: u64) -> String {
    match std::thread::available_parallelism() {
        Ok(count) => format!("{} {}", count.get() >= 1, x),
        Err(error) => format!("error {error}"),
    }
}
