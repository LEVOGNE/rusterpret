use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

struct Accounting;
static LIVE_BLOCKS: AtomicIsize = AtomicIsize::new(0);
static LIVE_BYTES: AtomicIsize = AtomicIsize::new(0);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Accounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        LIVE_BLOCKS.fetch_add(1, Ordering::Relaxed);
        LIVE_BYTES.fetch_add(layout.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE_BLOCKS.fetch_sub(1, Ordering::Relaxed);
        LIVE_BYTES.fetch_sub(layout.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static GLOBAL: Accounting = Accounting;

fn snapshot() -> (isize, isize, usize) {
    (LIVE_BLOCKS.load(Ordering::Relaxed), LIVE_BYTES.load(Ordering::Relaxed), ALLOCATIONS.load(Ordering::Relaxed))
}

pub fn run(x: i32) -> String {
    let size = [0usize, 10, 1000, 10_000][x.rem_euclid(4) as usize];
    let silent = x >= 4;
    if silent {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let message = "m".repeat(size);
    let warm = std::panic::catch_unwind(|| panic!("warm up")).is_err();
    let before = snapshot();
    let mut caught = 0;
    for round in 0..20 {
        caught += std::panic::catch_unwind(|| panic!("{message}{round}")).is_err() as u32;
    }
    let after = snapshot();
    format!("warm {warm}, caught {caught}, message {size} bytes: {} blocks and {} bytes still live, {} allocations", after.0 - before.0, after.1 - before.1, after.2 - before.2)
}
