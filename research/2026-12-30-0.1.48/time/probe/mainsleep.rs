use std::thread;
use std::time::{Duration, Instant};

pub fn run(x: u64) -> String {
    let began = Instant::now();
    thread::sleep(Duration::from_millis(x));
    format!("{}", began.elapsed() >= Duration::from_millis(x))
}
