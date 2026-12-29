use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread;

struct Stuck;

impl Stuck {
    fn twice(x: i32) -> String {
        let kept = Mutex::new(x);
        let first = kept.lock();
        let second = kept.lock();
        format!("{} {}", first.is_ok(), second.is_ok())
    }

    fn crossed(x: i32) -> String {
        let pair = Arc::new((Mutex::new(x), Mutex::new(x), Barrier::new(2)));
        let other = Arc::clone(&pair);
        let handle = thread::spawn(move || {
            let second = other.1.lock();
            other.2.wait();
            let first = other.0.lock();
            first.is_ok() && second.is_ok()
        });
        let first = pair.0.lock();
        pair.2.wait();
        let second = pair.1.lock();
        let both = first.is_ok() && second.is_ok();
        drop((first, second));
        format!("{both} {:?}", handle.join().ok())
    }

    fn unsignalled(x: i32) -> String {
        let pair = (Mutex::new(x), Condvar::new());
        let held = pair.0.lock();
        let woken = held.map(|held| pair.1.wait(held).is_ok());
        format!("{woken:?}")
    }

    fn unsent(x: i32) -> String {
        let (sender, receiver) = mpsc::channel::<i32>();
        let handle = thread::spawn(move || receiver.recv().unwrap_or(x));
        let joined = handle.join().ok();
        drop(sender);
        format!("{joined:?}")
    }
}

pub fn run(case: i32, x: i32) -> String {
    match case {
        0 => Stuck::twice(x),
        1 => Stuck::crossed(x),
        2 => Stuck::unsignalled(x),
        3 => Stuck::unsent(x),
        _ => String::from("no such case"),
    }
}
