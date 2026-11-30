use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, Once, OnceLock, RwLock};

struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        println!("farewell {}", self.0);
    }
}

static COUNT: AtomicU32 = AtomicU32::new(0);
static FLAG: AtomicBool = AtomicBool::new(false);
static WIDE: AtomicI64 = AtomicI64::new(-5);
static KEPT: Mutex<Vec<Farewell>> = Mutex::new(Vec::new());
static NAMES: RwLock<Vec<String>> = RwLock::new(Vec::new());
static ONCE: OnceLock<Farewell> = OnceLock::new();
static LAZY: LazyLock<Vec<i32>> = LazyLock::new(|| {
    println!("lazy static initialised");
    vec![1, 2, 3]
});
static LAZY_FAREWELL: LazyLock<Farewell> = LazyLock::new(|| Farewell("lazy static"));
static INIT: Once = Once::new();
static TABLE: [(&str, fn(i32) -> i32); 3] = [("inc", |v| v + 1), ("dbl", |v| v * 2), ("neg", |v| -v)];
static NESTED: &[&[&str]] = &[&["a", "b"], &[], &["c"]];
static mut RAW: [i32; 4] = [1, 2, 3, 4];
static mut POINTER: Option<fn() -> u32> = None;
const LIMIT: usize = 3;
static BACKING: AtomicUsize = AtomicUsize::new(10);
static REFERENCE: &AtomicUsize = &BACKING;
static SELF_REF: &&str = &"static text";

fn next() -> u32 {
    COUNT.fetch_add(1, Ordering::SeqCst)
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    out.push(next().to_string());
    out.push(next().to_string());
    out.push(COUNT.load(Ordering::Relaxed).to_string());
    out.push(FLAG.swap(true, Ordering::AcqRel).to_string());
    out.push(FLAG.load(Ordering::Acquire).to_string());
    out.push(WIDE.fetch_sub(s as i64, Ordering::SeqCst).to_string());
    out.push(format!("{:?}", WIDE.compare_exchange(-5 - s as i64, 100, Ordering::SeqCst, Ordering::SeqCst)));
    out.push(format!("{:?}", WIDE.compare_exchange(1, 2, Ordering::SeqCst, Ordering::SeqCst)));
    out.push(format!("{:?}", WIDE.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some(v * 2))));
    KEPT.lock().unwrap().push(Farewell("in a static mutex, never dropped"));
    KEPT.lock().unwrap().push(Farewell("second in the static mutex"));
    out.push(KEPT.lock().unwrap().len().to_string());
    if s % 2 == 0 {
        let removed = KEPT.lock().unwrap().pop();
        println!("popped {}", removed.as_ref().map_or("nothing", |f| f.0));
    }
    NAMES.write().unwrap().push(format!("name{s}"));
    NAMES.write().unwrap().push("other".to_string());
    out.push(NAMES.read().unwrap().join("+"));
    out.push(ONCE.get().is_none().to_string());
    out.push(ONCE.get_or_init(|| Farewell("in a once lock")).0.to_string());
    out.push(ONCE.set(Farewell("rejected by the once lock")).is_err().to_string());
    println!("before lazy");
    out.push(LAZY.len().to_string());
    out.push(LAZY.iter().sum::<i32>().to_string());
    out.push(LAZY_FAREWELL.0.to_string());
    let mut ran = 0;
    INIT.call_once(|| ran += 1);
    INIT.call_once(|| ran += 10);
    out.push(format!("{ran} {}", INIT.is_completed()));
    out.push(TABLE.iter().map(|(name, f)| format!("{name}{}", f(s))).collect::<Vec<_>>().join(","));
    out.push(NESTED.iter().map(|inner| inner.len().to_string()).collect::<String>());
    unsafe {
        RAW[1] += s;
        let raw = &raw mut RAW;
        (*raw)[3] *= 2;
        out.push(format!("{:?}", *raw));
        POINTER = Some(next);
        let pointer = POINTER;
        out.push(pointer.map_or(0, |f| f()).to_string());
    }
    out.push(REFERENCE.fetch_add(LIMIT, Ordering::SeqCst).to_string());
    out.push(REFERENCE.load(Ordering::SeqCst).to_string());
    out.push(SELF_REF.len().to_string());
    let poisoned = Mutex::new(Farewell("in a local mutex"));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = poisoned.lock().unwrap();
        panic!("while holding the lock");
    }));
    out.push(format!("{} {}", caught.is_err(), poisoned.is_poisoned()));
    out.push(poisoned.lock().map(|g| g.0).unwrap_or_else(|e| e.into_inner().0).to_string());
    let local = RefCell::new(Farewell("in a local cell"));
    out.push(local.borrow().0.len().to_string());
    let leaked: &'static mut Farewell = Box::leak(Box::new(Farewell("leaked box")));
    leaked.0 = "leaked box, renamed";
    out.push(leaked.0.len().to_string());
    std::mem::forget(Farewell("forgotten"));
    let manual = std::mem::ManuallyDrop::new(Farewell("manually kept"));
    out.push(manual.0.len().to_string());
    let mut manual_dropped = std::mem::ManuallyDrop::new(Farewell("manually dropped"));
    unsafe { std::mem::ManuallyDrop::drop(&mut manual_dropped) };
    let taken = std::mem::ManuallyDrop::into_inner(std::mem::ManuallyDrop::new(Farewell("taken out again")));
    out.push(taken.0.len().to_string());
    out.join(" ")
}
