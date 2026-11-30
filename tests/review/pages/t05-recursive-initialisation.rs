use std::cell::{Cell, RefCell};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
const NAMES: [&str; 4] = ["zero", "one", "two", "three"];

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    static RECURSIVE: Noisy = {
        let depth = DEPTH.get();
        DEPTH.set(depth + 1);
        println!("initialiser enters at depth {depth}");
        if depth < 2 {
            RECURSIVE.with(|inner| println!("depth {depth} sees {}", inner.0));
        }
        println!("initialiser leaves at depth {depth}");
        Noisy(NAMES[depth])
    };
    static NEVER_TOUCHED: Noisy = const { Noisy("never touched") };
    static NEVER_TOUCHED_LAZY: Noisy = Noisy("never touched lazy");
    static FIRST_USE_WHILE_UNWINDING: RefCell<Vec<Noisy>> = RefCell::new(vec![Noisy("made while unwinding")]);
    static COUNTER: Cell<u32> = const { Cell::new(0) };
    static CHAIN_A: Noisy = {
        CHAIN_B.with(|b| println!("a needs {}", b.0));
        Noisy("chain a")
    };
    static CHAIN_B: Noisy = {
        CHAIN_C.with(|c| println!("b needs {}", c.0));
        Noisy("chain b")
    };
    static CHAIN_C: Noisy = Noisy("chain c");
}
struct TouchOnDrop;
impl Drop for TouchOnDrop {
    fn drop(&mut self) {
        FIRST_USE_WHILE_UNWINDING.with_borrow_mut(|list| {
            list.push(Noisy("pushed while unwinding"));
            println!("list has {}", list.len());
        });
    }
}
fn count_calls() -> u32 {
    COUNTER.set(COUNTER.get() + 1);
    COUNTER.get()
}

pub fn run(x: i32) -> u32 {
    match x {
        0 => {
            RECURSIVE.with(|outer| println!("run sees {}", outer.0));
            RECURSIVE.with(|outer| println!("run sees {} again", outer.0));
            DEPTH.get() as u32
        }
        1 => {
            let caught = std::panic::catch_unwind(|| {
                let _touch = TouchOnDrop;
                panic!("unwinding");
            });
            caught.is_err() as u32
        }
        2 => {
            let _touch = TouchOnDrop;
            panic!("leaving while a destructor makes a thread-local");
        }
        3 => {
            CHAIN_A.with(|a| println!("run has {}", a.0));
            3
        }
        4 => {
            CHAIN_C.with(|c| println!("run has {}", c.0));
            CHAIN_A.with(|a| println!("run has {}", a.0));
            4
        }
        5 => {
            let pointers: [fn() -> u32; 3] = [count_calls, || COUNTER.get() * 10, count_calls];
            pointers.iter().map(|f| f()).sum()
        }
        6 => {
            fn deep(n: u32) -> u32 {
                if n == 0 { COUNTER.get() } else { count_calls() + deep(n - 1) }
            }
            deep(20)
        }
        _ => 0,
    }
}
