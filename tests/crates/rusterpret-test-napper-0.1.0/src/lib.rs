use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

pub struct Napper;

impl Napper {
    pub fn napped(millis: u64) -> String {
        let span = Duration::from_millis(millis);
        let began = Instant::now();
        thread::sleep(span);
        let slept = began.elapsed() >= span;
        let (sender, receiver) = mpsc::channel::<u64>();
        let late = receiver.recv_timeout(span);
        let child = thread::spawn(move || {
            thread::sleep(span);
            sender.send(millis + 1).is_ok()
        });
        let sent = receiver.recv_timeout(Duration::from_secs(3600));
        let joined = child.join().unwrap_or(false);
        format!("{slept} {late:?} {sent:?} {joined} {}", began.elapsed() >= span * 3)
    }
}
