#[cfg(target_os = "macos")]
pub fn run() -> String {
    format!("mac {}", m::value())
}

#[cfg(target_os = "linux")]
pub fn run() -> String {
    format!("linux {}", l::value())
}
