#[link(name = "c", kind = "static", modifiers = "+whole-archive")]
unsafe extern "C" {}
pub fn run() -> i32 { mylib::value() }
