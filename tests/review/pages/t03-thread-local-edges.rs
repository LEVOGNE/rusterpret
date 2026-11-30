use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;

struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        println!("farewell {}", self.0);
    }
}

struct SelfAccess(&'static str);
impl Drop for SelfAccess {
    fn drop(&mut self) {
        let again = SELF.try_with(|s| s.borrow().is_some());
        println!("{} accesses itself: {:?}", self.0, again.map_err(|e| e.to_string()));
    }
}

struct UsesKeyInDrop;
impl Drop for UsesKeyInDrop {
    fn drop(&mut self) {
        TRACE.with_borrow_mut(|t| t.push("local dropped"));
        println!("trace is {:?}", TRACE.with_borrow(|t| t.clone()));
    }
}

struct HardAccess(&'static str);
impl Drop for HardAccess {
    fn drop(&mut self) {
        println!("{} goes", self.0);
        let caught = panic::catch_unwind(|| GONE.with(|g| g.0.len()));
        println!("hard access caught: {}", caught.is_err());
    }
}

thread_local! {
    static ATTEMPTS: Cell<u32> = const { Cell::new(0) };
    static FAILS_ONCE: String = {
        let attempt = ATTEMPTS.get() + 1;
        ATTEMPTS.set(attempt);
        println!("initialiser attempt {attempt}");
        if attempt < 3 {
            panic!("initialiser gives up on attempt {attempt}");
        }
        format!("made on attempt {attempt}")
    };
    static DEPENDS: i64 = BASE.with(|b| *b) * 2 + 1;
    static BASE: i64 = {
        println!("base initialised");
        20
    };
    static SELF: RefCell<Option<SelfAccess>> = const { RefCell::new(None) };
    static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static GONE: Farewell = Farewell("gone");
    static HARD: RefCell<Option<HardAccess>> = const { RefCell::new(None) };
    static SHARED: Rc<RefCell<Vec<Farewell>>> = Rc::new(RefCell::new(Vec::new()));
    static HANDLERS: RefCell<Vec<Box<dyn Fn(i32) -> i32>>> = const { RefCell::new(Vec::new()) };
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

fn in_function(add: u32) -> u32 {
    thread_local! {
        static INNER: Cell<u32> = const { Cell::new(100) };
    }
    INNER.set(INNER.get() + add);
    INNER.get()
}
fn in_generic<T: Default + std::fmt::Debug>(add: u32) -> String {
    thread_local! {
        static INNER: Cell<u32> = Cell::new(1000);
    }
    INNER.set(INNER.get() + add);
    format!("{:?}{}", T::default(), INNER.get())
}
struct Scope;
impl Scope {
    fn enter() -> Scope {
        DEPTH.set(DEPTH.get() + 1);
        Scope
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get() - 1);
    }
}
fn recurse(n: u32) -> u32 {
    let _scope = Scope::enter();
    if n == 0 { DEPTH.get() } else { recurse(n - 1) + DEPTH.get() }
}

pub fn run(x: i32) -> String {
    match x {
        0 => {
            let mut out = Vec::new();
            for _ in 0..4 {
                let result = panic::catch_unwind(|| FAILS_ONCE.with(|s| s.clone()));
                out.push(match result {
                    Ok(text) => text,
                    Err(_) => "failed".to_string(),
                });
            }
            out.join(",")
        }
        1 => {
            println!("before depends");
            let d = DEPENDS.with(|d| *d);
            println!("after depends");
            format!("{d} {}", BASE.with(|b| *b))
        }
        2 => {
            SELF.set(Some(SelfAccess("self")));
            "set".to_string()
        }
        3 => {
            let _local = UsesKeyInDrop;
            TRACE.with_borrow_mut(|t| t.push("run"));
            "local".to_string()
        }
        4 => {
            GONE.with(|_| ());
            HARD.set(Some(HardAccess("hard")));
            "hard".to_string()
        }
        5 => {
            HARD.set(Some(HardAccess("hard")));
            GONE.with(|_| ());
            "hard other order".to_string()
        }
        6 => {
            let mine = SHARED.with(Rc::clone);
            mine.borrow_mut().push(Farewell("shared 0"));
            SHARED.with(|s| s.borrow_mut().push(Farewell("shared 1")));
            format!("{} {}", Rc::strong_count(&mine), mine.borrow().len())
        }
        7 => {
            let mine = SHARED.with(Rc::clone);
            mine.borrow_mut().push(Farewell("leaked with the rc"));
            std::mem::forget(mine);
            "forgot".to_string()
        }
        8 => {
            let captured = Rc::new(Farewell("captured by handler"));
            let other = Rc::clone(&captured);
            HANDLERS.with_borrow_mut(|h| {
                h.push(Box::new(|v| v + 1));
                h.push(Box::new(move |v| v * other.0.len() as i32));
                h.push(Box::new(|v| v - ATTEMPTS.get() as i32));
            });
            ATTEMPTS.set(4);
            let result = HANDLERS.with_borrow(|h| h.iter().fold(3, |v, f| f(v)));
            format!("{result} {}", Rc::strong_count(&captured))
        }
        9 => format!("{} {} {}", in_function(1), in_function(2), in_function(3)),
        10 => format!("{} {} {}", in_generic::<u8>(1), in_generic::<String>(2), in_generic::<u8>(3)),
        11 => format!("{} {}", recurse(5), DEPTH.get()),
        12 => {
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                let _a = Scope::enter();
                let _b = Scope::enter();
                if DEPTH.get() == 2 {
                    panic!("with scopes open");
                }
            }));
            format!("{} {}", result.is_err(), DEPTH.get())
        }
        13 => {
            let result = panic::catch_unwind(|| {
                TRACE.with_borrow_mut(|t| {
                    t.push("before");
                    TRACE.with_borrow_mut(|inner| inner.push("never"));
                })
            });
            format!("{} {:?}", result.is_err(), TRACE.with_borrow(|t| t.clone()))
        }
        14 => {
            let result = panic::catch_unwind(|| {
                TRACE.with_borrow_mut(|t| {
                    t.push("before a panic inside with");
                    if t.len() == 1 {
                        panic!("inside with_borrow_mut");
                    }
                })
            });
            let after = TRACE.try_with(|t| t.try_borrow().map(|t| t.len()).ok());
            format!("{} {:?}", result.is_err(), after)
        }
        _ => String::new(),
    }
}
