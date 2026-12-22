pub fn value() -> i32 {
    if cfg!(feature = "std") { 100 } else { 1 }
}
