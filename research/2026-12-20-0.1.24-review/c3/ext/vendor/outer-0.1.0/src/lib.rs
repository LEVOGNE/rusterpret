pub fn file() -> &'static str { file!() }
pub fn manifest() -> &'static str { env!("CARGO_MANIFEST_DIR") }
pub fn boom(v: &[i32]) -> i32 { v[7] }
pub fn included() -> &'static str { include_str!("../data.txt") }
