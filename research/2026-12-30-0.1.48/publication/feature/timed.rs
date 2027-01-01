use std::sync::mpsc;
use std::time::{Duration, Instant};

pub fn run() -> String {
    let (_sender, receiver) = mpsc::channel::<i32>();
    let began = Instant::now();
    let answer = receiver.recv_timeout(Duration::from_millis(300));
    format!("{answer:?} {}", began.elapsed() >= Duration::from_millis(300))
}
