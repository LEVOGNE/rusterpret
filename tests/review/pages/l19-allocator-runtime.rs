use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::fmt::Write as FmtWrite;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

struct Accounting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Accounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        FREES.fetch_add(1, Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static GLOBAL: Accounting = Accounting;

struct Noisy(String);
impl Drop for Noisy {
    fn drop(&mut self) {
        self.0.clear();
    }
}
thread_local! {
    static PLAIN: RefCell<u32> = const { RefCell::new(0) };
    static LAZY: RefCell<Vec<u8>> = RefCell::new(Vec::with_capacity(100));
    static WITH_DROP: RefCell<Option<Noisy>> = const { RefCell::new(None) };
}
static ONCE: OnceLock<String> = OnceLock::new();

fn measure<T>(out: &mut String, label: &str, work: impl FnOnce() -> T) {
    let before = (ALLOCATIONS.load(Ordering::Relaxed), FREES.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    let value = work();
    let after = (ALLOCATIONS.load(Ordering::Relaxed), FREES.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    drop(value);
    let _ = writeln!(out, "{label}: {} allocations, {} frees, {} bytes", after.0 - before.0, after.1 - before.1, after.2 - before.2);
}

pub fn run(x: i32) -> String {
    let mut out = String::with_capacity(4096);
    measure(&mut out, "first println", || println!("first line {x}"));
    measure(&mut out, "second println", || println!("second line"));
    measure(&mut out, "print without newline", || print!("partial"));
    measure(&mut out, "first eprintln", || eprintln!("to stderr {x}"));
    measure(&mut out, "stdout lock and write", || { let mut lock = std::io::stdout().lock(); let _ = writeln!(lock, " locked"); });
    measure(&mut out, "long println", || println!("{}", "x".repeat(3000)));
    measure(&mut out, "thread local plain", || PLAIN.with_borrow_mut(|v| { *v += 1; *v }));
    measure(&mut out, "thread local lazy first", || LAZY.with_borrow(|v| v.capacity()));
    measure(&mut out, "thread local lazy second", || LAZY.with_borrow(|v| v.capacity()));
    measure(&mut out, "thread local with drop", || WITH_DROP.set(Some(Noisy(String::from("kept")))));
    measure(&mut out, "once lock", || ONCE.get_or_init(|| "initialised".to_string()).len());
    measure(&mut out, "mutex", || { let m = Mutex::new(5); let v = *m.lock().unwrap_or_else(|e| e.into_inner()); v });
    measure(&mut out, "arc mutex", || Arc::new(Mutex::new(vec![1, 2, 3])));
    measure(&mut out, "caught panic with text", || std::panic::catch_unwind(|| panic!("a caught panic")).is_err());
    measure(&mut out, "caught panic with format", || std::panic::catch_unwind(|| panic!("a caught panic {}", x)).is_err());
    measure(&mut out, "caught panic with value", || std::panic::catch_unwind(|| std::panic::panic_any(5u8)).is_err());
    measure(&mut out, "caught unwrap", || std::panic::catch_unwind(|| None::<i32>.unwrap_or_else(|| panic!("none"))).is_err());
    measure(&mut out, "caught index", || std::panic::catch_unwind(|| [1, 2, 3][x.unsigned_abs() as usize + 3]).is_err());
    measure(&mut out, "format number", || format!("{x}"));
    measure(&mut out, "format float", || format!("{:.3}", x as f64 / 7.0));
    measure(&mut out, "to_string", || x.to_string());
    measure(&mut out, "parse", || "12345".parse::<i32>().is_ok());
    measure(&mut out, "error box", || Box::<dyn std::error::Error>::from("an error"));
    measure(&mut out, "io error", || std::io::Error::other("an io error"));
    measure(&mut out, "char to uppercase", || 'ß'.to_uppercase().collect::<String>());
    measure(&mut out, "hash map default", || std::collections::HashMap::<u8, u8>::new());
    measure(&mut out, "hash map one", || std::collections::HashMap::from([(1u8, 2u8)]));
    measure(&mut out, "hash set four", || std::collections::HashSet::from([1u64, 2, 3, 4]));
    measure(&mut out, "btree one", || std::collections::BTreeMap::from([(1u8, 2u8)]));
    measure(&mut out, "sort small", || { let mut v = [5, 3, 1, 4, 2]; v.sort(); v });
    measure(&mut out, "sort stable 200", || { let mut v: Vec<u32> = (0..200u32).map(|i| i.wrapping_mul(2654435761) >> 7).collect(); v.sort(); v[0] });
    measure(&mut out, "sort stable strings", || { let mut v: Vec<String> = (0..100).map(|i| format!("{}", (i * 37) % 101)).collect(); v.sort(); v.len() });
    out
}
