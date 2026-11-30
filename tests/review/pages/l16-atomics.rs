use std::fmt::Write;
use std::sync::atomic::{AtomicBool, AtomicI8, AtomicI16, AtomicI32, AtomicI64, AtomicIsize, AtomicPtr, AtomicU8, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering};

macro_rules! exercise {
    ($out:expr, $atomic:ty, $int:ty) => {{
        let values: [$int; 9] = [0, 1, 2, <$int>::MAX, <$int>::MIN, <$int>::MAX / 2, <$int>::MIN / 2 + 1, 0x55 as $int, !(0x0f as $int)];
        let mut sum = 0xcbf29ce484222325u64;
        let mut wrong = 0;
        let mut note = |value: $int| sum = (sum ^ value as u64).wrapping_mul(0x100000001b3);
        for a in values {
            for b in values {
                let cell = <$atomic>::new(a);
                let old = cell.fetch_add(b, Ordering::SeqCst);
                wrong += (old != a || cell.load(Ordering::SeqCst) != a.wrapping_add(b)) as u32;
                note(cell.swap(a, Ordering::AcqRel));
                note(cell.fetch_sub(b, Ordering::Relaxed));
                wrong += (cell.load(Ordering::Acquire) != a.wrapping_sub(b)) as u32;
                cell.store(a, Ordering::Release);
                note(cell.fetch_max(b, Ordering::SeqCst));
                wrong += (cell.load(Ordering::SeqCst) != a.max(b)) as u32;
                cell.store(a, Ordering::SeqCst);
                note(cell.fetch_min(b, Ordering::SeqCst));
                wrong += (cell.load(Ordering::SeqCst) != a.min(b)) as u32;
                cell.store(a, Ordering::SeqCst);
                note(cell.fetch_and(b, Ordering::SeqCst));
                wrong += (cell.swap(a, Ordering::SeqCst) != a & b) as u32;
                note(cell.fetch_or(b, Ordering::SeqCst));
                wrong += (cell.swap(a, Ordering::SeqCst) != a | b) as u32;
                note(cell.fetch_xor(b, Ordering::SeqCst));
                wrong += (cell.swap(a, Ordering::SeqCst) != a ^ b) as u32;
                note(cell.fetch_nand(b, Ordering::SeqCst));
                wrong += (cell.swap(a, Ordering::SeqCst) != !(a & b)) as u32;
                let exchanged = cell.compare_exchange(b, 7 as $int, Ordering::SeqCst, Ordering::SeqCst);
                wrong += (exchanged != if a == b { Ok(a) } else { Err(a) }) as u32;
                note(cell.swap(a, Ordering::SeqCst));
                let mut weak = cell.compare_exchange_weak(a, b, Ordering::SeqCst, Ordering::Relaxed);
                while weak.is_err() {
                    weak = cell.compare_exchange_weak(a, b, Ordering::SeqCst, Ordering::Relaxed);
                }
                wrong += (cell.load(Ordering::SeqCst) != b) as u32;
                let updated = cell.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| v.checked_add(1));
                wrong += (updated != if b == <$int>::MAX { Err(b) } else { Ok(b) }) as u32;
                note(cell.into_inner());
            }
        }
        let mut cell = <$atomic>::new(5 as $int);
        *cell.get_mut() = 9 as $int;
        let _ = writeln!($out, "{}: checksum {:016x}, wrong {wrong}, {:?} {}", stringify!($atomic), sum, cell, cell.load(Ordering::SeqCst));
    }};
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);
static FLAGS: AtomicU32 = AtomicU32::new(0);
static HIGH_WATER: AtomicI64 = AtomicI64::new(i64::MIN);

pub fn run(x: i32) -> String {
    let mut out = String::new();
    match x.rem_euclid(4) {
        0 => {
            exercise!(out, AtomicU8, u8);
            exercise!(out, AtomicI8, i8);
            exercise!(out, AtomicU16, u16);
            exercise!(out, AtomicI16, i16);
        }
        1 => {
            exercise!(out, AtomicU32, u32);
            exercise!(out, AtomicI32, i32);
            exercise!(out, AtomicUsize, usize);
        }
        2 => {
            exercise!(out, AtomicU64, u64);
            exercise!(out, AtomicI64, i64);
            exercise!(out, AtomicIsize, isize);
        }
        _ => {
            for a in [false, true] {
                for b in [false, true] {
                    let flag = AtomicBool::new(a);
                    let results = (flag.fetch_and(b, Ordering::SeqCst), flag.swap(a, Ordering::SeqCst), flag.fetch_or(b, Ordering::SeqCst), flag.swap(a, Ordering::SeqCst), flag.fetch_xor(b, Ordering::SeqCst), flag.swap(a, Ordering::SeqCst), flag.fetch_nand(b, Ordering::SeqCst), flag.swap(a, Ordering::SeqCst), flag.fetch_not(Ordering::SeqCst), flag.swap(a, Ordering::SeqCst), flag.compare_exchange(b, !b, Ordering::SeqCst, Ordering::SeqCst), flag.load(Ordering::SeqCst));
                    let _ = writeln!(out, "{a} {b}: {results:?}");
                }
            }
            let mut targets = [1, 2, 3];
            let pointer = AtomicPtr::new(&mut targets[0] as *mut i32);
            let second = &mut targets[1] as *mut i32;
            let old = pointer.swap(second, Ordering::SeqCst);
            let exchanged = pointer.compare_exchange(second, old, Ordering::SeqCst, Ordering::SeqCst).is_ok();
            let failed = pointer.compare_exchange(second, std::ptr::null_mut(), Ordering::SeqCst, Ordering::SeqCst).is_err();
            let _ = writeln!(out, "pointer: {} {exchanged} {failed} {}", unsafe { *old }, unsafe { *pointer.load(Ordering::SeqCst) });
            for i in 0..100usize {
                COUNTER.fetch_add(i, Ordering::Relaxed);
                FLAGS.fetch_or(1 << (i % 32), Ordering::Relaxed);
                FLAGS.fetch_and(!(1 << ((i * 7) % 32)), Ordering::Relaxed);
                HIGH_WATER.fetch_max((i as i64 * 37 + x as i64) % 101 - 50, Ordering::Relaxed);
            }
            let _ = writeln!(out, "statics: {} {:#034b} {} {:?}", COUNTER.load(Ordering::SeqCst), FLAGS.load(Ordering::SeqCst), HIGH_WATER.load(Ordering::SeqCst), COUNTER);
        }
    }
    out
}
