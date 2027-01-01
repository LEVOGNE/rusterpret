use std::time::{Duration, Instant};

pub fn run(x: i32) -> String {
    let started = Instant::now();
    std::thread::park_timeout(Duration::from_secs(x as u64));
    format!("returned {} ms", started.elapsed().as_millis())
}
