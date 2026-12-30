use std::thread;
use std::time::Duration;

pub fn run(x: u64) -> String {
    let child = thread::spawn(move || {
        thread::park_timeout(Duration::from_millis(x));
        3
    });
    format!("{}", child.join().unwrap())
}
