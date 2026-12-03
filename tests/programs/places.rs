use std::hint::black_box;
use std::panic::{self, AssertUnwindSafe};
use std::ptr::NonNull;
use std::sync::atomic::{
    AtomicBool, AtomicI64, AtomicPtr, AtomicUsize, Ordering, compiler_fence, fence,
};

fn order(index: usize) -> Ordering {
    black_box(
        [
            Ordering::Relaxed,
            Ordering::Release,
            Ordering::Acquire,
            Ordering::AcqRel,
            Ordering::SeqCst,
        ][index],
    )
}

fn located(x: i32) {
    let number = AtomicUsize::new(1);
    let flag = AtomicBool::new(false);
    let wide = AtomicI64::new(5);
    let mut byte = 3u8;
    let pointer = AtomicPtr::new(&mut byte as *mut u8);
    let unit: *const () = &();
    let mut place = ();
    let place: *mut () = &mut place;
    let dangling = NonNull::<()>::dangling();
    match x {
        1 => drop(number.load(order(1))),
        2 => drop(number.load(order(3))),
        3 => number.store(2, order(2)),
        4 => number.store(2, order(3)),
        5 => drop(number.compare_exchange(1, 2, Ordering::SeqCst, order(1))),
        6 => drop(number.compare_exchange(7, 2, Ordering::SeqCst, order(3))),
        7 => drop(wide.compare_exchange_weak(5, 6, Ordering::Relaxed, order(1))),
        8 => drop(wide.compare_exchange_weak(5, 6, Ordering::Relaxed, order(3))),
        9 => fence(order(0)),
        10 => compiler_fence(order(0)),
        11 => drop(flag.load(order(3))),
        12 => flag.store(true, order(2)),
        13 => drop(flag.compare_exchange(false, true, order(1), order(3))),
        14 => drop(pointer.load(order(1))),
        15 => drop(number.try_update(Ordering::SeqCst, order(1), |n| Some(n + 1))),
        16 => drop(unsafe { unit.offset_from(unit) }),
        17 => drop(unsafe { place.offset_from(place) }),
        18 => drop(unsafe { dangling.offset_from(dangling) }),
        19 => drop(unsafe { dangling.offset_from_unsigned(dangling) }),
        20 => drop(unsafe { unit.offset_from_unsigned(unit) }),
        21 => drop(number.update(Ordering::SeqCst, order(3), |n| n + 1)),
        _ => drop(number.swap(3, Ordering::SeqCst)),
    }
}

pub fn run(x: i32) -> i32 {
    if x < 0 {
        panic::set_hook(Box::new(|info| {
            if let Some(place) = info.location() {
                println!("{}:{}:{}", place.file(), place.line(), place.column());
            }
        }));
        let caught = (1..=21)
            .filter(|case| panic::catch_unwind(AssertUnwindSafe(|| located(*case))).is_err())
            .count();
        drop(panic::take_hook());
        return caught as i32;
    }
    located(x);
    0
}
