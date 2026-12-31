use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;

static READY: AtomicBool = AtomicBool::new(false);
static ASKED: Mutex<(bool, bool)> = Mutex::new((false, false));
static TURN: Condvar = Condvar::new();

struct Last {
    name: Cell<&'static str>,
    asks: Cell<bool>,
}

impl Drop for Last {
    fn drop(&mut self) {
        eprintln!(
            "closed {} in {:?}",
            self.name.get(),
            thread::current().name()
        );
        if self.asks.get() {
            let mut asked = ASKED.lock().unwrap();
            asked.0 = true;
            TURN.notify_all();
            while !asked.1 {
                asked = TURN.wait(asked).unwrap();
            }
            eprintln!("the sibling answered");
        }
    }
}

thread_local! {
    static LAST: Last = const {
        Last {
            name: Cell::new("unset"),
            asks: Cell::new(false),
        }
    };
}

struct Leaving;

impl Leaving {
    fn marked(name: &'static str, asks: bool) {
        LAST.with(|last| {
            last.name.set(name);
            last.asks.set(asks);
        });
    }

    fn left(name: &'static str, asks: bool) -> ! {
        Self::marked(name, asks);
        print!(" {name} wrote");
        std::process::exit(3)
    }

    fn started(name: &str, body: impl FnOnce() + Send + 'static) -> thread::JoinHandle<()> {
        thread::Builder::new()
            .name(String::from(name))
            .spawn(body)
            .unwrap()
    }

    fn awaited() {
        while !READY.load(Ordering::SeqCst) {
            thread::yield_now();
        }
    }

    fn sibling() {
        Self::started("sibling", || {
            let mut asked = ASKED.lock().unwrap();
            READY.store(true, Ordering::SeqCst);
            while !asked.0 {
                asked = TURN.wait(asked).unwrap();
            }
            asked.1 = true;
            eprintln!("the sibling ran");
            TURN.notify_all();
        });
        Self::awaited();
    }
}

pub fn run(x: i32) -> i32 {
    print!("before");
    Leaving::marked("first", false);
    match x {
        1 => {
            let child = Leaving::started("child", || Leaving::left("child", false));
            let _ = child.join();
            println!(" after the join");
        }
        2 => {
            Leaving::started("child", || {
                Leaving::marked("child", false);
                READY.store(true, Ordering::SeqCst);
                loop {
                    thread::park();
                }
            });
            Leaving::awaited();
            Leaving::left("first", false)
        }
        3 => {
            let child = Leaving::started("child", || {
                Leaving::marked("child", false);
                let inner = Leaving::started("grandchild", || Leaving::left("grandchild", false));
                let _ = inner.join();
                eprintln!("after the inner join");
            });
            let _ = child.join();
            println!(" after the join");
        }
        4 => {
            Leaving::sibling();
            let child = Leaving::started("child", || Leaving::left("child", true));
            let _ = child.join();
            println!(" after the join");
        }
        5 => {
            Leaving::sibling();
            Leaving::left("first", true)
        }
        _ => {}
    }
    x
}
