use std::sync::atomic::{AtomicI32, Ordering};

pub static COUNT: AtomicI32 = AtomicI32::new(0);

pub const STEP: i32 = 10;

pub fn bump() -> i32 {
    COUNT.fetch_add(STEP, Ordering::Relaxed) + STEP
}
