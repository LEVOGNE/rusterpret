use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static ZEROED: AtomicUsize = AtomicUsize::new(0);
static GROWN: AtomicUsize = AtomicUsize::new(0);
static FREED: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ZEROED.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        GROWN.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(size, Ordering::Relaxed);
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        FREED.fetch_add(1, Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

struct Counted;

impl Counted {
    fn now() -> [usize; 5] {
        [&ALLOCATED, &ZEROED, &GROWN, &FREED, &BYTES].map(|count| count.load(Ordering::Relaxed))
    }

    fn during<T>(work: impl FnOnce() -> T) -> String {
        let before = Self::now();
        let made = work();
        let after = Self::now();
        drop(made);
        let last = Self::now();
        format!(
            "{:?} then {:?}",
            std::array::from_fn::<usize, 5, _>(|at| after[at] - before[at]),
            std::array::from_fn::<usize, 5, _>(|at| last[at] - after[at])
        )
    }
}

impl Counted {
    fn left(work: impl FnOnce()) -> String {
        let live = |counts: [usize; 5]| (counts[0] + counts[1]) as isize - counts[3] as isize;
        let before = live(Self::now());
        work();
        format!("{} blocks left after caught panics", live(Self::now()) - before)
    }
}

pub fn run(x: i32) -> i32 {
    let told = match x {
        1 => Counted::during(|| Box::new(7u64)),
        2 => Counted::during(|| (0..100).fold(Vec::new(), |mut list, number| {
            list.push(number);
            list
        })),
        3 => Counted::during(|| vec![0u8; 4096]),
        4 => Counted::during(|| "ab".repeat(50).to_uppercase()),
        5 => Counted::during(|| (0..10).map(|number| number.to_string()).collect::<Vec<String>>()),
        6 => Counted::during(|| std::rc::Rc::new(std::cell::RefCell::new(vec![1u16, 2, 3]))),
        7 => {
            std::panic::set_hook(Box::new(|_| {}));
            Counted::left(|| {
                for round in 0..10usize {
                    let _ = std::panic::catch_unwind(|| panic!("the round {round} gives up"));
                    let _ = std::panic::catch_unwind(|| [1, 2, 3][round + 3]);
                }
            })
        }
        _ => String::new(),
    };
    print!("{told}");
    x + 1
}
