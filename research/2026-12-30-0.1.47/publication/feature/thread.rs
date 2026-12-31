use std::sync::{Arc, Mutex};

pub fn run() -> i32 {
    let total = Arc::new(Mutex::new(0));
    let started: Vec<_> = (1..=4)
        .map(|number| {
            let total = Arc::clone(&total);
            std::thread::spawn(move || {
                *total.lock().unwrap() += number * 10;
            })
        })
        .collect();
    for thread in started {
        thread.join().unwrap();
    }
    *total.lock().unwrap()
}
