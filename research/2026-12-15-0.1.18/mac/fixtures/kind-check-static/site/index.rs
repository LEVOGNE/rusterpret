#[link(name = "c", kind = "static")]
unsafe extern "C" {}
pub fn run() -> i32 { mylib::value() }
