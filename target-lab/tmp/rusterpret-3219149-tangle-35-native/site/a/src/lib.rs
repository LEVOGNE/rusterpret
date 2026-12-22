#[cfg(feature = "extra")]
pub fn value() -> i32 {
    c::value() + 100
}

#[cfg(not(feature = "extra"))]
pub fn value() -> i32 {
    0
}
