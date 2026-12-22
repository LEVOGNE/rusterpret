pub fn value() -> i32 {
    if cfg!(feature = "loud") { 10 } else { 1 }
}
