use std::thread;
use std::time::{Duration, Instant};

pub fn run() -> String {
    let began = Instant::now();
    let first = thread::spawn(|| {
        thread::sleep(Duration::from_millis(600));
        1
    });
    let second = thread::spawn(|| {
        thread::sleep(Duration::from_millis(600));
        2
    });
    let sum = first.join().unwrap_or(0) + second.join().unwrap_or(0);
    let took = began.elapsed();
    format!(
        "{sum} {} {}",
        took >= Duration::from_millis(600),
        took < Duration::from_millis(1100)
    )
}
