pub fn place() -> &'static str { file!() }
pub fn third(v: &[i32]) -> i32 { v[2] }
pub fn manifest() -> &'static str { env!("CARGO_MANIFEST_DIR") }
pub fn envs() -> String { format!("{:?} {:?} {:?}", option_env!("HOME"), option_env!("TMPDIR"), option_env!("SECRET_PROBE")) }
