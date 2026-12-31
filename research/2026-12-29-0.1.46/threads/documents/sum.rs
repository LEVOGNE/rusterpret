use std::sync::{Arc, Mutex};
use std::thread;

pub fn run(x: u64) -> u64 {
    let sum = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (1..=4)
        .map(|part| {
            let sum = Arc::clone(&sum);
            thread::spawn(move || *sum.lock().unwrap() += part * x)
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    *sum.lock().unwrap()
}
