#[link(name = "c")]
unsafe extern "C" {}
pub fn run() -> i32 { mylib::value() }
