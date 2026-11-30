use std::cell::{Cell, RefCell};

struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        println!("farewell {}", self.0);
    }
}
struct Counting(&'static str, u32);
impl Drop for Counting {
    fn drop(&mut self) {
        let seen = COUNT.try_with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        println!("counting {} {} sees {:?}", self.0, self.1, seen.ok());
    }
}
struct TouchesOther(&'static str);
impl Drop for TouchesOther {
    fn drop(&mut self) {
        let other = LATE.try_with(|l| l.borrow().as_ref().map(|f| f.0));
        println!("{} sees late: {:?}", self.0, other.ok());
        let log = LOG.try_with(|l| l.borrow().join(","));
        println!("{} sees log: {:?}", self.0, log.ok());
    }
}
struct Reinitialises(&'static str);
impl Drop for Reinitialises {
    fn drop(&mut self) {
        let result = FRESH.try_with(|f| {
            *f.borrow_mut() = Some(Farewell("made inside a destructor"));
        });
        println!("{} reinitialised: {}", self.0, result.is_ok());
    }
}

thread_local! {
    static COUNT: Cell<u32> = const { Cell::new(0) };
    static A: RefCell<Option<Farewell>> = const { RefCell::new(None) };
    static B: RefCell<Option<Farewell>> = RefCell::new(None);
    static C: Farewell = Farewell("c lazy value");
    static D: Counting = Counting("d", 1);
    static E: RefCell<Vec<Counting>> = const { RefCell::new(Vec::new()) };
    static LATE: RefCell<Option<Farewell>> = const { RefCell::new(None) };
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static TOUCH: RefCell<Option<TouchesOther>> = const { RefCell::new(None) };
    static FRESH: RefCell<Option<Farewell>> = const { RefCell::new(None) };
    static REINIT: RefCell<Option<Reinitialises>> = const { RefCell::new(None) };
    static BOXED: RefCell<Option<Box<dyn Fn() -> u8>>> = const { RefCell::new(None) };
    static NESTED: RefCell<Vec<Vec<Farewell>>> = RefCell::new(vec![vec![Farewell("nested 0")]]);
    static STRING: RefCell<String> = RefCell::new(String::from("needs drop but silent"));
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            A.set(Some(Farewell("a")));
            B.set(Some(Farewell("b")));
        }
        1 => {
            B.set(Some(Farewell("b")));
            A.set(Some(Farewell("a")));
        }
        2 => {
            C.with(|c| println!("touch {}", c.0));
            A.set(Some(Farewell("a after c")));
        }
        3 => {
            D.with(|d| println!("touch d {}", d.1));
            E.with_borrow_mut(|e| e.extend([Counting("e", 0), Counting("e", 1), Counting("e", 2)]));
            println!("count now {}", COUNT.get());
        }
        4 => {
            TOUCH.set(Some(TouchesOther("touch first")));
            LATE.set(Some(Farewell("late")));
            LOG.with_borrow_mut(|l| l.push("entry".to_string()));
        }
        5 => {
            LATE.set(Some(Farewell("late")));
            LOG.with_borrow_mut(|l| l.push("entry".to_string()));
            TOUCH.set(Some(TouchesOther("touch last")));
        }
        6 => {
            REINIT.set(Some(Reinitialises("reinit")));
        }
        7 => {
            FRESH.set(Some(Farewell("fresh before")));
            REINIT.set(Some(Reinitialises("reinit after fresh")));
        }
        8 => {
            let kept = Farewell("kept by closure");
            BOXED.set(Some(Box::new(move || kept.0.len() as u8)));
            println!("boxed says {}", BOXED.with_borrow(|b| b.as_ref().map(|f| f())).unwrap_or(0));
        }
        9 => {
            NESTED.with_borrow_mut(|n| {
                n.push(vec![Farewell("nested 1a"), Farewell("nested 1b")]);
                n[0].push(Farewell("nested 0b"));
            });
            STRING.with_borrow_mut(|s| s.push('!'));
        }
        10 => {
            A.set(Some(Farewell("a first")));
            A.set(Some(Farewell("a second")));
            let taken = A.take();
            println!("taken {}", taken.as_ref().map_or("none", |f| f.0));
            A.set(Some(Farewell("a third")));
            std::mem::forget(taken);
        }
        11 => {
            A.set(Some(Farewell("a")));
            C.with(|_| ());
            D.with(|_| ());
            B.set(Some(Farewell("b")));
            E.with_borrow_mut(|e| e.push(Counting("e", 9)));
            println!("about to panic");
            panic!("leaving with thread locals alive");
        }
        12 => {
            A.set(Some(Farewell("a")));
            let caught = std::panic::catch_unwind(|| {
                B.set(Some(Farewell("b set inside caught panic")));
                panic!("caught");
            });
            println!("caught {}", caught.is_err());
        }
        13 => {
            A.set(Some(Farewell("a")));
            print!("no line feed before the destructors");
        }
        14 => {
            let local = Farewell("local");
            A.set(Some(Farewell("a")));
            let _ = &local;
            println!("end of run");
        }
        _ => {}
    }
    x
}
