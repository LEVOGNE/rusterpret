#[track_caller]
pub fn tracked() -> String {
    std::panic::panic_any("F8 local panic")
}

pub fn ordinary() -> String {
    std::panic::panic_any("F8 local panic")
}
