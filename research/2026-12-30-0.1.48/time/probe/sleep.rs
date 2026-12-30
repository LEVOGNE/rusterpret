use std::thread;
use std::time::{Duration, Instant};

pub fn run(x: u64) -> String {
    let began = Instant::now();
    let child = thread::spawn(move || {
        thread::sleep(Duration::from_millis(x));
        7
    });
    let got = child.join().unwrap();
    format!("{} {}", got, began.elapsed() >= Duration::from_millis(x))
}
