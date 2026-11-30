use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicPtr, AtomicU8, AtomicU64, Ordering};

pub fn run(x: i32) -> i64 {
    let a = AtomicI32::new(x);
    let u = AtomicU64::new(x as u64 & 0xff);
    let b = AtomicU8::new(200);
    let i = AtomicIsize::new(-3);
    let mut target = 5i32;
    let p = AtomicPtr::new(&mut target as *mut i32);
    match x {
        0 => a.fetch_max(7, Ordering::SeqCst) as i64,
        1 => a.fetch_min(-7, Ordering::SeqCst) as i64,
        2 => u.fetch_max(7, Ordering::SeqCst) as i64,
        3 => u.fetch_min(1, Ordering::SeqCst) as i64,
        4 => a.fetch_nand(6, Ordering::SeqCst) as i64 + a.load(Ordering::SeqCst) as i64,
        5 => a.fetch_and(6, Ordering::SeqCst) as i64 + a.load(Ordering::SeqCst) as i64,
        6 => a.fetch_or(8, Ordering::SeqCst) as i64 + a.load(Ordering::SeqCst) as i64,
        7 => a.fetch_xor(15, Ordering::SeqCst) as i64 + a.load(Ordering::SeqCst) as i64,
        8 => b.fetch_add(100, Ordering::SeqCst) as i64 + b.load(Ordering::SeqCst) as i64,
        9 => i.swap(9, Ordering::SeqCst) as i64 + i.load(Ordering::SeqCst) as i64,
        10 => unsafe { *p.load(Ordering::SeqCst) as i64 },
        11 => {
            let mut other = 11i32;
            let old = p.swap(&mut other, Ordering::SeqCst);
            unsafe { (*old + *p.load(Ordering::SeqCst)) as i64 }
        }
        12 => a.compare_exchange_weak(12, 1, Ordering::SeqCst, Ordering::Relaxed).unwrap_or(-1) as i64,
        13 => a.into_inner() as i64,
        14 => {
            let mut m = AtomicI32::new(3);
            *m.get_mut() += x;
            m.load(Ordering::Relaxed) as i64
        }
        15 => {
            std::sync::atomic::fence(Ordering::SeqCst);
            std::sync::atomic::compiler_fence(Ordering::SeqCst);
            std::hint::spin_loop();
            15
        }
        _ => 0,
    }
}
