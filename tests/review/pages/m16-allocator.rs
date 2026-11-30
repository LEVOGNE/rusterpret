use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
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
static GLOBAL: Counting = Counting;

pub fn run(x: i32) -> String {
    let before = (ALLOCATIONS.load(Ordering::Relaxed), FREES.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    {
        let boxed = Box::new(x);
        let list: Vec<u64> = Vec::with_capacity(10);
        let text = String::from("twelve bytes");
        std::hint::black_box((&boxed, &list, &text));
    }
    let after = (ALLOCATIONS.load(Ordering::Relaxed), FREES.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    format!("{} {} {}", after.0 - before.0, after.1 - before.1, after.2 - before.2)
}
