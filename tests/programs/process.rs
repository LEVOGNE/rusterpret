use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;

#[cfg(target_vendor = "apple")]
type Key = std::ffi::c_ulong;

#[cfg(not(target_vendor = "apple"))]
type Key = std::ffi::c_uint;

unsafe extern "C" {
    fn pthread_key_create(
        key: *mut Key,
        destructor: Option<unsafe extern "C" fn(*mut c_void)>,
    ) -> i32;
    fn pthread_setspecific(key: Key, value: *const c_void) -> i32;
    fn pthread_getspecific(key: Key) -> *mut c_void;
}

struct Probe;

impl Probe {
    unsafe extern "C" fn last(value: *mut c_void) {
        print!(", the destructor of a key with {}", value as usize);
    }

    fn thread() -> String {
        let current = std::thread::current();
        format!("{:?} {:?}", current.name(), current.id())
    }

    fn keys() -> String {
        let (mut first, mut second): (Key, Key) = (Key::MAX, Key::MAX);
        unsafe {
            let made = pthread_key_create(&mut first, Some(Self::last));
            let again = pthread_key_create(&mut second, None);
            let before = pthread_getspecific(first) as usize;
            let set = pthread_setspecific(first, 7 as *const c_void);
            let other = pthread_setspecific(second, 9 as *const c_void);
            let after = pthread_getspecific(first) as usize + pthread_getspecific(second) as usize;
            format!(
                "{made} {again} {} {before} {set} {other} {after} {}",
                second - first,
                first < 1 << 16 && second < 1 << 16
            )
        }
    }

    fn blocks(seed: u8) -> String {
        let mut seen = Vec::new();
        for (size, align) in [(1usize, 1usize), (24, 8), (100, 16), (64, 64), (4096, 4096), (3, 2)] {
            let layout = Layout::from_size_align(size, align).expect("layout");
            let half = Layout::from_size_align(size.div_ceil(2), align).expect("layout");
            let triple = Layout::from_size_align(size * 3, align).expect("layout");
            let filled = |at: usize| (at as u8).wrapping_add(seed);
            unsafe {
                let plain = System.alloc(layout);
                let zeroed = System.alloc_zeroed(layout);
                for at in 0..size {
                    plain.add(at).write(filled(at));
                }
                let zeros = (0..size).filter(|at| zeroed.add(*at).read() == 0).count();
                let grown = System.realloc(plain, layout, triple.size());
                let kept = (0..size)
                    .filter(|at| grown.add(*at).read() == filled(*at))
                    .count();
                let shrunk = System.realloc(grown, triple, half.size());
                let left = (0..half.size())
                    .filter(|at| shrunk.add(*at).read() == filled(*at))
                    .count();
                seen.push(format!(
                    "{size}/{align}: {} {} {zeros} {kept} {left}",
                    zeroed as usize % align,
                    shrunk as usize % align
                ));
                System.dealloc(shrunk, half);
                System.dealloc(zeroed, layout);
            }
        }
        seen.join(", ")
    }
}

pub fn run(x: i32) -> i32 {
    match x {
        1 => print!("{}", Probe::thread()),
        2 => print!("{}", Probe::keys()),
        3 | 4 => print!("{}", Probe::blocks(x as u8)),
        5 => {
            print!("{}, ", Probe::thread());
            panic!("after the handle of the thread was made");
        }
        6 => {
            print!("{} and {}", Probe::keys(), Probe::thread());
        }
        _ => {}
    }
    x + 1
}
