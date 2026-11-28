use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

pub fn run(x: i32) -> String {
    panic::set_hook(Box::new(|info| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        if let Some(location) = info.location() {
            CALLS.fetch_add(location.line() as usize * 100, Ordering::SeqCst);
        }
    }));
    let first = panic::catch_unwind(AssertUnwindSafe(|| {
        if x > 0 {
            panic!("with a hook");
        }
        x
    }));
    let hooked = CALLS.load(Ordering::SeqCst);
    drop(panic::take_hook());
    let second = panic::catch_unwind(AssertUnwindSafe(|| [1, 2, 3][x as usize + 2]));
    format!(
        "{} {hooked} {} {}",
        first.is_err(),
        second.is_err(),
        CALLS.load(Ordering::SeqCst)
    )
}
