pub fn got() -> &'static [u8] { include_bytes!("/proc/self/cwd/Cargo.toml") }
