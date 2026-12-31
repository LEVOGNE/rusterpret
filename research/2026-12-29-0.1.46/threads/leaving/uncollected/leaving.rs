use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static DONE: AtomicBool = AtomicBool::new(false);

struct Last(Cell<&'static str>);

impl Drop for Last {
    fn drop(&mut self) {
        eprintln!("closed {} in {:?}", self.0.get(), thread::current().name());
    }
}

struct Told;

impl Drop for Told {
    fn drop(&mut self) {
        DONE.store(true, Ordering::SeqCst);
    }
}

thread_local! {
    static LAST: Last = const { Last(Cell::new("unset")) };
}

pub fn run(x: i32) -> i32 {
    print!("before");
    LAST.with(|last| last.0.set("first"));
    match x {
        1 => {
            thread::Builder::new()
                .name(String::from("child"))
                .spawn(|| {
                    LAST.with(|last| last.0.set("child"));
                    print!(" child wrote");
                    let _told = Told;
                    panic!("the child gave up");
                })
                .unwrap();
            while !DONE.load(Ordering::SeqCst) {
                thread::yield_now();
            }
        }
        2 => {
            let child = thread::Builder::new()
                .name(String::from("child"))
                .spawn(|| {
                    LAST.with(|last| last.0.set("child"));
                    print!(" child wrote");
                    std::process::abort()
                })
                .unwrap();
            let _ = child.join();
            println!(" after the join");
        }
        _ => {}
    }
    x
}
