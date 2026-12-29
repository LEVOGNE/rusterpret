#![deny(unsafe_code)]
#[repr(C)]
struct Limit {
    soft: u64,
    hard: u64,
}

#[allow(unsafe_code)]
unsafe extern "C" {
    safe fn getrlimit(resource: i32, limit: &mut Limit) -> i32;
    safe fn setrlimit(resource: i32, limit: &Limit) -> i32;
}

struct Descriptors;

impl Descriptors {
    const OPEN: i32 = if cfg!(target_vendor = "apple") { 8 } else { 7 };

    fn run() {
        let mut limit = Limit { soft: 0, hard: 0 };
        let read = getrlimit(Self::OPEN, &mut limit);
        println!("read {read}: soft {} hard {}", limit.soft, limit.hard);
        let raised = Limit { soft: limit.hard.min(limit.soft + 64), hard: limit.hard };
        let set = setrlimit(Self::OPEN, &raised);
        let mut after = Limit { soft: 0, hard: 0 };
        getrlimit(Self::OPEN, &mut after);
        println!("set {set}: soft {} hard {}", after.soft, after.hard);
    }
}

fn main() {
    Descriptors::run();
}
