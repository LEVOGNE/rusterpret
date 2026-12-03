use std::cell::RefCell;
use std::io::{self, BufWriter, Write};
use std::panic::{self, AssertUnwindSafe};

struct Farewell(&'static str);

impl Drop for Farewell {
    fn drop(&mut self) {
        print!("{}", self.0);
    }
}

thread_local! {
    static FIRST: RefCell<Option<Farewell>> = const { RefCell::new(None) };
    static SECOND: RefCell<Option<Farewell>> = RefCell::new(None);
}

pub fn run(x: i32) -> i32 {
    match x {
        1 => print!("no line feed"),
        2 => {
            println!("a line");
            print!("and a rest");
        }
        3 => {
            for round in 0..300 {
                print!("{round:>9}.");
            }
        }
        4 => {
            eprint!("to the error stream, ");
            print!("to the output, ");
            eprint!("and to the error stream again, ");
        }
        5 => {
            print!("held by a lock that is never given back");
            std::mem::forget(io::stdout().lock());
        }
        6 => print!("one\ntwo"),
        7 => {
            let mut wide = BufWriter::new(io::stdout());
            let _ = write!(wide, "through a writer of its own");
        }
        8 => {
            let mut out = io::stdout();
            let _ = out.write_all(b"flushed by the page");
            let _ = out.flush();
            print!(", and a rest");
        }
        9 => {
            let caught = panic::catch_unwind(AssertUnwindSafe(|| {
                print!("before a caught panic, ");
                let _kept = Farewell("while unwinding, ");
                panic::resume_unwind(Box::new(x));
            }));
            print!("after it: {}", caught.is_err());
        }
        10 => {
            let _kept = Farewell("from a destructor at the end");
            print!("before the end, ");
        }
        11 => {
            print!("before a panic that leaves the page, ");
            let _kept = Farewell("while unwinding");
            panic::resume_unwind(Box::new(x));
        }
        12 => {
            print!("before a panic with a message, ");
            let _kept = Farewell("while unwinding");
            panic!("the page gives up at {x}");
        }
        13 => {
            let text = "ä".repeat(700);
            print!("{text}");
        }
        14 => {
            FIRST.with(|kept| *kept.borrow_mut() = Some(Farewell("the first thread local, ")));
            SECOND.with(|kept| *kept.borrow_mut() = Some(Farewell("the second thread local, ")));
            print!("before the end, ");
        }
        15 => {
            SECOND.with(|kept| *kept.borrow_mut() = Some(Farewell("the second thread local, ")));
            FIRST.with(|kept| *kept.borrow_mut() = Some(Farewell("the first thread local, ")));
            print!("before a panic, ");
            panic::resume_unwind(Box::new(x));
        }
        16 => {
            FIRST.with(|kept| *kept.borrow_mut() = Some(Farewell("replaced, ")));
            FIRST.with(|kept| *kept.borrow_mut() = Some(Farewell("the first thread local")));
            println!("a line before the end");
        }
        17 => {
            let missing: Option<i32> = None;
            print!("before a value that is missing, ");
            let found = missing
                .or(None)
                .unwrap();
            print!("{found}");
        }
        18 => {
            let list = [1, 2, 3];
            print!("before a panic inside the library, ");
            let chosen = list.iter().step_by(list.len() - 3).count();
            print!("{chosen}");
        }
        19 => {
            print!("before a panic with a value, ");
            panic::panic_any(Farewell("and the value is dropped"));
        }
        20 => {
            FIRST.with(|kept| *kept.borrow_mut() = Some(Farewell(", then the thread local")));
            print!("before a panic that is passed on, ");
            panic::resume_unwind(Box::new(Farewell("its value is dropped")));
        }
        21 => {
            println!("note: in Miri, you may have to set MEIN TEXT");
            eprintln!("note: run with `RUST_BACKTRACE=1` environment variable for this page");
        }
        22 => {
            println!("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
            eprintln!("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
            eprintln!(
                "note: in Miri, you may have to set `MIRIFLAGS=-Zmiri-env-forward=RUST_BACKTRACE` for the environment variable to have an effect"
            );
        }
        23 => {
            eprintln!("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
            panic!("note: in Miri, you may have to set this message of the page");
        }
        24 => {
            let caught = panic::catch_unwind(|| {
                if x > 0 {
                    panic!("a caught panic at {x}");
                }
            });
            eprintln!("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
            print!("after it: {}", caught.is_err());
        }
        25 => {
            panic!("note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace");
        }
        _ => {}
    }
    x + 1
}
