use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::time::Instant;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[repr(C)]
struct Memory([u64; 16]);

struct Page {
    run: extern "C-unwind" fn(u64) -> Memory,
}

impl Page {
    fn load(path: &str, symbol: &str) -> (Page, f64) {
        let started = Instant::now();
        let name = CString::new(path).expect("path");
        let handle = unsafe { dlopen(name.as_ptr(), 2) };
        if handle.is_null() {
            panic!("dlopen failed: {:?}", unsafe { CStr::from_ptr(dlerror()) });
        }
        let symbol = CString::new(symbol).expect("symbol");
        let address = unsafe { dlsym(handle, symbol.as_ptr()) };
        assert!(!address.is_null(), "run not found");
        let page = Page {
            run: unsafe { std::mem::transmute::<*mut c_void, extern "C-unwind" fn(u64) -> Memory>(address) },
        };
        (page, started.elapsed().as_secs_f64() * 1000.0)
    }

    fn call(&self, x: i32) -> String {
        let memory = (self.run)(x as u32 as u64);
        unsafe { std::ptr::read(memory.0.as_ptr().cast::<String>()) }
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let (page, loading) = Page::load(&arguments[1], &arguments[2]);
    let started = Instant::now();
    let first = page.call(7);
    let first_call = started.elapsed().as_secs_f64() * 1000.0;
    let rounds = 10_000;
    let started = Instant::now();
    for _ in 0..rounds {
        assert_eq!(page.call(7), first);
    }
    let per_call = started.elapsed().as_secs_f64() * 1e6 / f64::from(rounds);
    println!("load {loading:.3} ms, first call {first_call:.3} ms, then {per_call:.2} us per call");
    println!("result: {first}");
}
