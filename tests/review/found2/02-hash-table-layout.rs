use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasherDefault;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

pub fn run(x: i32) -> String {
    if x == 0 {
        let set: HashSet<String, BuildHasherDefault<DefaultHasher>> = (0..28).map(|i| format!("key-{i}")).collect();
        set.iter().map(String::as_str).collect::<Vec<_>>().join(" ")
    } else {
        let before = BYTES.load(Ordering::Relaxed);
        let map: HashMap<u64, u64> = HashMap::with_capacity(14);
        let used = BYTES.load(Ordering::Relaxed) - before;
        format!("{used} bytes for a capacity of {}", map.capacity())
    }
}
