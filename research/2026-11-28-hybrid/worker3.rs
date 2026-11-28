use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::fmt::Formatter;
use std::panic::{self, AssertUnwindSafe};
use std::time::Instant;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[repr(C)]
struct Memory([u64; 16]);

type Handler = Box<dyn Fn([u64; 4]) -> u64>;

thread_local! {
    static HANDLERS: RefCell<Vec<Option<std::rc::Rc<Handler>>>> = RefCell::new((0..Trampolines::COUNT).map(|_| None).collect());
}

struct Trampolines;

macro_rules! trampolines {
    ($($name:ident = $slot:expr),* $(,)?) => {
        $(
            extern "C-unwind" fn $name(a: u64, b: u64, c: u64, d: u64) -> u64 {
                Trampolines::enter($slot, [a, b, c, d])
            }
        )*
        impl Trampolines {
            const TABLE: [extern "C-unwind" fn(u64, u64, u64, u64) -> u64; Trampolines::COUNT] = [$($name),*];
        }
    };
}

trampolines!(t0 = 0, t1 = 1, t2 = 2, t3 = 3, t4 = 4, t5 = 5, t6 = 6, t7 = 7);

impl Trampolines {
    const COUNT: usize = 8;

    fn enter(slot: usize, words: [u64; 4]) -> u64 {
        let handler = HANDLERS.with(|handlers| handlers.borrow()[slot].clone());
        match handler {
            Some(handler) => handler(words),
            None => panic!("trampoline {slot} is not bound"),
        }
    }

    fn bind(slot: usize, handler: Handler) -> u64 {
        HANDLERS.with(|handlers| handlers.borrow_mut()[slot] = Some(std::rc::Rc::new(handler)));
        Self::TABLE[slot] as usize as u64
    }
}

struct Library {
    handle: *mut c_void,
    symbols: HashMap<String, usize>,
}

impl Library {
    fn open(path: &str, survey: &str) -> Library {
        let name = CString::new(path).expect("path");
        let handle = unsafe { dlopen(name.as_ptr(), 2) };
        if handle.is_null() {
            panic!("dlopen failed: {:?}", unsafe { CStr::from_ptr(dlerror()) });
        }
        let mut library = Library {
            handle,
            symbols: HashMap::new(),
        };
        for line in survey.lines() {
            if let ["PLAN", path, symbol, ..] = line.split_whitespace().collect::<Vec<_>>().as_slice() {
                let address = library.symbol(symbol);
                library.symbols.insert(path.to_string(), address);
            }
        }
        library
    }

    fn symbol(&self, name: &str) -> usize {
        let name = CString::new(name).expect("symbol");
        let address = unsafe { dlsym(self.handle, name.as_ptr()) };
        assert!(!address.is_null(), "symbol {name:?} not found");
        address as usize
    }

    fn address(&self, path: &str) -> usize {
        self.symbols[path]
    }

    fn word2(&self, path: &str, a: u64, b: u64) -> u64 {
        let function = unsafe { std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64) -> u64>(self.address(path)) };
        function(a, b)
    }

    fn word1(&self, path: &str, a: u64) -> u64 {
        let function = unsafe { std::mem::transmute::<usize, extern "C-unwind" fn(u64) -> u64>(self.address(path)) };
        function(a)
    }

    fn memory2(&self, path: &str, a: u64, b: u64) -> Memory {
        let function = unsafe { std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64) -> Memory>(self.address(path)) };
        function(a, b)
    }

    fn unit4(&self, path: &str, words: [u64; 4]) {
        let function = unsafe { std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64, u64, u64)>(self.address(path)) };
        function(words[0], words[1], words[2], words[3]);
    }
}

struct Experiment<'l> {
    library: &'l Library,
}

impl Experiment<'_> {
    fn apply(&self, x: i32) -> i32 {
        let pointer = Trampolines::bind(0, Box::new(|words| (words[0] as u32 as i32).wrapping_mul(10) as u32 as u64));
        self.library.word2("probe::apply", pointer, x as u32 as u64) as u32 as i32
    }

    fn describe(&self, value: i32) -> String {
        let drop = Trampolines::bind(1, Box::new(|_| 0));
        let format = Trampolines::bind(
            2,
            Box::new(|words| {
                let value = unsafe { *(words[0] as *const i32) };
                let formatter = unsafe { &mut *(words[1] as *mut Formatter<'_>) };
                u64::from(formatter.write_str(&format!("High({value})")).is_err())
            }),
        );
        let vtable: [u64; 4] = [drop, 4, 4, format];
        let data = value;
        let memory = self.library.memory2(
            "probe::describe",
            &data as *const i32 as u64,
            vtable.as_ptr() as u64,
        );
        unsafe { std::ptr::read(memory.0.as_ptr().cast::<String>()) }
    }

    fn each(&self, values: &[i32]) -> i32 {
        let mut sum: i32 = 0;
        let drop = Trampolines::bind(3, Box::new(|_| 0));
        let once = Trampolines::bind(4, Box::new(|_| panic!("call_once is not used through &mut dyn FnMut")));
        let call = Trampolines::bind(
            5,
            Box::new(|words| {
                let state = unsafe { &mut *(words[0] as *mut i32) };
                *state += words[1] as u32 as i32;
                0
            }),
        );
        let vtable: [u64; 5] = [drop, 4, 4, once, call];
        self.library.unit4(
            "probe::each",
            [
                values.as_ptr() as u64,
                values.len() as u64,
                &mut sum as *mut i32 as u64,
                vtable.as_ptr() as u64,
            ],
        );
        sum
    }

    fn boom(&self, x: i32) -> Result<i32, String> {
        panic::catch_unwind(AssertUnwindSafe(|| self.library.word1("probe::boom", x as u32 as u64) as u32 as i32))
            .map_err(Self::message)
    }

    fn failing_callback(&self, x: i32) -> Result<i32, String> {
        let pointer = Trampolines::bind(6, Box::new(|words| panic!("interpreted code panicked for {}", words[0] as u32 as i32)));
        panic::catch_unwind(AssertUnwindSafe(|| self.library.word2("probe::apply", pointer, x as u32 as u64) as u32 as i32))
            .map_err(Self::message)
    }

    fn message(payload: Box<dyn std::any::Any + Send>) -> String {
        payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
            .unwrap_or_else(|| String::from("unknown panic payload"))
    }

    fn resident() -> u64 {
        let output = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&output.stdout).trim().parse().unwrap_or(0)
    }

    fn check(name: &str, got: String, expected: &str) {
        println!("{name:<17} got {got:?} expected {expected:?} -> {}", if got == expected { "OK" } else { "WRONG" });
    }

    fn run(&self) {
        panic::set_hook(Box::new(|_| {}));
        Self::check("apply (fn ptr)", self.apply(4).to_string(), "41");
        Self::check("describe (dyn)", self.describe(13), "[High(13)]");
        Self::check("each (dyn FnMut)", self.each(&[1, 2, 30]).to_string(), "33");
        Self::check("boom(0)", format!("{:?}", self.boom(0)), "Ok(0)");
        Self::check("boom(5) native", format!("{:?}", self.boom(5)), "Err(\"boom 5\")");
        Self::check(
            "panic in callback",
            format!("{:?}", self.failing_callback(9)),
            "Err(\"interpreted code panicked for 9\")",
        );
        Self::check("after panics", self.apply(7).to_string(), "71");
        let before = Self::resident();
        let rounds = 100_000;
        let started = Instant::now();
        for round in 0..rounds {
            assert_eq!(self.apply(round), round * 10 + 1);
            assert_eq!(self.describe(round), format!("[High({round})]"));
            assert_eq!(self.each(&[round, 1]), round + 1);
        }
        let callbacks = started.elapsed();
        let panics = 20_000;
        let started = Instant::now();
        for round in 1..=panics {
            assert!(self.boom(round).is_err());
            assert!(self.failing_callback(round).is_err());
        }
        let unwinding = started.elapsed();
        println!(
            "{} calls with callbacks in {:.1} ms ({:.0} ns per call), {} caught panics in {:.1} ms ({:.2} us per panic), resident memory {} KiB before, {} KiB after",
            rounds * 3,
            callbacks.as_secs_f64() * 1000.0,
            callbacks.as_nanos() as f64 / f64::from(rounds * 3),
            panics * 2,
            unwinding.as_secs_f64() * 1000.0,
            unwinding.as_secs_f64() * 1e6 / f64::from(panics * 2),
            before,
            Self::resident()
        );
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let survey = std::fs::read_to_string(&arguments[2]).expect("survey");
    let library = Library::open(&arguments[1], &survey);
    Experiment { library: &library }.run();
}
