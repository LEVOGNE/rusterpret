use std::cell::RefCell;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

thread_local! {
    static KEPT: RefCell<Option<Noisy>> = RefCell::new(None);
}

pub fn run(x: i32) -> i32 {
    let _local = Noisy("local");
    print!("before the end, without a line feed");
    if x > 1 {
        KEPT.with(|kept| *kept.borrow_mut() = Some(Noisy("thread-local")));
    }
    if x >= 0 {
        std::process::exit(x * 7);
    }
    x
}
