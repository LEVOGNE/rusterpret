use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

struct Lingers;

impl Lingers {
    fn parked(millis: u64) -> String {
        let began = Instant::now();
        thread::park_timeout(Duration::from_millis(millis));
        format!("returned {}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn received(millis: u64, sent: bool) -> String {
        let (sender, receiver) = mpsc::channel::<u64>();
        if sent {
            sender.send(millis).expect("the receiver lives");
        }
        let began = Instant::now();
        let got = receiver.recv_timeout(Duration::from_millis(millis));
        let waited = sent || began.elapsed() >= Duration::from_millis(millis);
        drop(sender);
        format!("{got:?} {waited}")
    }

    fn unparked(millis: u64) -> String {
        thread::current().unpark();
        thread::park_timeout(Duration::from_millis(millis));
        String::from("returned")
    }
}

pub fn run(case: i32, x: u64) -> String {
    match case {
        0 => Lingers::parked(x),
        1 => Lingers::received(x, false),
        2 => Lingers::received(x, true),
        3 => Lingers::unparked(x),
        _ => String::from("no case"),
    }
}
