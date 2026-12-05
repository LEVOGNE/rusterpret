#[link(name = "util")]
#[link(name = "rt")]
#[link(name = "pthread")]
#[link(name = "m")]
#[link(name = "dl")]
#[link(name = "c")]
extern "C" {}

pub fn value() -> i32 {
    7
}
