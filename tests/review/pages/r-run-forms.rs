#![allow(unused)]

mod helpers {
    pub fn double(v: i32) -> i32 {
        v.wrapping_mul(2)
    }
    pub mod deeper {
        pub fn run(v: i32) -> i32 {
            v.wrapping_add(1000)
        }
    }
}
use helpers::deeper::run as inner_run;

trait Entry {
    fn run(x: i32) -> i32;
}
struct Other;
impl Entry for Other {
    fn run(x: i32) -> i32 {
        x.wrapping_sub(1)
    }
}
impl Other {
    fn run_twice(x: i32) -> i32 {
        <Other as Entry>::run(<Other as Entry>::run(x))
    }
}

pub const fn run(x: i32) -> i32 {
    if x < -1000 {
        return run(x / 2);
    }
    x.wrapping_mul(3)
}

fn main_like() -> i32 {
    run(1) + inner_run(2) + Other::run_twice(3) + helpers::double(4)
}

static FROM_RUN: i32 = run(14);
const ALSO: i32 = run(-5000);
