#[link(name = "c", kind = "dylib")]
unsafe extern "C" {}
pub fn run() -> i32 { mylib::value() }
