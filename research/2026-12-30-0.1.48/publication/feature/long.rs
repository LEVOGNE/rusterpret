use std::thread;
use std::time::Duration;

pub fn run() -> String {
    thread::sleep(Duration::from_secs(11));
    String::from("slept")
}
