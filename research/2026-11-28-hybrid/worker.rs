use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::mem::ManuallyDrop;
use std::time::Instant;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[repr(C)]
struct Memory([u64; 16]);

#[repr(C)]
struct Two(u64, u64);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Ignore,
    Direct,
    Pair,
    Indirect,
}

impl Mode {
    fn parse(text: &str) -> Mode {
        match text.split(':').next() {
            Some("ignore") => Mode::Ignore,
            Some("direct") => Mode::Direct,
            Some("pair") => Mode::Pair,
            Some("indirect") => Mode::Indirect,
            other => panic!("pass mode {other:?} is not part of the experiment"),
        }
    }
}

enum Argument {
    Word(u64),
    Pair(u64, u64),
    Place(*mut u8),
}

enum Returned {
    Nothing,
    Word(u64),
    Pair(u64, u64),
    Memory(Memory),
}

struct Native {
    address: usize,
    arguments: Vec<Mode>,
    result: Mode,
}

impl Native {
    fn words(&self, arguments: &[Argument]) -> Vec<u64> {
        let mut words = Vec::new();
        for (mode, argument) in self.arguments.iter().zip(arguments) {
            match (mode, argument) {
                (Mode::Ignore, _) => {}
                (Mode::Direct, Argument::Word(word)) => words.push(*word),
                (Mode::Pair, Argument::Pair(first, second)) => words.extend([*first, *second]),
                (Mode::Indirect, Argument::Place(place)) => words.push(*place as u64),
                (mode, _) => panic!("argument does not fit pass mode {mode:?}"),
            }
        }
        words
    }

    unsafe fn word(&self, words: &[u64]) -> u64 {
        unsafe {
            match *words {
                [] => std::mem::transmute::<usize, extern "C" fn() -> u64>(self.address)(),
                [a] => std::mem::transmute::<usize, extern "C" fn(u64) -> u64>(self.address)(a),
                [a, b] => std::mem::transmute::<usize, extern "C" fn(u64, u64) -> u64>(self.address)(a, b),
                [a, b, c] => std::mem::transmute::<usize, extern "C" fn(u64, u64, u64) -> u64>(self.address)(a, b, c),
                _ => panic!("too many words"),
            }
        }
    }

    unsafe fn two(&self, words: &[u64]) -> Two {
        unsafe {
            match *words {
                [a] => std::mem::transmute::<usize, extern "C" fn(u64) -> Two>(self.address)(a),
                [a, b] => std::mem::transmute::<usize, extern "C" fn(u64, u64) -> Two>(self.address)(a, b),
                _ => panic!("too many words"),
            }
        }
    }

    unsafe fn memory(&self, words: &[u64]) -> Memory {
        unsafe {
            match *words {
                [a] => std::mem::transmute::<usize, extern "C" fn(u64) -> Memory>(self.address)(a),
                [a, b] => std::mem::transmute::<usize, extern "C" fn(u64, u64) -> Memory>(self.address)(a, b),
                [a, b, c] => std::mem::transmute::<usize, extern "C" fn(u64, u64, u64) -> Memory>(self.address)(a, b, c),
                _ => panic!("too many words"),
            }
        }
    }

    unsafe fn call(&self, arguments: &[Argument]) -> Returned {
        let words = self.words(arguments);
        unsafe {
            match self.result {
                Mode::Ignore => {
                    self.word(&words);
                    Returned::Nothing
                }
                Mode::Direct => Returned::Word(self.word(&words)),
                Mode::Pair => {
                    let two = self.two(&words);
                    Returned::Pair(two.0, two.1)
                }
                Mode::Indirect => Returned::Memory(self.memory(&words)),
            }
        }
    }
}

struct Library {
    handle: *mut c_void,
    functions: HashMap<String, Native>,
    layout: (usize, Vec<usize>),
}

impl Library {
    fn open(path: &str, survey: &str) -> Library {
        let name = CString::new(path).expect("path");
        let handle = unsafe { dlopen(name.as_ptr(), 2) };
        if handle.is_null() {
            let error = unsafe { CStr::from_ptr(dlerror()) };
            panic!("dlopen failed: {error:?}");
        }
        let mut library = Library {
            handle,
            functions: HashMap::new(),
            layout: (0, Vec::new()),
        };
        for line in survey.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["PLAN", path, symbol, arguments, result] => {
                    let arguments = arguments.trim_start_matches("args=");
                    let native = Native {
                        address: library.symbol(symbol),
                        arguments: if arguments == "-" {
                            Vec::new()
                        } else {
                            arguments.split(',').map(Mode::parse).collect()
                        },
                        result: Mode::parse(result.trim_start_matches("ret=")),
                    };
                    library.functions.insert(path.to_string(), native);
                }
                ["LAYOUT", "probe::Card", size, _, offsets] => {
                    library.layout = (
                        size.trim_start_matches("size=").parse().expect("size"),
                        offsets
                            .trim_start_matches("offsets=")
                            .split(',')
                            .map(|offset| offset.parse().expect("offset"))
                            .collect(),
                    );
                }
                _ => {}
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

    fn function(&self, path: &str) -> &Native {
        self.functions.get(path).unwrap_or_else(|| panic!("{path} not planned"))
    }

    fn shout(&self, text: &str) -> String {
        let mut owned = ManuallyDrop::new(String::from(text));
        let place = (&mut *owned as *mut String).cast::<u8>();
        match unsafe { self.function("probe::shout").call(&[Argument::Place(place)]) } {
            Returned::Memory(memory) => unsafe { std::ptr::read(memory.0.as_ptr().cast::<String>()) },
            _ => panic!("shout must return through memory"),
        }
    }

    fn total(&self, values: &[i32]) -> i32 {
        let mut owned = ManuallyDrop::new(values.to_vec());
        let place = (&mut *owned as *mut Vec<i32>).cast::<u8>();
        match unsafe { self.function("probe::total").call(&[Argument::Place(place)]) } {
            Returned::Word(word) => word as u32 as i32,
            _ => panic!("total must return a word"),
        }
    }

    fn words(&self, text: &str) -> Vec<String> {
        let argument = Argument::Pair(text.as_ptr() as u64, text.len() as u64);
        match unsafe { self.function("probe::words").call(&[argument]) } {
            Returned::Memory(memory) => unsafe { std::ptr::read(memory.0.as_ptr().cast::<Vec<String>>()) },
            _ => panic!("words must return through memory"),
        }
    }

    fn render(&self, title: &str, votes: i32) -> String {
        let (size, offsets) = &self.layout;
        let mut card = vec![0u64; size.div_ceil(8)];
        let base = card.as_mut_ptr().cast::<u8>();
        unsafe {
            std::ptr::write(base.add(offsets[0]).cast::<String>(), String::from(title));
            std::ptr::write(base.add(offsets[1]).cast::<i32>(), votes);
        }
        let result = match unsafe { self.function("probe::render").call(&[Argument::Word(base as u64)]) } {
            Returned::Memory(memory) => unsafe { std::ptr::read(memory.0.as_ptr().cast::<String>()) },
            _ => panic!("render must return through memory"),
        };
        unsafe { std::ptr::drop_in_place(base.add(offsets[0]).cast::<String>()) };
        result
    }
}

struct Experiment;

impl Experiment {
    fn resident() -> u64 {
        let output = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&output.stdout).trim().parse().unwrap_or(0)
    }

    fn run(library: &Library) {
        let checks = [
            (String::from("shout"), library.shout("hello"), String::from("HELLO!")),
            (String::from("total"), library.total(&[7, 2, 3]).to_string(), String::from("12")),
            (
                String::from("words"),
                library.words("rusterpret web app").join("|"),
                String::from("rusterpret|web|app"),
            ),
            (
                String::from("render"),
                library.render("Rusterpret", 7),
                String::from("<li>Rusterpret (7 votes)</li>"),
            ),
        ];
        for (name, got, expected) in &checks {
            println!("{name:<7} got {got:?} expected {expected:?} -> {}", if got == expected { "OK" } else { "WRONG" });
        }
        let before = Self::resident();
        let rounds = 200_000;
        let started = Instant::now();
        for round in 0..rounds {
            let text = format!("round {round} of the loop");
            assert_eq!(library.shout(&text), format!("{}!", text.to_uppercase()));
            assert_eq!(library.total(&[round, 1, 2]), round + 3);
            assert_eq!(library.words(&text).len(), 5);
            assert_eq!(library.render(&text, round), format!("<li>{text} ({round} votes)</li>"));
        }
        let elapsed = started.elapsed();
        let after = Self::resident();
        println!(
            "{} native calls in {:.1} ms ({:.0} ns per call including the work), resident memory {} KiB before, {} KiB after",
            rounds * 4,
            elapsed.as_secs_f64() * 1000.0,
            elapsed.as_nanos() as f64 / f64::from(rounds * 4),
            before,
            after
        );
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let survey = std::fs::read_to_string(&arguments[2]).expect("survey");
    let library = Library::open(&arguments[1], &survey);
    Experiment::run(&library);
}
