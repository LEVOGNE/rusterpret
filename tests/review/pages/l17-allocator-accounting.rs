use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Write;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Accounting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
static REALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static ZEROED: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static LARGEST_ALIGN: AtomicUsize = AtomicUsize::new(0);

impl Accounting {
    fn grow(size: usize, align: usize) {
        TOTAL.fetch_add(size, Ordering::Relaxed);
        let live = LIVE.fetch_add(size, Ordering::Relaxed) + size;
        PEAK.fetch_max(live, Ordering::Relaxed);
        LARGEST_ALIGN.fetch_max(align, Ordering::Relaxed);
    }
}
unsafe impl GlobalAlloc for Accounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        Self::grow(layout.size(), layout.align());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        FREES.fetch_add(1, Ordering::Relaxed);
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ZEROED.fetch_add(1, Ordering::Relaxed);
        Self::grow(layout.size(), layout.align());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        Self::grow(new_size, layout.align());
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}
#[global_allocator]
static GLOBAL: Accounting = Accounting;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Snapshot {
    allocations: usize,
    frees: usize,
    reallocations: usize,
    zeroed: usize,
    live: usize,
    total: usize,
}
impl Snapshot {
    fn take() -> Snapshot {
        Snapshot { allocations: ALLOCATIONS.load(Ordering::Relaxed), frees: FREES.load(Ordering::Relaxed), reallocations: REALLOCATIONS.load(Ordering::Relaxed), zeroed: ZEROED.load(Ordering::Relaxed), live: LIVE.load(Ordering::Relaxed), total: TOTAL.load(Ordering::Relaxed) }
    }
    fn since(self, earlier: Snapshot) -> String {
        format!("alloc {} free {} realloc {} zeroed {} live {:+} total {}", self.allocations - earlier.allocations, self.frees - earlier.frees, self.reallocations - earlier.reallocations, self.zeroed - earlier.zeroed, self.live as i64 - earlier.live as i64, self.total - earlier.total)
    }
}
#[repr(align(64))]
struct Wide([u8; 100]);

fn measure<T>(out: &mut String, label: &str, work: impl FnOnce() -> T) {
    let before = Snapshot::take();
    let value = work();
    let during = Snapshot::take();
    drop(value);
    let after = Snapshot::take();
    let _ = writeln!(out, "{label}: {} | after drop: {}", during.since(before), after.since(before));
}

pub fn run(x: i32) -> String {
    let n = 10 + x.rem_euclid(5) as usize * 300;
    let mut out = String::with_capacity(8192);
    measure(&mut out, "box", || Box::new(x));
    measure(&mut out, "box of unit", || Box::new(()));
    measure(&mut out, "vec with capacity", || Vec::<u64>::with_capacity(n));
    measure(&mut out, "vec pushes", || { let mut v = Vec::new(); for i in 0..n { v.push(i as u32); } v });
    measure(&mut out, "vec collect", || (0..n as u64).collect::<Vec<_>>());
    measure(&mut out, "vec collect filtered", || (0..n as u64).filter(|v| v % 3 == 0).collect::<Vec<_>>());
    measure(&mut out, "vec zeroed", || vec![0u8; n * 10]);
    measure(&mut out, "vec ones", || vec![1u8; n * 10]);
    measure(&mut out, "vec of vecs", || vec![vec![0u16; 7]; n / 10]);
    measure(&mut out, "vec shrink", || { let mut v: Vec<u8> = Vec::with_capacity(n * 4); v.extend_from_slice(b"abc"); v.shrink_to_fit(); v });
    measure(&mut out, "string pushes", || { let mut s = String::new(); for i in 0..n { s.push(char::from(b'a' + (i % 26) as u8)); } s });
    measure(&mut out, "string format", || format!("{x} and {:>20} and {:.3}", "text", 1.5));
    measure(&mut out, "string repeat", || "ab".repeat(n));
    measure(&mut out, "string concat", || ["a", "b", "c"].concat() + &n.to_string());
    measure(&mut out, "string join", || (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(","));
    measure(&mut out, "to_uppercase", || "Größe und Maß".repeat(n / 10).to_uppercase());
    measure(&mut out, "replace", || "a-b-c-d".repeat(n / 5).replace('-', "--"));
    measure(&mut out, "boxed slice", || vec![1u32; n].into_boxed_slice());
    measure(&mut out, "boxed str", || String::from("text").into_boxed_str());
    measure(&mut out, "rc", || Rc::new([0u8; 33]));
    measure(&mut out, "rc slice", || Rc::<[u32]>::from(vec![1u32; n]));
    measure(&mut out, "rc str", || Rc::<str>::from("shared"));
    measure(&mut out, "deque", || { let mut d = VecDeque::new(); for i in 0..n { d.push_front(i); } d });
    measure(&mut out, "btree map", || (0..n).map(|i| (i, i)).collect::<BTreeMap<_, _>>());
    measure(&mut out, "btree inserts", || { let mut m = BTreeMap::new(); for i in 0..n { m.insert((i * 7919) % 1009, i); } m });
    measure(&mut out, "hash map", || { let mut m = HashMap::new(); for i in 0..n { m.insert(i, i); } m });
    measure(&mut out, "hash map with capacity", || HashMap::<u64, u64>::with_capacity(n));
    measure(&mut out, "aligned box", || Box::new(Wide([1; 100])));
    measure(&mut out, "sort", || { let mut v: Vec<u32> = (0..n as u32).map(|i| i.wrapping_mul(2654435761)).collect(); v.sort(); v });
    measure(&mut out, "sort unstable", || { let mut v: Vec<u32> = (0..n as u32).map(|i| i.wrapping_mul(2654435761)).collect(); v.sort_unstable(); v });
    measure(&mut out, "sort by cached key", || { let mut v: Vec<u32> = (0..n as u32).collect(); v.sort_by_cached_key(|i| i.wrapping_mul(2654435761)); v });
    measure(&mut out, "closures", || { let b: Vec<Box<dyn Fn(usize) -> usize>> = (0..n / 10).map(|i| Box::new(move |v| v + i) as Box<dyn Fn(usize) -> usize>).collect(); b });
    measure(&mut out, "chars to string", || "häßlich".chars().rev().collect::<String>());
    measure(&mut out, "lossy", || String::from_utf8_lossy(b"ok \xff bad").into_owned());
    measure(&mut out, "nothing", || 5);
    let _ = writeln!(out, "largest alignment {} peak above live {}", LARGEST_ALIGN.load(Ordering::Relaxed), PEAK.load(Ordering::Relaxed) >= LIVE.load(Ordering::Relaxed));
    out
}
