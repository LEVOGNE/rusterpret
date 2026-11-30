use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

struct Accounting;
static LIVE_BYTES: AtomicIsize = AtomicIsize::new(0);
unsafe impl GlobalAlloc for Accounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE_BYTES.fetch_add(layout.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE_BYTES.fetch_sub(layout.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static GLOBAL: Accounting = Accounting;

pub fn run(x: i32) -> isize {
    std::panic::set_hook(Box::new(|_| {}));
    let message = "m".repeat(10_000);
    let rounds = if x == 0 { 20 } else { 5000 };
    let before = LIVE_BYTES.load(Ordering::Relaxed);
    for round in 0..rounds {
        let _ = std::panic::catch_unwind(|| panic!("{message}{round}"));
    }
    LIVE_BYTES.load(Ordering::Relaxed) - before
}
