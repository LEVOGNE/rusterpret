use std::any::Any;
use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Noted(Log, &'static str);

impl Drop for Noted {
    fn drop(&mut self) {
        let state = if std::thread::panicking() {
            "unwinding"
        } else {
            "leaving"
        };
        self.0.borrow_mut().push(format!("{} {state}", self.1));
    }
}

struct Calm(Log);

impl Drop for Calm {
    fn drop(&mut self) {
        let quiet = panic::catch_unwind(|| panic!("inside a destructor"));
        self.0.borrow_mut().push(format!("calm {}", quiet.is_err()));
    }
}

fn inner(log: &Log, x: i32) -> i32 {
    let _calm = Calm(Rc::clone(log));
    let _guard = Noted(Rc::clone(log), "inner");
    let values = vec![1, 2, 3];
    match x.rem_euclid(6) {
        0 => panic!("plain text"),
        1 => panic!("formatted {x}"),
        2 => values[x.unsigned_abs() as usize % 7 + 3],
        3 => panic::panic_any(x),
        4 => i32::MAX - 6 + x.rem_euclid(13),
        _ => x / 2,
    }
}

fn outer(log: &Log, x: i32) -> i32 {
    let _first = Noted(Rc::clone(log), "first");
    let boxed = Box::new(Noted(Rc::clone(log), "boxed"));
    let value = inner(log, x);
    drop(boxed);
    let _second = Noted(Rc::clone(log), "second");
    value + 1
}

fn describe(result: Result<i32, Box<dyn Any + Send>>) -> String {
    match result {
        Ok(value) => format!("ok {value}"),
        Err(payload) => {
            if let Some(text) = payload.downcast_ref::<&str>() {
                format!("str {text}")
            } else if let Some(text) = payload.downcast_ref::<String>() {
                format!("string {text}")
            } else if let Some(number) = payload.downcast_ref::<i32>() {
                format!("number {number}")
            } else {
                String::from("other")
            }
        }
    }
}

pub fn run(x: i32) -> String {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let first = panic::catch_unwind(AssertUnwindSafe(|| outer(&log, x)));
    let again = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = Noted(Rc::clone(&log), "again");
        match panic::catch_unwind(AssertUnwindSafe(|| inner(&log, x.wrapping_add(1)))) {
            Ok(value) => value,
            Err(payload) => panic::resume_unwind(payload),
        }
    }));
    format!(
        "{} | {} | {:?} | {}",
        describe(first),
        describe(again),
        log.borrow(),
        std::thread::panicking()
    )
}
