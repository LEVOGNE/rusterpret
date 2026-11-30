use std::io::Write;
use std::panic::{self, AssertUnwindSafe};

struct Payload(&'static str);
impl Drop for Payload {
    fn drop(&mut self) {
        println!("payload {} dropped", self.0);
    }
}
struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        println!("farewell {}", self.0);
    }
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            panic::set_hook(Box::new(|info| {
                let location = info.location().map(|l| format!("{}:{}", l.line(), l.column())).unwrap_or_default();
                println!("custom hook: {:?} at {location}", info.payload_as_str());
            }));
            let caught = panic::catch_unwind(|| panic!("first"));
            println!("caught {}", caught.is_err());
            let caught = panic::catch_unwind(|| panic::panic_any(5));
            println!("caught {}", caught.is_err());
        }
        1 => {
            panic::set_hook(Box::new(|info| {
                eprintln!("hook to stderr: {info}");
            }));
            let _kept = Farewell("unwinding");
            panic!("leaves the page with a custom hook {x}");
        }
        2 => {
            let old = panic::take_hook();
            panic::set_hook(Box::new(move |info| {
                print!("[before default]");
                old(info);
                print!("[after default]");
            }));
            let caught = panic::catch_unwind(|| panic!("wrapped"));
            println!("caught {}", caught.is_err());
        }
        3 => {
            panic::set_hook(Box::new(|_| {}));
            let caught = panic::catch_unwind(|| panic!("silent"));
            println!("caught {}", caught.is_err());
            let _ = panic::take_hook();
            let caught = panic::catch_unwind(|| panic!("loud again"));
            println!("caught {}", caught.is_err());
        }
        4 => {
            panic::set_hook(Box::new(|_| {}));
            panic!("silent and leaving");
        }
        5 => {
            let caught = panic::catch_unwind(|| panic::panic_any(Payload("caught")));
            println!("caught, payload still alive");
            drop(caught);
            println!("after drop");
        }
        6 => {
            let _kept = Farewell("unwinding");
            panic::panic_any(Payload("leaving"));
        }
        7 => {
            let _kept = Farewell("unwinding");
            panic::resume_unwind(Box::new(Payload("resumed and leaving")));
        }
        8 => {
            print!("partial line before the panic");
            std::mem::forget(std::io::stdout().lock());
            panic!("with a forgotten lock");
        }
        9 => {
            let mut out = std::io::stdout().lock();
            write!(out, "locked while panicking, ").unwrap();
            panic!("lock held on the stack");
        }
        10 => {
            let caught = panic::catch_unwind(AssertUnwindSafe(|| {
                let _a = Farewell("a");
                let result: Result<i32, Payload> = Err(Payload("in a result"));
                match result {
                    Ok(v) => v,
                    Err(payload) => panic::panic_any(payload),
                }
            }));
            match caught {
                Ok(_) => println!("no panic"),
                Err(payload) => println!("is payload: {}", payload.is::<Payload>()),
            }
            println!("after match");
        }
        11 => {
            panic::set_hook(Box::new(|info| {
                let text = info.payload().downcast_ref::<String>().cloned().unwrap_or_default();
                println!("hook sees string {text:?}");
            }));
            let caught = panic::catch_unwind(|| panic!("formatted {}", 1 + 1));
            println!("caught {}", caught.is_err());
            let caught = panic::catch_unwind(|| {
                let v: Vec<i32> = Vec::new();
                v[3]
            });
            println!("caught {}", caught.is_err());
        }
        12 => {
            let result = std::thread::panicking();
            println!("panicking outside: {result}");
            struct Check;
            impl Drop for Check {
                fn drop(&mut self) {
                    println!("panicking inside drop: {}", std::thread::panicking());
                }
            }
            let _ = panic::catch_unwind(|| {
                let _check = Check;
                panic!("checked");
            });
            let _check = Check;
        }
        13 => {
            eprintln!("to stderr before");
            println!("to stdout before");
            panic!("ordering {}", "matters");
        }
        14 => {
            let message = "x".repeat(5000);
            panic!("{message}");
        }
        15 => {
            panic!("unicode ünïcödé 日本 \u{1F600} and\nnewlines\tand tabs");
        }
        16 => {
            let caught = panic::catch_unwind(|| {
                let caught_inner = panic::catch_unwind(|| panic!("inner"));
                if caught_inner.is_err() {
                    panic!("outer after inner");
                }
            });
            println!("caught {}", caught.is_err());
            panic!("third and leaving");
        }
        _ => {}
    }
    x
}
