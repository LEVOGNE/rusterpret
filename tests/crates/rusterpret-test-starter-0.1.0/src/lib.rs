use std::sync::atomic::{AtomicI32, Ordering};

static STARTED: AtomicI32 = AtomicI32::new(0);

extern "C" fn start() {
    STARTED.store(5, Ordering::Relaxed);
}

#[used]
#[link_section = ".init_array.00200"]
static START: extern "C" fn() = start;

pub fn started() -> i32 {
    STARTED.load(Ordering::Relaxed)
}
