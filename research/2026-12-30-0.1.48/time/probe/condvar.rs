use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

pub fn run(x: u64) -> String {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let other = Arc::clone(&pair);
    let child = thread::spawn(move || {
        *other.0.lock().unwrap() = true;
        other.1.notify_one();
    });
    let (lock, signal) = &*pair;
    let (guard, waited) = signal
        .wait_timeout_while(lock.lock().unwrap(), Duration::from_millis(200 + x), |ready| !*ready)
        .unwrap();
    let seen = *guard;
    drop(guard);
    child.join().unwrap();
    let (_held, late) = signal.wait_timeout(lock.lock().unwrap(), Duration::from_millis(x)).unwrap();
    format!("{} {} {}", seen, waited.timed_out(), late.timed_out())
}
