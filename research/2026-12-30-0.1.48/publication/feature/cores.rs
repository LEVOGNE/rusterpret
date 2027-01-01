use std::thread;

pub fn run() -> String {
    match thread::available_parallelism() {
        Ok(count) => format!("ok {}", count.get() >= 1),
        Err(error) => format!("error {error}"),
    }
}
