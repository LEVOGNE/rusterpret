use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn run(x: u64) -> String {
    let (sender, receiver) = mpsc::channel::<u64>();
    let child = thread::spawn(move || {
        sender.send(x).unwrap();
    });
    let first = receiver.recv_timeout(Duration::from_millis(200));
    child.join().unwrap();
    let second = receiver.recv_timeout(Duration::from_millis(x));
    format!("{:?} {:?}", first, second)
}
