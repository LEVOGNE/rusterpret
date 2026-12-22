pub fn value() -> i32 {
    if cfg!(feature = "loud") { 100 } else { 1 }
}
