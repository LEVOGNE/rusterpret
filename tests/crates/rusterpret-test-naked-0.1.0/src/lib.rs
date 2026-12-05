use std::sync::atomic::{AtomicI32, Ordering};

static STARTED: AtomicI32 = AtomicI32::new(0);

pub extern "C" fn start() {
    STARTED.store(5, Ordering::Relaxed);
}

pub fn started() -> i32 {
    STARTED.load(Ordering::Relaxed)
}

#[unsafe(naked)]
pub extern "C" fn trampoline() {
    core::arch::naked_asm!(
        ".pushsection .init_array,\"aw\"",
        ".balign 8",
        ".quad {start}",
        ".popsection",
        "ret",
        start = sym start,
    );
}
