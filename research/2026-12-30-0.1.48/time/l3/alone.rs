use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub fn run(x: u64, lock: bool) -> String {
    thread::spawn(|| thread::sleep(Duration::from_secs(3600)));
    let began = Instant::now();
    if lock {
        let held = Arc::new(Mutex::new(0u64));
        let other = Arc::clone(&held);
        thread::spawn(move || {
            let _guard = other.lock();
            thread::park();
        });
        thread::sleep(Duration::from_millis(x));
        let _second = held.lock();
        return String::from("never");
    }
    let mut turns = 0;
    while turns < x {
        turns += 1;
        thread::yield_now();
    }
    format!("{turns} turns alone beside a sleeper in {:?}", began.elapsed())
}
