use std::thread;
use std::time::{Duration, Instant};

pub fn run(x: u64, alone: bool) -> String {
    let began = Instant::now();
    let mut turns = 0u64;
    if alone {
        while turns < x {
            turns += 1;
            thread::yield_now();
        }
        return format!("{turns} turns alone in {:?}", began.elapsed());
    }
    let handles: Vec<thread::JoinHandle<()>> = (0..25)
        .map(|_| thread::spawn(move || thread::sleep(Duration::from_millis(x))))
        .collect();
    while !handles.iter().all(|handle| handle.is_finished()) {
        turns += 1;
        thread::yield_now();
    }
    format!("{turns} turns in {:?}", began.elapsed())
}
