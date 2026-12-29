use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static SHARED: Mutex<i32> = Mutex::new(0);
static HOLDS: AtomicBool = AtomicBool::new(false);

struct Last(&'static str);

impl Drop for Last {
    fn drop(&mut self) {
        eprintln!("closing {}", self.0);
        let held = SHARED.lock().map(|guard| *guard).unwrap_or(-1);
        eprintln!("closed {} {held}", self.0);
    }
}

thread_local! {
    static LAST: Last = const { Last("local") };
}

pub fn run(x: i32) -> i32 {
    HOLDS.store(false, Ordering::SeqCst);
    *SHARED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
    print!("before");
    match x / 10 {
        1 => {
            thread::spawn(|| {
                let mut out = std::io::stdout().lock();
                let _ = write!(out, " held");
                HOLDS.store(true, Ordering::SeqCst);
                thread::park();
            });
        }
        2 => {
            LAST.with(|_| ());
            thread::spawn(|| {
                let mut guard = SHARED.lock().unwrap();
                *guard += 1;
                HOLDS.store(true, Ordering::SeqCst);
                thread::park();
            });
        }
        _ => {
            LAST.with(|_| ());
        }
    }
    while x >= 10 && !HOLDS.load(Ordering::SeqCst) {
        thread::yield_now();
    }
    match x % 10 {
        1 => panic!("gave up"),
        2 => std::process::exit(3),
        3 => {
            let _own = Last("own");
            panic!("gave up with a value")
        }
        _ => x,
    }
}
