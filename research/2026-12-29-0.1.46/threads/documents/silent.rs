use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub fn run(x: i32) -> i32 {
    let flag = Arc::new(AtomicBool::new(false));
    let setter = Arc::clone(&flag);
    thread::spawn(move || setter.store(true, Ordering::SeqCst));
    while !flag.load(Ordering::SeqCst) {
        if x == 1 {
            std::hint::spin_loop();
        }
    }
    x
}
