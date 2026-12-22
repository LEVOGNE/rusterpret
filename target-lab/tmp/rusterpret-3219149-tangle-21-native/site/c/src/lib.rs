pub fn checked() -> bool {
    cfg!(debug_assertions)
}

pub fn added(value: i32) -> i32 {
    std::hint::black_box(value) + std::hint::black_box(2)
}
