use std::thread;

pub fn run(x: i32) -> i32 {
    for round in 0..40 {
        drop(thread::spawn(move || round));
        if x == 1 {
            thread::yield_now();
        }
    }
    x
}
