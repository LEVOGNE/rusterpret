#[cfg(feature = "extra")]
pub fn value() -> i32 {
    c::value() + 10
}

#[cfg(not(feature = "extra"))]
pub fn value() -> i32 {
    0
}
