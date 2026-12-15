#[link(name = "c", modifiers = "+verbatim")]
unsafe extern "C" {}
pub fn run() -> i32 { mylib::value() }
