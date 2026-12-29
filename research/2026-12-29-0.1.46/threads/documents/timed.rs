use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

pub fn run(x: i32) -> String {
    match x {
        0 => {
            thread::sleep(Duration::from_millis(1));
            String::from("slept")
        }
        1 => {
            let (sender, receiver) = mpsc::channel::<i32>();
            let answer = receiver.recv_timeout(Duration::from_millis(1));
            drop(sender);
            format!("{answer:?}")
        }
        2 => {
            let pair = Arc::new((Mutex::new(false), Condvar::new()));
            let guard = pair.0.lock().unwrap();
            let (guard, timed) = pair.1.wait_timeout(guard, Duration::from_millis(1)).unwrap();
            format!("{} {}", *guard, timed.timed_out())
        }
        3 => {
            let handle = thread::spawn(|| 5);
            let before = handle.is_finished();
            thread::yield_now();
            let after = handle.is_finished();
            format!("{before} {after} {:?}", handle.join().ok())
        }
        _ => format!("{:?}", thread::available_parallelism().map(|n| n.get()).ok()),
    }
}
